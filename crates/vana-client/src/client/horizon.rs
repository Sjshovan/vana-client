//! Opt-in server installations. Only the player chooses a local folder.
//! The server catalogue and the client and retail updaters stay independent.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

const API: &str = "https://api.horizonxi.com/api/v1/launcher";
const GAME: &str = "SquareEnix/FINAL FANTASY XI";
const MARK: &str = ".horizon-vana.json";
const OTHER: &str = ".vana-install.json";

#[derive(Clone, Default, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
struct State {
    format: String,
    build: u32,
    version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pending: Option<u32>,
    source: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    server: String,
}

pub fn managed(game: &Path) -> bool {
    game.parent().and_then(Path::parent).is_some_and(|r| r.join(MARK).is_file() || r.join(OTHER).is_file())
}

pub fn incomplete(game: &Path) -> bool {
    let Some(root) = game.parent().and_then(Path::parent) else { return false };
    [MARK, OTHER].iter().any(|m| {
        let path = root.join(m);
        path.exists() && read_state(&path).is_none_or(|s| s.pending.is_some() || s.build == 0)
    })
}

fn read_state(file: &Path) -> Option<State> {
    serde_json::from_slice(&fs::read(file).ok()?).ok()
}

fn state(root: &Path, source: &str) -> Result<State> {
    ensure!(root.is_absolute() && !root.is_symlink(), "Choose a separate folder");
    let (name, format) = if source.is_empty() { (MARK, "horizon-vana-1") } else { (OTHER, "vana-zip-1") };
    let file = root.join(name);
    if let Some(s) = read_state(&file) {
        ensure!(s.format == format && s.source == source && !file.is_symlink(), "Different installation source");
        return Ok(s);
    }
    ensure!(
        !root.exists() || fs::read_dir(root)?.next().is_none(),
        "That folder is occupied. Choose a new folder or select Existing install."
    );
    Ok(State { format: format.into(), source: source.into(), ..Default::default() })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Base {
    base_game_version: u32,
    base_game_marketing_version: String,
    base_game_magnet_link: String,
    base_zip_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Feed {
    latest_version: u32,
    install_data: Base,
    update_data: Vec<Update>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Update {
    version: u32,
    marketing_version: String,
    update_zip_name: String,
    update_magnet_link: String,
    #[serde(default)]
    delete_files: Vec<String>,
}

/// A server may publish an ordered list of HTTPS ZIPs, starting with its full install.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive {
    build: u32,
    version: String,
    url: String,
    size: u64,
    sha256: String,
    #[serde(default)]
    delete: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    format: u32,
    name: String,
    server: String,
    #[serde(default)]
    catalogue: String,
    archives: Vec<Archive>,
}

pub(super) struct Plan {
    root: PathBuf,
    current: State,
    name: String,
    server: String,
    catalogue: String,
    items: Vec<Archive>,
}

fn fetch<T: serde::de::DeserializeOwned>(url: &str) -> Result<T> {
    ensure!(url.starts_with("https://"), "Use HTTPS");
    let mut r = agent().get(url).call()?;
    Ok(serde_json::from_slice(&r.body_mut().with_config().limit(4 * 1024 * 1024).read_to_vec()?)?)
}

fn horizon_chain(doc: Feed, updates: Vec<Update>, have: u32) -> Result<Vec<Archive>> {
    let b = doc.install_data;
    let after = if have == 0 { b.base_game_version } else { have };
    ensure!(after >= b.base_game_version && after <= doc.latest_version, "Build outside the current install chain");
    let newer = |v: Vec<Update>| -> Result<BTreeMap<u32, Update>> {
        let mut sorted = BTreeMap::new();
        for row in v.into_iter().filter(|u| u.version > after) {
            ensure!(sorted.entry(row.version).or_insert_with(|| row.clone()) == &row, "Conflicting updates");
        }
        Ok(sorted)
    };
    let rows = newer(updates)?;
    ensure!(
        rows == newer(doc.update_data)? && rows.keys().copied().eq((after..doc.latest_version).map(|i| i + 1)),
        "Horizon feeds disagree or have missing builds"
    );
    let base = Update {
        version: b.base_game_version,
        marketing_version: b.base_game_marketing_version,
        update_zip_name: b.base_zip_name,
        update_magnet_link: b.base_game_magnet_link,
        delete_files: vec![],
    };
    let mut items = Vec::new();
    for u in (have == 0).then_some(base).into_iter().chain(rows.into_values()) {
        let url = u.update_magnet_link;
        let name = u.update_zip_name;
        ensure!(name.starts_with("HorizonXI") && name.ends_with(".zip") && safe_name(&name), "Unexpected ZIP name");
        let query = url.strip_prefix("magnet:?").context("Missing magnet")?;
        ensure!(query.split('&').filter_map(|x| x.strip_prefix("dn=")).eq([name.as_str()]), "Archive name mismatch");
        ensure!(
            query
                .split('&')
                .filter_map(|v| v.strip_prefix("xt=urn:btih:"))
                .any(|v| v.len() == 40 && v.bytes().all(|c| c.is_ascii_hexdigit())),
            "Missing torrent hash"
        );
        let size = query.split('&').find_map(|x| x.strip_prefix("xl=")).context("Missing size")?.parse()?;
        ensure!(size > 0 && size < 64_000_000_000, "Invalid update size");
        items.push(Archive {
            build: u.version,
            version: u.marketing_version,
            url,
            size,
            sha256: String::new(),
            delete: u.delete_files,
        });
    }
    Ok(items)
}

pub(super) fn plan(root: PathBuf, source: &str) -> Result<Plan> {
    let current = state(&root, source)?;
    let have = current.build;
    if source.is_empty() {
        let doc: Feed = fetch(&format!("{API}/install-game"))?;
        let after = if have == 0 { doc.install_data.base_game_version } else { have };
        let updates = fetch(&format!("{API}/update-game?ver={after}"))?;
        let items = horizon_chain(doc, updates, have)?;
        if items.is_empty() {
            validate_game(&root, true)?;
        }
        return Ok(Plan {
            root,
            current,
            name: "HorizonXI".into(),
            server: String::new(),
            catalogue: String::new(),
            items,
        });
    }
    profile_plan(root, current, fetch(source)?)
}

/// Read and validate a discovery URL once, then show the exact plan awaiting approval.
pub(super) fn from_url(base: PathBuf, source: &str) -> Result<(crate::config::ServerProfile, Plan)> {
    import_profile(base, source, fetch(source)?)
}

fn import_profile(base: PathBuf, source: &str, p: Profile) -> Result<(crate::config::ServerProfile, Plan)> {
    let profile =
        crate::config::ServerProfile::new(&p.name, &p.server, 54231, 54230, 54001).map_err(anyhow::Error::msg)?;
    ensure!(
        !matches!(
            profile.host.as_str(),
            super::server_picker::HORIZON | super::distribution::CAT | super::distribution::EDEN
        ),
        "Use the built-in server entry"
    );
    let root = base.join(profile.key().replace(':', "_"));
    let current = state(&root, source)?;
    let plan = profile_plan(root, current, p)?;
    plan.check_host(&profile.host)?;
    Ok((profile, plan))
}

fn profile_plan(root: PathBuf, current: State, p: Profile) -> Result<Plan> {
    let have = current.build;
    ensure!(
        p.format == 1
            && !p.server.is_empty()
            && p.server.len() <= 253
            && p.server.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b)),
        "Invalid server profile"
    );
    ensure!(
        current.server.is_empty() || current.server.eq_ignore_ascii_case(&p.server),
        "The profile changed login hosts. Choose a new folder."
    );
    ensure!(!p.archives.is_empty() && p.archives.len() <= 512, "Invalid number of archives");
    let mut previous = 0;
    for a in &p.archives {
        ensure!(
            a.build == previous + 1
                && a.size > 0
                && a.size < 64_000_000_000
                && a.url.starts_with("https://")
                && a.sha256.len() == 64
                && a.sha256.bytes().all(|c| c.is_ascii_hexdigit()),
            "Invalid ZIP manifest"
        );
        previous = a.build;
    }
    ensure!(previous >= have, "This profile would downgrade the install");
    let items: Vec<_> = p.archives.into_iter().filter(|a| a.build > have).collect();
    if items.is_empty() {
        validate_game(&root, false)?;
    }
    Ok(Plan { root, current, name: p.name, server: p.server, catalogue: p.catalogue, items })
}

