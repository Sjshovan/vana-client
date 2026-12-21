use vana_touch_pad::{Overlay, Phase::*, Sample};

fn screen() -> Overlay {
    let mut pad = Overlay::default();
    pad.viewport([800, 400], true);
    pad
}

#[test]
fn default_layout_drives_both_sticks_and_a_short_cross_tap() {
    let mut pad = screen();
    assert!(!pad.touch(5, Down, [400., 200.]));
    assert!(pad.touch(1, Down, [210., 310.]));
    assert!(pad.touch(2, Down, [590., 310.]));
    pad.touch(1, Move, [226., 310.]);
    pad.touch(2, Move, [590., 260.]);
    pad.touch(3, Down, [710., 250.]);
    pad.touch(3, Up, [710., 250.]);
    let s: Sample = pad.poll();
    assert_eq!(s.buttons, 1 << 3);
    assert!((s.sticks[0][0] - 0.5).abs() < 0.001);
    assert_eq!(s.sticks[1], [0., 1.]);
    pad.touch(2, Cancel, [0.; 2]);
    let next = pad.poll();
    assert_eq!(next.buttons, 0);
    assert_eq!(next.sticks, [s.sticks[0], [0., 0.]]);
    pad.release();
    assert_eq!(pad.poll().sticks, [[0.; 2]; 2]);
}

#[test]
fn editor_saves_button_binding_position_scale_opacity_and_trigger_mode() {
    let mut pad = screen();
    let mut tap = |x, y| {
        assert!(pad.touch(9, Down, [x, y]));
        pad.touch(9, Up, [x, y]);
    };
    tap(20., 328.); // Side tab
    tap(82., 349.); // Edit
    tap(710., 250.); // Cross
    tap(351., 115.); // Choose Cancel
    tap(295., 22.); // Larger
    tap(341., 22.); // Less opaque
    tap(480., 22.); // Hold
    pad.touch(1, Down, [710., 208.]);
    pad.touch(1, Move, [650., 220.]);
    pad.touch(1, Up, [650., 220.]);
    assert_eq!(pad.poll().buttons, 0);
    pad.touch(1, Down, [595., 22.]); // Save
    pad.touch(1, Up, [595., 22.]);
    let saved = pad.settings().clone();
    assert!(saved.hold);
    assert_eq!(saved.bindings[3], 0);
    assert!(saved.opacity < 75);
    let encoded = serde_json::to_string(&saved).unwrap();
    let mut again = Overlay::new(serde_json::from_str(&encoded).unwrap());
    again.viewport([800, 400], true);
    assert!(again.touch(1, Down, [650., 266.]));
    assert_eq!(again.poll().buttons, 1 << saved.bindings[3]);
}

fn tap(pad: &mut Overlay, x: f32, y: f32) {
    assert!(pad.touch(10, Down, [x, y]));
    assert!(pad.touch(10, Up, [x, y]));
}

#[test]
fn lobby_pad_drives_menus_without_blocking_the_form_or_carrying_presses_into_the_world() {
    let mut pad = Overlay::default();
    pad.viewport([800, 400], false);
    assert!(!pad.touch(2, Down, [400., 200.]));
    assert!(!pad.touch(2, Down, [400., 23.]));
    pad.touch(3, Down, [210., 280.]);
    assert_eq!(pad.poll().buttons, 1 << 6);
    pad.touch(3, Up, [210., 280.]);
    tap(&mut pad, 90., 250.);
    assert_eq!(pad.poll().buttons, 1 << 7);
    tap(&mut pad, 752., 208.);
    assert_eq!(pad.poll().buttons, 1);
    assert!(pad.touch(1, Down, [710., 250.]));
    assert_eq!(pad.poll().buttons, 1 << 3);
    pad.viewport([800, 400], true);
    assert_eq!(pad.poll().buttons, 0);
    tap(&mut pad, 710., 250.);
    assert_eq!(pad.poll().buttons, 1 << 3);
}

