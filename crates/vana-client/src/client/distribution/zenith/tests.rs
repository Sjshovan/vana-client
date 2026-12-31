use super::*;

#[test]
#[ignore = "checks live ZenithXI public setup metadata without installing or signing in"]
fn official_zenith_preflight() -> Result<()> {
    let setup = prepare(None, &Progress::default())?;
    println!("ZenithXI {}, {} effective files", setup.revision, setup.files.len());
    Ok(())
}

fn entry(path: &str, content: &[u8]) -> Entry {
    Entry { path: path.into(), hash: hex::encode(digest::digest(&SHA256, content)), file_size: content.len() as u64 }
}

#[test]
fn zenith_endpoint_reuses_dat_objects_and_pins_a_complete_set() -> Result<()> {
    let mut m = Manifest::default();
    m.add(entry(BOOT, b"command = --server game.zenithxi.com --hairpin"))?;
    m.add(entry(&format!("{REQUIRED}ROM/1/1.DAT"), b"required"))?;
    let mirror = Endpoint::parse("https://files.example.com/")?;
    assert_eq!(
        mirror.profile(&m)?,
        "https://files.example.com/zenith/v1/sets/d114d269887e895388bc085c131e6b0826226a45dc4721623571b24f32cfc783"
    );
    let dat = mirror.dat(&m.overrides["ROM/1/1.DAT"])?;
    assert_eq!(
        dat,
        "https://files.example.com/zenith/v1/data/d0a3630555bbec7fc05a98d311c23b00fd1ab4d8296ac4a4125976d80b6a6959"
    );
    let first = mirror.profile(&m)?;
    m.add(entry(&format!("{REQUIRED}ROM/1/2.DAT"), b"second"))?;
    assert_ne!(first, mirror.profile(&m)?);
    assert_eq!(dat, mirror.dat(&m.overrides["ROM/1/1.DAT"])?);
    m.add(entry(&format!("{FFXI}/FFXiMain.dll"), b"local"))?;
    assert!(mirror.dat(&m.game["FFXiMain.dll"]).is_err());
    for url in [
        "http://files.example.com",
        "https://user@files.example.com",
        "https://files.example.com/?secret=x",
        "https://files.example.com/parent",
        "https://files.example.com#frag",
    ] {
        assert!(Endpoint::parse(url).is_err(), "{url}");
    }
    Ok(())
}

