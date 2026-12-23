//! Full-screen Android launcher pages. The illustration and controls stay put while the actions scroll.
use super::{
    dashboard::{GOLD, MUTE, SKY},
    *,
};
use egui::{Mesh, Pos2};

const NAVY: C = C::from_rgb(8, 17, 29);

fn shade(p: &egui::Painter, r: Rect, from: C, to: C, horizontal: bool) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(r.left_top(), from);
    mesh.colored_vertex(r.right_top(), if horizontal { to } else { from });
    mesh.colored_vertex(r.right_bottom(), to);
    mesh.colored_vertex(r.left_bottom(), if horizontal { from } else { to });
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
}

fn button(ui: &mut Ui, rect: Rect, text: &str, back: bool, u: f32) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(back), egui::Sense::click());
    let p = ui.painter();
    let edge = if response.is_pointer_button_down_on() { GOLD } else { C::from_rgb(92, 132, 161) };
    p.rect(rect, 10. * u, C::from_rgba_unmultiplied(9, 24, 40, 220), Stroke::new(1. * u, edge), StrokeKind::Inside);
    if back {
        let at = rect.left_center() + vec2(18., 0.) * u;
        p.line(vec![at + vec2(3., -5.) * u, at - vec2(2., 0.) * u, at + vec2(3., 5.) * u], Stroke::new(1.9 * u, SKY));
    }
    let at = rect.center() + vec2(if back { 7. * u } else { 0. }, 0.);
    p.text(at, Align2::CENTER_CENTER, text, FontId::proportional(14.5 * u), C::WHITE);
    response.clicked()
}

fn heading(p: &egui::Painter, at: Pos2, anchor: Align2, text: &str, max_width: f32, size: f32, u: f32) {
    let font = FontId::proportional(size * u);
    let galley = p.layout_no_wrap(text.into(), font, C::WHITE);
    if galley.size().x <= max_width {
        p.galley(anchor.anchor_size(at, galley.size()).min, galley, C::WHITE);
    } else {
        let shrink = (max_width / galley.size().x).max(0.56);
        let mut job = egui::text::LayoutJob::simple_singleline(
            text.to_owned(),
            FontId::proportional(size * u * shrink),
            C::WHITE,
        );
        job.wrap.max_width = max_width;
        job.wrap.max_rows = 1;
        let galley = p.layout_job(job);
        p.galley(anchor.anchor_size(at, galley.size()).min, galley, C::WHITE);
    }
}

impl Picker {
    fn section(&self) -> (usize, &'static str, &str) {
        match self.page {
            Page::Home => (1, "Connections", "Choose a server or add your own."),
            Page::Custom => (1, "Connection details", "Use a hostname or a local network address."),
            Page::Details => (1, "Server profile", "Check the connection and select your installation."),
            Page::Library => (2, "Installations", "Manage the game files on this device."),
            Page::Files => (2, "Game files", &self.chosen.name),
            Page::Verify => (3, "Choose an installation", "Check local files without changing your active server."),
            Page::Inspect => (3, "Results", &self.chosen.name),
            Page::Preferences => (0, "Game preferences", "Set up playback, the interface and in-game tools."),
            Page::Storage => (2, "Storage access", "Allow access to your game folders."),
            Page::Manifest => (1, "Server profile", "Review the download before installing."),
            Page::Folders => (2, "Device storage", &self.chosen.name),
            Page::Busy if self.inspecting => (3, "Checking files", &self.chosen.name),
            _ => (2, "Game files", &self.chosen.name),
        }
    }

