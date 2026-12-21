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
    pub fn paint(&self, ctx: &egui::Context) {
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
        if self.preview {
            ui.rect_filled(Rect::from_min_size(Pos2::ZERO, self.screen * u), 0., C::from_rgb(9, 14, 24));
        } else if self.draft.is_some() {
            ui.rect_filled(Rect::from_min_size(Pos2::ZERO, self.screen * u), 0., C::from_black_alpha(174));
        }
        p.set_opacity(self.layout().opacity as f32 / 100.);
        let active = |n: u8| self.contacts.values().any(|v| matches!(v, Touch::Play(_, Some(b)) if *b == n));
        if self.visible() {
            for i in 0..12 {
                let at = centre(i);
                let s = u * self.scale(i);
                let edge = |c| Stroke::new(1.35 * s, c);
                if self.draft.is_some() && self.selected == i {
                    let size = match i {
                        0 | 1 => vec2(144., 144.),
                        2 | 3 => vec2(120., 120.),
                        _ => vec2(84., 47.),
                    };
                    ui.rect_stroke(
                        Rect::from_center_size(at, size * s),
                        9. * u,
                        Stroke::new(1.6 * u, ICE),
                        StrokeKind::Inside,
                    );
                }
                match i {
                    0 => {
                        p.circle(at, 62. * s, INK, edge(KEY));
                        for (j, d) in DIRS.iter().copied().enumerate() {
                            let pressed = active(4 + j as u8);
                            let v = d.rot90();
                            let point = |x, y| at + (d * x + v * y) * s;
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
        let x = self.screen.x * 0.5 * u;
        if self.picking && self.draft.is_some() {
            let frame = box_at(pos2(x, 156. * u), 411., 218.);
            ui.rect_filled(frame, 12. * u, INK);
            ui.rect_stroke(frame, 12. * u, Stroke::new(u, KEY), StrokeKind::Inside);
        }
        for b in self.bars() {
            let r = Rect::from_min_max(b.area.min * u, b.area.max * u);
            if b.action == Action::Keyboard && self.keyboard.is_none() {
                let a = r.center();
                let lit = self.contacts.values().any(|v| matches!(v, Touch::Bar(Action::Keyboard)));
                p.circle(a, 15.5 * u, if lit { DOWN } else { INK }, Stroke::new(u, ICE));
                p.rect_stroke(box_at(a, 20., 13.), 2. * u, Stroke::new(1.3 * u, WHITE), StrokeKind::Inside);
                for row in [-3., 0.] {
                    for col in -2..=2 {
                        p.circle_filled(a + vec2(col as f32 * 3., row) * u, 0.85 * u, WHITE);
                    }
                }
                p.rect_filled(box_at(a + vec2(0., 3.) * u, 9., 1.6), u, WHITE);
                continue;
            }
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
                let tab = Rect::from_center_size(r.center() - vec2(4. * u, 0.), vec2(33. * u, 39. * u));
                ui.rect_filled(tab, 10. * u, C::from_rgba_unmultiplied(14, 20, 31, 175));
                let a = tab.center() + vec2(1.5 * u, 0.);
                let dx = if self.expanded { -3. } else { 3. } * u;
                ui.line_segment([a + vec2(-dx, -6. * u), a + vec2(dx, 0.)], Stroke::new(2. * u, ICE));
                ui.line_segment([a + vec2(-dx, 6. * u), a + vec2(dx, 0.)], Stroke::new(2. * u, ICE));
                continue;
            }
            let choice = matches!(b.action, Action::Bind(_));
            let selected = matches!(b.action, Action::Bind(n) if self.button.is_some_and(|i| self.layout().bindings[i as usize]==n));
            let highlight = selected
                || matches!(b.action, Action::Save | Action::Panel)
                || b.action == Action::Power && self.settings.enabled;
            let fill = if selected {
                ICE
            } else if highlight {
                DOWN
            } else if choice {
                KEY
            } else {
                INK
            };
            ui.rect_filled(r, 8. * u, fill);
            if !choice {
                ui.rect_stroke(r, 8. * u, Stroke::new(u, if highlight { ICE } else { RIM }), StrokeKind::Inside);
            }
            label(r.center(), b.label, if choice { 11.5 } else { 12. }, if selected { INK } else { WHITE });
        }
        if let Some(d) = self.draft.as_ref() {
            if let Some(n) = self.button {
                let to = d.bindings[n as usize] as usize;
                ui.rect_filled(box_at(pos2(x, 69. * u), 175., 36.), 8. * u, INK);
                label(pos2(x, 69. * u), &format!("{}  /  {}", LABELS[n as usize], ACTIONS[to]), 12., ICE);
            }
            if self.picking {
                return;
            }
            let at = pos2(x, 105. * u);
            ui.rect_filled(box_at(at, 275., 23.), 6. * u, INK);
            label(
                at,
                &format!(
                    "{}   {}%     Opacity {}%     L2/R2 {}",
                    GROUPS[self.selected],
                    d.places[self.selected].size,
                    d.opacity,
                    if d.hold { "Hold" } else { "Tap" }
                ),
                11.5,
                WHITE,
            );
            if !d.bindings.contains(&3) {
                label(pos2(x, 132. * u), "No Confirm button. Select Cross and tap Default.", 12., FACES[0]);
            } else {
                label(pos2(x, 132. * u), "Drag to move   /   Tap a button to reassign", 12., WHITE);
            }
        } else if self.preview {
            label(pos2(x, 86. * u), "Controller test", 19., WHITE);
            let mut pressed = Vec::new();
            if self.contacts.values().any(|t| matches!(t, Touch::Bar(Action::Keyboard))) {
                pressed.push("Keyboard".to_owned());
            }
            for target in self.contacts.values() {
                if let Touch::Play(i, button) = *target {
                    if let Some(n) = button {
                        let to = self.settings.bindings[n as usize] as usize;
                        pressed.push(format!("{} / {}", LABELS[n as usize], ACTIONS[to]));
                    } else if i == 2 || i == 3 {
                        pressed.push(GROUPS[i].to_owned());
                    }
                }
            }
            if pressed.is_empty() {
                label(pos2(x, 110. * u), "Try the controls here. They go live in game.", 12., WHITE);
            } else {
                for (i, entry) in pressed.iter().take(5).enumerate() {
                    label(pos2(x, (115. + i as f32 * 22.) * u), entry, 14., ICE);
                }
            }
        }
        if self.save_failed {
            label(pos2(x, 155. * u), "Could not save controls", 13., FACES[0]);
        }
    }
}
