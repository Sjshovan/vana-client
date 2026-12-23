//! Private server installations and saved accounts, selected together before sign-in.
use super::*;

#[cfg(test)]
use std::path::Path;

/// Names are editable labels. A separate login or lobby endpoint is a separate identity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServerProfile {
    pub name: String,
    pub host: String,
    pub auth: u16,
    pub data: u16,
    pub view: u16,
}

impl ServerProfile {
    pub fn new(name: &str, host: &str, auth: u16, data: u16, view: u16) -> Result<Self, String> {
        let host = server_key(host);
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 32 || name.chars().any(char::is_control) {
            return Err("Enter a server name (1–32 characters).".into());
        }
        if host == "playonline"
            || host.len() > 253
            || host.split('.').any(|part| {
                part.is_empty()
                    || part.len() > 63
                    || part.starts_with('-')
                    || part.ends_with('-')
                    || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            })
        {
            return Err("Enter only a hostname or IPv4 address. Set ports in Advanced.".into());
        }
        if [auth, data, view].contains(&0) {
            return Err("Ports must be between 1 and 65535.".into());
        }
        Ok(Self { name: name.to_string(), host, auth, data, view })
    }

    pub fn key(&self) -> String {
        endpoint(&self.host, self.auth, self.data, self.view)
    }

    pub fn from_config(c: &Config) -> Self {
        let host = server_key(&c.server);
        let key = endpoint(&host, c.auth_port, c.data_port, c.view_port);
        c.server_profiles.get(&key).cloned().unwrap_or_else(|| Self {
            name: host.clone(),
            host,
            auth: c.auth_port,
            data: c.data_port,
            view: c.view_port,
        })
    }
}

fn endpoint(host: &str, auth: u16, data: u16, view: u16) -> String {
    let host = server_key(host);
    if (auth, data, view) == (54231, 54230, 54001) || host == "playonline" {
        host
    } else {
        format!("{host}:{auth}-{data}-{view}")
    }
}

impl Config {
    pub(super) fn profile_key(&self, server: &str) -> String {
        if same_server(server, &self.server) {
            let key = endpoint(server, self.auth_port, self.data_port, self.view_port);
            if self.server_profiles.contains_key(&key) {
                return key;
            }
        }
        server_key(server)
    }

    pub(super) fn account_scope(&self, server: &str) -> String {
        let k = self.profile_key(server);
        if k == server_key(server) { String::new() } else { k }
    }

    pub fn select_profile(&mut self, p: &ServerProfile, dir: PathBuf) {
        let key = p.key();
        let old = self.profile_key(&self.server);
        self.server_profiles.insert(key.clone(), p.clone());
        self.activate_endpoint(&old, &p.host, p.auth, p.data, p.view);
        self.server_game_dirs.insert(key, dir.clone());
        self.login_game_dir = Some(dir);
    }

    pub fn select_retail(&mut self) {
        self.activate_endpoint(&self.profile_key(&self.server), "PlayOnline", 54231, 54230, 54001);
    }

    fn activate_endpoint(&mut self, old: &str, server: &str, auth: u16, data: u16, view: u16) {
        let new = endpoint(server, auth, data, view);
        if old != new && !self.mods.is_empty() {
            // Same distinction as the DAT and Lua pages in Settings.
            let lua = crate::modpack::lua_folders();
            let mut enabled = Vec::new();
            let selected = self.profile_dats.remove(&new).unwrap_or_default();
            for pack in self.mods.iter_mut().filter(|m| !lua.contains(&m.name)) {
                if pack.enabled {
                    enabled.push(pack.name.clone())
                }
                pack.enabled = selected.contains(&pack.name);
            }
            self.profile_dats.insert(old.to_owned(), enabled);
        }
        self.server = server.into();
        (self.auth_port, self.data_port, self.view_port) = (auth, data, view);
        self.login_game_dir = None;
        let login = self
            .saved_login(server, None)
            .cloned()
            .unwrap_or_else(|| SavedLogin { server: server.into(), ..Default::default() });
        self.use_login(&login);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_profiles_missing_binding_cannot_use_the_previous_game() {
        let mut c = Config::default();
        let p = ServerProfile::new("Home", "192.168.1.50", 54231, 54230, 54001).unwrap();
        c.select_profile(&p, "home".into());
        c.set_server_game_dir(&p.host, None);
        assert!(c.enter_server_game_dir().is_err());
        for host in ["PlayOnline", "https://ff.example", "../live", "host:123", "user@server"] {
            assert!(ServerProfile::new("Home", host, 54231, 54230, 54001).is_err());
        }
    }
    #[test]
    fn server_profiles_keep_dat_choices_local() {
        let mut c = Config { server: "live.example".into(), ..Default::default() };
        let live = ServerProfile::new("Live", "live.example", 54231, 54230, 54001).unwrap();
        let test = ServerProfile::new("Test", "test.example", 54231, 54230, 54001).unwrap();
        c.mods.push(ModRef { name: "custom-dats".into(), enabled: true, ..Default::default() });
        c.select_profile(&live, "a".into());
        assert!(c.mods[0].enabled);
        c.select_profile(&test, "b".into());
        assert!(!c.mods[0].enabled);
        let mut restored: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        restored.select_profile(&live, "a".into());
        assert!(restored.mods[0].enabled);
    }

    #[test]
    fn server_profiles_switch_on_one_host_without_reusing_files_or_trust() {
        let mut c = Config { game_dir: "original".into(), ..Default::default() };
        let live = ServerProfile::new("Live", "ff.example", 54231, 54230, 54001).unwrap();
        let test = ServerProfile::new("Test", "FF.example", 55231, 55230, 55001).unwrap();
        c.select_profile(&live, "live".into());
        c.username = "one".into();
        c.trust_token = "live-only".into();
        c.remember_login();
        c.select_profile(&test, "test".into());
        assert_eq!(c.server_game_dir("ff.example"), Some(Path::new("test")));
        assert_eq!((c.auth_port, c.data_port, c.view_port), (55231, 55230, 55001));
        assert!(c.trust_token.is_empty() && c.accounts("ff.example").is_empty());
        c.username = "one".into();
        c.remember_login();
        let mut restored: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        restored.select_profile(&live, "live".into());
        assert_eq!(restored.ffxi_dir(), Path::new("live").join("FINAL FANTASY XI"));
        assert_eq!(restored.trust_token, "live-only");
        assert_eq!(restored.server_game_dir("ff.example"), Some(Path::new("live")));
        assert_eq!(restored.game_dir, Path::new("original"));
        restored.select_retail();
        assert_eq!(restored.ffxi_dir(), Path::new("original").join("FINAL FANTASY XI"));
        assert!(restored.trust_token.is_empty());
    }
}
