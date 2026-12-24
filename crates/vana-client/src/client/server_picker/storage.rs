//! Disk usage for the Installations page. Read metadata and local indices on a worker.
use super::*;
use std::collections::HashMap;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default, Debug)]
struct Share {
    exclusive: u64,
    shared: u64,
}

#[derive(Default)]
struct Report {
    rows: HashMap<String, Share>,
    exclusive: u64,
    shared: u64,
    downloads: u64,
    other: u64,
    partial: bool,
}

impl Report {
    fn total(&self) -> u64 {
        self.exclusive + self.shared + self.downloads + self.other
    }

    fn add(&mut self, size: u64, owners: &[usize], keys: &[String], download: bool) {
        if download {
            self.downloads += size;
        } else if owners.is_empty() {
            self.other += size;
        } else if let [i] = owners {
            self.exclusive += size;
            self.rows.get_mut(&keys[*i]).unwrap().exclusive += size;
        } else {
            self.shared += size;
            for i in owners {
                self.rows.get_mut(&keys[*i]).unwrap().shared += size;
            }
        }
    }
}

// Android reports allocated space in 512-byte blocks, including for sparse files.
fn allocated(m: &fs::Metadata) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        m.blocks() * 512
    }
    #[cfg(not(unix))]
    {
        if m.is_file() { m.len() } else { 0 }
    }
}

