//! Configuration storage: `~/.RogPerfTuner/config/config.yaml` plus the sudo
//! password kept in the desktop keyring.

use std::{
    fs,
    io::{self, Write},
    path::Path,
    sync::{LazyLock, Mutex, RwLock},
};

use log::{error, info};

use crate::{models::settings::RootConfig, utils::constants};

const LOG: &str = "ConfigurationWrapper";

static CONFIG: LazyLock<RwLock<RootConfig>> = LazyLock::new(|| RwLock::new(load_from_disk().unwrap_or_default()));
/// Last YAML written to (or read from) disk, to skip writes that wouldn't change anything
static LAST_SAVED: Mutex<String> = Mutex::new(String::new());

fn config_path() -> String {
    format!("{}/{}", *constants::CONFIG_DIR, constants::CONFIG_FILE)
}

/// Loads the configuration, creating it when missing. Returns `None` when the file can't be used: a copy of
/// it is kept, as the next save overwrites it.
fn load_from_disk() -> Option<RootConfig> {
    let path = config_path();
    let error = match fs::read_to_string(&path) {
        Ok(content) => match noyalib::from_str::<RootConfig>(&content) {
            Ok(cfg) => {
                *LAST_SAVED.lock().unwrap() = noyalib::to_string(&cfg).unwrap_or_default();
                return Some(cfg);
            }
            Err(e) => e.to_string(),
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            info!(target: LOG, "No configuration found, creating defaults");
            let cfg = RootConfig::default();
            write_to_disk(&cfg);
            return Some(cfg);
        }
        Err(e) => e.to_string(),
    };
    error!(target: LOG, "Error reading {path}: {error}");
    match backup_invalid(Path::new(&path)) {
        Ok(backup) => error!(target: LOG, "Invalid configuration kept as {backup}"),
        Err(e) => error!(target: LOG, "Couldn't keep a copy of the invalid configuration: {e}"),
    }
    LAST_SAVED.lock().unwrap().clear();
    None
}

fn backup_invalid(path: &Path) -> io::Result<String> {
    let backup = format!("{}.invalid-{}", path.display(), chrono::Local::now().format("%Y%m%d%H%M%S"));
    fs::copy(path, &backup)?;
    Ok(backup)
}

/// Replaces the file in a single step, so it is never left half written.
fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    // Keep symbolic links, replacing the file they point to
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let tmp = target.with_extension("yaml.tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    fs::rename(&tmp, &target)
}

fn write_to_disk(cfg: &RootConfig) {
    let _ = fs::create_dir_all(constants::CONFIG_DIR.as_str());
    match noyalib::to_string(cfg) {
        Ok(yaml) => {
            let mut last = LAST_SAVED.lock().unwrap();
            if *last == yaml {
                return;
            }
            match write_atomic(Path::new(&config_path()), &yaml) {
                Ok(()) => *last = yaml,
                Err(e) => error!(target: LOG, "Error saving configuration: {e}"),
            }
        }
        Err(e) => error!(target: LOG, "Error serializing configuration: {e}"),
    }
}

/// Reads from the configuration.
pub fn read<T>(f: impl FnOnce(&RootConfig) -> T) -> T {
    f(&CONFIG.read().unwrap())
}

/// Modifies the configuration and saves it (only when something actually changed).
pub fn update<T>(f: impl FnOnce(&mut RootConfig) -> T) -> T {
    let mut cfg = CONFIG.write().unwrap();
    let res = f(&mut cfg);
    write_to_disk(&cfg);
    res
}

/// Reloads the configuration from disk, keeping the current one when the file is invalid.
pub fn reload() {
    let mut cfg = CONFIG.write().unwrap();
    if let Some(loaded) = load_from_disk() {
        *cfg = loaded;
    }
}

fn keyring_entry() -> Option<keyring::Entry> {
    keyring::Entry::new(constants::EXEC_NAME, "password")
        .map_err(|e| error!(target: LOG, "Error accessing keyring: {e}"))
        .ok()
}

pub fn password() -> String {
    keyring_entry()
        .and_then(|e| match e.get_password() {
            Ok(p) => Some(p),
            Err(keyring::Error::NoEntry) => None,
            Err(e) => {
                error!(target: LOG, "Error on password fetching: {e}");
                None
            }
        })
        .unwrap_or_default()
}

pub fn set_password(pass: &str) -> Result<(), String> {
    keyring_entry()
        .ok_or("Keyring not available")?
        .set_password(pass)
        .map_err(|e| format!("Error saving password: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_and_backup() {
        let dir = std::env::temp_dir().join(format!("rpt-config-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.yaml");
        write_atomic(&path, "first").unwrap();
        write_atomic(&path, "second").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "second");

        let link = dir.join("link.yaml");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        write_atomic(&link, "third").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&path).unwrap(), "third");

        let backup = backup_invalid(&path).unwrap();
        assert_eq!(fs::read_to_string(backup).unwrap(), "third");
        // config.yaml, link.yaml and the backup: no temporary file left
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
        fs::remove_dir_all(&dir).unwrap();
    }
}
