use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

#[path = "paths/migration.rs"]
mod migration;

pub use migration::{
    adopt_legacy_data_file, canonical_data_file_name, is_migration_artifact, legacy_data_file_name,
};

fn first_override(mut variable: impl FnMut(&str) -> Option<OsString>) -> Option<PathBuf> {
    ["PEBREL_CONFIG_DIR", "NEBULA_CONFIG_DIR"]
        .into_iter()
        .find_map(|name| variable(name).filter(|value| !value.is_empty()))
        .map(PathBuf::from)
}

/// The explicit settings directory, including the legacy input alias.
pub fn settings_dir_override() -> Option<PathBuf> {
    first_override(|name| std::env::var_os(name))
}

fn default_dir(name: &str) -> PathBuf {
    #[cfg(windows)]
    let root = std::env::var_os("APPDATA")
        .filter(|value| !value.is_empty())
        .or_else(|| std::env::var_os("USERPROFILE").filter(|value| !value.is_empty()))
        .map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let root = std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| PathBuf::from(home).join("Library/Application Support"));
    #[cfg(all(unix, not(target_os = "macos")))]
    let root = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|value| !value.is_empty())
                .map(|home| PathBuf::from(home).join(".config"))
        });
    let name = if cfg!(all(unix, not(target_os = "macos"))) {
        name.to_lowercase()
    } else {
        name.to_owned()
    };
    root.unwrap_or_else(std::env::temp_dir).join(name)
}

/// The installed profile, independent of update handoff or sandbox overrides.
pub fn default_settings_dir() -> PathBuf {
    default_dir("Pebrel")
}

/// Pebrel's data directory. The legacy override remains an input alias.
pub fn settings_dir() -> PathBuf {
    settings_dir_override().unwrap_or_else(default_settings_dir)
}

pub fn settings_path() -> PathBuf {
    settings_dir().join("pebrel_settings.txt")
}

pub const SSH_PROFILES_DIR_KEY: &str = "ssh_profiles_dir";
const SSH_PROFILES_FILE: &str = "ssh_profiles.json";
const MAX_SSH_PROFILES_DIR_CHARS: usize = 1024;

/// Validate a persisted or user-selected SSH profiles directory. Empty means
/// the default data directory. Invalid persisted values fall back in callers.
pub fn validate_ssh_profiles_dir(value: &str) -> Result<Option<PathBuf>, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > MAX_SSH_PROFILES_DIR_CHARS
        || value.chars().any(char::is_control)
    {
        return Err("SSH profiles directory is invalid".into());
    }
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        return Err("SSH profiles directory must be an absolute path".into());
    }
    Ok(Some(path))
}

/// Effective directory for `ssh_profiles.json`. Invalid values fall back to
/// the default data directory without preventing settings or startup.
pub fn ssh_profiles_dir() -> PathBuf {
    crate::RawSettings::load()
        .value(SSH_PROFILES_DIR_KEY)
        .and_then(|value| validate_ssh_profiles_dir(value).ok().flatten())
        .unwrap_or_else(settings_dir)
}

pub fn ssh_profiles_path() -> PathBuf {
    ssh_profiles_dir().join(SSH_PROFILES_FILE)
}

/// Run at process startup before settings, databases or background tasks open.
pub fn migrate_legacy_data() -> io::Result<()> {
    let destination = settings_dir();
    let source = settings_dir_override().unwrap_or_else(|| default_dir("Nebula"));
    migration::migrate_data_at(&source, &destination).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "Could not migrate Nebula data from {} to {}: {error}",
                source.display(),
                destination.display(),
            ),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_override_precedes_legacy_alias_and_empty_values_are_ignored() {
        assert_eq!(
            first_override(|name| Some(OsString::from(name))),
            Some(PathBuf::from("PEBREL_CONFIG_DIR"))
        );
        assert_eq!(
            first_override(|name| Some(OsString::from(if name == "PEBREL_CONFIG_DIR" {
                ""
            } else {
                "legacy"
            }))),
            Some(PathBuf::from("legacy"))
        );
        assert_eq!(first_override(|_| None), None);
    }

    #[test]
    fn ssh_profiles_directory_validation_accepts_empty_and_absolute_paths() {
        assert_eq!(validate_ssh_profiles_dir(""), Ok(None));
        assert_eq!(validate_ssh_profiles_dir("   "), Ok(None));
        let absolute = if cfg!(windows) { r"C:\sessions\ssh" } else { "/tmp/sessions/ssh" };
        assert_eq!(validate_ssh_profiles_dir(absolute), Ok(Some(PathBuf::from(absolute))));
        assert!(validate_ssh_profiles_dir("relative/path").is_err());
        assert!(validate_ssh_profiles_dir("bad\npath").is_err());
        assert!(validate_ssh_profiles_dir(&"a".repeat(MAX_SSH_PROFILES_DIR_CHARS + 1)).is_err());
        assert_eq!(
            validate_ssh_profiles_dir(&format!(" {absolute} ")).unwrap(),
            Some(PathBuf::from(absolute))
        );
    }
}
