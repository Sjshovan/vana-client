//! A profile owns its file tables and DLL. Only numbered ROM data can be shared.
//! Paths come from the selected install and SHA-256, never from a downloaded manifest.
use anyhow::{Result, ensure};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const MANIFEST: &str = ".vana-rom-v1.json";
const GAME: &str = "SquareEnix/FINAL FANTASY XI";

pub(crate) fn is_profile(root: &Path) -> bool {
    root.parent().is_some_and(|p| p.ends_with("Library/profiles"))
}

#[cfg(any(target_os = "android", test))]
pub(crate) fn has_index(root: &Path) -> bool {
    root.join(MANIFEST).is_file()
}

fn key(rom: u8, packed: u16) -> u32 {
    (u32::from(rom) << 16) | u32::from(packed)
}

fn digest_ok(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

#[derive(Default)]
pub(crate) struct Index {
    pool: PathBuf,
    files: BTreeMap<u32, String>,
}

impl Index {
    pub(crate) fn open(game: &Path) -> Result<Self> {
        let Some(root) = game.ancestors().nth(2).filter(|r| is_profile(r) && game.ends_with(GAME)) else {
            return Ok(Self::default());
        };
        let path = root.join(MANIFEST);
        ensure!(!path.is_symlink() && path.metadata()?.len() <= 32 << 20, "Invalid library index");
        let files: BTreeMap<u32, String> = serde_json::from_slice(&fs::read(path)?)?;
        ensure!(files.values().all(|s| digest_ok(s)), "Invalid DAT fingerprint");
        Ok(Self { pool: pool(root)?, files })
    }

    fn object(&self, hash: &str) -> PathBuf {
        self.pool.join(&hash[..2]).join(format!("{hash}.DAT"))
    }

    pub(super) fn path(&self, rom: u8, packed: u16) -> Option<PathBuf> {
        self.files.get(&key(rom, packed)).map(|s| self.object(s))
    }
}

fn pool(root: &Path) -> Result<PathBuf> {
    let library = root.ancestors().nth(2).unwrap();
    let pool = library.join("objects");
    ensure!(root.ancestors().take(3).all(|p| !p.is_symlink()) && !pool.is_symlink(), "Linked library directory");
    Ok(pool)
}

#[cfg(any(target_os = "android", test))]
pub(crate) use write::*;

#[cfg(any(target_os = "android", test))]
mod write {
    use super::*;
    use ring::digest::{Context, SHA256};
    use std::io::{self, Read, Write};

    pub(crate) const BUFFERED_DAT: u64 = 1024 * 1024;

    /// Only canonical paths address the numbered records. File tables stay local.
    fn number(path: &Path) -> Option<u32> {
        let mut it = path.iter();
        let suffix = it.next()?.to_str()?.strip_prefix("ROM")?;
        let rom: u8 = if suffix.is_empty() { 1 } else { suffix.parse().ok()? };
        let dir = it.next()?.to_str()?;
        let file = it.next()?.to_str()?.strip_suffix(".DAT")?;
        let d: u16 = dir.parse().ok()?;
        let f: u16 = file.parse().ok()?;
        if it.next().is_some()
            || !(1..=crate::dat::MAX_ROM).contains(&rom)
            || d >= 512
            || f >= 128
            || (!suffix.is_empty() && (rom == 1 || suffix != rom.to_string()))
            || dir != d.to_string()
            || file != f.to_string()
        {
            return None;
        }
        Some(key(rom, d << 7 | f))
    }

    pub(crate) fn numbered(path: &Path) -> bool {
        number(path).is_some()
    }

    fn copy_hash(input: &mut impl Read, mut output: impl Write) -> Result<String> {
        let mut digest = Context::new(&SHA256);
        let mut buf = [0; 64 * 1024];
        loop {
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            digest.update(&buf[..n]);
            output.write_all(&buf[..n])?;
        }
        output.flush()?;
        Ok(hex::encode(digest.finish()))
    }

    impl Index {
        /// Local storage accounting uses the same paths as the DAT resolver.
        pub(crate) fn objects(&self) -> impl Iterator<Item = PathBuf> + '_ {
            self.files.values().map(|hash| self.object(hash))
        }

        // Check directory entries once per bucket. Avoid opening and hashing
        // tens of thousands of Android files on every launch.
        pub(crate) fn missing_hashes(&self) -> Result<std::collections::HashSet<String>> {
            let mut missing = std::collections::HashSet::new();
            let mut buckets = BTreeMap::<&str, std::collections::HashSet<&str>>::new();
            for hash in self.files.values() {
                buckets.entry(&hash[..2]).or_default().insert(hash);
            }
            for (prefix, mut wanted) in buckets {
                let bucket = self.pool.join(prefix);
                ensure!(!bucket.is_symlink(), "Linked library bucket");
                if bucket.try_exists()? {
                    for entry in fs::read_dir(bucket)? {
                        let entry = entry?;
                        let name = entry.file_name();
                        if let Some(hash) = name.to_str().and_then(|s| s.strip_suffix(".DAT"))
                            && wanted.contains(hash)
                            && entry.file_type()?.is_file()
                        {
                            wanted.remove(hash);
                        }
                    }
                }
                missing.extend(wanted.into_iter().map(str::to_owned));
            }
            Ok(missing)
        }

        pub(crate) fn lookup(&self, relative: &Path) -> Option<PathBuf> {
            if self.files.is_empty() {
                return None;
            }
            self.files.get(&number(relative)?).map(|s| self.object(s))
        }
    }

    /// The existing installer keeps the profile pending until validation succeeds.
    /// An open reader keeps its old index, including across a subsequent update.
    pub(crate) struct Writer {
        root: PathBuf,
        index: Index,
        buffer: Vec<u8>,
    }

    impl Writer {
        pub(crate) fn open(root: &Path) -> Result<Self> {
            let index = if !is_profile(root) {
                Index::default()
            } else if root.join(MANIFEST).try_exists()? {
                Index::open(&root.join(GAME))?
            } else {
                Index { pool: pool(root)?, ..Default::default() }
            };
            Ok(Self { root: root.to_owned(), index, buffer: Vec::new() })
        }

        pub(crate) fn lookup(&self, rel: &Path) -> Option<PathBuf> {
            self.index.lookup(rel)
        }

        /// A missing object may have several ROM paths. Try each until one
        /// restores the exact bytes. The profile's index never changes.
        pub(crate) fn missing_paths(&self) -> Result<Vec<PathBuf>> {
            let missing = self.index.missing_hashes()?;
            let mut paths = Vec::new();
            for (&id, hash) in &self.index.files {
                if missing.contains(hash) {
                    let rom = id >> 16;
                    let packed = id as u16;
                    let dir = if rom == 1 { "ROM".to_owned() } else { format!("ROM{rom}") };
                    paths
                        .push(PathBuf::from(dir).join((packed >> 7).to_string()).join(format!("{}.DAT", packed & 127)));
                }
            }
            Ok(paths)
        }

        pub(crate) fn restore(&mut self, rel: &Path, input: &mut fs::File) -> Result<bool> {
            let Some(id) = number(rel) else { return Ok(false) };
            let Some(expected) = self.index.files.get(&id) else { return Ok(false) };
            let part = self.staging_file()?;
            let actual = copy_hash(input, fs::File::create(&part)?)?;
            if &actual != expected {
                fs::remove_file(&part)?;
                return Ok(false);
            }
            self.publish(id, &actual, Some(&part))?;
            Ok(true)
        }

        /// The downloader hashed this file while checking the provider's tag. A file
        /// already in this pool needs only a reference, with no second read or write.
        pub(crate) fn reuse(&mut self, rel: &Path, path: &Path, hash: String) -> Result<bool> {
            let Some(id) = number(rel).filter(|_| !self.index.pool.as_os_str().is_empty()) else { return Ok(false) };
            ensure!(digest_ok(&hash), "Invalid DAT fingerprint");
            if path != self.index.object(&hash) {
                return Ok(false);
            }
            ensure!(!path.is_symlink() && !path.parent().unwrap().is_symlink(), "Linked shared DAT");
            self.index.files.insert(id, hash);
            Ok(true)
        }

        pub(crate) fn forget(&mut self, rel: &Path) {
            if let Some(id) = number(rel) {
                self.index.files.remove(&id);
            }
        }

        /// A complete server list supersedes earlier entries, unlike an incremental ZIP.
        pub(crate) fn retain<'a>(&mut self, paths: impl Iterator<Item = &'a Path>) {
            if self.index.files.is_empty() {
                return;
            }
            let keys: std::collections::HashSet<_> = paths.filter_map(number).collect();
            self.index.files.retain(|id, _| keys.contains(id));
        }

        /// Take a verified staging file. Never overwrite a shared file in place.
        pub(crate) fn adopt(&mut self, rel: &Path, part: &Path, hash: &str) -> Result<bool> {
            let Some(id) = number(rel).filter(|_| !self.index.pool.as_os_str().is_empty()) else { return Ok(false) };
            ensure!(digest_ok(hash), "Invalid DAT fingerprint");
            self.publish(id, hash, Some(part))?;
            Ok(true)
        }

        /// Small entries stay in memory until we know they need a new object.
        /// Large entries and downloads have already been staged on disk.
        fn publish(&mut self, id: u32, hash: &str, staged: Option<&Path>) -> Result<()> {
            let dest = self.index.object(hash);
            let bucket = dest.parent().unwrap();
            ensure!(!bucket.is_symlink() && !dest.is_symlink(), "Linked library object");
            if dest.try_exists()? {
                ensure!(copy_hash(&mut fs::File::open(&dest)?, io::sink())? == hash, "Damaged shared DAT {hash}");
                if let Some(part) = staged {
                    fs::remove_file(part)?;
                }
            } else {
                fs::create_dir_all(bucket)?;
                if let Some(part) = staged {
                    fs::rename(part, &dest)?;
                } else {
                    let part = self.staging_file()?;
                    fs::write(&part, &self.buffer)?;
                    fs::rename(part, &dest)?;
                }
            }
            self.index.files.insert(id, hash.to_owned());
            Ok(())
        }

        fn staging_file(&self) -> Result<PathBuf> {
            let part = self.root.join(".vana-object.tmp");
            ensure!(!part.is_symlink(), "Linked library staging file");
            Ok(part)
        }

        pub(crate) fn put(&mut self, rel: &Path, input: &mut impl Read) -> Result<bool> {
            let Some(id) = number(rel).filter(|_| !self.index.pool.as_os_str().is_empty()) else { return Ok(false) };
            self.buffer.clear();
            input.take(BUFFERED_DAT + 1).read_to_end(&mut self.buffer)?;
            if self.buffer.len() as u64 <= BUFFERED_DAT {
                let hash = hex::encode(ring::digest::digest(&SHA256, &self.buffer));
                self.publish(id, &hash, None)?;
            } else {
                let part = self.staging_file()?;
                let mut stream = self.buffer.as_slice().chain(input);
                let hash = copy_hash(&mut stream, fs::File::create(&part)?)?;
                self.publish(id, &hash, Some(&part))?;
            }
            Ok(true)
        }

        pub(crate) fn commit(&self) -> Result<()> {
            if self.index.pool.as_os_str().is_empty() {
                return Ok(());
            }
            let part = self.root.join(".vana-rom.tmp");
            ensure!(!part.is_symlink(), "Linked index staging file");
            let mut output = io::BufWriter::new(fs::File::create(&part)?);
            serde_json::to_writer(&mut output, &self.index.files)?;
            output.flush()?;
            output.get_ref().sync_all()?;
            drop(output);
            fs::rename(part, self.root.join(MANIFEST))?;
            Ok(())
        }
    }
}