impl Plan {
    pub(super) fn folder(&self) -> PathBuf {
        self.root.join("SquareEnix")
    }
    pub(super) fn check_host(&self, host: &str) -> Result<()> {
        let expected = if self.current.source.is_empty() { super::server_picker::HORIZON } else { &self.server };
        ensure!(expected.eq_ignore_ascii_case(host), "These files are for {expected}, not {host}.");
        Ok(())
    }
    pub(super) fn update(&self) -> Option<String> {
        self.items.last().map(|last| {
            format!(
                "{}  /  {}  /  {:.1} MB",
                self.name,
                last.version,
                self.items.iter().map(|a| a.size).sum::<u64>() as f64 / 1e6
            )
        })
    }
    pub(super) fn catalogue(&self) -> &str {
        &self.catalogue
    }
}

pub(super) fn installed_source(game_dir: &Path) -> Option<String> {
    let root = game_dir.parent()?;
    if root.join(MARK).is_file() {
        return Some(String::new());
    }
    read_state(&root.join(OTHER)).map(|s| s.source)
}

/// Version recorded by the last completed download. Imported folders have no version marker.
pub(super) fn installation_label(dir: &Path) -> String {
    let state = dir.parent().and_then(|root| read_state(&root.join(MARK)).or_else(|| read_state(&root.join(OTHER))));
    match state {
        Some(s) if s.pending.is_some() => "Update incomplete".into(),
        Some(s) if s.source == "catseye:main" => "CatsEyeXI main".into(),
        Some(s) if !s.version.trim().is_empty() => format!("Version {}", s.version),
        Some(s) => format!("Build {}", s.build),
        None => "Local files".into(),
    }
}