    pub(super) fn page_ui(&mut self, ctx: &egui::Context, cfg: &Config) -> Action {
        let full = ctx.content_rect();
        let u = (full.width() / 800.).min(full.height() / 400.).max(0.1);
        let point = |x: f32, y: f32| full.min + vec2(x, y) * u;
        let w = full.width() / u;
        let h = full.height() / u;
        let page = self.page;
        let pad = self.pad_visible();
        let split = if pad { w } else { (w * 0.37).min(390.) };
        let left = if pad { 155. } else { split + 18. };
        let right = if pad { w - 155. } else { w - 24. };
        let mut result = Action::Stay;
        egui::Area::new(egui::Id::unique("Vana launcher pages"))
            .order(egui::Order::Foreground)
            .fixed_pos(full.min)
            .default_size(full.size())
            .movable(false)
            .constrain(false)
            .show(ctx, |ui| {
                ui.set_min_size(full.size());
                let p = ui.painter().clone();
                p.rect_filled(full, 0., NAVY);
                let (illustration, section, description) = self.section();
                let scene = Rect::from_min_max(full.min, point(split, if pad { h * 0.62 } else { h }));
                if let Some(art) = &self.art {
                    p.image(art.id(), scene, dashboard::landscape_uv(illustration, scene), C::WHITE);
                }
                if pad {
                    p.rect_filled(scene, 0., C::from_black_alpha(125));
                    shade(&p, scene, C::TRANSPARENT, NAVY, false);
                } else {
                    shade(&p, Rect::from_min_max(point(split * 0.68, 0.), scene.max), C::TRANSPARENT, NAVY, true);
                    shade(&p, Rect::from_min_max(point(0., h * 0.17), scene.max), C::TRANSPARENT, NAVY, false);
                    shade(&p, Rect::from_min_max(point(0., h * 0.53), scene.max), C::TRANSPARENT, NAVY, false);
                }
                let back_label = if self.setup && self.history.is_empty() {
                    "More"
                } else if self.history.is_empty() {
                    "Close"
                } else {
                    "Back"
                };
                if page != Page::Busy
                    && button(ui, Rect::from_min_size(point(20., 13.), vec2(88., 39.) * u), back_label, true, u)
                {
                    result = self.back();
                    return;
                }
                let toggle = button(
                    ui,
                    Rect::from_min_size(point(w - 161., 13.), vec2(137., 39.) * u),
                    if pad { "Hide controller" } else { "Show controller" },
                    false,
                    u,
                );

                if pad {
                    heading(&p, point(w * 0.5, 32.), Align2::CENTER_CENTER, self.title(), (w - 340.) * u, 24., u);
                } else {
                    let max = (split - 42.) * u;
                    let y = h - 125.;
                    p.rect_filled(Rect::from_min_size(point(24., y - 13.), vec2(36., 3.) * u), 2. * u, GOLD);
                    heading(&p, point(23., y + 19.), Align2::LEFT_CENTER, self.title(), max, 32., u);
                    let detail = p.layout(description.to_string(), FontId::proportional(15. * u), MUTE, max);
                    p.galley(point(24., y + 48.), detail, MUTE);
                    p.text(point(left, 32.), Align2::LEFT_CENTER, section, FontId::proportional(18. * u), SKY);
                }
                if toggle {
                    self.toggle_pad();
                    ctx.request_repaint();
                    return;
                }
                let line = Stroke::new(0.8 * u, C::from_rgb(39, 63, 85));
                p.line_segment([point(left, 62.), point(right, 62.)], line);
                let bottom = if self.note.is_empty() { h - 14. } else { h - 78. };
                if !self.note.is_empty() {
                    let message = Rect::from_min_max(point(left, bottom + 7.), point(right, h - 6.));
                    let mut footer = ui.new_child(egui::UiBuilder::new().max_rect(message));
                    footer.set_clip_rect(message);
                    egui::ScrollArea::vertical()
                        .id_salt("status")
                        .scroll_source(egui::scroll_area::ScrollSource::ALL)
                        .show(&mut footer, |f| {
                            f.label(RichText::new(&self.note).size(14. * u).color(C::LIGHT_RED));
                        });
                }
                let bounds = Rect::from_min_max(point(left, 72.), point(right, bottom));
                let mut body = ui.new_child(egui::UiBuilder::new().id_salt(("actions", page as u8)).max_rect(bounds));
                body.set_clip_rect(bounds);
                body.spacing_mut().item_spacing = vec2(6., 6.) * u;
                body.style_mut().override_text_style = Some(egui::TextStyle::Body);
                body.style_mut().text_styles.insert(egui::TextStyle::Body, FontId::proportional(15. * u));
                body.visuals_mut().override_text_color = Some(MUTE);
                // Android forwards a finger as a primary pointer, so enable drag scrolling explicitly.
                egui::ScrollArea::vertical()
                    .scroll_source(egui::scroll_area::ScrollSource::ALL)
                    .id_salt(("launcher scroll", page as u8, &self.cwd, &self.chosen.host))
                    .auto_shrink([false; 2])
                    .show(&mut body, |ui| result = self.content(ui, u, cfg));
            });
        result
    }
}
