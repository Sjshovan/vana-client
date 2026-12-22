use glam::Vec3;
use std::time::Duration;
use vana_navigation::{Goal, Progress, Search, Terrain};

// A small room with a wall between two grid columns. Only a swept segment can see it.
struct Room {
    opening: bool,
}

impl Terrain for Room {
    fn height(&self, p: Vec3, _: f32) -> Option<f32> {
        ((0.0..=12.0).contains(&p.x) && p.z.abs() <= 6.).then_some(0.)
    }

    fn traverse(&self, a: Vec3, b: Vec3) -> Option<Vec3> {
        if (a.x - 5.) * (b.x - 5.) <= 0. && a.x != b.x {
            let z = a.z + (b.z - a.z) * (5. - a.x) / (b.x - a.x);
            if !self.opening || z.abs() < 3. {
                return None;
            }
        }
        Some(b)
    }
}

fn solve(room: &Room, end: Vec3) -> Option<Vec<Vec3>> {
    let mut search = Search::new(Vec3::ZERO, vec![Goal { centre: end, tolerance: 0.5 }]);
    assert!(matches!(search.advance(room, Duration::ZERO), Progress::Searching));
    for _ in 0..100 {
        if let Progress::Finished(path) = search.advance(room, Duration::from_millis(1)) {
            return path;
        }
    }
    panic!("finite room did not finish")
}

#[test]
fn goes_around_the_wall_and_checks_the_last_segment() {
    let room = Room { opening: true };
    let end = Vec3::new(7., 0., 0.);
    let path = solve(&room, end).unwrap();
    assert_eq!(path.first(), Some(&Vec3::ZERO));
    assert_eq!(path.last(), Some(&end));
    assert!(path.iter().any(|p| p.z.abs() >= 3.));
    assert!(path.windows(2).all(|ab| room.traverse(ab[0], ab[1]).is_some()));
}

#[test]
fn no_guidance_through_a_wall_or_to_an_unreachable_floor() {
    assert!(solve(&Room { opening: false }, Vec3::new(7., 0., 0.)).is_none());
    assert!(solve(&Room { opening: true }, Vec3::new(7., -6., 0.)).is_none());
}

#[test]
fn a_candidate_must_pass_the_walking_check_even_after_a_repair() {
    let room = Room { opening: true };
    let start = Vec3::new(3., 0., 2.);
    let end = Vec3::new(7., 0., 2.);
    let preview = [start, end];
    assert!(room.traverse(start, end).is_none());
    let path = vana_navigation::validate(&room, &preview, || false).unwrap();
    assert_eq!(path.first(), Some(&start));
    assert_eq!(path.last(), Some(&end));
    assert!(path.windows(2).all(|ab| room.traverse(ab[0], ab[1]).is_some()));
    assert!(vana_navigation::validate(&Room { opening: false }, &preview, || false).is_none());
    assert!(vana_navigation::validate(&room, &preview, || true).is_none());
}