fn measure(installs: Vec<(String, PathBuf)>, home: &Path, count: Arc<AtomicUsize>) -> Report {
    let mut report = Report::default();
    let mut keys = Vec::new();
    let mut roots = HashMap::<PathBuf, Vec<usize>>::new();
    let mut objects = HashMap::<PathBuf, Vec<usize>>::new();
    // Retained bases, incomplete profiles and unused objects also occupy disk space.
    for name in ["Bases", "Library"] {
        let path = home.join(name);
        if path.is_dir() && !path.is_symlink() {
            if let Ok(dir) = path.canonicalize() {
                roots.entry(dir).or_default();
            } else {
                report.partial = true;
            }
        }
    }
    for (key, dir) in installs {
        let Ok(dir) = dir.canonicalize() else {
            report.partial = true;
            continue;
        };
        let game = dir.join("FINAL FANTASY XI");
        let i = keys.len();
        report.rows.insert(key.clone(), Share::default());
        keys.push(key);
        if let Some(root) = dir.parent().filter(|_| horizon::managed(&game)) {
            roots.entry(root.to_owned()).or_default().push(i);
            if library::is_profile(root) {
                roots.entry(root.ancestors().nth(2).unwrap().to_owned()).or_default();
                match library::Index::open(&game) {
                    Ok(index) => {
                        for object in index.objects() {
                            let owners = objects.entry(object).or_default();
                            // A single profile can refer to the same object under several DAT IDs.
                            if owners.last() != Some(&i) {
                                owners.push(i);
                            }
                        }
                    }
                    Err(_) => report.partial = true,
                }
            }
        } else {
            // The selected parent may contain unrelated files on the user's device.
            for name in ["FINAL FANTASY XI", "PlayOnlineViewer", "TetraMaster", ".download", ".downloads"] {
                let path = dir.join(name);
                if path.is_dir() {
                    roots.entry(path).or_default().push(i);
                }
            }
            if !game.is_dir() {
                report.partial = true;
            }
        }
    }

    for (root, owners) in &roots {
        let mut stack = vec![(root.clone(), false)];
        while let Some((path, downloading)) = stack.pop() {
            if Arc::strong_count(&count) == 1 {
                return report; // The picker dropped this scan.
            }
            if &path != root && roots.contains_key(&path) {
                continue;
            }
            let Ok(meta) = path.symlink_metadata() else {
                report.partial = true;
                continue;
            };
            if meta.is_symlink() {
                continue;
            }
            let downloading = downloading || path.ends_with(".downloads") || path.ends_with(".download");
            let refs = objects.remove(&path);
            report.add(allocated(&meta), refs.as_ref().unwrap_or(owners), &keys, downloading);
            if meta.is_dir() {
                let Ok(entries) = fs::read_dir(&path) else {
                    report.partial = true;
                    continue;
                };
                for file in entries {
                    match file {
                        Ok(e) => stack.push((e.path(), downloading)),
                        Err(_) => report.partial = true,
                    }
                }
            } else {
                count.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    report.partial |= !objects.is_empty();
    report
}

fn size(bytes: u64) -> String {
    for (scale, unit) in [(1 << 30, "GiB"), (1 << 20, "MiB"), (1 << 10, "KiB")] {
        if bytes >= scale {
            return format!("{:.1} {unit}", bytes as f64 / scale as f64);
        }
    }
    format!("{bytes} B")
}

#[cfg(test)]
#[test]
fn pooled_objects_are_shared_between_installations_only_and_downloads_stay_separate() -> anyhow::Result<()> {
    let home = std::env::temp_dir().join(format!("vana-size-pool-{}", std::process::id()));
    let a = home.join("Library/profiles/a");
    let b = home.join("Library/profiles/b");
    let count = Arc::new(AtomicUsize::new(0));
    let scan =
        || measure(vec![("a".into(), a.join("SquareEnix")), ("b".into(), b.join("SquareEnix"))], &home, count.clone());
    let shared = vec![1; 1024 * 1024];
    let single = vec![2; 2 * 1024 * 1024];
    for root in [&a, &b] {
        fs::create_dir_all(root.join("SquareEnix/FINAL FANTASY XI"))?;
        let mut index = library::Writer::open(root)?;
        index.put(Path::new("ROM/0/1.DAT"), &mut shared.as_slice())?;
        if root == &a {
            index.put(Path::new("ROM/0/2.DAT"), &mut single.as_slice())?;
            index.put(Path::new("ROM/0/3.DAT"), &mut single.as_slice())?;
        }
        index.commit()?;
    }
    fs::create_dir_all(a.join(".downloads/2"))?;
    fs::write(a.join(".downloads/2/patch.zip"), &shared)?;
    let full = scan();
    assert!(!full.partial);
    assert_eq!(size(full.shared), "1.0 MiB");
    assert_eq!(full.rows["a"].shared, full.rows["b"].shared);
    assert_eq!(size(full.rows["a"].exclusive), "2.0 MiB");
    assert_eq!(size(full.downloads), "1.0 MiB");
    let installed = full.total();
    assert!((4 * 1024 * 1024..5 * 1024 * 1024).contains(&installed));
    // An interrupted repair must not report missing files as allocated space.
    let file = library::Index::open(&b.join("SquareEnix/FINAL FANTASY XI"))?.objects().next().unwrap();
    fs::remove_file(file)?;
    let partial = scan();
    fs::remove_dir_all(home)?;
    assert!(partial.partial);
    assert_eq!(partial.shared, 0);
    assert_eq!(installed - partial.total(), 1024 * 1024);
    Ok(())
}

#[derive(Default)]
pub(super) struct Usage {
    count: Arc<AtomicUsize>,
    worker: Option<JoinHandle<Report>>,
    report: Option<Report>,
}

impl Usage {
    pub(super) fn update(&mut self, ctx: &egui::Context, folders: impl FnOnce() -> Vec<(String, PathBuf)>) {
        if self.report.is_some() {
            return;
        }
        if self.worker.is_none() {
            let dirs = folders();
            let count = self.count.clone();
            let home = folder_pick::storage_root().join("Game/Vana");
            self.worker =
                std::thread::Builder::new().name("game-storage".into()).spawn(move || measure(dirs, &home, count)).ok();
        }
        if self.worker.as_ref().is_some_and(|w| !w.is_finished()) {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
            return;
        }
        self.report = Some(
            self.worker
                .take()
                .and_then(|w| w.join().ok())
                .unwrap_or_else(|| Report { partial: true, ..Default::default() }),
        );
    }

    pub(super) fn ready(&self) -> bool {
        self.report.is_some()
    }

    pub(super) fn detail(&self, key: &str) -> Option<String> {
        let row = self.report.as_ref()?.rows.get(key)?;
        Some(format!("{} exclusive   /   {} shared", size(row.exclusive), size(row.shared)))
    }

    pub(super) fn draw(&self, p: &egui::Painter, r: egui::Rect, u: f32) {
        use dashboard::{GOLD, MUTE, SKY};
        p.rect(
            r,
            12. * u,
            C::from_rgba_unmultiplied(6, 17, 33, 235),
            egui::Stroke::new(u, C::from_rgb(49, 81, 104)),
            egui::StrokeKind::Inside,
        );
        let at = |x, y| r.min + vec2(x, y) * u;
        let label = |y, text: &str, font, colour| {
            p.text(at(14., y), Align2::LEFT_CENTER, text, FontId::proportional(font * u), colour);
        };
        let Some(s) = &self.report else {
            label(27., "Measuring storage…", 18., C::WHITE);
            label(57., &format!("{} files checked", self.count.load(Ordering::Relaxed)), 14., MUTE);
            label(127., "You can keep using the launcher.", 13., SKY);
            return;
        };
        let total = s.total();
        label(21., &format!("{} on disk", size(total)), 19., C::WHITE);
        let mut x = 14.;
        let width = r.width() / u - 28.;
        let rows = [
            ("Exclusive", s.exclusive, SKY),
            ("Shared", s.shared, C::from_rgb(181, 154, 255)),
            ("Downloads", s.downloads, GOLD),
            ("Other game files", s.other, MUTE),
        ];
        for (i, (name, bytes, colour)) in rows.into_iter().enumerate() {
            let w = width * (bytes as f64 / total.max(1) as f64) as f32;
            if w > 0. {
                p.rect_filled(egui::Rect::from_min_size(at(x, 39.), vec2(w, 6.) * u), 0., colour);
            }
            x += w;
            let y = 62. + i as f32 * 21.;
            p.circle_filled(at(18., y), 3. * u, colour);
            p.text(at(28., y), Align2::LEFT_CENTER, name, FontId::proportional(14. * u), MUTE);
            p.text(at(width + 14., y), Align2::RIGHT_CENTER, size(bytes), FontId::proportional(14. * u), C::WHITE);
        }
        if s.partial {
            label(145., "Partial count · check game files", 12., GOLD);
        }
    }
}
