//! ZenithXI publishes SHA-256 records for the game, required DATs and its Windows launcher.
//! Only the verified boot profile supplies the login host. Never run a launcher or import credentials.
use super::*;
use crate::{config::ServerProfile, dat::library};
use serde::Deserialize;

pub(in crate::client) const SOURCE: &str = "zenithxi:game";
const MANIFEST: &str = "https://updatexi.zenithxi.com/api/updates/manifest";
const VERSION: &str = "https://updatexi.zenithxi.com/api/updates/game-version";
const XIDL: &str = "https://xidl.loteklabs.io";
const REQUIRED: &str = "polplugins/DATs/ZenithXI-REQ/";
const BOOT: &str = "config/boot/zenithxi.ini";
static DOWNLOADS: LazyLock<transport::Client> = LazyLock::new(transport::Client::new);

// Only the download origin is configurable. The publisher still supplies all hashes.
#[derive(Clone)]
struct Endpoint(String);

impl Endpoint {
    fn parse(url: &str) -> Result<Self> {
        let origin = url.strip_suffix('/').unwrap_or(url);
        let host = origin.strip_prefix("https://").context("ZenithXI downloads require HTTPS")?;
        ensure!(
            host.len() <= 253
                && host.contains('.')
                && host.split('.').all(|label| (1..=63).contains(&label.len())
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')),
            "Invalid ZenithXI download host"
        );
        Ok(Self(origin.to_owned()))
    }

    // The publisher writes the profile last. A new DAT cannot use an old ready marker.
    fn profile(&self, manifest: &Manifest) -> Result<String> {
        let boot = manifest.boot.as_ref().context("Missing ZenithXI boot profile")?;
        let mut key = digest::Context::new(&SHA256);
        key.update(boot.hash.to_ascii_lowercase().as_bytes());
        let mut tags: Vec<_> = manifest.overrides.values().map(|a| &a.tag).collect();
        tags.sort_unstable();
        for tag in tags {
            key.update(tag.as_bytes());
        }
        Ok(format!("{}/zenith/v1/sets/{}", self.0, hex::encode(key.finish())))
    }

    fn dat(&self, asset: &Asset) -> Result<String> {
        ensure!(asset.url.starts_with(REQUIRED), "ZenithXI requires a matching Square Enix base");
        Ok(format!("{}/zenith/v1/data/{}", self.0, asset.tag))
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[serde(rename = "relativePath")]
    path: String,
    hash: String,
    file_size: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Version {
    version: String,
    total_files: usize,
    total_size: u64,
}

impl Version {
    fn check(&self, entries: &[Entry]) -> Result<()> {
        ensure!(
            !self.version.is_empty()
                && self.version.len() <= 40
                && self.version.bytes().all(|b| b.is_ascii_digit() || b == b'.'),
            "Invalid ZenithXI version"
        );
        let size = entries.iter().try_fold(0u64, |n, file| n.checked_add(file.file_size));
        ensure!(
            entries.len() == self.total_files && size == Some(self.total_size),
            "ZenithXI file list changed or is incomplete. Check again."
        );
        Ok(())
    }
}

#[derive(Default)]
struct Manifest {
    game: Assets,
    overrides: Assets,
    boot: Option<Entry>,
}

impl Manifest {
    fn parse(bytes: &[u8], version: &Version) -> Result<Self> {
        let mut manifest = Self::default();
        let entries: Vec<Entry> = serde_json::from_slice(bytes)?;
        version.check(&entries)?;
        for entry in entries {
            manifest.add(entry)?;
        }
        manifest.validate()?;
        Ok(manifest)
    }

    fn add(&mut self, file: Entry) -> Result<()> {
        let path = file.path.as_str();
        let required = path.strip_prefix(REQUIRED);
        let game = path.strip_prefix("SquareEnix/FINAL FANTASY XI/");
        if path != BOOT && required.is_none() && game.is_none() {
            return Ok(());
        }
        if path == BOOT {
            ensure!(self.boot.is_none() && file.file_size <= 64 * 1024, "Invalid ZenithXI boot profile");
        }
        let key = if let Some(name) = required.or(game) {
            ensure!(!name.contains('\\'), "Unexpected ZenithXI path");
            let Some(key) = asset_path(name)? else {
                ensure!(required.is_none(), "Unexpected ZenithXI override");
                return Ok(());
            };
            ensure!(required.is_none() || library::numbered(Path::new(&key)), "Unexpected ZenithXI override");
            Some(key)
        } else {
            None
        };
        ensure!(
            (1..=1 << 30).contains(&file.file_size)
                && file.hash.len() == 64
                && file.hash.bytes().all(|c| c.is_ascii_hexdigit()),
            "Invalid ZenithXI file record"
        );
        if let Some(key) = key {
            let files = if required.is_some() { &mut self.overrides } else { &mut self.game };
            ensure!(!files.contains_key(&key), "Duplicate ZenithXI file {key}");
            // Never follow downloadUrl from the manifest. Use this same approved relative path for imports.
            files.insert(key, Asset { url: file.path, tag: file.hash.to_ascii_lowercase(), verified: false });
        } else {
            self.boot = Some(file);
        }
        Ok(())
    }

    fn validate(&self) -> Result<()> {
        ensure!(self.boot.is_some() && (45000..100000).contains(&self.game.len()), "Incomplete ZenithXI list");
        ensure!(
            !self.overrides.is_empty() && self.overrides.keys().all(|key| self.game.contains_key(key)),
            "Missing or incompatible ZenithXI DAT overrides"
        );
        for name in ["FFXiMain.dll", "VTABLE.DAT", "FTABLE.DAT"] {
            ensure!(self.game.contains_key(name), "Missing ZenithXI {name}");
        }
        // The ZenithXI distribution ends at ROM9. Do not require CatsEyeXI's ROM10.
        for n in 2..=9 {
            for table in ["VTABLE", "FTABLE"] {
                ensure!(self.game.contains_key(&format!("ROM{n}/{table}{n}.DAT")), "Missing ZenithXI ROM{n} {table}");
            }
        }
        Ok(())
    }

    fn effective(mut self) -> Assets {
        self.game.append(&mut self.overrides);
        self.game
    }
}

fn profile(bytes: &[u8], hash: &str) -> Result<ServerProfile> {
    ensure!(
        hex::encode(digest::digest(&SHA256, bytes)).eq_ignore_ascii_case(hash),
        "ZenithXI connection settings differ from the published version"
    );
    let text = std::str::from_utf8(bytes)?.trim_start_matches('\u{feff}');
    let mut commands = text.lines().filter_map(|line| {
        let (name, value) = line.split_once('=')?;
        name.trim().eq_ignore_ascii_case("command").then_some(value)
    });
    let mut args = commands.next().context("No ZenithXI command in the published profile")?.split_ascii_whitespace();
    ensure!(commands.next().is_none(), "Ambiguous ZenithXI connection");
    let mut host = None;
    while let Some(arg) = args.next() {
        match arg {
            "--server" if host.is_none() => host = Some(args.next().context("Missing ZenithXI address")?),
            "--hairpin" => {}
            _ => bail!("Unsupported ZenithXI connection options"),
        }
    }
    let p = ServerProfile::new("ZenithXI", host.context("Missing ZenithXI address")?, 54231, 54230, 54001)
        .map_err(anyhow::Error::msg)?;
    ensure!(p.host.ends_with(".zenithxi.com"), "Unrecognised ZenithXI login host");
    Ok(p)
}

pub(in crate::client) struct Setup {
    pub(in crate::client) server: ServerProfile,
    source: Source,
    files: Assets,
    revision: String,
}

enum Source {
    Folder(PathBuf),
    Download(Endpoint),
}

impl Source {
    fn select(local: Option<PathBuf>, endpoint: Option<&str>) -> Result<Self> {
        match local {
            Some(path) => Ok(Self::Folder(path)),
            None => Ok(Self::Download(Endpoint::parse(endpoint.unwrap_or(XIDL))?)),
        }
    }
}

fn open_local(root: &Path, relative: &str) -> Result<fs::File> {
    ensure!(root.is_absolute() && root.is_dir() && !root.is_symlink(), "Select the ZenithXI launcher folder");
    let path = horizon::checked(root, Path::new(relative))?;
    ensure!(path.is_file(), "Missing ZenithXI file {relative}");
    Ok(fs::File::open(path)?)
}

pub(in crate::client) fn prepare(local: Option<PathBuf>, p: &Progress) -> Result<Setup> {
    p.report(Step::Checking, 0, 0, "Checking ZenithXI files and login address…".into());
    let version: Version = DOWNLOADS.fetch(VERSION, &p.cancel, |mut body| {
        Ok(serde_json::from_slice(&body.with_config().limit(65536).read_to_vec()?)?)
    })?;
    let bytes =
        DOWNLOADS.fetch(MANIFEST, &p.cancel, |mut body| Ok(body.with_config().limit(48 << 20).read_to_vec()?))?;
    let manifest = Manifest::parse(&bytes, &version)?;
    let revision = version.version;
    drop(bytes);
    p.check()?;
    let source = Source::select(local, option_env!("VANA_ZENITH_ENDPOINT"))?;
    configure(manifest, revision, source, p, &DOWNLOADS)
}

fn configure(
    manifest: Manifest,
    revision: String,
    source: Source,
    p: &Progress,
    client: &transport::Client,
) -> Result<Setup> {
    let boot = manifest.boot.as_ref().context("Missing ZenithXI boot profile")?;
    let config = match &source {
        Source::Folder(root) => {
            let mut data = Vec::new();
            open_local(root, BOOT)?.take(boot.file_size + 1).read_to_end(&mut data)?;
            data
        }
        Source::Download(mirror) => client
            .fetch(&mirror.profile(&manifest)?, &p.cancel, |mut body| {
                Ok(body.with_config().limit(boot.file_size + 1).read_to_vec()?)
            })
            .context("The ZenithXI update is not available yet. Try again later.")?,
    };
    let server = profile(&config, &boot.hash)?;
    p.check()?;
    Ok(Setup { server, source, files: manifest.effective(), revision })
}

impl Setup {
    pub(in crate::client) fn local(&self) -> Option<&Path> {
        match &self.source {
            Source::Folder(root) => Some(root),
            Source::Download(_) => None,
        }
    }

    pub(in crate::client) fn install(
        &self,
        root: &Path,
        sources: Vec<PathBuf>,
        p: &Progress,
        base: Option<impl FnOnce() -> Result<PathBuf>>,
    ) -> Result<PathBuf> {
        p.check()?;
        let game = horizon::checked(root, Path::new(FFXI))?;
        ensure!(!crate::dat::own_ffximain(&game).exists(), "A separate patched DLL is active in this folder");
        let previous = horizon::installed_revision(root, &self.server.host, SOURCE)?;
        let mut base = base.filter(|_| self.local().is_none());
        let first = if previous.is_none() && sources.is_empty() && !horizon::pending(&root.join("SquareEnix")) {
            base.take()
        } else {
            None
        };
        let sources = prepare_sources(sources, self.files.len(), first)?;
        p.check()?;
        horizon::managed_install(root, &self.server.host, SOURCE, &self.revision, || {
            fs::create_dir_all(&game)?;
            with_base(sources, base, |local| self.sync(&game, local, p, &DOWNLOADS))?;
            p.check()?;
            p.report(Step::Verify, 0, 0, "Checking ZenithXI files and command table".into());
            Ok(())
        })
    }

    fn sync(&self, game: &Path, local: &[PathBuf], p: &Progress, client: &transport::Client) -> Result<()> {
        let mode = match &self.source {
            Source::Folder(_) => Delivery::Local,
            Source::Download(_) => Delivery::Overrides(REQUIRED),
        };
        sync_from(game, local, &self.files, mode, p, |name, asset, writer| match &self.source {
            Source::Folder(folder) => {
                let mut file = open_local(folder, &asset.url).with_context(|| {
                    if asset.url.starts_with(REQUIRED) {
                        format!("Missing required ZenithXI DAT {name}. Check the polplugins folder")
                    } else {
                        format!("No matching base file for {name}. Include the launcher's SquareEnix folder or update the base")
                    }
                })?;
                receive(game, name, &mut file, &asset.tag, p, writer)
            }
            Source::Download(mirror) => client.fetch(&mirror.dat(asset)?, &p.cancel, |mut body| {
                receive(game, name, &mut body.as_reader(), &asset.tag, p, writer)
            }),
        })
    }
}

#[cfg(test)]
mod tests;
