use super::{Control, Fingers, Sample};
use egui::{Pos2, Rect, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

mod paint;

// Layout units at an 800 x 400 baseline. Stored centres are fractions of the current surface.
const DEFAULTS: [(f32, f32); 12] = [
    (90., 208.),
    (710., 208.),
    (210., 310.),
    (590., 310.),
    (90., 51.),
    (90., 103.),
    (710., 51.),
    (710., 103.),
    (290., 344.),
    (510., 344.),
    (351., 295.),
    (449., 295.),
];
const KEYBOARD: usize = DEFAULTS.len();
const GROUPS: [&str; 13] =
    ["D-pad", "Face", "Move", "Camera", "L2", "L1", "R2", "R1", "L3", "R3", "Select", "Start", "Keyboard"];
const BUTTONS: [u8; 8] = [9, 8, 12, 11, 10, 13, 15, 14];
const LABELS: [&str; 16] = [
    "Circle", "Square", "Triangle", "Cross", "Right", "Left", "Up", "Down", "L1", "L2", "L3", "R1", "R2", "R3",
    "Start", "Select",
];
const ACTIONS: [&str; 16] = [
    "Cancel",
    "Main menu",
    "Active window",
    "Confirm",
    "Right",
    "Left",
    "Up",
    "Down",
    "Autorun",
    "Ctrl macros",
    "Rest / lock",
    "Keyboard",
    "Alt macros",
    "View",
    "Log out",
    "Hide UI",
];
const DIRS: [Vec2; 4] = [Vec2::RIGHT, Vec2::LEFT, Vec2::UP, Vec2::DOWN];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Place {
    x: f32,
    y: f32,
    size: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub hold: bool,
    pub opacity: u8,
    pub bindings: [u8; 16],
    places: [Place; 12],
    // Keep the original fixed-length array readable in saved layouts.
    keyboard: Place,
    tools_right: bool,
    tools_y: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            hold: false,
            opacity: 75,
            bindings: std::array::from_fn(|i| i as u8),
            tools_right: false,
            tools_y: 0.82,
            places: DEFAULTS.map(|(x, y)| Place { x: x / 800., y: y / 400., size: 100 }),
            keyboard: Place { x: 0.5, y: 295. / 400., size: 100 },
        }
    }
}

impl Settings {
    fn place(&self, i: usize) -> &Place {
        if i == KEYBOARD { &self.keyboard } else { &self.places[i] }
    }

    fn place_mut(&mut self, i: usize) -> &mut Place {
        if i == KEYBOARD { &mut self.keyboard } else { &mut self.places[i] }
    }

