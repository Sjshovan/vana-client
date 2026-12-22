//! The zone browser and pin editor hand a single confirmed choice back to the requesting VM.
use super::{World, api};
use crate::dat::names::NameSource;
use jni::objects::{JClass, JString, JValue};
use mlua::{Lua, Table};
use std::sync::{
    Mutex,
    atomic::{AtomicI64, Ordering},
};
use vana_navigation::places::Places;

struct Picker {
    id: i64,
    here: u16,
    nearby: Vec<u16>,
    names: Places,
    reply: Option<(i32, String)>,
}
static PICKER: Mutex<Option<Picker>> = Mutex::new(None);
static NEXT: AtomicI64 = AtomicI64::new(1);

#[derive(Default)]
struct Panel {
    visible: bool,
    available: bool,
    requested: bool,
    request: Option<i64>,
}

impl Drop for Panel {
    fn drop(&mut self) {
        if let Ok(mut slot) = PICKER.lock()
            && slot.as_ref().is_some_and(|p| Some(p.id) == self.request)
        {
            *slot = None;
        }
    }
}

pub(in crate::client) fn panel(w: &World) -> Option<&Lua> {
    if w.lua.all_hidden.get() {
        return None;
    }
    w.lua
        .vms
        .iter()
        .find(|vm| {
            vm.manifest.id == "wayfinder"
                && vm.suspended.is_none()
                && vm.st.borrow().granted.iter().any(|g| g == "input.capture")
        })
        .map(|vm| &vm.lua)
}

pub(in crate::client) fn open(w: &World) -> bool {
    panel(w).is_some_and(|lua| lua.app_data_ref::<Panel>().is_some_and(|p| p.visible))
}

/// Keep all three copies of the Mods list in sync, then let the normal mod change handler
/// load or unload the VM. Opening the map never dispatches a line to chat or the server.
pub(in crate::client) fn tools(
    w: &mut World,
    mods: &mut [crate::config::ModRef],
    pad: &mut vana_touch_pad::Overlay,
) -> Option<bool> {
    use vana_touch_pad::ToolRequest;
    let request = pad.take_tool_request();
    if request.is_none() && !pad.drawer_open() {
        return None;
    }
    let (name, job) = super::super::uiconf::at(w);
    let job = job.as_deref();
    let state = mods.iter().find(|m| m.name == "wayfinder").and_then(|m| m.active(Some(&name), job));
    let ready = panel(w).is_some_and(|lua| lua.app_data_ref::<Panel>().is_some_and(|p| p.available));
    pad.wayfinder(state, ready);
    match request? {
        ToolRequest::OpenWayfinder => {
            if state == Some(true)
                && ready
                && let Some(mut p) = panel(w)?.app_data_mut::<Panel>()
            {
                p.requested = true;
            }
            None
        }
        ToolRequest::WayfinderEnabled(on) => {
            let switch = |list: &mut [crate::config::ModRef]| super::android_wayfinder::switch(list, &name, job, on);
            if !switch(mods) {
                return None;
            }
            if let Some(s) = w.settings.as_mut() {
                switch(&mut s.s.mods);
            }
            if let Some(mm) = w.modmgr.as_mut() {
                switch(&mut mm.s.s.mods);
            }
            Some(on)
        }
    }
}

