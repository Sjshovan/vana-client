//! Fixed DAT releases share the base ROM objects and media. The DLL and file
//! tables stay profile-local.
use super::*;
use crate::dat::library;

pub(in crate::client) const PHOENIX: &str = "play.phoenix-xi.com";
pub(in crate::client) const SUPERNOVA: &str = "login.supernovaffxi.com";

pub(in crate::client) struct Pack {
    host: &'static str,
    pub(in crate::client) source: &'static str,
    url: &'static str,
    prefix: &'static str,
    bytes: u64,
    sha: &'static str,
    files: u64,
    range: Option<&'static str>,
}

pub(in crate::client) fn preset(key: &str) -> Option<&'static Pack> {
    match key {
        PHOENIX => Some(&Pack {
            host: PHOENIX,
            source: "phoenix:era-dats",
            url: "https://codeload.github.com/phoenixffxi/Era-DATs/zip/a7668b90698688a96ddfef9b53d58a5568a5d955",
            prefix: "Era-DATs-a7668b90698688a96ddfef9b53d58a5568a5d955/",
            bytes: 105_828_816,
            sha: "54461a386887132883373342eb8fcec56954d5cbe7b22f0ba33349d1004e0358",
            files: 159,
            range: None,
        }),
        // The first seven local file records are the entire DAT portion.
        // Reject a changed archive or a server ignoring Range.
        SUPERNOVA => Some(&Pack {
            host: SUPERNOVA,
            source: "supernova:dats",
            url: "https://dl.dropboxusercontent.com/s/bh1b6tsdh2l9gpc/supernova-dats.zip",
            prefix: "supernova-dats/",
            bytes: 16_595,
            sha: "1fefe553642741f48be44333db7e8a06941ef47f7718e9f86d367b65359773cc",
            files: 7,
            range: Some("bytes 0-16594/11852293"),
        }),
        _ => None,
    }
}

impl Pack {
    fn fetch(&self, file: &Path, p: &Progress) -> Result<()> {
        p.check()?;
        p.report(Step::Archive, 0, self.bytes, "Downloading server DATs".into());
        let mut req = horizon::agent().get(self.url).header("Accept-Encoding", "identity");
        if self.range.is_some() {
            req = req.header("Range", format!("bytes=0-{}", self.bytes - 1));
        }
        let mut response = req.call()?;
        ensure!(
            response.status().as_u16() == if self.range.is_some() { 206 } else { 200 }
                && response.headers().get("content-range").and_then(|v| v.to_str().ok()) == self.range,
            "Server DAT package has changed. Check the setup guide."
        );
        let mut input = response.body_mut().as_reader().take(self.bytes + 1);
        let mut dest = fs::File::create(file)?;
        let mut buf = vec![0; 256 * 1024];
        let mut done = 0;
        loop {
            p.check()?;
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            done += n as u64;
            dest.write_all(&buf[..n])?;
            p.report(Step::Archive, done, self.bytes, "Downloading server DATs".into());
        }
        ensure!(done == self.bytes, "Server DAT download changed or was interrupted");
        Ok(())
    }