/// Older ZIP markers only identify the source. New installs also remember the declared login host.
pub(crate) fn check_owner(dir: &Path, server: &str) -> Result<(), String> {
    let Some(root) = dir.parent() else { return Ok(()) };
    let horizon = server.eq_ignore_ascii_case(super::server_picker::HORIZON);
    let other = root.join(OTHER);
    if root.join(MARK).is_file() && !horizon
        || other.is_file()
            && (horizon
                || super::is_playonline(server)
                || read_state(&other).is_none_or(|s| !s.server.is_empty() && !s.server.eq_ignore_ascii_case(server)))
    {
        return Err("That installation belongs to another server.".into());
    }
    Ok(())
}

fn validate_game(root: &Path, horizon: bool) -> Result<()> {
    let game = root.join(GAME);
    let index = crate::dat::DatIndex::open_stock(&game)?;
    let dll = fs::read(crate::dat::ffximain(&game))?;
    ensure!(
        super::textcmd::supports_basic_commands(&dll),
        "Unrecognized command layout. Keep this installation separate until the client supports it."
    );
    if horizon {
        ensure!(index.path(7025).is_some_and(|p| p.is_file()), "Missing English emote resource 7025");
    }
    Ok(())
}

fn safe_name(s: &str) -> bool {
    !s.is_empty()
        && !s.ends_with(['.', ' '])
        && !s.contains(['/', '\\', ':', '<', '>', '"', '|', '?', '*'])
        && !s.chars().any(char::is_control)
}

fn selected(raw: &str) -> Result<Option<PathBuf>> {
    let name = raw.replace('\\', "/");
    let mut parts: Vec<_> = name.trim_end_matches('/').split('/').collect();
    ensure!(parts.iter().all(|p| safe_name(p)), "Unsafe archive path");
    if matches!(parts[0], "HorizonXI" | "patch2.1") {
        parts.remove(0);
    }
    let mut out = PathBuf::new();
    match parts.as_slice() {
        ["SquareEnix", "FINAL FANTASY XI", first, ..] => {
            let low = name.to_ascii_lowercase();
            if matches!(first.to_ascii_lowercase().as_str(), "user" | "vana-client" | "temp" | "screenshots")
                || low.ends_with(".exe")
                || (low.ends_with(".dll") && !low.ends_with("/ffximain.dll"))
            {
                return Ok(None);
            }
        }
        ["SquareEnix", "PlayOnlineViewer", "data", "dic", _, ..] | ["config", "pivot", "pivot.ini"] => {}
        ["polplugins", "DATs" | "pivot", _, _, ..]
            if [".dat", ".bgw", ".spw"].iter().any(|s| name.to_ascii_lowercase().ends_with(s)) =>
        {
            parts[1] = "DATs";
        }
        _ => return Ok(None),
    }
    for (i, p) in parts.iter().enumerate() {
        if parts[0] == "SquareEnix" && parts[1] == "FINAL FANTASY XI" {
            if (i == 2 && p.to_ascii_uppercase().starts_with("ROM")) || p.to_ascii_lowercase().ends_with(".dat") {
                out.push(p.to_ascii_uppercase());
                continue;
            }
            if p.eq_ignore_ascii_case("ffximain.dll") {
                out.push("FFXiMain.dll");
                continue;
            }
        }
        out.push(p);
    }
    Ok(Some(out))
}

pub(super) fn checked(root: &Path, rel: &Path) -> Result<PathBuf> {
    let mut p = root.to_owned();
    for c in rel.components() {
        ensure!(matches!(c, std::path::Component::Normal(_)), "Unexpected path");
        p.push(c);
        ensure!(!p.is_symlink(), "Linked destination");
    }
    Ok(p)
}

pub(super) fn atomic(root: &Path, rel: &Path, input: &mut (impl Read + ?Sized)) -> Result<()> {
    let dest = checked(root, rel)?;
    fs::create_dir_all(dest.parent().unwrap())?;
    let tmp = root.join(".vana-write");
    ensure!(!tmp.is_symlink(), "Linked staging file");
    let mut f = fs::File::create(&tmp)?;
    io::copy(input, &mut f)?;
    drop(f);
    fs::rename(tmp, dest)?;
    Ok(())
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(45)))
        .timeout_recv_body(Some(Duration::from_secs(90)))
        .build()
        .into()
}