pub(super) fn install(lua: &Lua, nav: &Table) -> mlua::Result<()> {
    super::super::tools_map::install(lua, nav)?;
    lua.set_app_data(Panel::default());
    nav.set(
        "drawer",
        lua.create_function(|lua, available: bool| {
            let Some(mut p) = lua.app_data_mut::<Panel>() else { return Ok(false) };
            p.available = available;
            Ok(std::mem::take(&mut p.requested) && available)
        })?,
    )?;
    nav.set(
        "visible",
        lua.create_function(|lua, visible: bool| {
            if let Some(mut p) = lua.app_data_mut::<Panel>() {
                p.visible = visible;
            }
            Ok(())
        })?,
    )?;
    nav.set(
        "picker",
        lua.create_function(|lua, (zones, near, label): (Table, Vec<u16>, Option<String>)| {
            api::need(lua, "input.capture")?;
            let world = api::world(lua)?;
            let gu = api::gu(lua).ok();
            let mut names = Places::default();
            let mut rows = Vec::new();
            if label.is_none() {
                let mut regions = std::collections::HashMap::new();
                if let Some(ui) = gu {
                    for (key, ids) in ui.region_groups() {
                        if let Some(name) = ui.item_msg(0x13, *key as usize).filter(|s| !s.is_empty()) {
                            for &id in ids {
                                regions.entry(id).or_insert_with(|| name.clone());
                            }
                        }
                    }
                }
                let Some(source) = world.names.as_ref() else { return Ok(false) };
                for id in zones.sequence_values::<u16>().take(512) {
                    let id = id?;
                    let Some(name) = source.place(id.into()).filter(|s| !s.is_empty()) else { continue };
                    names.add(id, &name);
                    let area = regions.get(&id).map(String::as_str).unwrap_or("Other areas");
                    rows.push(serde_json::json!([id, name, area]));
                }
            }
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let request = serde_json::json!({"label":label,"here":world.zone,"near":near,"zones":rows}).to_string();
            let Ok(mut slot) = PICKER.lock() else { return Ok(false) };
            *slot = Some(Picker { id, here: world.zone.unwrap_or_default(), nearby: near, names, reply: None });
            drop(slot);
            let ok = crate::android_fs::with_activity(|env, activity| {
                let payload = env.new_string(request)?;
                env.call_method(
                    activity,
                    "showWayfinder",
                    "(JLjava/lang/String;)V",
                    &[JValue::Long(id), JValue::Object(&payload)],
                )?;
                Ok(())
            })
            .is_ok();
            if ok {
                if let Some(mut p) = lua.app_data_mut::<Panel>() {
                    p.request = Some(id);
                }
            } else if let Ok(mut slot) = PICKER.lock() {
                *slot = None;
            }
            Ok(ok)
        })?,
    )?;
    nav.set(
        "choice",
        lua.create_function(|lua, ()| {
            let Some(mut panel) = lua.app_data_mut::<Panel>() else { return Ok((None, None)) };
            if let Some(id) = panel.request
                && let Ok(mut slot) = PICKER.lock()
                && let Some(p) = slot.as_mut().filter(|p| p.id == id)
                && let Some((zone, label)) = p.reply.take()
            {
                panel.request = None;
                *slot = None;
                return Ok((Some(zone), Some(label)));
            }
            Ok((None, None))
        })?,
    )?;
    Ok(())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_vanaclient_WayfinderPicker_matches(
    mut env: jni::JNIEnv<'_>,
    _: JClass<'_>,
    id: i64,
    text: JString<'_>,
) -> jni::sys::jintArray {
    let Ok(query) = env.get_string(&text) else { return std::ptr::null_mut() };
    let query: String = query.into();
    let Ok(slot) = PICKER.lock() else { return std::ptr::null_mut() };
    let Some(p) = slot.as_ref().filter(|p| p.id == id) else { return std::ptr::null_mut() };
    let matches: Vec<i32> = p.names.ranked(&query, p.here, &p.nearby).into_iter().map(i32::from).collect();
    let Ok(a) = env.new_int_array(matches.len() as i32) else { return std::ptr::null_mut() };
    if env.set_int_array_region(&a, 0, &matches).is_err() {
        return std::ptr::null_mut();
    }
    a.into_raw()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_vanaclient_WayfinderPicker_complete(
    mut env: jni::JNIEnv<'_>,
    _: JClass<'_>,
    id: i64,
    zone: i32,
    text: JString<'_>,
) {
    if let Ok(mut slot) = PICKER.lock()
        && let Some(p) = slot.as_mut().filter(|p| p.id == id && p.reply.is_none())
    {
        let label: String = env.get_string(&text).map(Into::into).unwrap_or_default();
        p.reply = Some((zone, label.chars().filter(|c| !c.is_control()).take(64).collect()));
    }
}
