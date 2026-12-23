//! One checklist across the base installer and the server-specific work.
use super::horizon::Step;
use super::*;
use crate::install::BaseStep;
use std::{collections::VecDeque, sync::atomic::Ordering};

const BASE: &[&str] =
    &["Download the FFXI installer", "Unpack the archive", "Install game files", "Update the base game"];
const CAT: &[&str] =
    &["Read CatsEyeXI file lists", "Check and reuse local files", "Download server changes", "Verify installation"];
const FULL: &[&str] = &[BASE[0], BASE[1], BASE[2], BASE[3], CAT[0], CAT[1], CAT[2], CAT[3]];
const ZIP: &[&str] = &["Download archive", "Install game files", "Apply server overlays", "Verify installation"];
const MINT: C = C::from_rgb(126, 232, 195);

pub(super) struct Status {
    steps: &'static [&'static str],
    index: usize,
    package: usize,
    packages: usize,
    detail: String,
    done: u64,
    total: u64,
    bytes: bool,
    pub can_stop: bool,
}

impl Picker {
    pub(super) fn install_status(&self) -> Option<Status> {
        let t = self.progress.transfer.lock().unwrap();
        let cat = self.chosen.host == distribution::CAT;
        if t.step == Step::Idle {
            let p = self.base.as_ref()?;
            let step = p.step.lock().unwrap();
            let index = match *step {
                BaseStep::Download => 0,
                BaseStep::Unpack => 1,
                BaseStep::Install => 2,
                BaseStep::Update => 3,
            };
            let mut detail = p.phase.lock().unwrap().clone();
            if detail.is_empty() {
                detail = "Checking saved files".into();
            }
            return Some(Status {
                steps: if cat { FULL } else { BASE },
                index,
                package: 0,
                packages: 1,
                detail,
                done: p.done.load(Ordering::Relaxed),
                total: p.total.load(Ordering::Relaxed),
                bytes: true,
                can_stop: false,
            });
        }
        let (steps, index) = match t.step {
            Step::Manifest | Step::Compare | Step::Changes | Step::Verify => {
                let i = match t.step {
                    Step::Manifest => 0,
                    Step::Compare => 1,
                    Step::Changes => 2,
                    _ => 3,
                };
                if self.base.is_some() { (FULL, 4 + i) } else { (CAT, i) }
            }
            Step::Archive => (ZIP, 0),
            Step::Extract => (ZIP, 1),
            Step::Overlay => (ZIP, 2),
            Step::Validate => (ZIP, 3),
            Step::Idle => return None,
        };
        Some(Status {
            steps,
            index,
            package: t.package,
            packages: t.packages.max(1),
            detail: self.progress.message.lock().unwrap().clone(),
            done: t.done,
            total: t.total,
            bytes: t.step == Step::Archive,
            can_stop: !matches!(t.step, Step::Verify | Step::Validate | Step::Overlay),
        })
    }
}

