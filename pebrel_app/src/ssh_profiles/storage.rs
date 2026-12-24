//! Transactional switching of the active SSH profiles directory.

use std::path::{Path, PathBuf};

use super::SshProfiles;

pub(crate) const PROFILES_FILE: &str = "ssh_profiles.json";
const DETECTED_OS_FILE: &str = "ssh_detected_os.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SwitchOutcome {
    Unchanged,
    Copied,
    UsedExisting,
}

pub(crate) fn current_profiles_dir() -> PathBuf {
    pebrel_settings::ssh_profiles_dir()
}

pub(crate) fn default_profiles_dir() -> PathBuf {
    pebrel_settings::settings_dir()
}

pub(crate) fn target_has_profiles(dir: &Path) -> bool {
    dir.join(PROFILES_FILE).exists()
}

pub(crate) fn switch_to_dir(
    target_dir: &Path,
    use_existing: bool,
) -> Result<SwitchOutcome, String> {
    let current = crate::ssh_profiles::profiles_path();
    let default_dir = default_profiles_dir();
    switch_profiles(&current, &default_dir, target_dir, use_existing, |target| {
        let value = target.map(|path| path.to_string_lossy().into_owned()).unwrap_or_default();
        pebrel_settings::persist_keys(&[(pebrel_settings::SSH_PROFILES_DIR_KEY, value)])
            .map_err(|error| error.to_string())
    })
}

pub(crate) fn switch_profiles(
    current_path: &Path,
    default_dir: &Path,
    target_dir: &Path,
    use_existing: bool,
    persist: impl FnOnce(Option<&Path>) -> Result<(), String>,
) -> Result<SwitchOutcome, String> {
    let target_text = target_dir.to_string_lossy();
    let Some(target_dir) = pebrel_settings::validate_ssh_profiles_dir(&target_text)? else {
        return Err("Choose an absolute SSH profiles directory".into());
    };
    let current_dir = current_path.parent().unwrap_or(current_path);
    if same_directory(current_dir, &target_dir) {
        return Ok(SwitchOutcome::Unchanged);
    }
    ensure_writable_dir(&target_dir)?;
    let target_file = target_dir.join(PROFILES_FILE);
    if target_file.exists() {
        if !use_existing {
            return Err("The selected directory already contains SSH profiles".into());
        }
        SshProfiles::load(&target_file)
            .map_err(|error| format!("Existing SSH profiles are invalid: {error}"))?;
        let setting = (!same_directory(&target_dir, default_dir)).then_some(target_dir.as_path());
        persist(setting)?;
        return Ok(SwitchOutcome::UsedExisting);
    }

    let source_bytes = match std::fs::read(current_path) {
        Ok(bytes) => {
            SshProfiles::load(current_path)
                .map_err(|error| format!("Current SSH profiles are invalid: {error}"))?;
            Some(bytes)
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(format!("Could not read current SSH profiles: {error}")),
    };
    let mut created = Vec::new();
    if let Some(bytes) = source_bytes {
        crate::atomic_file::write(&target_file, &bytes)
            .map_err(|error| format!("Could not copy SSH profiles: {error}"))?;
        created.push(target_file.clone());
    }
    let source_sidecar = current_path.with_file_name(DETECTED_OS_FILE);
    if let Ok(bytes) = std::fs::read(&source_sidecar) {
        let target_sidecar = target_file.with_file_name(DETECTED_OS_FILE);
        if let Err(error) = crate::atomic_file::write(&target_sidecar, &bytes) {
            for path in &created {
                let _ = std::fs::remove_file(path);
            }
            return Err(format!("Could not copy detected systems: {error}"));
        }
        created.push(target_sidecar);
    }
    let setting = (!same_directory(&target_dir, default_dir)).then_some(target_dir.as_path());
    if let Err(error) = persist(setting) {
        for path in created {
            let _ = std::fs::remove_file(path);
        }
        return Err(error);
    }
    Ok(SwitchOutcome::Copied)
}

fn ensure_writable_dir(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|error| format!("Could not create SSH profiles directory: {error}"))?;
    if !dir.is_dir() {
        return Err("SSH profiles path is not a directory".into());
    }
    let probe = dir.join(format!(".pebrel-write-test-{}", std::process::id()));
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(probe);
            Ok(())
        },
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(format!("SSH profiles directory is not writable: {error}")),
    }
}