    pub fn load(path: &Path) -> Self {
        std::fs::read(path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, path)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Request {
    Keyboard,
    Speak,
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Keyboard,
    Speak,
    Drawer,
    Restore,
    Power,
    Edit,
    Smaller,
    Larger,
    Dim,
    Bright,
    Macro,
    Save,
    Cancel,
    Reset,
    Bind(u8),
    Dismiss,
}

#[derive(Clone, Copy)]
struct Bar {
    area: Rect,
    action: Action,
    label: &'static str,
}

#[derive(Clone, Copy)]
enum Touch {
    Bar(Action),
    Keyboard,
    Tools { action: Action, start: Pos2, at: Option<Pos2> },
    Play(usize, Option<u8>),
    Drag { group: usize, offset: Vec2, start: Pos2, moved: bool },
    Blocked,
}

pub struct Overlay {
    settings: Settings,
    draft: Option<Settings>,
    selected: usize,
    button: Option<u8>,
    picking: bool,
    unit: f32,
    screen: Vec2,
    world: bool,
    lobby_field: bool,
    lobby_keyboard: bool,
    expanded: bool,
    contacts: BTreeMap<u64, Touch>,
    fingers: Fingers,
    dirty: bool,
    pub save_failed: bool,
    keyboard: Option<[f32; 4]>,
    request: Option<Request>,
}

impl Default for Overlay {
    fn default() -> Self {
        Self::new(Settings::default())
    }
}

impl Overlay {
    pub fn new(mut settings: Settings) -> Self {
        settings.opacity = settings.opacity.clamp(20, 100);
        for (i, b) in settings.bindings.iter_mut().enumerate() {
            if *b >= 16 {
                *b = i as u8;
            }
        }
        for p in settings.places.iter_mut().chain([&mut settings.keyboard]) {
            p.x = p.x.clamp(0., 1.);
            p.y = p.y.clamp(0., 1.);
            p.size = p.size.clamp(60, 160);
        }
        Self {
            settings,
            draft: None,
            selected: 0,
            button: None,
            picking: false,
            unit: 1.,
            screen: Vec2::ZERO,
            world: false,
            lobby_field: false,
            lobby_keyboard: false,
            expanded: false,
            contacts: BTreeMap::new(),
            fingers: Fingers::default(),
            dirty: false,
            save_failed: false,
            keyboard: None,
            request: None,
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }
    fn layout(&self) -> &Settings {
        self.draft.as_ref().unwrap_or(&self.settings)
    }
    /// Moving between lobby fields with the controller must not cover the buttons with Android's IME.
    /// Tapping the text field or keyboard icon still lets the platform edit the focused field.
    pub fn lobby_ime(&mut self, focused: bool, tapped: bool) -> bool {
        self.lobby_field = focused && !self.world && self.draft.is_none();
        self.lobby_keyboard = self.lobby_field && (tapped || self.lobby_keyboard || !self.settings.enabled);
        self.lobby_keyboard
    }

    pub fn request(&mut self) -> Option<Request> {
        self.request.take()
    }

    /// Attach the mic and dismiss keys to the existing Classic or Modern software keyboard.
    pub fn keyboard(&mut self, bounds: Option<[f32; 4]>) {
        if bounds.is_some() != self.keyboard.is_some() {
            self.release();
            self.draft = None;
            self.expanded = false;
            self.button = None;
            self.picking = false;
        }
        self.keyboard = bounds;
    }

    fn visible(&self) -> bool {
        self.keyboard.is_none() && (self.draft.is_some() || self.settings.enabled)
    }

    pub fn viewport(&mut self, pixels: [u32; 2], world: bool) {
        let [w, h] = pixels.map(|x| x as f32);
        let unit = (w / 800.).min(h / 400.).max(0.01);
        let screen = vec2(w, h) / unit;
        if self.screen != screen || self.unit != unit || self.world != world {
            self.release();
            if self.world != world {
                self.lobby_field = false;
                self.lobby_keyboard = false;
                self.expanded = false;
                self.draft = None;
            }
            (self.screen, self.unit, self.world) = (screen, unit, world);
        }
    }

    pub fn release(&mut self) {
        self.fingers = Fingers::default();
        self.contacts.clear();
    }

    fn groups(&self) -> std::ops::Range<usize> {
        0..if self.world || self.lobby_field || self.draft.is_some() { GROUPS.len() } else { KEYBOARD }
    }

    fn scale(&self, i: usize) -> f32 {
        self.layout().place(i).size as f32 / 100.
    }

    fn centre(&self, i: usize) -> Pos2 {
        let p = self.layout().place(i);
        let margin = match i {
            0 | 1 => vec2(68., 68.),
            2 | 3 => vec2(56., 56.),
            KEYBOARD => Vec2::splat(17.),
            _ => vec2(39., 21.),
        } * self.scale(i)
            + Vec2::splat(5.);
        let at = vec2(p.x * self.screen.x, p.y * self.screen.y);
        let top = if (at.x - self.screen.x * 0.5).abs() < 215. + margin.x { 96. } else { 0. };
        at.clamp(margin + vec2(0., top), self.screen - margin).to_pos2()
    }

    fn hit(&self, point: Pos2) -> Option<(usize, Option<u8>)> {
        for i in self.groups().rev() {
            let v = (point - self.centre(i)) / self.scale(i);
            match i {
                0 if v.length() <= 69. => return Some((0, direction(v))),
                1 => {
                    for (b, d) in DIRS.into_iter().enumerate() {
                        if (v - d * 42.).length() <= 25. {
                            return Some((1, Some(b as u8)));
                        }
                    }
                    if self.draft.is_some() && v.length() <= 65. {
                        return Some((1, None));
                    }
                }
                2 | 3 if v.length() <= 57. => return Some((i, None)),
                KEYBOARD => {
                    if v.x.abs() <= 16. && v.y.abs() <= 17. {
                        return Some((i, None));
                    }
                }
                4.. if v.x.abs() <= 39. && v.y.abs() <= 22. => return Some((i, Some(BUTTONS[i - 4]))),
                _ => {}
            }
        }
        None
    }

    fn control(&self, i: usize, b: Option<u8>, point: Pos2) -> Control {
        let delta = (point - self.centre(i)) / self.scale(i);
        if i == 2 || i == 3 {
            return Control::Stick { right: i == 3, x: delta.x / 32., y: -delta.y / 32. };
        }
        let button = if i == 0 { direction(delta) } else { b };
        button.map_or(Control::Neutral, |n| Control::Button {
            index: self.settings.bindings[n as usize],
            hold: self.settings.hold,
        })
    }

    fn tool_anchor(&self) -> Pos2 {
        let x = if self.settings.tools_right { self.screen.x - 19. } else { 19. };
        pos2(x, (self.settings.tools_y * self.screen.y).clamp(44., self.screen.y - 44.))
    }

    fn bars(&self) -> Vec<Bar> {
        use Action::*;
        let mut bars = Vec::new();
        if let Some(bounds) = self.keyboard {
            let [x, y, w, h] = bounds.map(|v| v / self.unit);
            let right = (x + w).clamp(134., self.screen.x - 4.);
            let cy = if y >= 44. {
                y - 23.
            } else if y + h + 44. <= self.screen.y {
                y + h + 23.
            } else {
                23.
            };
            bars.push(Bar {
                area: Rect::from_center_size(pos2(right - 84., cy), vec2(78., 36.)),
                action: Speak,
                label: "Speak",
            });
            bars.push(Bar {
                area: Rect::from_center_size(pos2(right - 20., cy), vec2(39., 36.)),
                action: Keyboard,
                label: "Close",
            });
            return bars;
        }
        let mut add = |x: f32, y: f32, w: f32, action, label| {
            bars.push(Bar {
                area: Rect::from_center_size(pos2(self.screen.x * 0.5 + x, y), vec2(w, 36.)),
                action,
                label,
            })
        };
        if self.draft.is_some() {
            add(-190., 23., 58., Cancel, "Back");
            add(-142., 23., 32., Smaller, "-");
            add(-105., 23., 32., Larger, "+");
            add(-59., 23., 48., Dim, "Dim");
            add(-4., 23., 54., Bright, "Bright");
            add(64., 23., 72., Macro, if self.layout().hold { "Hold" } else { "Toggle" });
            add(133., 23., 58., Reset, "Reset");
            add(195., 23., 58., Save, "Save");
            if self.button.is_some() {
                add(168., 69., 68., Restore, "Default");
                if self.picking {
                    add(-150., 69., 78., Dismiss, "Close");
                    let order = [3, 0, 1, 2, 6, 7, 5, 4, 8, 11, 9, 12, 10, 13, 15, 14];
                    for (i, n) in order.into_iter().enumerate() {
                        add(
                            -147. + (i % 4) as f32 * 98.,
                            115. + (i / 4) as f32 * 41.,
                            93.,
                            Bind(n),
                            ACTIONS[n as usize],
                        );
                    }
                }
            }
        } else {
            let anchor = self
                .contacts
                .values()
                .find_map(|touch| match touch {
                    Touch::Tools { at, .. } => *at,
                    _ => None,
                })
                .unwrap_or_else(|| self.tool_anchor());
            bars.push(Bar { area: Rect::from_center_size(anchor, vec2(38., 50.)), action: Drawer, label: "" });
            if self.expanded {
                let x = anchor.x + if self.settings.tools_right { -63. } else { 63. };
                let button = |dy, action, label| Bar {
                    area: Rect::from_center_size(pos2(x, anchor.y + dy), vec2(78., 38.)),
                    action,
                    label,
                };
                bars.push(button(-21., Power, if self.settings.enabled { "Pad on" } else { "Pad off" }));
                if self.settings.enabled {
                    bars.push(button(21., Edit, "Edit"));
                }
            }
        }
        bars
    }

    fn action(&mut self, action: Action) {
        use Action::*;
        if action == Drawer {
            self.expanded = !self.expanded;
            return;
        }
        if matches!(action, Power | Edit) {
            self.expanded = false;
        }
        self.picking = false;
        self.fingers = Fingers::default();
        for target in self.contacts.values_mut() {
            *target = Touch::Blocked;
        }
        match action {
            Keyboard | Speak => {
                if self.world {
                    self.request = Some(if action == Keyboard { Request::Keyboard } else { Request::Speak });
                } else if action == Keyboard && self.lobby_field {
                    self.lobby_keyboard = true;
                }
            }
            Power => {
                self.settings.enabled = !self.settings.enabled;
                self.dirty = true;
            }
            Edit => {
                self.draft = Some(self.settings.clone());
                self.button = None;
            }
            Cancel => self.draft = None,
            Save => {
                if let Some(draft) = self.draft.take() {
                    self.settings = draft;
                    self.dirty = true;
                }
            }
            other => {
                if let Some(d) = &mut self.draft {
                    let size = &mut d.place_mut(self.selected).size;
                    match other {
                        Macro => d.hold = !d.hold,
                        Smaller => *size = (*size - 10).max(60),
                        Larger => *size = (*size + 10).min(160),
                        Dim => d.opacity = (d.opacity - 5).max(20),
                        Bright => d.opacity = (d.opacity + 5).min(100),
                        Bind(value) => {
                            if let Some(b) = self.button {
                                d.bindings[b as usize] = value;
                            }
                        }
                        Restore => {
                            if let Some(b) = self.button {
                                d.bindings[b as usize] = b;
                            }
                        }
                        Reset => {
                            *d = Settings {
                                enabled: d.enabled,
                                tools_right: d.tools_right,
                                tools_y: d.tools_y,
                                ..Settings::default()
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// Capture a finger at its start. Moving over a control never claims a game's existing drag.
    pub fn touch(&mut self, id: u64, phase: Phase, xy: [f32; 2]) -> bool {
        if self.screen.x < 799. {
            return false;
        }
        let point = pos2(xy[0] / self.unit, xy[1] / self.unit);
        let bar = || self.bars().iter().find(|b| b.area.contains(point)).map(|b| b.action);
        if phase == Phase::Down {
            let target = if let Some(action) = bar() {
                if matches!(action, Action::Drawer | Action::Power | Action::Edit) {
                    if self.contacts.values().any(|t| matches!(t, Touch::Tools { .. })) {
                        Touch::Blocked
                    } else {
                        Touch::Tools { action, start: point, at: None }
                    }
                } else {
                    Touch::Bar(action)
                }
            } else if self.visible()
                && let Some((i, b)) = self.hit(point)
            {
                if self.draft.is_some() {
                    self.selected = i;
                    self.button = b;
                    self.picking = false;
                    Touch::Drag { group: i, offset: point - self.centre(i), start: point, moved: false }
                } else if i == KEYBOARD {
                    Touch::Keyboard
                } else if matches!(i, 0 | 2 | 3)
                    && self.contacts.values().any(|v| matches!(v, Touch::Play(n, _) if *n == i))
                {
                    Touch::Blocked
                } else {
                    self.fingers.start(id, self.control(i, b, point));
                    Touch::Play(i, b)
                }
            } else if self.draft.is_some() {
                self.picking = false;
                Touch::Blocked
            } else {
                return false;
            };
            self.lobby_keyboard = false;
            self.contacts.insert(id, target);
            return true;
        }
        let Some(&target) = self.contacts.get(&id) else {
            return false;
        };
        if let Touch::Tools { action, start, at } = target {
            let clicked = phase == Phase::Up && bar() == Some(action);
            // A drag moves only the tool tab. Do not activate the button the drag began on.
            let moved = at.is_some() || point.distance(start) >= 5.;
            let mut anchor = self.tool_anchor() + (point - start);
            anchor.y = anchor.y.clamp(44., self.screen.y - 44.);
            anchor.x = anchor.x.clamp(19., self.screen.x - 19.);
            if phase == Phase::Move {
                self.contacts.insert(id, Touch::Tools { action, start, at: moved.then_some(anchor) });
            } else {
                self.contacts.remove(&id);
                if phase == Phase::Up && moved {
                    self.settings.tools_right = point.x >= self.screen.x / 2.;
                    self.settings.tools_y = anchor.y / self.screen.y;
                    self.expanded = false;
                    self.dirty = true;
                } else if clicked {
                    self.action(action);
                }
            }
            return true;
        }
        if phase == Phase::Move {
            match target {
                Touch::Play(i, b) => {
                    self.fingers.update(id, self.control(i, b, point));
                    if i == 0 {
                        self.contacts.insert(id, Touch::Play(i, direction((point - self.centre(i)) / self.scale(i))));
                    }
                }
                Touch::Drag { group: i, offset, start, moved } => {
                    if !moved && point.distance(start) < 4. {
                        return true;
                    }
                    self.contacts.insert(id, Touch::Drag { group: i, offset, start, moved: true });
                    if let Some(d) = &mut self.draft {
                        let at = point - offset;
                        let place = d.place_mut(i);
                        place.x = (at.x / self.screen.x).clamp(0., 1.);
                        place.y = (at.y / self.screen.y).clamp(0., 1.);
                    }
                }
                _ => {}
            }
        } else {
            let click = matches!(target, Touch::Bar(a) if phase == Phase::Up && Some(a) == bar());
            self.contacts.remove(&id);
            self.fingers.end(id, phase == Phase::Cancel);
            if click && let Touch::Bar(a) = target {
                self.action(a);
            } else if matches!(target, Touch::Keyboard)
                && phase == Phase::Up
                && matches!(self.hit(point), Some((KEYBOARD, _)))
            {
                self.action(Action::Keyboard);
            } else if let Touch::Drag { group, start, moved: false, .. } = target
                && phase == Phase::Up
                && point.distance(start) < 4.
                && group == self.selected
            {
                self.picking = self.button.is_some();
            }
        }
        true
    }

    pub fn poll(&mut self) -> Sample {
        let mut sample = Sample::default();
        self.fingers.poll(&mut sample);
        if !self.visible() || self.draft.is_some() {
            return Sample::default();
        }
        if !self.world {
            // Lobby menus read direction keys, not movement axes.
            let [x, y] = sample.sticks[0];
            if let Some(n) = direction(vec2(x, -y) * 24.) {
                sample.buttons |= 1 << self.settings.bindings[n as usize];
            }
            sample.sticks = [[0.; 2]; 2];
        }
        sample
    }
}

fn direction(v: Vec2) -> Option<u8> {
    if v.length() < 9. {
        None
    } else if v.x.abs() > v.y.abs() {
        Some(if v.x > 0. { 4 } else { 5 })
    } else {
        Some(if v.y < 0. { 6 } else { 7 })
    }
}