#[test]
fn zenith_http_endpoint_rejects_partial_rollout_and_repairs_only_bad_dat() -> Result<()> {
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
    };
    const INI: &str = "command = --server game.zenithxi.com --hairpin";
    let socket = TcpListener::bind("127.0.0.1:0")?;
    let origin = format!("http://{}", socket.local_addr()?);
    let server = std::thread::spawn(move || -> Result<Vec<String>> {
        let mut requests = Vec::new();
        for (code, payload) in [("404 Not Found", ""), ("200 OK", INI), ("200 OK", "corrupt!"), ("200 OK", "required")]
        {
            let (mut conn, _) = socket.accept()?;
            let mut lines = BufReader::new(&conn).lines();
            requests.push(lines.next().context("Missing request")??);
            for line in lines {
                if line?.is_empty() {
                    break;
                }
            }
            write!(conn, "HTTP/1.1 {code}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len())?;
        }
        Ok(requests)
    });
    let endpoint = Endpoint(origin);
    let client = transport::Client::for_test();
    let p = Progress::default();
    let start = || {
        let mut m = Manifest::default();
        m.add(entry(BOOT, INI.as_bytes()))?;
        m.add(entry(&format!("{REQUIRED}ROM/1/1.DAT"), b"required"))?;
        configure(m, "test".into(), Source::Download(endpoint.clone()), &p, &client)
    };
    assert!(start().err().context("Accepted incomplete set")?.to_string().contains("not available"));
    let setup = start()?;
    assert_eq!(setup.server.host, "game.zenithxi.com");
    let root = std::env::temp_dir().join(format!("vana-zenith-http-{}", std::process::id()));
    let dest = root.join("Library/profiles/test").join(FFXI);
    let rel = Path::new("ROM/1/1.DAT");
    assert!(setup.sync(&dest, &[], &p, &client).unwrap_err().to_string().contains("Incomplete or outdated"));
    assert!(Index::open(&dest)?.lookup(rel).is_none());
    setup.sync(&dest, &[], &p, &client)?;
    assert_eq!(fs::read(Index::open(&dest)?.lookup(rel).unwrap())?, b"required");
    setup.sync(&dest, &[], &p, &client)?;
    let requests = server.join().unwrap()?;
    assert!(requests[0].starts_with("GET /zenith/v1/sets/"));
    assert_eq!(requests[0], requests[1]);
    assert!(requests[2].starts_with("GET /zenith/v1/data/"));
    assert_eq!(requests[2], requests[3]);
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn zenith_mirror_missing_one_base_file_bootstraps_once_before_http() -> Result<()> {
    let root = std::env::temp_dir().join(format!("vana-zenith-mirror-{}", std::process::id()));
    let base = root.join("base");
    let dest = root.join("Library/profiles/test").join(FFXI);
    // Setup::install creates the managed folder before the first comparison.
    fs::create_dir_all(&dest)?;
    let mut m = Manifest::default();
    m.add(entry(&format!("{FFXI}/VTABLE.DAT"), b"table"))?;
    m.add(entry(&format!("{REQUIRED}ROM/1/1.DAT"), b"required"))?;
    let files = m.effective();
    let progress = Progress::default();
    let mode = Delivery::Overrides(REQUIRED);
    let run = |sources: &[PathBuf]| {
        sync_from(&dest, sources, &files, mode, &progress, |rel, file, writer| {
            ensure!(base.exists() && rel == "ROM/1/1.DAT", "Unnecessary request for {rel}");
            receive(&dest, rel, &mut &b"required"[..], &file.tag, &progress, writer)
        })
    };
    let err = run(&[]).unwrap_err();
    assert!(err.is::<NeedBase>(), "{err:#}");
    with_base(
        vec![],
        Some(|| {
            fs::create_dir_all(&base)?;
            fs::write(base.join("VTABLE.DAT"), b"table")?;
            Ok(base.clone())
        }),
        run,
    )?;
    assert_eq!(fs::read(dest.join("VTABLE.DAT"))?, b"table");
    sync_from(&dest, &[], &files, mode, &progress, |_, _, _| bail!("Already installed"))?;
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn zenith_overrides_win_regardless_of_order_and_only_game_files_are_imported() -> Result<()> {
    let base = entry(&format!("{FFXI}/ROM/25/44.DAT"), b"base");
    let overlay = entry(&format!("{REQUIRED}ROM/25/44.DAT"), b"required");
    for pair in [[base.clone(), overlay.clone()], [overlay.clone(), base.clone()]] {
        let mut manifest = Manifest::default();
        for file in pair {
            manifest.add(file)?;
        }
        for path in ["bootloader/xiloader.exe", "addons/file.lua", "SquareEnix/FINAL FANTASY XI/polboot.exe"] {
            manifest.add(entry(path, b"skip"))?;
        }
        let files = manifest.effective();
        assert_eq!(files.len(), 1);
        assert_eq!(files["ROM/25/44.DAT"].tag, overlay.hash);
        assert_eq!(files["ROM/25/44.DAT"].url, overlay.path);
    }
    Ok(())
}

#[test]
fn zenith_stock_download_uses_xidl_and_folder_import_needs_no_endpoint() -> Result<()> {
    let mut m = Manifest::default();
    m.add(entry(BOOT, b"command = --server game.zenithxi.com --hairpin"))?;
    m.add(entry(&format!("{REQUIRED}ROM/1/1.DAT"), b"required"))?;
    let Source::Download(endpoint) = Source::select(None, None)? else { bail!("No download source") };
    assert_eq!(
        endpoint.profile(&m)?,
        "https://xidl.loteklabs.io/zenith/v1/sets/d114d269887e895388bc085c131e6b0826226a45dc4721623571b24f32cfc783"
    );
    assert_eq!(
        endpoint.dat(&m.overrides["ROM/1/1.DAT"])?,
        "https://xidl.loteklabs.io/zenith/v1/data/d0a3630555bbec7fc05a98d311c23b00fd1ab4d8296ac4a4125976d80b6a6959"
    );
    assert!(Source::select(None, Some("http://example.com")).is_err());
    let local = std::env::temp_dir();
    assert!(matches!(Source::select(Some(local.clone()), Some("invalid"))?, Source::Folder(p) if p == local));
    Ok(())
}

#[test]
fn zenith_rejects_unsafe_and_ambiguous_manifests() -> Result<()> {
    let mut m = Manifest::default();
    m.add(entry("SquareEnix/FINAL FANTASY XI/ROM/1/2.DAT", b"first"))?;
    for path in [
        "SquareEnix/FINAL FANTASY XI/rom/1/2.dat",
        "SquareEnix/FINAL FANTASY XI/../ROM/1/2.DAT",
        "polplugins/DATs/ZenithXI-REQ/FFXiMain.dll",
        "polplugins/DATs/ZenithXI-REQ/ROM/1/2.DAT?uncached",
        "polplugins/DATs/ZenithXI-REQ/ROM/1/2.DAT/../../bad",
    ] {
        assert!(m.add(entry(path, b"bad")).is_err(), "{path}");
    }
    let mut short = entry("SquareEnix/FINAL FANTASY XI/VTABLE.DAT", b"bad");
    short.hash.truncate(6);
    assert!(m.add(short).is_err());
    assert!(m.validate().is_err());
    Ok(())
}

#[test]
fn zenith_only_uses_an_explicit_verified_login_host() -> Result<()> {
    let ini = b"[ashita.boot]\r\ncommand = --server game.zenithxi.com --hairpin\r\n";
    let hash = entry(BOOT, ini).hash;
    assert_eq!(profile(ini, &hash)?.key(), "game.zenithxi.com");
    assert!(profile(ini, &"0".repeat(64)).is_err());
    for text in [
        ";command=--server game.zenithxi.com",
        "command=--server zenithxi.com.example.org",
        "command=--server 127.0.0.1",
        "command=--server game.zenithxi.com --server other.zenithxi.com",
        "command=--server game.zenithxi.com --port 1234",
        "command=--server game.zenithxi.com --user example --pass example",
    ] {
        let bytes = text.as_bytes();
        assert!(profile(bytes, &entry(BOOT, bytes).hash).is_err());
    }
    Ok(())
}

#[test]
fn zenith_import_uses_required_dat_and_keeps_failed_installs_pending() -> Result<()> {
    let temp = std::env::temp_dir().join(format!("vana-zenith-import-{}", std::process::id()));
    let source = temp.join("ZenithXI");
    let root = temp.join("Library/profiles/game.zenithxi.com");
    let rel = "ROM/25/44.DAT";
    let original = format!("{FFXI}/{rel}");
    let patch = format!("{REQUIRED}{rel}");
    let mut manifest = Manifest::default();
    for (path, bytes) in [(&original, "base"), (&patch, "overlay")] {
        fs::create_dir_all(source.join(path).parent().unwrap())?;
        fs::write(source.join(path), bytes)?;
        manifest.add(entry(path, bytes.as_bytes()))?;
    }
    let server = ServerProfile::new("ZenithXI", "game.zenithxi.com", 54231, 54230, 54001).unwrap();
    let setup =
        Setup { server, source: Source::Folder(source.clone()), files: manifest.effective(), revision: "test".into() };
    let run = || {
        setup.install(&root, Vec::new(), &Progress::default(), Some(|| panic!("local import tried to fetch a base")))
    };
    fs::write(source.join(&patch), "invalid")?;
    assert!(run().unwrap_err().to_string().contains(rel));
    assert!(horizon::pending(&root.join("SquareEnix")));
    fs::write(source.join(&patch), "overlay")?;
    // The partial fixture intentionally lacks a readable FFXI table and must never become playable.
    assert!(run().is_err());
    let path = Index::open(&root.join(FFXI))?.lookup(Path::new(rel)).unwrap();
    assert_eq!(fs::read(&path)?, b"overlay");
    assert_eq!(fs::read(source.join(&original))?, b"base");
    assert!(horizon::pending(&root.join("SquareEnix")));
    fs::remove_dir_all(temp)?;
    Ok(())
}

#[test]
fn zenith_compact_import_only_needs_overrides_with_a_matching_base() -> Result<()> {
    let root = std::env::temp_dir().join(format!("vana-zenith-compact-{}", std::process::id()));
    let base = root.join("Base");
    let dest = root.join("Library/profiles/test").join(FFXI);
    let mut manifest = Manifest::default();
    for (name, bytes) in [
        ("FFXiMain.dll", "patched"),
        ("VTABLE.DAT", "tables"),
        ("ROM9/FTABLE9.DAT", "expansion"),
        ("ROM/1/1.DAT", "original"),
        ("ROM/1/2.DAT", "unchanged"),
    ] {
        let path = if name == "FFXiMain.dll" { crate::dat::own_ffximain(&base) } else { base.join(name) };
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, bytes)?;
        manifest.add(entry(&format!("{FFXI}/{name}"), bytes.as_bytes()))?;
    }
    fs::write(base.join("FFXiMain.dll"), "stale")?;
    let overlay = "ROM/1/1.DAT";
    manifest.add(entry(&format!("{REQUIRED}{overlay}"), b"required"))?;
    let files = manifest.effective();
    let p = Progress::default();
    let import = |name: &str, asset: &Asset, writer: &Mutex<Writer>| {
        ensure!(name == overlay, "Unnecessary import of {name}");
        receive(&dest, name, &mut &b"required"[..], &asset.tag, &p, writer)
    };
    sync_from(&dest, std::slice::from_ref(&base), &files, Delivery::Local, &p, import)?;
    assert_eq!(fs::read(dest.join("FFXiMain.dll"))?, b"patched");
    assert_eq!(fs::read(dest.join("ROM9/FTABLE9.DAT"))?, b"expansion");
    assert_eq!(fs::read(Index::open(&dest)?.lookup(Path::new(overlay)).unwrap())?, b"required");
    fs::write(crate::dat::own_ffximain(&base), "updated")?;
    fs::write(base.join("VTABLE.DAT"), "updated")?;
    assert_eq!(fs::read(dest.join("FFXiMain.dll"))?, b"patched");
    assert_eq!(fs::read(dest.join("VTABLE.DAT"))?, b"tables");
    fs::remove_file(dest.join("FFXiMain.dll"))?;
    let mismatch = sync_from(&dest, &[base], &files, Delivery::Local, &p, import).unwrap_err();
    assert!(mismatch.to_string().contains("FFXiMain.dll"), "{mismatch}");
    assert!(!dest.join("FFXiMain.dll").exists());
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
#[ignore = "requires a local FFXI base and the official ZenithXI manifest"]
fn official_zenith_tables_and_dll_from_base() -> Result<()> {
    let dir = PathBuf::from(std::env::var("VANA_ZENITH_MANIFESTS")?);
    let base = PathBuf::from(std::env::var("VANA_ZENITH_REFERENCE")?);
    let version: Version = serde_json::from_slice(&fs::read(dir.join("game-version.json"))?)?;
    let manifest = Manifest::parse(&fs::read(dir.join("manifest.json"))?, &version)?;
    let mut files = manifest.effective();
    files.retain(|name, _| name == "FFXiMain.dll" || name.contains("TABLE"));
    ensure!(files.len() >= 19, "Missing ZenithXI file tables");
    let root = std::env::temp_dir().join(format!("vana-zenith-tables-{}", std::process::id()));
    fs::create_dir(&root)?;
    let p = Progress::default();
    let result =
        sync_from(&root, &[base], &files, Delivery::Local, &p, |name, _, _| bail!("Missing or mismatched {name}"))
            .and_then(|()| {
                for (name, asset) in &files {
                    ensure!(matching_hash(&root.join(name), &asset.tag, &p)?.is_some(), "Failed copy of {name}");
                }
                Ok(())
            });
    fs::remove_dir_all(root)?;
    result
}

#[test]
fn zenith_rejects_incomplete_or_mixed_releases() -> Result<()> {
    let version = Version { version: "1.0.302".into(), total_files: 1, total_size: 3 };
    let record = entry(BOOT, b"abc");
    version.check(std::slice::from_ref(&record))?;
    assert!(version.check(&[]).is_err());
    assert!(version.check(&[record.clone(), record]).is_err());
    assert!(version.check(&[entry(BOOT, b"changed")]).is_err());
    Ok(())
}

#[test]
#[ignore = "requires the official ZenithXI manifest saved on disk"]
fn official_zenith_manifest() -> Result<()> {
    let dir = PathBuf::from(std::env::var("VANA_ZENITH_MANIFESTS")?);
    let version: Version = serde_json::from_slice(&fs::read(dir.join("game-version.json"))?)?;
    let manifest = Manifest::parse(&fs::read(dir.join("manifest.json"))?, &version)?;
    println!("{} base files, {} required overrides", manifest.game.len(), manifest.overrides.len());
    println!("Verified set key {}", Endpoint::parse(XIDL)?.profile(&manifest)?);
    assert!(manifest.game.contains_key("ROM9/FTABLE9.DAT"));
    let overlay = manifest.overrides["ROM/25/44.DAT"].tag.clone();
    let files = manifest.effective();
    assert_eq!(files["ROM/25/44.DAT"].tag, overlay);
    assert!(files.keys().all(|key| asset_path(key).unwrap().as_deref() == Some(key)));
    Ok(())
}

#[test]
#[ignore = "downloads the current ZenithXI DAT set into a temporary library and verifies stored content"]
fn official_zenith_download_and_reuse_overrides() -> Result<()> {
    let p = Progress::default();
    let mut setup = prepare(None, &p)?;
    setup.files.retain(|_, file| file.url.starts_with(REQUIRED));
    ensure!(!setup.files.is_empty(), "No required DATs");
    let root = std::env::temp_dir().join(format!("vana-zenith-live-{}", std::process::id()));
    fs::create_dir(&root)?;
    let game = root.join("Library/profiles/test").join(FFXI);
    let result = (|| -> Result<()> {
        setup.sync(&game, &[], &p, &DOWNLOADS)?;
        let index = Index::open(&game)?;
        for (name, asset) in &setup.files {
            let path = index.lookup(Path::new(name)).context("DAT missing from the shared index")?;
            ensure!(matching_hash(&path, &asset.tag, &p)?.is_some(), "Incorrect DAT {name}");
        }
        sync_from(&game, &[], &setup.files, Delivery::Overrides(REQUIRED), &p, |name, _, _| {
            bail!("Tried to download {name} again")
        })?;
        println!("ZenithXI {} verified and reused {} DATs", setup.revision, setup.files.len());
        Ok(())
    })();
    fs::remove_dir_all(root)?;
    result
}