fn same_directory(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    match (std::fs::canonicalize(left), std::fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let default_dir = directory.path().join("default");
        let current_dir = directory.path().join("current");
        std::fs::create_dir_all(&default_dir).unwrap();
        std::fs::create_dir_all(&current_dir).unwrap();
        (directory, default_dir, current_dir)
    }

    #[test]
    fn switching_to_an_empty_directory_copies_profiles_and_detected_icons() {
        let (_directory, default_dir, current_dir) = fixture();
        let current_path = current_dir.join(PROFILES_FILE);
        let mut profiles = SshProfiles::default();
        profiles.upsert(profiles.for_destination("root@example.com"));
        profiles.save(&current_path).unwrap();
        super::super::detected_os::remember(&current_path, "root@example.com", "debian").unwrap();
        let target_dir = current_dir.parent().unwrap().join("target");
        let mut persisted = None;
        let outcome = switch_profiles(&current_path, &default_dir, &target_dir, false, |setting| {
            persisted = setting.map(Path::to_owned);
            Ok(())
        })
        .unwrap();
        assert_eq!(outcome, SwitchOutcome::Copied);
        assert_eq!(persisted.as_deref(), Some(target_dir.as_path()));
        assert_eq!(
            std::fs::read(target_dir.join(PROFILES_FILE)).unwrap(),
            std::fs::read(&current_path).unwrap()
        );
        assert!(target_dir.join(DETECTED_OS_FILE).exists());
    }

    #[test]
    fn existing_target_requires_confirmation_and_never_overwrites() {
        let (_directory, default_dir, current_dir) = fixture();
        let current_path = current_dir.join(PROFILES_FILE);
        let mut profiles = SshProfiles::default();
        profiles.upsert(profiles.for_destination("root@current"));
        profiles.save(&current_path).unwrap();
        let target_dir = current_dir.parent().unwrap().join("target");
        std::fs::create_dir_all(&target_dir).unwrap();
        let target_path = target_dir.join(PROFILES_FILE);
        let mut existing = SshProfiles::default();
        existing.upsert(existing.for_destination("root@target"));
        existing.save(&target_path).unwrap();
        let original = std::fs::read(&target_path).unwrap();
        assert!(
            switch_profiles(&current_path, &default_dir, &target_dir, false, |_| {
                panic!("conflict must not persist")
            })
            .is_err()
        );
        assert_eq!(std::fs::read(&target_path).unwrap(), original);
        let mut persisted = None;
        let outcome = switch_profiles(&current_path, &default_dir, &target_dir, true, |setting| {
            persisted = setting.map(Path::to_owned);
            Ok(())
        })
        .unwrap();
        assert_eq!(outcome, SwitchOutcome::UsedExisting);
        assert_eq!(persisted.as_deref(), Some(target_dir.as_path()));
        assert_eq!(std::fs::read(&target_path).unwrap(), original);
    }

    #[test]
    fn restoring_the_default_directory_clears_the_override_and_failed_persist_rolls_back() {
        let (_directory, default_dir, current_dir) = fixture();
        let current_path = current_dir.join(PROFILES_FILE);
        let mut profiles = SshProfiles::default();
        profiles.upsert(profiles.for_destination("root@current"));
        profiles.save(&current_path).unwrap();
        let mut persisted = Some(PathBuf::from("placeholder"));
        let outcome =
            switch_profiles(&current_path, &default_dir, &default_dir, false, |setting| {
                persisted = setting.map(Path::to_owned);
                Ok(())
            })
            .unwrap();
        assert_eq!(outcome, SwitchOutcome::Copied);
        assert_eq!(persisted, None);
        assert!(default_dir.join(PROFILES_FILE).exists());

        let target_dir = current_dir.parent().unwrap().join("rollback");
        let result = switch_profiles(&current_path, &default_dir, &target_dir, false, |_| {
            Err("settings write failed".into())
        });
        assert!(result.is_err());
        assert!(!target_dir.join(PROFILES_FILE).exists());
    }

    #[test]
    fn same_directory_is_a_no_op_and_invalid_targets_are_rejected() {
        let (_directory, default_dir, current_dir) = fixture();
        let current_path = current_dir.join(PROFILES_FILE);
        let outcome = switch_profiles(&current_path, &default_dir, &current_dir, false, |_| {
            panic!("no setting write for a no-op")
        })
        .unwrap();
        assert_eq!(outcome, SwitchOutcome::Unchanged);
        assert!(
            switch_profiles(&current_path, &default_dir, Path::new("relative"), false, |_| Ok(()))
                .is_err()
        );
    }
}
