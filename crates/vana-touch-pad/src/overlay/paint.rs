use super::*;
use egui::{Align2, Color32 as C, FontId, Id, LayerId, Order, Shape, Stroke, StrokeKind};

const INK: C = C::from_rgb(14, 20, 31);
const KEY: C = C::from_rgb(32, 42, 59);
const RIM: C = C::from_rgb(139, 158, 182);
const ICE: C = C::from_rgb(116, 226, 250);
const WHITE: C = C::from_rgb(236, 244, 252);
const DOWN: C = C::from_rgb(33, 98, 128);
const FACES: [C; 4] =
    [C::from_rgb(255, 107, 114), C::from_rgb(255, 158, 216), C::from_rgb(88, 240, 188), C::from_rgb(113, 182, 255)];

impl Overlay {
    /// Draw and hit test in the same coordinate system, independent of Vana's UI scaling.
    pub fn paint(&self, ctx: &egui::Context, color: impl Fn(&str) -> C) {
        if self.screen.x < 799. {
            return;
        }
        let ui = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("ps2 touch pad")));
        let mut p = ui.clone();
        let u = self.unit / ctx.pixels_per_point();
        let centre = |i| self.centre(i) * u;
        let box_at = |at, w, h| Rect::from_center_size(at, vec2(w * u, h * u));
        let label = |at, text: &str, size: f32, col| {
            ui.text(at, Align2::CENTER_CENTER, text, FontId::proportional(size * u), col);
        };
        if self.draft.is_some() {
            ui.rect_filled(Rect::from_min_size(Pos2::ZERO, self.screen * u), 0., C::from_black_alpha(174));
        }

        let active = |n: u8| self.contacts.values().any(|v| matches!(v, Touch::Play(_, Some(b)) if *b == n));
        if self.visible() {
            for i in self.groups() {
                let at = centre(i);
                p.set_opacity(self.layout().opacity_for(i, None) as f32 / 100.);
                let s = u * self.scale(i);
                let edge = |c| Stroke::new(1.35 * s, c);
                if self.draft.is_some() && !self.all && self.selected == i && self.page != Page::Macros {
                    let size = match i {
                        0 | 1 => Vec2::splat(0.),
                        2 | 3 => vec2(120., 120.),
                        KEYBOARD => Vec2::splat(40.),
                        _ => vec2(84., 47.),
                    };
                    let (focus, extent) = if i < 2 {
                        let b = self.button.unwrap_or(3);
                        let dir = DIRS[(b % 4) as usize];
                        let shift = if i == 0 { 31. } else { 42. };
                        (at + dir * (shift * s), Vec2::splat(52. * self.button_scale(i, Some(b)) * u))
                    } else {
                        (at, size * s)
                    };
                    ui.rect_stroke(
                        Rect::from_center_size(focus, extent),
                        9. * u,
                        Stroke::new(1.6 * u, ICE),
                        StrokeKind::Inside,
                    );
                }
                match i {
                    0 => {
                        p.set_opacity(self.layout().opacity as f32 / 100.);
                        p.circle(at, 62. * s, INK, edge(KEY));
                        for (j, d) in DIRS.iter().copied().enumerate() {
                            let pressed = active(4 + j as u8);
                            let v = d.rot90();
                            let b = Some(4 + j as u8);
                            p.set_opacity(self.layout().opacity_for(i, b) as f32 / 100.);
                            let scale = self.button_scale(i, b) * u;
                            let point =
                                |x: f32, y: f32| at + d * (31. * s + (x - 31.) * scale).max(2. * u) + v * y * scale;
                            let path =
                                [(5., 0.), (18., -15.), (52., -15.), (56., -11.), (56., 11.), (52., 15.), (18., 15.)];
                            p.add(Shape::convex_polygon(
                                path.map(|(x, y)| point(x, y)).to_vec(),
                                if pressed { DOWN } else { KEY },
                                edge(if pressed { ICE } else { RIM }),
                            ));
                            p.add(Shape::convex_polygon(
                                vec![point(45., 0.), point(33., 8.), point(33., -8.)],
                                if pressed { ICE } else { WHITE },
                                Stroke::NONE,
                            ));
                        }
                    }
                    1 => {
                        for (j, d) in DIRS.iter().enumerate() {
                            let a = at + *d * (42. * s);
                            let b = Some(j as u8);
                            let s = self.button_scale(i, b) * u;
                            p.set_opacity(self.layout().opacity_for(i, b) as f32 / 100.);
                            let pressed = active(j as u8);
                            let col = FACES[j];
                            p.circle_filled(a + vec2(0., 2. * s), 22. * s, INK);
                            p.circle(
                                a,
                                21. * s,
                                if pressed { DOWN } else { KEY },
                                edge(if pressed { col } else { RIM }),
                            );
                            let line = Stroke::new(2.9 * s, col);
                            let point = |x, y| a + vec2(x, y) * s;
                            match j {
                                0 => {
                                    p.circle_stroke(a, 11. * s, line);
                                }
                                1 => {
                                    p.rect_stroke(
                                        Rect::from_center_size(a, Vec2::splat(19. * s)),
                                        s,
                                        line,
                                        StrokeKind::Middle,
                                    );
                                }
                                2 => {
                                    p.add(Shape::closed_line(
                                        vec![point(0., -12.), point(12., 9.), point(-12., 9.)],
                                        line,
                                    ));
                                }
                                _ => {
                                    for dx in [-9., 9.] {
                                        p.line_segment([point(dx, -9.), point(-dx, 9.)], line);
                                    }
                                }
                            }
                        }
                    }
                    2 | 3 => {
                        let mut offset = Vec2::ZERO;
                        let mut held = false;
                        for (control, _) in self.fingers.down.values() {
                            if let Control::Stick { right, x, y } = *control
                                && right == (i == 3)
                            {
                                offset = vec2(x, -y) / x.hypot(y).max(1.) * 32. * s;
                                held = true;
                            }
                        }
                        let ring = if held { ICE } else { RIM };
                        p.circle(at, 53. * s, INK, edge(ring));
                        p.circle_stroke(at, 43. * s, edge(KEY));
                        for d in DIRS {
                            p.line_segment([at + d * 44. * s, at + d * 49. * s], edge(ring));
                        }
                        let a = at + offset;
                        p.circle_filled(a + vec2(0., 3. * s), 27. * s, C::BLACK);
                        p.circle(a, 26. * s, if held { DOWN } else { KEY }, edge(ring));
                        p.circle_stroke(a, 20. * s, edge(INK));
                        for x in -1..=1 {
                            for y in -1..=1 {
                                p.circle_filled(a + vec2(x as f32, y as f32) * 6. * s, 1.2 * s, ring);
                            }
                        }
                    }
                    KEYBOARD => {
                        let lit = self.contacts.values().any(|v| matches!(v, Touch::Keyboard));
                        p.circle(at, 15.5 * s, if lit { DOWN } else { INK }, Stroke::new(s, ICE));
                        p.rect_stroke(
                            Rect::from_center_size(at, vec2(20., 13.) * s),
                            2. * s,
                            Stroke::new(1.3 * s, WHITE),
                            StrokeKind::Inside,
                        );
                        for row in [-3., 0.] {
                            for col in -2..=2 {
                                p.circle_filled(at + vec2(col as f32 * 3., row) * s, 0.85 * s, WHITE);
                            }
                        }
                        p.rect_filled(Rect::from_center_size(at + vec2(0., 3.) * s, vec2(9., 1.6) * s), s, WHITE);
                    }
                    _ => {
                        let b = BUTTONS[i - 4];
                        let pressed = active(b);
                        let rect = Rect::from_center_size(at, if i <= 7 { vec2(76., 38.) } else { vec2(66., 33.) } * s);
                        p.rect_filled(rect.translate(vec2(0., 2. * s)), 11. * s, INK);
                        p.rect_filled(rect, 11. * s, if pressed { DOWN } else { KEY });
                        p.rect_stroke(rect, 11. * s, edge(if pressed { ICE } else { RIM }), StrokeKind::Inside);
                        p.text(
                            at,
                            Align2::CENTER_CENTER,
                            if i >= 10 { LABELS[b as usize].to_uppercase() } else { GROUPS[i].to_owned() },
                            FontId::proportional(if i >= 10 { 11. } else { 16. } * s),
                            WHITE,
                        );
                    }
                }
            }
        }
        let gold = color("gold");
        let text = color("text");
        let rim = color("bronze");
        let surface = color("surface");
        let stroke = |c| Stroke::new(u, c);
        let panel = self.panel();
        let at = |x: f32, y: f32| (panel.center() + vec2(x, y - 140.)) * u;
        if let Some(d) = &self.draft {
            let bounds = Rect::from_min_max(panel.min * u, panel.max * u);
            ui.rect_filled(bounds, 10. * u, color("panel_bottom"));
            ui.rect_filled(bounds.shrink(2. * u), 9. * u, color("panel_top").gamma_multiply(0.64));
            ui.rect_stroke(bounds, 10. * u, stroke(rim), StrokeKind::Inside);
            ui.line_segment([at(-145., 9.), at(145., 9.)], stroke(gold));
            let note = |y, s: &str| label(at(0., y), s, 12., text);
            match self.page {
                Page::Layout => {
                    let msg = if self.all {
                        "Tap a control to select it. Drag it to move."
                    } else if self.selected < 2 {
                        "Drag the group. Sliders affect only the selected button."
                    } else {
                        "Drag to move. Sliders affect only this control."
                    };
                    note(210., msg);
                }
                Page::Buttons => {
                    if let Some(button) = self.button {
                        let action = d.bindings[button as usize];
                        label(
                            at(-28., 99.),
                            &format!("{}   /   {}", LABELS[button as usize], ACTIONS[action as usize]),
                            13.,
                            gold,
                        );
                    } else {
                        note(143., "Tap a button on the pad to change its action.");
                    }
                }
                Page::Macros => {
                    note(196., "Default triggers     L2   Ctrl macros      R2   Alt macros");
                    note(214., "Use the D-pad to select and Cross to run a macro.");
                }
                Page::Reset => {
                    note(90., "Restore default positions, sizes, opacity and actions?");
                    note(112., "Changes take effect when you save.");
                }
            }
            if !d.bindings.contains(&3) {
                label(at(-102., 248.), "No Confirm button", 12., FACES[0]);
            }
        }
        for b in self.bars() {
            let r = Rect::from_min_max(b.area.min * u, b.area.max * u);
            if b.action == Action::Speak {
                let a = r.center() - vec2(22. * u, 0.);
                ui.rect_filled(r, 9. * u, DOWN);
                ui.rect_stroke(r, 9. * u, Stroke::new(u, ICE), StrokeKind::Inside);
                ui.rect_filled(box_at(a - vec2(0., 3.) * u, 7., 12.), 4. * u, WHITE);
                let arc = (0..=12).map(|i| a + Vec2::angled(i as f32 * std::f32::consts::PI / 12.) * 6. * u).collect();
                ui.add(Shape::line(arc, Stroke::new(1.5 * u, WHITE)));
                ui.line_segment([a + vec2(0., 6.) * u, a + vec2(0., 10.) * u], Stroke::new(2. * u, WHITE));
                label(r.center() + vec2(9., 0.) * u, "Speak", 12., WHITE);
                continue;
            }
            if b.action == Action::Drawer {
                let side = if self.settings.tools_right { -1. } else { 1. };
                let tab = r.translate(vec2(-side * 2. * u, 0.));
                ui.rect_filled(tab, 10. * u, color("panel_bottom"));
                ui.rect_stroke(tab, 10. * u, stroke(rim), StrokeKind::Inside);
                let mid = tab.center() - vec2(side * 5. * u, 0.);
                // The grips (positive y in icon space) face the docked edge.
                let pt = |x: f32, y: f32| mid + vec2(-y * side, x * side) * u;
                let outline = [
                    (-13., 8.),
                    (-10., -7.),
                    (-7., -9.),
                    (7., -9.),
                    (10., -7.),
                    (13., 8.),
                    (10., 10.),
                    (5., 5.),
                    (-5., 5.),
                    (-10., 10.),
                ];
                let line = Stroke::new(1.7 * u, gold);
                ui.add(Shape::closed_line(outline.map(|(x, y)| pt(x, y)).to_vec(), line));
                ui.line_segment([pt(-9., -2.), pt(-3., -2.)], line);
                ui.line_segment([pt(-6., -5.), pt(-6., 1.)], line);
                for (x, y) in [(5., 0.), (8., -4.)] {
                    ui.circle_filled(pt(x, y), 1.55 * u, gold);
                }
                let a = tab.center() + vec2(side * 15. * u, 0.);
                let dx = if self.expanded { -3. } else { 3. } * u * side;
                ui.add(Shape::line(vec![a + vec2(-dx, -6. * u), a + vec2(dx, 0.), a + vec2(-dx, 6. * u)], line));
                continue;
            }
            use Action::*;
            let mid = r.center();
            let selected = match b.action {
                Tab(page) => self.page == page,
                Bind(n) => self.button.is_some_and(|i| self.layout().bindings[i as usize] == n),
                All(value) => self.all == value,
                Mode(hold) => self.layout().hold == hold,
                Save => true,
                _ => false,
            };
            match b.action {
                MovePanel => {
                    for x in [-119., -114.] {
                        for y in [-5., 0., 5.] {
                            ui.circle_filled(mid + vec2(x, y) * u, 1.3 * u, color("muted"));
                        }
                    }
                    label(mid - vec2(65. * u, 0.), b.label, 17., text);
                }
                Tab(_) if self.page != Page::Reset => {
                    let c = if selected { gold } else { text };
                    label(mid, b.label, 14., c);
                    ui.line_segment(
                        [r.left_bottom(), r.right_bottom()],
                        Stroke::new(if selected { 2. * u } else { u }, if selected { gold } else { rim }),
                    );
                }
                Slide(kind) => {
                    let (min, max) = kind.range();
                    let value = self.slider_value(kind);
                    let f = (value as f32 - min) / (max - min);
                    label(mid - vec2(144. * u, 0.), b.label, 13., text);
                    let l = r.left_center();
                    let knob = l + vec2(r.width() * f, 0.);
                    ui.line_segment([l, r.right_center()], Stroke::new(7. * u, color("charcoal")));
                    ui.line_segment([l, knob], Stroke::new(7. * u, rim));
                    ui.circle_filled(knob, 8. * u, gold);
                    label(mid + vec2(130. * u, 0.), &format!("{value}%"), 13., gold);
                }
                action => {
                    let danger = action == Reset || action == Power && self.settings.enabled;
                    let fill = if danger {
                        C::from_rgb(147, 31, 56)
                    } else if selected {
                        rim.gamma_multiply(0.75)
                    } else {
                        surface
                    };
                    let line = if danger {
                        color("alert")
                    } else if selected {
                        gold
                    } else {
                        rim
                    };
                    ui.rect_filled(r, 7. * u, fill);
                    ui.rect_stroke(r, 7. * u, stroke(line), StrokeKind::Inside);
                    let c = if danger {
                        WHITE
                    } else if selected {
                        gold
                    } else {
                        text
                    };
                    if let Mode(hold) = action {
                        label(mid - vec2(0., 20. * u), b.label, 15., c);
                        let lines = if hold {
                            ["Hold to keep open.", "Release to close."]
                        } else {
                            ["Tap to open.", "Tap again to close."]
                        };
                        for (i, line) in lines.into_iter().enumerate() {
                            label(mid + vec2(0., (4. + i as f32 * 16.) * u), line, 12., text);
                        }
                    } else {
                        label(mid, b.label, if matches!(action, Bind(_)) { 11.5 } else { 13.5 }, c);
                    }
                }
            }
        }
        if self.save_failed {
            label(pos2(self.screen.x * 0.5 * u, 22. * u), "Could not save controls", 13., FACES[0]);
        }
    }
}