    fn verify(&self, file: &Path, p: &Progress) -> Result<()> {
        let mut input = fs::File::open(file)?;
        ensure!(input.metadata()?.len() == self.bytes, "Unexpected server DAT package size");
        let mut hash = digest::Context::new(&SHA256);
        let mut buf = vec![0; 256 * 1024];
        loop {
            p.check()?;
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        ensure!(hex::encode(hash.finish()) == self.sha, "Server DAT checksum changed. Check the setup guide.");
        Ok(())
    }

    fn apply(&self, root: &Path, base: &Path, file: &Path, p: &Progress) -> Result<()> {
        p.report(Step::Compare, 0, 0, "Connecting shared game files".into());
        let mut writer = Writer::open(root)?;
        writer.inherit_base(base)?;
        let name = base.file_name().and_then(|s| s.to_str()).context("Invalid base folder")?;
        horizon::atomic(root, Path::new(library::MEDIA_BASE), &mut name.as_bytes())?;
        ensure!(library::media_base(&library::game_path(root))?.as_deref() == Some(base), "Wrong media base");
        copy_tables(root, &library::game_path(base), Path::new(""), p)?;
        p.report(Step::Extract, 0, self.files, "Applying server DATs".into());
        let mut input = io::BufReader::new(fs::File::open(file)?);
        let mut seen = HashSet::new();
        // Both pinned packages use sized local records. The range ends
        // exactly at the last DAT, before the rest of the ZIP.
        while (seen.len() as u64) < self.files {
            p.check()?;
            let mut entry = zip::read::read_zipfile_from_stream(&mut input)?.context("Incomplete DAT package")?;
            let raw = entry.name()?;
            if entry.is_dir() || !raw.ends_with(".DAT") {
                continue;
            }
            let name = raw.strip_prefix(self.prefix).context("Unexpected DAT path")?;
            let path = PathBuf::from(name);
            ensure!(library::numbered(&path) && seen.insert(path.clone()), "Unexpected or duplicate DAT");
            ensure!(writer.put(&path, &mut entry)?, "Cannot share server DAT");
            p.report(Step::Extract, seen.len() as u64, self.files, "Applying server DATs".into());
        }
        p.report(Step::Validate, 0, 0, "Checking game files".into());
        ensure!(writer.missing_paths()?.is_empty(), "Shared game files are missing. Repair the Square Enix base.");
        p.check()?;
        writer.finish()
    }

    pub(in crate::client) fn install(&self, root: &Path, base: &Path, p: &Progress) -> Result<PathBuf> {
        horizon::managed_install(root, self.host, self.source, self.sha, || {
            let file = horizon::checked(root, Path::new(".downloads/server-dats.zip"))?;
            fs::create_dir_all(file.parent().unwrap())?;
            p.report(Step::Archive, 0, 0, "Checking saved server DATs".into());
            if self.verify(&file, p).is_err() {
                p.check()?;
                self.fetch(&file, p)?;
                self.verify(&file, p)?;
            }
            self.apply(root, base, &file, p)?;
            p.report(Step::Cleanup, 0, 0, "Cleaning up".into());
            fs::remove_file(file)?;
            Ok(())
        })
    }
}

// Use the existing game asset allow-list. Never import settings, executables,
// user directories or another server's modifications. Skip pooled ROM trees.
fn copy_tables(root: &Path, game: &Path, dir: &Path, p: &Progress) -> Result<()> {
    for item in fs::read_dir(horizon::checked(game, dir)?)? {
        p.check()?;
        let item = item?;
        let rel = dir.join(item.file_name());
        let kind = item.file_type()?;
        let lower = item.file_name().to_string_lossy().to_ascii_lowercase();
        if kind.is_dir() {
            if dir.as_os_str().is_empty() && lower.starts_with("rom") {
                copy_tables(root, game, &rel, p)?;
            }
        } else if kind.is_file()
            && !library::numbered(&rel)
            && let Some(Ok(Some(name))) = rel.to_str().map(asset_path)
        {
            horizon::atomic(root, &Path::new(FFXI).join(name), &mut fs::File::open(item.path())?)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dat_packs_are_pinned_to_the_default_connection_and_exact_bytes() {
        assert!(preset("login.supernovaffxi.com:9999").is_none());
        let p = Progress::default();
        for host in [PHOENIX, SUPERNOVA] {
            let pack = preset(host).unwrap();
            assert_eq!(host, pack.host);
            assert!(pack.verify(Path::new("Cargo.toml"), &p).is_err());
        }
    }

    #[test]
    #[ignore = "requires local publisher archives"]
    fn publisher_archives_share_the_base_and_keep_overrides_separate() -> Result<()> {
        let source = PathBuf::from(std::env::var("VANA_TEST_OVERLAYS")?);
        let home = source.join(format!("test-{}", std::process::id())).join("Game/Vana");
        let base = home.join("Bases/test");
        let game = library::game_path(&base);
        fs::create_dir_all(game.join("ROM3/3"))?;
        fs::create_dir_all(game.join("sound/win/se/se000"))?;
        fs::create_dir_all(game.join("sound2/win/music/data"))?;
        fs::create_dir_all(game.join("mov"))?;
        let media = ["sound/win/se/se000/se000001.spw", "sound2/win/music/data/music001.bgw", "mov/mov999.pmv"];
        for path in media {
            fs::write(game.join(path), b"base fixture")?;
        }
        fs::write(game.join("ROM3/3/21.DAT"), b"original")?;
        fs::write(game.join("ROM3/3/111.DAT"), b"unchanged")?;
        fs::write(game.join("ROM3/FTABLE3.DAT"), b"table")?;
        fs::write(game.join("FFXiMain.dll"), b"client")?;
        fs::write(game.join("private.txt"), b"private")?;
        library::pool_base(&base, |_, _| Ok(()))?;
        let shared = Path::new("ROM3/3/111.DAT");
        let changed = Path::new("ROM3/3/21.DAT");
        let original = Index::open(&game)?;
        let mut paths = HashSet::new();
        for (host, file) in [(PHOENIX, "phoenix.zip"), (SUPERNOVA, "nova-dats.bin")] {
            let root = home.join("Library/profiles").join(host);
            fs::create_dir_all(&root)?;
            let pack = preset(host).unwrap();
            pack.verify(&source.join(file), &Progress::default())?;
            pack.apply(&root, &base, &source.join(file), &Progress::default())?;
            let target = library::game_path(&root);
            let idx = Index::open(&target)?;
            ensure!(idx.lookup(shared) == original.lookup(shared) && idx.lookup(shared).is_some());
            let own = idx.lookup(changed).context("Missing override")?;
            ensure!(own.is_file() && own != original.lookup(changed).unwrap() && paths.insert(own));
            ensure!(fs::read(target.join("ROM3/FTABLE3.DAT"))? == b"table");
            ensure!(fs::read(target.join("FFXiMain.dll"))? == b"client");
            ensure!(!target.join("private.txt").exists());
            for path in media {
                ensure!(!target.join(path).exists(), "Copied shared media {path}");
            }
            ensure!(fs::read_to_string(root.join(".vana-media-base"))? == "test");
        }
        ensure!(fs::read(original.lookup(changed).unwrap())? == b"original");
        fs::remove_dir_all(home)?;
        Ok(())
    }
}