fn tree(root: &Path, dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let p = checked(root, dir)?;
    if !p.exists() {
        return Ok(());
    }
    ensure!(dir.components().count() < 20, "Too many directories");
    for entry in fs::read_dir(p)? {
        let entry = entry?;
        let rel = dir.join(entry.file_name());
        let ty = entry.file_type()?;
        if ty.is_dir() {
            tree(root, &rel, files)?
        } else if ty.is_file() {
            files.push(rel)
        } else {
            bail!("Unexpected link in asset folder")
        }
    }
    Ok(())
}

/// XIPivot redirects individual music tracks and numbered DATs only.
fn overlay(rel: &Path) -> Option<PathBuf> {
    let mut it = rel.iter();
    let base = it.next()?.to_str()?.to_ascii_lowercase();
    let suffix = |prefix: &str| {
        base.strip_prefix(prefix)
            .is_some_and(|s| matches!(s, "" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "10"))
    };
    let mut target = PathBuf::from(GAME);
    if suffix("rom") {
        let dir = it.next()?.to_str()?;
        let name = it.next()?.to_str()?.to_ascii_uppercase();
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
        if it.next().is_some() || !digits(dir) || !digits(name.strip_suffix(".DAT")?) {
            return None;
        }
        target.push(base.to_ascii_uppercase());
        target.push(dir);
        target.push(name);
    } else if suffix("sound") {
        if !matches!(rel.extension()?.to_str()?.to_ascii_lowercase().as_str(), "bgw" | "spw")
            || !rel.iter().all(|s| s.to_str().is_some_and(safe_name))
        {
            return None;
        }
        target.push(rel);
    } else {
        return None;
    }
    Some(target)
}

fn valid_overlay(path: &Path) -> bool {
    path.strip_prefix(GAME).ok().and_then(overlay).as_deref() == Some(path)
}

fn restore(root: &Path) -> Result<()> {
    let added = checked(root, Path::new(".added.json"))?;
    if added.exists() {
        for rel in serde_json::from_slice::<Vec<PathBuf>>(&fs::read(&added)?)? {
            ensure!(valid_overlay(&rel), "Unknown overlay target");
            let p = checked(root, &rel)?;
            if p.is_file() {
                fs::remove_file(p)?;
            }
        }
        fs::remove_file(added)?;
    }
    let mut saved = vec![];
    tree(root, Path::new(".stock"), &mut saved)?;
    for file in saved {
        let target = file.strip_prefix(".stock")?;
        ensure!(valid_overlay(target), "Unknown stock file");
        fs::rename(checked(root, &file)?, checked(root, target)?)?;
    }
    Ok(())
}

fn apply_overlays(root: &Path) -> Result<usize> {
    let cfg = checked(root, Path::new("config/pivot/pivot.ini"))?;
    if !cfg.exists() {
        return Ok(0);
    }
    let mut order = BTreeMap::new();
    let mut active = false;
    for line in fs::read_to_string(cfg)?.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.starts_with('[') {
            active = line.eq_ignore_ascii_case("[overlays]");
        } else if active && let Some((key, name)) = line.split_once('=') {
            order.insert(key.trim().parse::<usize>()?, name.trim().to_ascii_lowercase());
        }
    }
    let prefix = Path::new("polplugins/DATs");
    let mut files = vec![];
    tree(root, prefix, &mut files)?;
    files.sort();
    let mut targets = BTreeMap::new();
    for name in order.values() {
        for file in &files {
            let rel = file.strip_prefix(prefix)?;
            let Some(group) = rel.iter().next() else { continue };
            if group.eq_ignore_ascii_case(name)
                && let Some(dest) = overlay(rel.strip_prefix(group)?)
            {
                targets.entry(dest).or_insert(file);
            }
        }
    }
    let mut added = vec![];
    for dest in targets.keys() {
        if !checked(root, dest)?.exists() {
            added.push(dest.to_string_lossy().replace('\\', "/"));
        }
    }
    atomic(root, Path::new(".added.json"), &mut serde_json::to_vec(&added)?.as_slice())?;
    for (dest, src) in &targets {
        let orig = checked(root, dest)?;
        if orig.is_file() {
            atomic(root, &Path::new(".stock").join(dest), &mut fs::File::open(orig)?)?
        }
        atomic(root, dest, &mut fs::File::open(checked(root, src)?)?)?;
    }
    Ok(targets.len())
}

#[derive(Default)]
pub(super) struct Progress {
    pub(super) cancel: AtomicBool,
    pub(super) message: Mutex<String>,
}
impl Progress {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(!self.cancel.load(Ordering::Relaxed), "Stopped. Check again to resume before playing.");
        Ok(())
    }
    pub(super) fn note(&self, text: String) {
        *self.message.lock().unwrap() = text;
    }
    fn bytes(&self, a: &Archive, n: u64) {
        self.note(format!(
            "Downloading {}   {:.1}%   {} / {} MB",
            a.version,
            100. * n as f64 / a.size as f64,
            n / 1_000_000,
            a.size / 1_000_000
        ));
    }
}