#[test]
fn cancelling_changes_and_disabling_do_not_leave_stuck_keys() {
    let mut pad = screen();
    tap(&mut pad, 20., 328.);
    tap(&mut pad, 82., 349.);
    tap(&mut pad, 710., 250.);
    tap(&mut pad, 351., 115.);
    tap(&mut pad, 210., 23.);
    assert!(!pad.take_changed());
    assert_eq!(*pad.settings(), Default::default());
    pad.touch(1, Down, [90., 51.]);
    assert_eq!(pad.poll().buttons, 1 << 9);
    tap(&mut pad, 20., 328.);
    tap(&mut pad, 82., 307.);
    assert!(pad.take_changed());
    assert!(!pad.settings().enabled);
    assert_eq!(pad.poll().buttons, 0);
    assert!(!pad.touch(2, Down, [710., 250.]));
    assert!(pad.touch(1, Up, [90., 51.]));
    tap(&mut pad, 20., 328.);
    tap(&mut pad, 82., 307.);
    assert!(pad.settings().enabled);
    assert_eq!(pad.poll().buttons, 0);
}

#[test]
fn toolbar_starts_folded_and_does_not_take_a_held_stick() {
    let mut pad = screen();
    assert!(!pad.touch(8, Down, [400., 23.]));
    pad.touch(7, Down, [242., 310.]);
    tap(&mut pad, 20., 328.);
    assert!(pad.poll().sticks[0][0] > 0.99);
    tap(&mut pad, 20., 328.);
    assert!(!pad.touch(8, Down, [400., 23.]));
    assert!(pad.poll().sticks[0][0] > 0.99);
}

#[test]
fn a_cancelled_tab_drag_preserves_the_pad_and_old_layout_files() {
    let old = r#"{"enabled":true,"opacity":55,"hold":true}"#;
    let saved: vana_touch_pad::Settings = serde_json::from_str(old).unwrap();
    let mut pad = Overlay::new(saved.clone());
    pad.viewport([800, 400], true);
    assert!(pad.touch(1, Down, [242., 310.]));
    assert!(pad.touch(2, Down, [19., 328.]));
    pad.touch(2, Move, [780., 80.]);
    pad.touch(2, Cancel, [780., 80.]);
    assert_eq!(pad.settings(), &saved);
    assert!(!pad.take_changed());
    tap(&mut pad, 19., 328.);
    assert!(pad.poll().sticks[0][0] > 0.99);
    assert!(!pad.touch(3, Down, [400., 23.]));
}

#[test]
fn dragging_the_tool_buttons_docks_only_the_tab_and_remembers_the_edge() {
    let mut pad = screen();
    tap(&mut pad, 19., 328.);
    // Grab Edit, move across the screen, and dock it on the right without opening the editor.
    assert!(pad.touch(7, Down, [82., 349.]));
    pad.touch(7, Move, [785., 175.]);
    pad.touch(7, Up, [785., 175.]);
    assert!(pad.take_changed());
    assert!(pad.settings().enabled);
    let saved = serde_json::to_string(pad.settings()).unwrap();
    let mut pad = Overlay::new(serde_json::from_str(&saved).unwrap());
    pad.viewport([800, 400], false);
    assert!(!pad.touch(7, Down, [19., 328.]));
    tap(&mut pad, 710., 250.);
    assert_eq!(pad.poll().buttons, 1 << 3);
    tap(&mut pad, 781., 154.);
    assert!(pad.touch(7, Down, [718., 133.])); // Drag the power button without toggling it.
    pad.touch(7, Move, [5., 62.]);
    pad.touch(7, Up, [5., 62.]);
    assert!(pad.settings().enabled && pad.take_changed());
    tap(&mut pad, 19., 83.);
    tap(&mut pad, 82., 104.);
    tap(&mut pad, 710., 250.);
    assert_eq!(pad.poll().buttons, 0);
    tap(&mut pad, 210., 23.);
    assert!(!pad.take_changed());
}

#[test]
fn picker_offers_every_action_in_one_tap_without_changing_other_buttons() {
    let actions = [3, 0, 1, 2, 6, 7, 5, 4, 8, 11, 9, 12, 10, 13, 15, 14];
    for (i, action) in actions.into_iter().enumerate() {
        let mut pad = screen();
        tap(&mut pad, 20., 328.);
        tap(&mut pad, 82., 349.);
        tap(&mut pad, 668., 208.); // Square
        tap(&mut pad, 253. + (i % 4) as f32 * 98., 115. + (i / 4) as f32 * 41.);
        assert_eq!(pad.poll().buttons, 0);
        assert!(!pad.take_changed());
        tap(&mut pad, 595., 23.);
        let mut expected = vana_touch_pad::Settings::default();
        expected.bindings[1] = action;
        assert_eq!(*pad.settings(), expected);
        tap(&mut pad, 668., 208.);
        assert_eq!(pad.poll().buttons, 1 << action);
    }
}