impl Status {
    pub(super) fn label(&self) -> &'static str {
        self.steps[self.index]
    }
    fn ordinal(&self) -> usize {
        self.package * self.steps.len() + self.index
    }
    fn fraction(&self) -> f32 {
        if self.total == 0 { 0. } else { (self.done as f32 / self.total as f32).min(1.) }
    }
    pub(super) fn draw(&self, ui: &mut Ui, u: f32) {
        let width = ui.available_width();
        let row = if self.steps.len() > 4 { 25. } else { 42. };
        let (area, _) =
            ui.allocate_exact_size(vec2(width, (row * self.steps.len() as f32 + 57.) * u), egui::Sense::hover());
        let p = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
        let mut y = area.top();
        for (i, name) in self.steps.iter().enumerate() {
            let current = i == self.index;
            let height = if current { 82. } else { row };
            let r = Rect::from_min_size(egui::pos2(area.left(), y), vec2(width, height * u));
            let at = r.left_top() + vec2(17., if current { 17. } else { height / 2. }) * u;
            let ink = if current {
                dashboard::SKY
            } else if i < self.index {
                MINT
            } else {
                C::from_rgb(135, 159, 183)
            };
            if current {
                p.rect(
                    r,
                    9. * u,
                    C::from_rgb(14, 41, 59),
                    Stroke::new(u, C::from_rgb(41, 112, 134)),
                    StrokeKind::Inside,
                );
            }
            if i < self.index {
                p.circle_filled(at, 8. * u, C::from_rgb(21, 61, 56));
                p.line(
                    vec![at + vec2(-4., 0.) * u, at + vec2(-1., 3.) * u, at + vec2(4., -3.) * u],
                    Stroke::new(1.6 * u, MINT),
                );
            } else {
                p.circle_stroke(at, 8.4 * u, Stroke::new(u, ink));
                p.text(at, Align2::CENTER_CENTER, (i + 1).to_string(), FontId::proportional(11.5 * u), ink);
            }
            p.text(
                at + vec2(19., 0.) * u,
                Align2::LEFT_CENTER,
                *name,
                FontId::proportional(if current { 16.5 * u } else { 14. * u }),
                if current { C::WHITE } else { dashboard::MUTE },
            );
            if current {
                let pc = if self.total > 0 { format!("{:.0}%", 100. * self.fraction()) } else { "".into() };
                p.text(
                    egui::pos2(r.right() - 14. * u, at.y),
                    Align2::RIGHT_CENTER,
                    pc,
                    FontId::proportional(15. * u),
                    dashboard::SKY,
                );
                let detail = if self.packages > 1 {
                    format!("Package {} of {}   •   {}", self.package + 1, self.packages, self.detail)
                } else {
                    self.detail.clone()
                };
                let mut line =
                    egui::text::LayoutJob::simple_singleline(detail, FontId::proportional(13. * u), dashboard::MUTE);
                line.wrap.max_width = width - 30. * u;
                line.wrap.max_rows = 1;
                p.galley(r.left_top() + vec2(15., 34.) * u, p.layout_job(line), dashboard::MUTE);
                let bar = Rect::from_min_size(r.left_top() + vec2(15., 62.) * u, vec2(width - 30. * u, 6. * u));
                p.rect_filled(bar, 3. * u, C::from_rgb(35, 65, 85));
                if self.total > 0 {
                    p.rect_filled(
                        Rect::from_min_size(bar.min, vec2(bar.width() * self.fraction(), bar.height())),
                        3. * u,
                        dashboard::SKY,
                    );
                } else {
                    let x = ui.ctx().input(|i| (i.time * 2.).sin() as f32 * 0.4 + 0.4);
                    p.rect_filled(
                        Rect::from_min_size(bar.min + vec2(bar.width() * x, 0.), vec2(bar.width() * 0.2, bar.height())),
                        3. * u,
                        dashboard::SKY,
                    );
                }
            }
            y += height * u;
        }
    }

    pub(super) fn header(&self, p: &egui::Painter, r: Rect, u: f32) {
        let n = self.packages * self.steps.len();
        p.text(
            r.right_top(),
            Align2::RIGHT_CENTER,
            format!("Step {} of {n}", self.ordinal() + 1),
            FontId::proportional(15. * u),
            dashboard::GOLD,
        );
        let parts = if n > 24 { 1 } else { n };
        let f = (self.ordinal() as f32 + self.fraction()) / n as f32;
        for i in 0..parts {
            let w = (r.width() + 4. * u) / parts as f32;
            let segment = Rect::from_min_size(r.left_bottom() + vec2(i as f32 * w, 0.), vec2(w - 4. * u, 4. * u));
            p.rect_filled(segment, 2. * u, C::from_rgb(39, 63, 85));
            let fill = (f * parts as f32 - i as f32).clamp(0., 1.);
            if fill > 0. {
                p.rect_filled(
                    Rect::from_min_size(segment.min, vec2(segment.width() * fill, segment.height())),
                    2. * u,
                    if fill == 1. { MINT } else { dashboard::SKY },
                );
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Meter {
    key: Option<(usize, u64, bool)>,
    samples: VecDeque<(f64, u64)>,
}

impl Meter {
    fn sample(&mut self, step: &Status, now: f64) -> Option<f64> {
        let key = (step.ordinal(), step.total, step.bytes);
        if self.key != Some(key) || self.samples.back().is_some_and(|&(time, _)| now - time > 5.0 || now < time) {
            self.samples.clear();
            self.key = Some(key);
        }
        if self.samples.back().is_none_or(|&(t, _)| now - t >= 0.9) {
            let done = self.samples.back().map_or(step.done, |&(_, prev)| step.done.max(prev));
            self.samples.push_back((now, done));
            if self.samples.len() > 25 {
                self.samples.pop_front();
            }
        }
        let (t, n) = *self.samples.back()?;
        let (start, count) = self.samples[self.samples.len().saturating_sub(10)];
        (t - start >= 2. && step.total > 0).then(|| (n - count) as f64 / (t - start))
    }

    pub(super) fn draw(&mut self, step: &Status, p: &egui::Painter, r: Rect, u: f32, now: f64) {
        let speed = self.sample(step, now);
        let eta = match speed {
            Some(v) if v > 0. => duration(step.total.saturating_sub(step.done) as f64 / v),
            Some(_) => "Waiting for data".into(),
            None if step.total == 0 => "Calculating…".into(),
            None => "Measuring…".into(),
        };
        let unit = if step.bytes { "MB/s" } else { "files/s" };
        let rate = speed
            .map(|v| format!("{:.1} {unit}", if step.bytes { v / 1e6 } else { v }))
            .unwrap_or_else(|| format!("— {unit}"));
        let point = |x: f32, y: f32| r.min + vec2(x, y) * u;
        let w = r.width() / u;
        p.rect(
            r,
            12. * u,
            C::from_rgba_unmultiplied(6, 18, 31, 238),
            Stroke::new(u, C::from_rgb(66, 99, 127)),
            StrokeKind::Inside,
        );
        let text =
            |x, y, anchor, s: &str, size: f32, c| p.text(point(x, y), anchor, s, FontId::proportional(size * u), c);
        text(15., 20., Align2::LEFT_CENTER, "Time left in this step", 13.5, dashboard::MUTE);
        text(15., 48., Align2::LEFT_CENTER, &eta, 22., C::WHITE);
        let chart = Rect::from_min_max(point(15., 76.), point(w - 15., 129.));
        for y in [0., 0.5, 1.] {
            let at = chart.left_top() + vec2(0., chart.height() * y);
            p.line_segment([at, at + vec2(chart.width(), 0.)], Stroke::new(u, C::from_rgb(34, 58, 78)));
        }
        let speeds: Vec<_> = self
            .samples
            .iter()
            .zip(self.samples.iter().skip(1))
            .map(|(&(a, x), &(b, y))| ((y - x) as f64 / (b - a)) as f32)
            .collect();
        let peak = speeds.iter().copied().fold(1.0_f32, f32::max);
        if step.total > 0 && !speeds.is_empty() {
            let points: Vec<_> = speeds
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    egui::pos2(
                        chart.right() - chart.width() * (speeds.len() - 1 - i) as f32 / 23.,
                        chart.bottom() - v / peak * chart.height(),
                    )
                })
                .collect();
            let last = *points.last().unwrap();
            for line in points.windows(2) {
                let [a, b] = [line[0], line[1]];
                if a.y == chart.bottom() && b.y == chart.bottom() {
                    continue;
                }
                p.add(egui::Shape::convex_polygon(
                    vec![a, b, egui::pos2(b.x, chart.bottom()), egui::pos2(a.x, chart.bottom())],
                    C::from_rgba_unmultiplied(68, 202, 230, 43),
                    Stroke::NONE,
                ));
            }
            if points.len() > 1 {
                p.line(points, Stroke::new(1.8 * u, dashboard::SKY));
            }
            p.circle_filled(last, 2.8 * u, dashboard::SKY);
        }
        text(15., 151., Align2::LEFT_CENTER, &rate, 14.5, dashboard::SKY);
        let count = if step.total == 0 {
            String::new()
        } else if step.bytes {
            let (scale, unit) = if step.total >= 1_000_000_000 {
                (1e9, "GB")
            } else if step.total >= 1_000_000 {
                (1e6, "MB")
            } else {
                (1e3, "KB")
            };
            format!("{:.1} / {:.1} {unit}", step.done as f64 / scale, step.total as f64 / scale)
        } else {
            format!("{} / {}", step.done, step.total)
        };
        text(w - 15., 151., Align2::RIGHT_CENTER, &count, 13., dashboard::MUTE);
    }
}

fn duration(seconds: f64) -> String {
    let seconds = seconds.ceil() as u64;
    if seconds >= 3600 {
        format!("~{} hr {} min", seconds / 3600, seconds / 60 % 60)
    } else if seconds >= 60 {
        format!("~{} min {} sec", seconds / 60, seconds % 60)
    } else if seconds > 0 {
        format!("~{seconds} sec")
    } else {
        "Finishing…".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn estimates_only_the_current_step_and_discards_old_samples() {
        let mut meter = Meter::default();
        let mut s = Status {
            steps: FULL,
            index: 5,
            package: 0,
            packages: 1,
            done: 0,
            total: 1000,
            detail: String::new(),
            bytes: false,
            can_stop: true,
        };
        assert_eq!(meter.sample(&s, 0.), None);
        s.done = 20;
        assert_eq!(meter.sample(&s, 2.), Some(10.));
        assert_eq!(duration(980. / 10.), "~1 min 38 sec");
        s.index = 6;
        s.done = 0;
        assert_eq!(meter.sample(&s, 3.), None);
        assert_eq!(meter.sample(&s, 6.), Some(0.));
        assert_eq!(meter.sample(&s, 15.), None);
    }
}