fn save(root: &Path, s: &State) -> Result<()> {
    let file = if s.source.is_empty() { MARK } else { OTHER };
    atomic(root, Path::new(file), &mut serde_json::to_vec(s)?.as_slice())
}

/// New providers share the same ownership and interrupted-install checks as archives.
pub(super) fn managed_install(
    root: &Path,
    host: &str,
    source: &str,
    write: impl FnOnce() -> Result<()>,
) -> Result<PathBuf> {
    let mut state = state(root, source)?;
    ensure!(state.server.is_empty() || state.server == host, "Server folder in use");
    fs::create_dir_all(root)?;
    state.server = host.into();
    state.pending = Some(1);
    save(root, &state)?;
    write()?;
    validate_game(root, false)?;
    state.pending = None;
    state.build = 1;
    save(root, &state)?;
    crate::dat::dll_files_changed();
    Ok(root.join("SquareEnix"))
}

fn unpack(root: &Path, path: &Path, a: &Archive, progress: &Progress) -> Result<()> {
    let mut zip = zip::ZipArchive::new(std::io::BufReader::new(fs::File::open(path)?))?;
    let mut seen = HashSet::new();
    let mut entries = vec![];
    let mut total = 0u64;
    ensure!(zip.len() <= 250_000, "Too many entries");
    for i in 0..zip.len() {
        let file = zip.by_index(i)?;
        ensure!(!file.is_symlink(), "Unexpected ZIP link");
        if file.is_dir() {
            continue;
        }
        if let Some(rel) = selected(&file.name()?)? {
            ensure!(seen.insert(rel.to_string_lossy().to_ascii_lowercase()), "Duplicate game file");
            total = total.saturating_add(file.size());
            ensure!(total <= 64_000_000_000, "Archive is too large");
            entries.push((i, rel));
        }
    }
    ensure!(!entries.is_empty(), "No supported game files");
    let mut deletes = vec![];
    for d in &a.delete {
        if let Some(rel) = selected(d)? {
            deletes.push(rel);
        }
    }
    progress.check()?;
    restore(root)?;
    for (n, (index, rel)) in entries.iter().enumerate() {
        progress.check()?;
        if n % 100 == 0 {
            progress.note(format!("Installing {}   {}/{} files", a.version, n + 1, entries.len()));
        }
        let mut file = zip.by_index(*index)?;
        atomic(root, rel, &mut file)?;
    }
    for rel in deletes {
        let file = checked(root, &rel)?;
        if file.exists() {
            fs::remove_file(file)?;
        }
    }
    progress.note("Applying server overlays…".into());
    apply_overlays(root)?;
    for key in ["VTABLE.DAT", "FTABLE.DAT", "FFXiMain.dll"] {
        ensure!(checked(root, &Path::new(GAME).join(key))?.metadata()?.len() > 0, "Missing {key}");
    }
    Ok(())
}

fn https_zip(a: &Archive, dir: &Path, progress: &Progress) -> Result<PathBuf> {
    use ring::digest;
    let path = checked(dir, Path::new("profile.zip"))?;
    let mut response = agent().get(&a.url).call()?;
    let mut stream = response.body_mut().as_reader();
    let mut file = fs::File::create(&path)?;
    let mut total = 0;
    let mut hash = digest::Context::new(&digest::SHA256);
    let mut buf = vec![0; 256 * 1024];
    loop {
        progress.check()?;
        let n = stream.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        ensure!(total <= a.size, "ZIP exceeds advertised size");
        hash.update(&buf[..n]);
        file.write_all(&buf[..n])?;
        progress.bytes(a, total);
    }
    let hex: String = hash.finish().as_ref().iter().map(|b| format!("{b:02x}")).collect();
    ensure!(total == a.size && hex.eq_ignore_ascii_case(&a.sha256), "ZIP length or SHA-256 mismatch");
    Ok(path)
}