#[test]
fn dragging_a_button_and_dismissing_a_picker_keep_the_binding() {
    let mut pad = screen();
    tap(&mut pad, 20., 328.);
    tap(&mut pad, 82., 349.);
    tap(&mut pad, 710., 250.);
    tap(&mut pad, 250., 69.); // Close the picker
    tap(&mut pad, 351., 115.); // Previous Cancel location
    pad.touch(1, Down, [710., 250.]);
    pad.touch(1, Move, [667., 220.]);
    pad.touch(1, Up, [667., 220.]);
    tap(&mut pad, 351., 115.);
    tap(&mut pad, 595., 23.);
    assert_eq!(pad.settings().bindings[3], 3);
    tap(&mut pad, 667., 220.);
    assert_eq!(pad.poll().buttons, 1 << 3);
}

#[test]
fn restore_only_cross_after_a_saved_directional_assignment() {
    let mut saved = vana_touch_pad::Settings::default();
    saved.hold = true;
    saved.bindings[3] = 4;
    let mut pad = Overlay::new(saved.clone());
    pad.viewport([800, 400], true);
    tap(&mut pad, 710., 250.);
    assert_eq!(pad.poll().buttons, 1 << 4);
    tap(&mut pad, 20., 328.);
    tap(&mut pad, 82., 349.);
    tap(&mut pad, 710., 250.);
    tap(&mut pad, 570., 69.); // Restore this button only
    tap(&mut pad, 400., 69.); // Reading the label must not cycle the action
    tap(&mut pad, 595., 23.);
    saved.bindings[3] = 3;
    assert_eq!(*pad.settings(), saved);
    tap(&mut pad, 710., 250.);
    assert_eq!(pad.poll().buttons, 1 << 3);
}

#[test]
fn dpad_slide_keeps_trigger_and_physical_camera_active() {
    let mut pad = screen();
    pad.touch(1, Down, [90., 51.]);
    pad.touch(2, Down, [90., 160.]);
    assert_eq!(pad.poll().buttons, 1 << 9 | 1 << 6);
    pad.touch(2, Move, [130., 208.]);
    let mut buttons = vec![9, 11];
    let mut axes = [0., 0., 0.2, 0.7, 0., 0.4];
    pad.poll().mix(&mut buttons, &mut axes);
    assert_eq!(buttons, [4, 9, 11]);
    assert_eq!(axes, [0., 0., 0.2, 0.7, 1., 0.4]);
    pad.touch(2, Move, [90., 208.]);
    assert_eq!(pad.poll().buttons, 1 << 9);
    pad.viewport([2340, 1080], true);
    assert_eq!(pad.poll().buttons, 0);
}

