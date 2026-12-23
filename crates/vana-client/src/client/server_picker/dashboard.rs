//! The pre-login Android launcher. The game starts only on an explicit Play action.
use super::*;
use egui::{ColorImage, TextureHandle, pos2};

pub(super) fn step(i: usize, key: Key) -> usize {
    match key {
        Key::ArrowRight => [1, 2, 2, 4, 4, 6, 6][i],
        Key::ArrowLeft => [0, 0, 1, 0, 3, 5, 5][i],
        Key::ArrowDown => [5, 3, 4, 5, 6, 5, 6][i],
        Key::ArrowUp => [0, 1, 2, 1, 2, 0, 4][i],
        Key::Tab => (i + 1) % 7,
        _ => i,
    }
}
fn art(ctx: &egui::Context) -> Option<TextureHandle> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(&include_bytes!("../../../assets/dashboard.png")[..]));
    dec.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let image =
        ColorImage::from_rgba_unmultiplied([info.width as usize, info.height as usize], &buf[..info.buffer_size()]);
    Some(ctx.load_texture("Vana landscapes", image, egui::TextureOptions::LINEAR))
}
const GOLD: C = C::from_rgb(255, 206, 135);
const MUTE: C = C::from_rgb(190, 211, 227);
const SKY: C = C::from_rgb(112, 231, 246);
fn tile(p: &egui::Painter, rect: Rect, art: Option<&TextureHandle>, id: usize, focused: bool, u: f32) {
    let round = 14. * u;
    let mut shape = egui::epaint::RectShape::filled(rect, round, C::from_rgb(24, 45, 73));
    if let Some(t) = art
        && id < 4
    {
        let (x, y) = ((id % 2) as f32 * 0.5, (id / 2) as f32 * 0.5);
        let w = rect.width() / rect.height();
        let uv = Rect::from_center_size(pos2(x + 0.25, y + 0.25), vec2((w / 1.5).min(1.), (1.5 / w).min(1.)) * 0.491);
        shape = egui::epaint::RectShape::filled(rect, round, C::WHITE).with_texture(t.id(), uv);
    }
    p.add(shape);
    if id == 4 {
        let center = rect.right_top() + vec2(-42., 33.) * u;
        let ink = C::from_rgb(61, 103, 141);
        for i in 0..3 {
            let y = (i as f32 - 1.) * 13. * u;
            let x = [-9., 10., -3.][i] * u;
            p.line_segment([center + vec2(-24. * u, y), center + vec2(24. * u, y)], Stroke::new(2.4 * u, ink));
            p.circle(center + vec2(x, y), 5. * u, C::from_rgb(24, 45, 73), Stroke::new(2.1 * u, SKY));
        }
    }
    // One continuous gradient with rounded lower corners leaves the skyline bright.
    let mut shade = egui::Mesh::default();
    let mut row = |y: f32, inset: f32, alpha: u8| {
        let color = C::from_rgba_unmultiplied(3, 12, 26, if id == 4 { alpha / 2 } else { alpha });
        let i = shade.vertices.len() as u32;
        shade.colored_vertex(pos2(rect.left() + inset, y), color);
        shade.colored_vertex(pos2(rect.right() - inset, y), color);
        if i >= 2 {
            shade.add_triangle(i - 2, i - 1, i);
            shade.add_triangle(i, i - 1, i + 1);
        }
    };
    row(rect.top() + round, 0., 0);
    row(rect.top() + rect.height() * 0.56, 0., 180);
    for n in 0..=8 {
        let angle = n as f32 * std::f32::consts::FRAC_PI_2 / 8.;
        row(rect.bottom() - round * (1. - angle.sin()), round * (1. - angle.cos()), 235);
    }
    p.add(egui::Shape::mesh(shade));
    let edge = if focused { GOLD } else { C::from_white_alpha(46) };
    p.rect_stroke(rect, round, Stroke::new(if focused { 2.1 * u } else { 0.8 * u }, edge), StrokeKind::Inside);
}