#[cfg(target_os = "android")]
fn torrent(a: &Archive, dir: &Path, progress: &Progress) -> Result<PathBuf> {
    use librqbit::{AddTorrent, AddTorrentOptions, DhtSessionConfig, Session, SessionOptions};
    let file = a.url.split('&').find_map(|s| s.strip_prefix("dn=")).context("Missing ZIP name")?;
    let path = checked(dir, Path::new(file))?;
    tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?.block_on(async {
        let opts = SessionOptions {
            dht: Some(DhtSessionConfig { persistence: None, ..Default::default() }),
            disable_upload: true,
            disable_local_service_discovery: true,
            ..Default::default()
        };
        let session = Session::new_with_opts(dir.to_owned(), opts).await?;
        let download = async {
            let task = session.add_torrent(
                AddTorrent::from_url(a.url.as_str()),
                Some(AddTorrentOptions { overwrite: true, ..Default::default() }),
            );
            let added =
                tokio::time::timeout(Duration::from_secs(180), task).await.context("No metadata from peers")??;
            let handle = added.into_handle().context("Torrent did not start")?;
            let mut last = (0, std::time::Instant::now());
            loop {
                let stats = handle.stats();
                if let Some(e) = stats.error {
                    bail!("{e}")
                }
                progress.bytes(a, stats.progress_bytes);
                if stats.finished {
                    break;
                }
                if stats.progress_bytes != last.0 {
                    last = (stats.progress_bytes, std::time::Instant::now());
                }
                ensure!(last.1.elapsed() < Duration::from_secs(600), "Peer transfer stalled. Check again later.");
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
            Ok::<_, anyhow::Error>(())
        };
        let stopped = async {
            while progress.check().is_ok() {
                tokio::time::sleep(Duration::from_millis(300)).await;
            }
            progress.check()
        };
        let result = tokio::select! {r=download=>r,r=stopped=>r};
        session.stop().await;
        result
    })?;
    ensure!(path.metadata()?.len() == a.size, "Unexpected archive size");
    Ok(path)
}

#[cfg(target_os = "android")]
pub(super) fn install(mut plan: Plan, progress: &Progress) -> Result<Plan> {
    let root = &plan.root;
    ensure!(state(root, &plan.current.source)? == plan.current, "Installation changed. Check again.");
    fs::create_dir_all(root)?;
    for a in &plan.items {
        progress.check()?;
        ensure!(plan.current.pending.is_none_or(|b| b == a.build), "Different pending update");
        let mut next = plan.current.clone();
        next.server.clone_from(&plan.server);
        next.pending = Some(a.build);
        if next.build == 0 {
            save(root, &next)?
        }
        let dir = checked(root, &Path::new(".downloads").join(a.build.to_string()))?;
        fs::create_dir_all(&dir)?;
        progress.note(format!("Connecting for {}…", a.version));
        let file = if next.source.is_empty() { torrent(a, &dir, progress)? } else { https_zip(a, &dir, progress)? };
        progress.note("Checking archive…".into());
        save(root, &next)?;
        unpack(root, &file, a, progress)?;
        validate_game(root, next.source.is_empty())?;
        next.pending = None;
        next.build = a.build;
        next.version = a.version.clone();
        save(root, &next)?;
        crate::dat::dll_files_changed();
        plan.current = next;
        let _ = fs::remove_file(file);
        let _ = fs::remove_dir(dir);
    }
    plan.items.clear();
    Ok(plan)
}

#[cfg(target_os = "android")]
mod view {
    use super::*;
    use crate::client::folder_pick;
    pub enum Choice {
        Stay,
        Back,
        Use(PathBuf),
    }

    pub struct Installer {
        source: Option<String>,
        parent: PathBuf,
        name: String,
        browse: Option<PathBuf>,
        note: String,
        progress: Arc<Progress>,
        task: Option<std::thread::JoinHandle<Result<Plan>>>,
        ready: Option<Plan>,
    }
    impl Installer {
        pub fn new(custom: bool, game: &Path) -> Self {
            let mut parent = folder_pick::storage_root().join("Game");
            let mut name = if custom { "Server-Vana" } else { "HorizonXI-Vana" }.to_owned();
            let mut source = custom.then(String::new);
            if let Some(root) = game.parent()
                && let Some(s) = read_state(&root.join(if custom { OTHER } else { MARK }))
                && let (Some(p), Some(n)) = (root.parent(), root.file_name())
            {
                parent = p.to_owned();
                name = n.to_string_lossy().into_owned();
                if custom {
                    source = Some(s.source);
                }
            }
            Self {
                source,
                parent,
                name,
                browse: None,
                note: String::new(),
                progress: Default::default(),
                task: None,
                ready: None,
            }
        }
        pub fn show(&mut self, ui: &mut egui::Ui) -> Choice {
            if self.task.as_ref().is_some_and(|t| t.is_finished()) {
                let r = self.task.take().unwrap().join().unwrap_or_else(|_| Err(anyhow::anyhow!("Worker stopped")));
                match r {
                    Ok(plan) if !self.progress.cancel.load(Ordering::Relaxed) => self.ready = Some(plan),
                    Ok(_) => self.note = "Stopped. Check again before playing.".into(),
                    Err(e) => self.note = format!("{e:#}"),
                }
            }
            ui.heading(if self.source.is_some() { "Server profile" } else { "HorizonXI" });
            if self.task.is_some() {
                ui.ctx().request_repaint_after(Duration::from_millis(150));
                ui.label(self.progress.message.lock().unwrap().as_str());
                ui.label("Leave Vana open until this finishes.");
                if ui.button("Stop").clicked() {
                    self.progress.cancel.store(true, Ordering::Relaxed);
                }
                return Choice::Stay;
            }
            if let Some(cwd) = self.browse.clone() {
                match folder_pick::browser(ui, &cwd, folder_pick::dir_listing(&cwd)) {
                    folder_pick::BrowserAction::Enter(p) => self.browse = Some(p),
                    folder_pick::BrowserAction::Up => self.browse = Some(folder_pick::go_up(&cwd)),
                    folder_pick::BrowserAction::Use => {
                        self.parent = cwd;
                        self.browse = None;
                    }
                    folder_pick::BrowserAction::Cancel => self.browse = None,
                    _ => {}
                }
                return Choice::Stay;
            }
            if let Some(p) = &self.ready {
                ui.label(format!("{}   {}", p.name, p.server));
                ui.label(p.root.display().to_string());
                if !p.catalogue.is_empty() {
                    ui.label(format!("Optional mod catalogue   {}", p.catalogue));
                }
                if p.current.build > 0 {
                    ui.label(format!("Installed {}   build {}", p.current.version, p.current.build));
                }
                if let Some(last) = p.items.last() {
                    let mb = p.items.iter().map(|a| a.size).sum::<u64>() as f64 / 1e6;
                    ui.label(format!("To {}   {} downloads   {mb:.1} MB", last.version, p.items.len()));
                    if p.current.source.is_empty() {
                        ui.label("Uses BitTorrent. Peers can see your IP address. Uploads are disabled.");
                    } else {
                        ui.label("Only use a profile from a server you trust.");
                    }
                    if ui.button("Download and install").clicked() {
                        let job = self.ready.take().unwrap();
                        self.progress = Default::default();
                        let progress = self.progress.clone();
                        self.task = Some(std::thread::spawn(move || install(job, &progress)));
                        return Choice::Stay;
                    }
                } else if !incomplete(&p.root.join(GAME)) {
                    ui.label(
                        "Up to date. Checked /heal, /yes, /no and /wave. You can return without changing your folder.",
                    );
                    if ui.button("Use these files").clicked() {
                        return Choice::Use(p.root.join("SquareEnix"));
                    }
                } else {
                    ui.label("Incomplete installation. Choose a new folder.");
                }
                if ui.button("Change settings").clicked() {
                    self.ready = None;
                }
            } else {
                if let Some(url) = &mut self.source {
                    ui.label("Server profile URL (HTTPS JSON)");
                    ui.text_edit_singleline(url);
                    if ui.button("Read URL from Download/vana-server.txt").clicked() {
                        match fs::read_to_string(folder_pick::storage_root().join("Download/vana-server.txt")) {
                            Ok(text) => *url = text.trim().to_owned(),
                            Err(e) => self.note = e.to_string(),
                        }
                    }
                }
                ui.label("Install in a separate subfolder");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Choose parent folder").clicked() {
                        self.browse = Some(folder_pick::start_dir(&self.parent));
                    }
                    ui.text_edit_singleline(&mut self.name);
                });
                let root = self.parent.join(&self.name);
                ui.label(root.display().to_string());
                let source = self.source.clone().unwrap_or_default();
                let valid = safe_name(&self.name) && (self.source.is_none() || source.starts_with("https://"));
                if ui.add_enabled(valid, egui::Button::new("Check install and updates")).clicked() {
                    self.note.clear();
                    self.progress = Default::default();
                    self.progress.note("Checking release list…".into());
                    self.task = Some(std::thread::spawn(move || plan(root, &source)));
                    return Choice::Stay;
                }
            }
            if !self.note.is_empty() {
                ui.colored_label(egui::Color32::LIGHT_RED, &self.note);
            }
            if ui.button("Back").clicked() { Choice::Back } else { Choice::Stay }
        }
    }
}
#[cfg(target_os = "android")]
pub use view::{Choice, Installer};