#[test]
fn saved_layout_survives_reopening_and_rejects_bad_bindings() {
    use vana_touch_pad::Settings;
    let path = std::env::temp_dir().join(format!("vana-pad-test-{}.json", std::process::id()));
    let settings = Settings::load(&path);
    settings.save(&path).unwrap();
    let mut changed = settings;
    changed.hold = true;
    changed.bindings[2] = 250;
    changed.save(&path).unwrap();
    let pad = Overlay::new(Settings::load(&path));
    assert!(pad.settings().hold);
    assert_eq!(pad.settings().bindings[2], 2);
    std::fs::write(&path, b"{").unwrap();
    assert_eq!(Settings::load(&path), Settings::default());
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn keyboard_moves_and_resizes_independently_and_reset_centres_it_again() {
    use vana_touch_pad::Request;
    let mut pad = screen();
    tap(&mut pad, 20., 328.);
    tap(&mut pad, 82., 349.);
    assert!(pad.touch(1, Down, [400., 295.]));
    pad.touch(1, Move, [540., 185.]);
    pad.touch(1, Up, [540., 185.]);
    tap(&mut pad, 295., 23.); // Larger
    tap(&mut pad, 295., 23.);
    assert_eq!(pad.request(), None);
    tap(&mut pad, 595., 23.); // Save
    let saved = serde_json::to_string(pad.settings()).unwrap();
    let mut pad = Overlay::new(serde_json::from_str(&saved).unwrap());
    pad.viewport([800, 400], true);
    tap(&mut pad, 558., 185.); // Inside the enlarged key only
    assert_eq!(pad.request(), Some(Request::Keyboard));
    assert_eq!(pad.poll().buttons, 0);
    assert!(!pad.touch(1, Down, [400., 295.]));
    tap(&mut pad, 351., 295.);
    assert_eq!(pad.poll().buttons, 1 << 15);
    tap(&mut pad, 449., 295.);
    assert_eq!(pad.poll().buttons, 1 << 14);

    tap(&mut pad, 20., 328.);
    tap(&mut pad, 82., 349.);
    tap(&mut pad, 533., 23.); // Reset
    tap(&mut pad, 595., 23.);
    assert_eq!(*pad.settings(), Default::default());
    tap(&mut pad, 400., 295.);
    assert_eq!(pad.request(), Some(Request::Keyboard));
    assert!(!pad.touch(1, Down, [540., 185.]));
}

#[test]
fn keyboard_stays_put_when_start_moves_and_is_editable_in_the_lobby() {
    let mut old = serde_json::to_value(vana_touch_pad::Settings::default()).unwrap();
    old.as_object_mut().unwrap().remove("keyboard");
    old["opacity"] = 55.into();
    let mut pad = Overlay::new(serde_json::from_value(old).unwrap());
    pad.viewport([800, 400], false);
    assert!(!pad.touch(1, Down, [400., 295.])); // No field focused
    tap(&mut pad, 20., 328.);
    tap(&mut pad, 82., 349.);
    pad.touch(1, Down, [449., 295.]);
    pad.touch(1, Move, [500., 180.]);
    pad.touch(1, Up, [500., 180.]);
    tap(&mut pad, 595., 23.);
    assert_eq!(pad.settings().opacity, 55);
    assert!(!pad.lobby_ime(true, false));
    tap(&mut pad, 400., 295.);
    assert!(pad.lobby_ime(true, false));
    pad.lobby_ime(false, false);
    tap(&mut pad, 20., 328.);
    tap(&mut pad, 82., 349.);
    pad.touch(1, Down, [400., 295.]);
    pad.touch(1, Move, [330., 200.]);
    pad.touch(1, Up, [330., 200.]);
    tap(&mut pad, 595., 23.);
    assert!(!pad.touch(1, Down, [330., 200.]));
    assert!(!pad.lobby_ime(true, false));
    tap(&mut pad, 330., 200.);
    assert!(pad.lobby_ime(true, false));
    assert_eq!(pad.request(), None);
}

#[test]
fn keyboard_and_speech_buttons_are_separate_from_pad_and_never_type_at_login() {
    use vana_touch_pad::Request;
    let mut pad = screen();
    tap(&mut pad, 400., 295.);
    assert_eq!(pad.request(), Some(Request::Keyboard));
    assert_eq!(pad.poll().buttons, 0);
    assert_eq!(pad.request(), None);
    pad.keyboard(Some([200., 180., 400., 150.]));
    assert!(!pad.touch(1, Down, [351., 295.])); // The live keyboard owns this area now.
    tap(&mut pad, 523., 157.);
    assert_eq!(pad.request(), Some(Request::Speak));
    tap(&mut pad, 580., 157.);
    assert_eq!(pad.request(), Some(Request::Keyboard));
    pad.keyboard(None);
    pad.viewport([800, 400], false);
    assert!(!pad.touch(1, Down, [400., 295.]));
    assert!(!pad.lobby_ime(true, false));
    tap(&mut pad, 400., 295.);
    assert!(pad.lobby_ime(true, false));
    tap(&mut pad, 90., 250.);
    assert!(!pad.lobby_ime(true, false));
    assert!(pad.lobby_ime(true, true));
    assert!(!pad.lobby_ime(false, false));
    assert_eq!(pad.request(), None);
}