impl Picker {
    pub(in crate::client) fn dashboard(cfg: &Config) -> Self {
        let mut p = Self::new(cfg);
        p.launcher = true;
        p.go(Page::Dashboard);
        p
    }
    pub(in crate::client) fn in_launcher(&self) -> bool {
        self.launcher
    }
    pub(in crate::client) fn pad_visible(&self) -> bool {
        self.page != Page::Dashboard || self.show_pad
    }
    fn ready(&self, cfg: &Config) -> bool {
        let f = cfg.ffxi_dir();
        cfg.installed
            && firstrun::install_complete(&f)
            && horizon::check_owner(f.parent().unwrap(), &cfg.server).is_ok()
    }
    pub(super) fn primary(&mut self, cfg: &Config) -> Action {
        if self.ready(cfg) {
            return Action::Play;
        }
        self.go(Page::Storage);
        Action::Stay
    }
    pub(super) fn home(&mut self, ctx: &egui::Context, cfg: &Config) -> Action {
        if self.art.is_none() {
            self.art = art(ctx)
        }
        // Avoid reading markers in Android shared storage on every frame. Play checks again.
        let ready = match self.ready_cache {
            Some((when, ready)) if when.elapsed().as_secs() < 2 => ready,
            _ => {
                let ready = self.ready(cfg);
                self.ready_cache = Some((std::time::Instant::now(), ready));
                ready
            }
        };
        let mut clicked = None;
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                if let egui::Event::Key { key, pressed: true, repeat, .. } = e {
                    match key {
                        Key::Enter | Key::Space if !repeat => clicked = Some(self.nav.row),
                        Key::Escape => clicked = Some(7),
                        Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown | Key::Tab => {
                            self.nav.row = step(self.nav.row, *key)
                        }
                        _ => return true,
                    }
                    return false;
                }
                true
            })
        });
        let rect = ctx.content_rect();
        let u = (rect.width() / 800.).min(rect.height() / 400.).max(0.1);
        let w = (rect.width() / u - 44.).min(900.);
        let start = rect.center() - vec2(w, 400.) * (0.5 * u);
        let point = |x: f32, y: f32| start + vec2(x, y) * u;
        let area = |x, y, dx, dy| Rect::from_min_size(point(x, y), vec2(dx, dy) * u);
        egui::Area::new(egui::Id::new("vana dashboard"))
            .fixed_pos(rect.min)
            .movable(false)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_min_size(rect.size());
                let p = ui.painter().clone();
                p.rect_filled(rect, 0., C::from_rgb(8, 17, 29));
                let label = |x, y, align, text: &str, size, color| {
                    p.text(point(x, y), align, text, FontId::proportional(size * u), color);
                };
                let left = Align2::LEFT_CENTER;
                let right = Align2::RIGHT_CENTER;
                let mut press = |id: usize, r: Rect| {
                    let res = ui.interact(r, ui.scope_id().with(id), egui::Sense::click());
                    if res.clicked() {
                        clicked = Some(id);
                    }
                    self.nav.row == id || res.is_pointer_button_down_on()
                };
                let gem = point(13., 33.);
                for (a, b, color) in [(-10., 0., SKY), (0., 10., C::from_rgb(70, 139, 233))] {
                    p.add(egui::Shape::convex_polygon(
                        vec![
                            gem + vec2(0., -15.) * u,
                            gem + vec2(b, 0.) * u,
                            gem + vec2(0., 15.) * u,
                            gem + vec2(a, 0.) * u,
                        ],
                        color,
                        Stroke::NONE,
                    ));
                }
                label(34., 32., left, "Vana Client", 25., C::WHITE);
                label(
                    w - 6.,
                    33.,
                    right,
                    if ready { "Ready to play" } else { "Setup required" },
                    15.,
                    if ready { SKY } else { GOLD },
                );
                let big = w * 0.487;
                let small = (w - big - 28.) * 0.5;
                let hero = area(0., 65., big, 286.);
                let focus = press(0, hero);
                tile(&p, hero, self.art.as_ref(), 0, focus, u);
                let name = selected_name(cfg);
                let server = if name.starts_with("Choose") { cfg.server.as_str() } else { &name };
                let short: String = server.chars().take(30).collect();
                let title = if ready { &short } else { "Get started" };
                let size = (525. / title.chars().count().max(1) as f32).min(39.);
                label(24., 188., left, title, size, C::WHITE);
                label(25., 226., left, if ready { "Selected server" } else { "Choose a server to install" }, 17., MUTE);
                let button = area(24., 267., big - 48., 59.);
                p.rect_filled(button, 10. * u, if focus { GOLD } else { C::from_rgb(228, 181, 118) });
                p.text(
                    button.center(),
                    Align2::CENTER_CENTER,
                    if ready { "Play now" } else { "Choose server" },
                    FontId::proportional(21. * u),
                    C::from_rgb(24, 25, 37),
                );
                for (i, (title, sub)) in [
                    ("Servers", "Switch or add"),
                    ("Game files", "Install or update"),
                    ("Verify", "Check game files"),
                    ("Settings", "Playback and controls"),
                ]
                .iter()
                .enumerate()
                {
                    let x = big + 14. + (i % 2) as f32 * (small + 14.);
                    let y = 65. + (i / 2) as f32 * 150.;
                    let r = area(x, y, small, 136.);
                    tile(&p, r, self.art.as_ref(), i + 1, press(i + 1, r), u);
                    label(x + 14., y + 84., left, title, 21., C::WHITE);
                    label(x + 14., y + 112., left, sub, 13.5, MUTE);
                }
                let pad = press(5, area(0., 353., 175., 46.));
                let coffee = press(6, area(w - 170., 353., 170., 46.));
                label(
                    2.,
                    376.,
                    left,
                    if !cfg.lotekkie_tools {
                        "Controller settings"
                    } else if self.show_pad {
                        "Hide controller"
                    } else {
                        "Show controller"
                    },
                    14.,
                    if pad { GOLD } else { MUTE },
                );
                label(w - 3., 376., right, "Support on Ko-fi", 14., if coffee { GOLD } else { MUTE });
                label(
                    w / 2.,
                    376.,
                    Align2::CENTER_CENTER,
                    if self.note.is_empty() { "Touch or use the D-pad" } else { &self.note },
                    13.,
                    if self.note.is_empty() { MUTE } else { GOLD },
                );
            });
        if let Some(i) = clicked {
            if i == 7 {
                return self.back();
            }
            self.nav.row = i;
            match i {
                0 => return self.primary(cfg),
                1 => self.go(Page::Storage),
                2 | 3 if ready => {
                    self.chosen = ServerProfile::from_config(cfg);
                    if self.chosen.host.eq_ignore_ascii_case(RETAIL) {
                        self.chosen = preset("Retail", RETAIL);
                    }
                    if i == 3 {
                        let dir = cfg.ffxi_dir();
                        self.inspect_folder(dir.parent().unwrap());
                    } else {
                        self.go(Page::Details);
                    }
                }
                2 | 3 => self.go(Page::Storage),
                4 => self.go(Page::Preferences),
                5 if cfg.lotekkie_tools => self.show_pad = !self.show_pad,
                5 => self.go(Page::Preferences),
                6 => {
                    #[cfg(target_os = "android")]
                    crate::android_fs::open_url("https://ko-fi.com/T8V12CVV2B");
                }
                _ => {}
            }
        }
        Action::Stay
    }
}
