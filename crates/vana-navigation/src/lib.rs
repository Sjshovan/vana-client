//! Incremental route planning for a loaded zone. The client owns collision and movement.
use glam::Vec3;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::time::{Duration, Instant};

pub trait Terrain {
    fn height(&self, p: Vec3, step: f32) -> Option<f32>;
    fn traverse(&self, from: Vec3, to: Vec3) -> Option<Vec3>;
}

#[derive(Clone, Copy)]
pub struct Goal {
    pub centre: Vec3,
    pub tolerance: f32,
}

#[derive(Clone, Copy)]
struct Node {
    p: Vec3,
    cost: f32,
    parent: Option<usize>,
}

struct Edge(Node, f32);
impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        self.1 == other.1
    }
}
impl Eq for Edge {}
impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Edge {
    fn cmp(&self, other: &Self) -> Ordering {
        other.1.total_cmp(&self.1)
    }
}

pub struct Search {
    start: Vec3,
    goals: Vec<Goal>,
    open: BinaryHeap<Edge>,
    closed: HashSet<(i32, i32, i32)>,
    nodes: Vec<Node>,
    step: f32,
}

pub enum Progress {
    Searching,
    Finished(Option<Vec<Vec3>>),
}

fn distance(a: Vec3, b: Vec3) -> f32 {
    (a.x - b.x).hypot(a.z - b.z)
}

impl Search {
    pub fn new(start: Vec3, goals: Vec<Goal>) -> Self {
        let near = goals.iter().any(|g| distance(g.centre, start) < 80.);
        let mut search = Self {
            start,
            goals,
            open: BinaryHeap::new(),
            closed: HashSet::new(),
            nodes: Vec::new(),
            step: if near { 2.0 } else { 3. },
        };
        search.seed();
        search
    }

    fn seed(&mut self) {
        self.open.clear();
        self.nodes.clear();
        self.closed.clear();
        self.open.push(Edge(Node { p: self.start, cost: 0., parent: None }, 0.));
    }

    fn key(&self, p: Vec3) -> (i32, i32, i32) {
        (
            ((p.x - self.start.x) / self.step).round() as i32,
            (p.y / 1.5).round() as i32,
            ((p.z - self.start.z) / self.step).round() as i32,
        )
    }

    /// Only sweep edges when they reach the front of the queue. A rejected approach leaves
    /// the cell available from another direction. Keep floors separate at bridges and tunnels.
    pub fn advance(&mut self, ground: &impl Terrain, budget: Duration) -> Progress {
        let deadline = Instant::now() + budget;
        loop {
            if self.nodes.len() >= 48_000 || self.open.len() > 96_000 || self.open.is_empty() {
                if self.step > 2. {
                    self.step = 1.5;
                    self.seed();
                } else {
                    return Progress::Finished(None);
                }
            }
            if Instant::now() >= deadline {
                return Progress::Searching;
            }
            let Edge(mut node, _) = self.open.pop().unwrap();
            if self.closed.contains(&self.key(node.p)) {
                continue;
            }
            if let Some(i) = node.parent {
                let Some(at) = ground.traverse(self.nodes[i].p, node.p) else { continue };
                node.p = at;
            }
            if !self.closed.insert(self.key(node.p)) {
                continue;
            }
            let p = node.p;
            let index = self.nodes.len();
            self.nodes.push(node);
            for g in &self.goals {
                if distance(p, g.centre) > self.step * 1.6 {
                    continue;
                }
                let mut end = g.centre;
                let Some(height) = ground.height(end.with_y(p.y), self.step * 1.6) else { continue };
                end.y = height;
                if (height - g.centre.y).abs() > g.tolerance {
                    continue;
                }
                if let Some(at) = ground.traverse(p, end)
                    && (at.y - g.centre.y).abs() <= g.tolerance
                {
                    let mut path = vec![at];
                    let mut prev = Some(index);
                    while let Some(i) = prev {
                        path.push(self.nodes[i].p);
                        prev = self.nodes[i].parent;
                    }
                    path.reverse();
                    return Progress::Finished(Some(path));
                }
            }
            for i in -1..=1 {
                for j in -1..=1 {
                    if i == 0 && j == 0 {
                        continue;
                    }
                    let mut next = p + Vec3::new(i as f32, 0., j as f32) * self.step;
                    let len = distance(p, next);
                    let Some(y) = ground.height(next, len) else { continue };
                    next.y = y;
                    if self.closed.contains(&self.key(next)) {
                        continue;
                    }
                    let h = self.goals.iter().map(|g| distance(next, g.centre)).fold(f32::INFINITY, f32::min);
                    let cost = node.cost + len;
                    self.open.push(Edge(Node { p: next, cost, parent: Some(index) }, cost + 1.65 * h));
                }
            }
        }
    }
}
pub mod places;
