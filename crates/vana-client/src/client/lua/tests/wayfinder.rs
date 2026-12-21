use super::repo_mod_vm;
use crate::client::ground::Ground;
use crate::dat::zone;
use glam::Vec3;
use mlua::Table;
use std::path::Path;

#[test]
fn android_adds_wayfinder_on_upgrade_and_keeps_player_choices() {
    use super::super::{android_defaults_at, ensure_touch_controls, manifest, read_json};
    use std::fs;
    let root = std::env::temp_dir().join(format!("vana-gps-{}-{}", std::process::id(), getrandom::u64().unwrap()));
    let mods = root.join("mods");
    let data = root.join("mod-data");
    let mut cfg = crate::config::Config::default();
    assert!(ensure_touch_controls(&mods, &data, &mut cfg));
    let grants = data.join("grants.json");
    let prior = read_json(&grants);
    assert!(android_defaults_at(&mods, &data, &mut cfg));
    let dir = mods.join("wayfinder");
    let m = manifest::read(&dir).unwrap();
    assert_eq!(m.name, "Wayfinder");
    assert_eq!(m.permissions, ["input.capture"]);
    assert!(cfg.mods.iter().any(|r| r.name == m.id && r.enabled));
    let mut granted = read_json(&grants);
    assert_eq!(granted["touch-controls"], prior["touch-controls"]);
    assert_eq!(granted["wayfinder"], serde_json::json!(["input.capture"]));
    let vm = repo_mod_vm(&dir);
    vm.lua.load(std::fs::read(dir.join("init.lua")).unwrap()).exec().unwrap();
    assert!(!dir.join("tests").exists());
    cfg.mods.iter_mut().find(|r| r.name == m.id).unwrap().enabled = false;
    granted["wayfinder"] = serde_json::json!([]);
    fs::write(&grants, serde_json::to_vec(&granted).unwrap()).unwrap();
    assert!(!android_defaults_at(&mods, &data, &mut cfg));
    assert!(!cfg.mods.iter().any(|r| r.name == m.id && r.enabled));
    assert_eq!(read_json(&grants), granted);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn zone_links_match_the_clients_walking_exits() {
    let vm = repo_mod_vm(&Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/wayfinder"));
    let links = vm.lua.load("return require('links')").eval::<Table>().unwrap();
    let mut rows = Vec::new();
    for pair in links.pairs::<u16, Table>() {
        let (from, row) = pair.unwrap();
        for i in (1..=row.raw_len()).step_by(2) {
            let token = row.get::<String>(i).unwrap();
            let to = row.get::<u16>(i + 1).unwrap();
            rows.push(format!("{from} {token} {to}"));
        }
    }
    let mut want: Vec<_> = include_str!("../../../../data/zonelines.txt")
        .lines()
        .filter(|s| !s.starts_with('#') && s.split_whitespace().next() != s.split_whitespace().last())
        .collect();
    rows.sort();
    want.sort();
    assert_eq!(rows, want);
}

/// An offline crossing with the player's own collision files. No game session or movement input.
#[test]
#[ignore = "requires a local FFXI installation"]
fn west_ronfaure_exit_on_local_ground() {
    let dir = crate::config::Config::load().ffxi_dir();
    let index = crate::dat::DatIndex::open(&dir).unwrap();
    let keys = zone::Keys::from_ffximain(&std::fs::read(crate::dat::ffximain(&dir)).unwrap()).unwrap();
    let scene = zone::load_scene(&keys, &index.read(zone::file_id(230)).unwrap()).unwrap();
    let ground = Ground::build(&scene);
    let exit = scene.regions.iter().find(|r| r.name.starts_with("z6e2")).unwrap();
    let vm = repo_mod_vm(&Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/wayfinder"));
    let lua = &vm.lua;
    let game = lua.globals().get::<Table>("game").unwrap();
    let [x, y, z] = exit.pos;
    let [w, h, d] = exit.scale.map(f32::abs);
    let corners = lua.create_table().unwrap();
    for [cx, cz] in exit.corners() {
        corners.push(lua.create_table_from([("x", cx), ("z", cz)]).unwrap()).unwrap();
    }
    let line = lua.create_table().unwrap();
    line.set("corners", corners).unwrap();
    line.set("name", exit.name.clone()).unwrap();
    line.set("centre", lua.create_table_from([("x", x), ("y", y), ("z", z)]).unwrap()).unwrap();
    line.set("size", lua.create_table_from([("x", w), ("y", h), ("z", d)]).unwrap()).unwrap();
    lua.globals().set("line", line).unwrap();
    let point = |t: Table| -> mlua::Result<Vec3> { Ok(Vec3::new(t.get("x")?, t.get("y")?, t.get("z")?)) };
    lua.scope(|scope| {
        game.set("floor", scope.create_function(|_, (a, b, c): (f32, f32, f32)| Ok(ground.settle(a, b, c)))?)?;
        game.set(
            "raycast",
            scope.create_function(|_, (a, b): (Table, Table)| Ok(ground.raycast(point(a)?, point(b)?)))?,
        )?;
        let path = lua
            .load(
                r#"
            local walk = require("walk")
            local goals = require("routes").exits(230,100,{line})
            local c = line.centre
            local start = { x=c.x, z=c.z+12 }
            start.y = assert(game.floor(start.x,start.z,c.y), "no ground at start")
            local step = walk.search(start,goals)
            for i=1,2000 do
              local done,path = step()
              if done then return assert(path, "no path to exit") end
            end
            error("search did not finish")
        "#,
            )
            .eval::<Table>()?;
        let mut p = point(path.get(1)?)?;
        assert!(!exit.contains(p.to_array()), "start inside trigger");
        for i in 2..=path.raw_len() {
            let b = point(path.get(i)?)?;
            let got = ground.walk(p, b, 1.2);
            assert!(got.distance(b) < 0.2, "{p:?} to {b:?} reached {got:?}");
            p = got;
        }
        assert!(exit.contains(p.to_array()), "route misses trigger at {p:?}");
        Ok(())
    })
    .unwrap();
}
