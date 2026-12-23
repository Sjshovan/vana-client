//! A menu-only instance of the PS2 overlay. Game remaps and the Tools master switch stay in the game.
use super::*;
use vana_touch_pad::{BUTTONS, Overlay, Phase};

pub(super) struct MenuPad {
    surface: Overlay,
    held: u16,
    repeat_at: f64,
}
impl MenuPad {
    fn new() -> Self {
        let mut surface = Overlay::new(Default::default());
        surface.server_menu(true);
        Self { surface, held: 0, repeat_at: 0. }
    }
    fn input(&mut self, ctx: &egui::Context) {
        let pixels = ctx.viewport_rect().size() * ctx.pixels_per_point();
        self.surface.viewport([pixels.x.round() as u32, pixels.y.round() as u32], false);
        let pressed = self.surface.poll().buttons;
        let now = ctx.input(|i| i.time);
        let fresh = pressed & !self.held;
        self.held = pressed;
        if fresh != 0 {
            self.repeat_at = now + 0.4
        }
        let repeat = now >= self.repeat_at;
        if repeat {
            self.repeat_at = now + 0.12
        }
        if pressed == 0 {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(80));
        for (bit, name) in BUTTONS.iter().enumerate() {
            if pressed & (1 << bit) == 0 {
                continue;
            }
            let key = match *name {
                "a" => Key::Enter,
                "b" => Key::Escape,
                "up" => Key::ArrowUp,
                "down" => Key::ArrowDown,
                "left" => Key::ArrowLeft,
                "right" => Key::ArrowRight,
                _ => continue,
            };
            let held = fresh & (1 << bit) == 0;
            if held && (!repeat || matches!(key, Key::Enter | Key::Escape)) {
                continue;
            }
            ctx.input_mut(|i| {
                i.events.push(egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: held,
                    modifiers: Default::default(),
                })
            });
        }
    }
}

impl Picker {
    pub(in crate::client) fn toggle_pad(&mut self) {
        self.pad = if self.pad.is_some() { None } else { Some(MenuPad::new()) };
    }
    pub(in crate::client) fn release_pad(&mut self) {
        if let Some(pad) = &mut self.pad {
            pad.surface.release();
            pad.held = 0;
        }
    }
    pub(in crate::client) fn pad_touch(&mut self, id: u64, phase: Phase, at: [f32; 2]) -> bool {
        self.pad.as_mut().is_some_and(|pad| pad.surface.touch(id, phase, at))
    }
    pub(super) fn read_pad(&mut self, ctx: &egui::Context) {
        if let Some(pad) = &mut self.pad {
            pad.input(ctx)
        }
    }
    pub(super) fn draw_pad(&self, ctx: &egui::Context) {
        if let Some(pad) = &self.pad {
            pad.surface.paint(ctx, |key| self.theme.color(key))
        }
    }
}
