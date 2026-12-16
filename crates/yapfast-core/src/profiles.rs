//! Multi-open profiles: each profile is its own data folder under
//! `<default>/profiles/<name>` with its own credential namespace (see
//! `yapfast_discord::token::set_profile`), so several windows can run
//! several accounts at once without sharing tokens, settings or caches.
//! The default profile is the default folder itself, as before.
//!
//! The shared registry, `profiles.json` in the default folder, remembers
//! the profiles for the account menu: name and what to show of the account
//! (display name, username, avatar address). It never holds a token.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// A profile name is a folder and credential name, so it stays plain.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

/// Where profile `name` keeps its data, under the default folder.
pub fn root(base: &Path, name: &str) -> PathBuf {
    base.join("profiles").join(name)
}

/// One remembered profile, as the account menu lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    #[serde(default)]
    pub display: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub avatar: String,
}

fn registry(base: &Path) -> PathBuf {
    base.join("profiles.json")
}

/// The remembered profiles, oldest first; none when there is no registry.
pub fn list(base: &Path) -> Vec<Entry> {
    std::fs::read(registry(base))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save(base: &Path, entries: &[Entry]) -> std::io::Result<()> {
    std::fs::create_dir_all(base)?;
    let path = registry(base);
    let waiting = path.with_extension("json.tmp");
    std::fs::write(&waiting, serde_json::to_vec(entries).unwrap_or_default())?;
    std::fs::rename(&waiting, &path)
}

/// Remembers `entry`, or refreshes what the menu shows of its profile.
pub fn upsert(base: &Path, entry: Entry) {
    if !valid_name(&entry.name) {
        return;
    }
    let mut entries = list(base);
    match entries.iter_mut().find(|other| other.name == entry.name) {
        Some(other) => *other = entry,
        None => entries.push(entry),
    }
    if let Err(error) = save(base, &entries) {
        tracing::warn!(%error, "could not remember the profile");
    }
}

/// Whether a window runs profile `name`: its folder's `instance.lock`
/// is held. A profile never opened, or whose window closed, isn't.
pub fn running(base: &Path, name: &str) -> bool {
    if !valid_name(name) {
        return false;
    }
    let folder = root(base, name);
    if !folder.is_dir() {
        return false;
    }
    let Ok(lock) = std::fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join("instance.lock"))
    else {
        return false;
    };
    matches!(lock.try_lock(), Err(std::fs::TryLockError::WouldBlock))
}

/// Forgets profile `name`: its credentials, its folder and its registry
/// entry, so a later profile of the same name starts signed out. The
/// caller confirms first, and never removes the profile this window
/// runs; a profile another window runs is refused, since deleting its
/// folder and logins under it would corrupt that window's session.
pub fn remove(base: &Path, name: &str) -> std::io::Result<()> {
    if !valid_name(name) {
        return Ok(());
    }
    if running(base, name) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::WouldBlock,
            "該帳號的視窗還開著，請先關閉該視窗再移除。",
        ));
    }
    #[cfg(feature = "discord")]
    yapfast_discord::token::forget_profile(name)
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    match std::fs::remove_dir_all(root(base, name)) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let entries: Vec<_> = list(base)
        .into_iter()
        .filter(|entry| entry.name != name)
        .collect();
    save(base, &entries)
}

/// The next free `account-N` name, for adding an account.
pub fn next_name(base: &Path) -> String {
    let entries = list(base);
    (2..)
        .map(|number| format!("account-{number}"))
        .find(|name| {
            !entries.iter().any(|entry| &entry.name == name) && !root(base, name).exists()
        })
        .expect("a free profile name")
}

/// Opens another window on profile `name` (the default profile when
/// `None`), as its own process: the instance lock is per folder, so it
/// runs beside this one instead of handing over to it.
pub fn spawn(name: Option<&str>) -> std::io::Result<()> {
    let program = std::env::current_exe()?;
    let mut command = std::process::Command::new(program);
    match name {
        Some(name) => {
            command.args(["--profile", name]);
        }
        // Not this window's profile, inherited through the environment.
        None => {
            command.env_remove("YAPFAST_PROFILE");
        }
    }
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_stay_plain() {
        assert!(valid_name("account-2"));
        assert!(valid_name("main_1"));
        assert!(!valid_name(""));
        assert!(!valid_name("../escape"));
        assert!(!valid_name("a b"));
        assert!(!valid_name(&"x".repeat(33)));
    }

    #[test]
    fn the_registry_remembers_and_forgets_profiles() {
        let base = tempfile::tempdir().unwrap();
        assert!(list(base.path()).is_empty());
        assert_eq!(next_name(base.path()), "account-2");
        upsert(
            base.path(),
            Entry {
                name: "account-2".into(),
                display: "小號".into(),
                username: "alt".into(),
                avatar: "https://cdn.test/a.png".into(),
            },
        );
        upsert(
            base.path(),
            Entry {
                name: "account-2".into(),
                display: "小號二".into(),
                ..Entry::default()
            },
        );
        let entries = list(base.path());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].display, "小號二");
        assert_eq!(next_name(base.path()), "account-3");
        std::fs::create_dir_all(root(base.path(), "account-2")).unwrap();
        assert!(!running(base.path(), "account-2"));
        remove(base.path(), "account-2").unwrap();
        assert!(list(base.path()).is_empty());
        assert!(!root(base.path(), "account-2").exists());
    }
    #[test]
    fn a_running_profile_cannot_be_removed() {
        let base = tempfile::tempdir().unwrap();
        let folder = root(base.path(), "account-2");
        std::fs::create_dir_all(&folder).unwrap();
        let lock = std::fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(folder.join("instance.lock"))
            .unwrap();
        lock.try_lock().unwrap();
        assert!(running(base.path(), "account-2"));
        assert!(remove(base.path(), "account-2").is_err());
        assert!(folder.exists());
        drop(lock);
        assert!(!running(base.path(), "account-2"));
        remove(base.path(), "account-2").unwrap();
        assert!(!folder.exists());
    }
}
