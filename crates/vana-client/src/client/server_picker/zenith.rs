//! Discover ZenithXI from its published boot profile before creating a server folder.
use super::*;
use distribution::zenith::{self, SOURCE};

pub(super) fn managed(cfg: &Config, p: &ServerProfile) -> bool {
    p.host.ends_with(".zenithxi.com")
        && cfg.server_game_dirs.get(&p.key()).is_some_and(|dir| {
            *dir == profile_root(p).join("SquareEnix") && horizon::installed_source(dir).as_deref() == Some(SOURCE)
        })
}

impl Picker {
    pub(super) fn zenith_folder(&self) -> bool {
        self.history.last().is_some_and(|(page, _)| *page == Page::Zenith)
    }

    pub(super) fn zenith_busy(&self) -> bool {
        self.page == Page::Busy && self.history.iter().any(|(page, _)| *page == Page::Zenith)
    }

    pub(super) fn zenith_page(&mut self, ui: &mut Ui, u: f32, cfg: &Config) -> Action {
        if self.page == Page::ZenithReview {
            let Some(setup) = self.zenith.clone() else { return self.previous() };
            let server = &setup.server;
            ui.label(format!("Login address  {}", server.host));
            if let Err(message) = self.check_zenith(cfg, server) {
                ui.colored_label(dashboard::GOLD, message);
                return Action::Stay;
            }
            if let Some(path) = setup.local() {
                ui.label(format!("Import from {}", path.display()));
                ui.label("Vana reuses matching files and checks the rest against ZenithXI’s file list. Original files stay in place.");
            } else {
                ui.label(
                    "Reuse matching files and download what’s missing. Vana checks the files against ZenithXI’s list.",
                );
                ui.label("If needed, Vana installs the Square Enix base first. Allow up to 35 GB for setup.");
            }
            if self.nav.button(ui, u, "Install ZenithXI", "Use a separate game folder") {
                self.install_zenith(cfg, setup);
            }
            return Action::Stay;
        }

        ui.label("Create your account and character on the ZenithXI website. Confirm client approval before playing.");
        if self.nav.button(ui, u, "Check ZenithXI downloads", "Review the connection before installing") {
            self.prepare_zenith(None);
        } else if self.nav.button(
            ui,
            u,
            "Import launcher folder",
            "Select the folder with config and polplugins. Include SquareEnix if your base differs.",
        ) {
            self.cwd = folder_pick::storage_root();
            self.go(Page::Folders);
        } else if self.nav.button(ui, u, "Setup guide", "zenithxi.com/download") {
            const GUIDE: &str = "https://zenithxi.com/download";
            #[cfg(target_os = "android")]
            crate::android_fs::open_url(GUIDE);
            #[cfg(not(target_os = "android"))]
            ui.ctx().open_url(egui::OpenUrl::new_tab(GUIDE));
        }
        Action::Stay
    }

    fn check_zenith(&self, cfg: &Config, server: &ServerProfile) -> Result<(), &'static str> {
        let key = server.key();
        if self.zenith_key.as_ref().is_some_and(|saved| saved != &key) {
            return Err("The published ZenithXI address changed. Check your existing connection.");
        }
        if cfg.connection(server).key() != key
            || self.private.iter().any(|p| (p.key() == key || cfg.connection(p).key() == key) && !managed(cfg, p))
        {
            return Err("This address is already assigned to another connection. Check your server settings.");
        }
        cfg.login_adapter_for(server).map(|_| ())
    }

    pub(super) fn prepare_zenith(&mut self, local: Option<PathBuf>) {
        self.begin_update_check();
        let progress = self.progress.clone();
        self.go(Page::Busy);
        self.worker = Some(self.monitor().spawn(move || Ok(Finished::Zenith(zenith::prepare(local, &progress)?))));
    }

    fn install_zenith(&mut self, cfg: &Config, setup: Arc<zenith::Setup>) {
        self.chosen = setup.server.clone();
        let root = profile_root(&self.chosen);
        let base = self.base_dir();
        let sources = Self::reuse_sources(cfg, &library::game_path(&root), &base, &folder_pick::storage_root());
        self.progress = Default::default();
        let progress = self.progress.clone();
        progress.report(horizon::Step::Manifest, 1, 1, "ZenithXI file list verified".into());
        let can_install = setup.local().is_none() && Self::can_bootstrap(&base);
        self.base = can_install.then(|| Arc::new(crate::install::Progress::default()));
        let base_progress = self.base.clone();
        progress.deferred_base.store(!sources.is_empty(), std::sync::atomic::Ordering::Relaxed);
        self.go(Page::Busy);
        self.worker = Some(self.monitor().spawn(move || {
            let install = base_progress.as_ref().map(|meter| || Self::install_base(&base, &progress, meter));
            Ok(Finished::Ready(setup.install(&root, sources, &progress, install)?))
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zenith_cannot_take_over_a_saved_connection_or_change_hosts() {
        let mut cfg = Config::default();
        let p = preset("ZenithXI", "game.zenithxi.com");
        let mut picker = Picker::new(&cfg);
        assert!(picker.check_zenith(&cfg, &p).is_ok());
        picker.zenith_key = Some("old.zenithxi.com".into());
        assert!(picker.check_zenith(&cfg, &p).is_err());
        cfg.select_profile(&preset("Existing", &p.host), "existing".into());
        let loaded: Config = serde_json::from_slice(&serde_json::to_vec(&cfg).unwrap()).unwrap();
        let picker = Picker::new(&loaded);
        assert!(picker.check_zenith(&loaded, &p).is_err());
        assert_eq!(loaded.server_game_dirs[&p.key()], Path::new("existing"));
    }
}