#[cfg(test)]
mod tests {
    #[test]
    fn custom_profile_prompts_before_creating_an_isolated_install() {
        let root = std::env::temp_dir().join(format!("vana-preview-{}", std::process::id()));
        let profile = |host: &str, build: u32| {
            let doc = serde_json::json!({"name":"Island","server":host,"format":1,"archives":[
                {"build":build,"version":"1.0","size":1024,"url":"https://files.example.org/base.zip","sha256":"a".repeat(64)}
            ]});
            super::import_profile(
                root.clone(),
                "https://files.example.org/profile.json",
                serde_json::from_value(doc).unwrap(),
            )
        };
        let (endpoint, plan) = profile("play.example.org", 1).unwrap();
        assert_eq!(endpoint.host, "play.example.org");
        assert_eq!(plan.folder(), root.join("play.example.org/SquareEnix"));
        assert!(plan.update().is_some() && !root.exists());
        assert!(profile("play.example.org", 2).is_err());
        assert!(profile("play.horizonxi.com", 1).is_err());
        assert!(profile("../elsewhere", 1).is_err());
    }
    use super::*;

    #[test]
    fn archive_paths_protect_player_data() {
        assert!(selected("SquareEnix/FINAL FANTASY XI/../user").is_err());
        assert!(selected("C:\\temp\\file.dat").is_err());
        for name in ["USER/a/mcr.dat", "vana-client/FFXiMain.dll", "start.exe", "plugin.dll"] {
            assert_eq!(selected(&format!("{GAME}/{name}")).unwrap(), None);
        }
        assert_eq!(
            selected("patch2.1/SquareEnix/FINAL FANTASY XI/rom10/1/2.dat").unwrap(),
            Some(Path::new(GAME).join("ROM10/1/2.DAT"))
        );
        assert!(!valid_overlay(&Path::new(GAME).join("FFXiMain.dll")));
        assert!(!valid_overlay(&Path::new(GAME).join("USER/1/2.DAT")));
        assert!(valid_overlay(&Path::new(GAME).join("ROM/1/2.DAT")));
    }

