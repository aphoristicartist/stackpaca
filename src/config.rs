//! Local configuration: account states and non-secret CLI settings. Never credentials.
use crate::catalog::{Catalog, Provider};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Clone, Copy, ValueEnum, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AccountState {
    Have,
    Need,
    Unknown,
}

impl AccountState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Have => "have",
            Self::Need => "need",
            Self::Unknown => "unknown",
        }
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "have" => Some(Self::Have),
            "need" => Some(Self::Need),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

impl std::fmt::Display for AccountState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OracleAuth {
    SecurityToken,
    ApiKey,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleConnection {
    pub profile: String,
    pub auth: OracleAuth,
    pub region: String,
}

impl OracleConnection {
    fn vars(&self) -> [(&'static str, String); 3] {
        [
            ("OCI_CLI_PROFILE", self.profile.clone()),
            (
                "OCI_CLI_AUTH",
                match self.auth {
                    OracleAuth::SecurityToken => "security_token",
                    OracleAuth::ApiKey => "api_key",
                }
                .into(),
            ),
            ("OCI_CLI_REGION", self.region.clone()),
        ]
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AgentSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub accounts: BTreeMap<String, AccountState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oracle: Option<OracleConnection>,
    /// Non-secret environment settings per provider, e.g. `HCLOUD_CONTEXT` or `AWS_PROFILE`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentSettings>,
}

/// Names that suggest a credential. Such values belong in the provider's own config.
pub fn looks_secret(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    [
        "TOKEN",
        "SECRET",
        "PASSWORD",
        "PASSWD",
        "API_KEY",
        "APIKEY",
        "PRIVATE",
        "CREDENTIAL",
    ]
    .iter()
    .any(|s| upper.contains(s))
        || upper.ends_with("_KEY")
}

impl Config {
    pub fn state(&self, catalog: &Catalog, p: &Provider) -> AccountState {
        self.accounts
            .get(catalog.account_id(p))
            .or_else(|| self.accounts.get(&p.id))
            .copied()
            .unwrap_or(AccountState::Unknown)
    }

    /// Environment for a provider's CLI. Variables already set in the process win.
    pub fn provider_env(&self, catalog: &Catalog, p: &Provider) -> Vec<(String, String)> {
        let mut vars = Vec::new();
        let account = catalog.account_id(p);
        if account == "oracle"
            && let Some(oracle) = &self.oracle
        {
            vars.extend(oracle.vars().into_iter().map(|(k, v)| (k.to_string(), v)));
        }
        for id in [account, p.id.as_str()] {
            if let Some(map) = self.env.get(id) {
                vars.extend(map.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
        }
        vars.retain(|(k, _)| env::var_os(k).is_none());
        vars
    }
}

pub fn apply_env(command: &mut Command, vars: &[(String, String)]) {
    for (k, v) in vars {
        command.env(k, v);
    }
}

pub fn config_path() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("STACKPACA_CONFIG").or_else(|| env::var_os("FREECLOUD_CONFIG"))
    {
        return Ok(PathBuf::from(path));
    }
    let root = dirs::config_dir()
        .ok_or("Cannot find a config directory. Set STACKPACA_CONFIG to a file path")?;
    default_config_path(&root)
}

fn default_config_path(root: &Path) -> Result<PathBuf, String> {
    // A receipt or providers.d may exist even if config.toml has never been written.
    let current = root.join("stackpaca");
    let legacy = root.join("freecloud");
    let exists = |p: &Path| {
        p.try_exists()
            .map_err(|e| format!("Cannot inspect {}: {e}", p.display()))
    };
    let dir = if !exists(&current)? && exists(&legacy)? {
        legacy
    } else {
        current
    };
    Ok(dir.join("config.toml"))
}

/// Directory for user provider files: `providers.d` next to the config file.
pub fn providers_dir(config: &Path) -> Option<PathBuf> {
    config.parent().map(|p| p.join("providers.d"))
}

pub fn load(path: &Path) -> Result<Config, String> {
    match fs::read_to_string(path) {
        Ok(contents) => toml::from_str(&contents).map_err(|_| {
            format!(
                "Invalid config {}. Check TOML syntax and field types.",
                path.display()
            )
        }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(format!("Cannot read config {}: {e}", path.display())),
    }
}

/// Refresh inside an exclusive lock so concurrent agents never write stale snapshots.
pub fn update(path: &Path, change: impl FnOnce(&mut Config)) -> Result<Config, String> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir).map_err(|e| format!("Cannot create config directory: {e}"))?;
    // Concurrent updates from the previous CLI must use the same lock.
    let legacy = dir.join(".freecloud-config.lock");
    let lock_path = if dir.ends_with("freecloud")
        || legacy.exists()
        || env::var_os("FREECLOUD_CONFIG").as_deref() == Some(path.as_os_str())
    {
        legacy
    } else {
        dir.join(".stackpaca-config.lock")
    };
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock_path)
        .map_err(|e| format!("Cannot open config lock: {e}"))?;
    lock.lock()
        .map_err(|e| format!("Cannot lock config: {e}"))?;
    let mut latest = load(path)?;
    change(&mut latest);
    let serialized = toml::to_string_pretty(&latest).map_err(|e| e.to_string())?;
    use std::io::Write;
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    temp.write_all(serialized.as_bytes())
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e| format!("Cannot write config: {e}"))?;
    temp.persist(path)
        .map_err(|e| format!("Cannot replace config: {e}"))?;
    Ok(latest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_keeps_receipts_without_creating_or_moving_files() {
        let root = tempfile::tempdir().unwrap();
        let path = || default_config_path(root.path()).unwrap();
        let current = root.path().join("stackpaca");
        let old = root.path().join("freecloud");
        assert_eq!(path(), current.join("config.toml"));
        fs::create_dir_all(old.join("operations")).unwrap();
        assert_eq!(path(), old.join("config.toml"));
        assert!(!current.exists());
        fs::create_dir(&current).unwrap();
        assert_eq!(path(), current.join("config.toml"));
        assert!(old.join("operations").is_dir());
    }
}
