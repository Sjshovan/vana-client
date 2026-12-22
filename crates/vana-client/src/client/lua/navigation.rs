//! Per-mod navigation adapter. Keep one cancellable worker per mod. Share the terrain and snapshot doors.
use super::api;
use crate::client::ground::Ground;
use glam::Vec3;
use mlua::{Lua, Table};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::Duration;
use vana_navigation::{Goal, Progress, Search, Terrain};

impl Terrain for Ground {
    fn height(&self, p: Vec3, step: f32) -> Option<f32> {
        self.settle(p.x, p.z, p.y).filter(|y| (y - p.y).abs() <= step)
    }
    fn traverse(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        if from.distance_squared(to) > 64. {
            return None;
        }
        let got = self.walk(from, to, 1.2);
        (got.distance(to) < 0.12).then_some(got)
    }
}

fn point(t: &Table) -> mlua::Result<Vec3> {
    let p = Vec3::new(t.get("x")?, t.get("y")?, t.get("z")?);
    if p.is_finite() && p.abs().max_element() < 32768. { Ok(p) } else { Err(mlua::Error::runtime("Invalid waypoint")) }
}

#[derive(Default)]
pub(super) struct Planner(Option<Pending>);

struct Pending {
    cancel: Arc<AtomicBool>,
    result: mpsc::Receiver<Option<Vec<Vec3>>>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Pending {
    fn start(ground: Ground, mut search: Search) -> mlua::Result<Self> {
        let (send, result) = mpsc::sync_channel(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        std::thread::Builder::new()
            .name("wayfinder".into())
            .spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    if let Progress::Finished(path) = search.advance(&ground, Duration::from_millis(2)) {
                        let _ = send.send(path);
                        return;
                    }
                }
            })
            .map_err(mlua::Error::external)?;
        Ok(Self { cancel, result })
    }
}

impl Planner {
    pub(super) fn step(
        &mut self,
        lua: &Lua,
        ground: &Ground,
        start: Option<Table>,
        goals: Option<Table>,
    ) -> mlua::Result<(bool, Option<Table>)> {
        if let Some(start) = start {
            self.0 = None;
            let mut targets = Vec::new();
            if let Some(goals) = goals {
                for table in goals.sequence_values::<Table>().take(64) {
                    let t = table?;
                    targets.push(Goal {
                        centre: point(&t)?,
                        tolerance: t.get::<Option<f32>>("tolerance")?.unwrap_or(1.25),
                    });
                }
            }
            if targets.is_empty() {
                return Ok((true, None));
            }
            self.0 = Some(Pending::start(ground.clone(), Search::new(point(&start)?, targets))?);
        }
        let Some(search) = self.0.as_mut() else { return Ok((true, None)) };
        match search.result.try_recv() {
            Err(mpsc::TryRecvError::Empty) => Ok((false, None)),
            Err(mpsc::TryRecvError::Disconnected) => {
                self.0 = None;
                Ok((true, None))
            }
            Ok(path) => {
                self.0 = None;
                let Some(points) = path else { return Ok((true, None)) };
                let out = lua.create_table()?;
                let mut remaining = 0.;
                for (i, p) in points.iter().enumerate().rev() {
                    if let Some(b) = points.get(i + 1) {
                        remaining += (b.x - p.x).hypot(b.z - p.z);
                    }
                    out.raw_set(
                        i + 1,
                        lua.create_table_from([("x", p.x), ("y", p.y), ("z", p.z), ("remaining", remaining)])?,
                    )?;
                }
                Ok((true, Some(out)))
            }
        }
    }
}

pub(super) fn install(lua: &Lua) -> mlua::Result<()> {
    let nav = lua.create_table()?;
    let planner = std::rc::Rc::new(std::cell::RefCell::new(Planner::default()));
    let cancel = planner.clone();
    nav.set(
        "cancel",
        lua.create_function(move |_, ()| {
            cancel.borrow_mut().0 = None;
            Ok(())
        })?,
    )?;
    nav.set(
        "step",
        lua.create_function_mut(move |lua, (start, goals): (Option<Table>, Option<Table>)| {
            let Some(g) = api::world(lua)?.ground.as_ref() else { return Ok((true, None)) };
            planner.borrow_mut().step(lua, g, start, goals)
        })?,
    )?;
    nav.set(
        "reaches",
        lua.create_function(|lua, (a, b): (Table, Table)| {
            let (a, b) = (point(&a)?, point(&b)?);
            Ok(api::world(lua)?.ground.as_ref().is_some_and(|g| g.traverse(a, b).is_some()))
        })?,
    )?;
    #[cfg(target_os = "android")]
    super::mobile_picker::install(lua, &nav)?;
    lua.globals().set("nav", nav)
}