    #[test]
    fn update_feeds_must_agree() {
        let row = Update {
            version: 22,
            marketing_version: "2.0.3".into(),
            update_zip_name: "HorizonXI-2_0_3.zip".into(),
            update_magnet_link:
                "magnet:?xt=urn:btih:0123456789012345678901234567890123456789&dn=HorizonXI-2_0_3.zip&xl=300".into(),
            delete_files: vec![],
        };
        let doc = || Feed {
            latest_version: 22,
            install_data: Base {
                base_game_version: 21,
                base_game_marketing_version: "2.0.2".into(),
                base_game_magnet_link: String::new(),
                base_zip_name: String::new(),
            },
            update_data: vec![row.clone()],
        };
        assert!(horizon_chain(doc(), vec![], 21).is_err());
        assert_eq!(horizon_chain(doc(), vec![row.clone()], 21).unwrap()[0].build, 22);
        assert!(horizon_chain(doc(), vec![], 22).unwrap().is_empty());
        assert!(horizon_chain(doc(), vec![], 23).is_err());
    }

    #[test]
    fn overlays_restore_originals_and_remove_only_new_files() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "vana-overlay-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()
        ));
        fs::create_dir(&dir)?;
        let write = |p: &str, data: &[u8]| atomic(&dir, Path::new(p), &mut &data[..]);
        let rel = format!("{GAME}/ROM/1/2.DAT");
        let extra = format!("{GAME}/sound/win/music/data.bgw");
        write(&rel, b"original")?;
        write("config/pivot/pivot.ini", b"[overlays]\n1=Second\n0=First\n")?;
        write("polplugins/DATs/first/ROM/1/2.dat", b"first")?;
        write("polplugins/DATs/second/ROM/1/2.DAT", b"second")?;
        write("polplugins/DATs/second/sound/win/music/data.bgw", b"new")?;
        assert_eq!(apply_overlays(&dir)?, 2);
        assert_eq!(fs::read(dir.join(&rel))?, b"first");
        assert!(dir.join(&extra).is_file());
        restore(&dir)?;
        assert_eq!(fs::read(dir.join(&rel))?, b"original");
        assert!(!dir.join(&extra).exists());
        assert!(state(&dir, "").is_err());
        let mut s = State { format: "horizon-vana-1".into(), build: 21, pending: Some(22), ..Default::default() };
        save(&dir, &s)?;
        assert!(managed(&dir.join(GAME)) && incomplete(&dir.join(GAME)));
        s.pending = None;
        save(&dir, &s)?;
        assert!(!incomplete(&dir.join(GAME)));
        assert!(state(&dir, "https://example.invalid/server.json").is_err());
        fs::remove_dir_all(dir)?;
        Ok(())
    }

    /// Optional local integration check. The caller supplies their own official archives.
    #[test]
    #[ignore = "needs Horizon archives, network, and a new scratch directory"]
    fn replay_local_archives() -> Result<()> {
        let root = PathBuf::from(std::env::var("VANA_REPLAY_DEST")?);
        let cache = PathBuf::from(std::env::var("VANA_ARCHIVES")?);
        ensure!(!root.exists(), "Requires a new scratch directory");
        let p = plan(root.clone(), "")?;
        fs::create_dir(&root)?;
        for a in p.items {
            let file = cache.join(a.url.split('&').find_map(|s| s.strip_prefix("dn=")).unwrap());
            ensure!(file.metadata()?.len() == a.size, "Archive length");
            unpack(&root, &file, &a, &Progress::default())?;
            validate_game(&root, true)?;
            println!("Build {} applied", a.build);
        }
        Ok(())
    }
}
