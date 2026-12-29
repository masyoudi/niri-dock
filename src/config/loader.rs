use std::env;
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::{Config, ConfigValidationError};

#[derive(Debug)]
pub enum ConfigError {
    NoConfigDirectory,
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    Serialize {
        path: PathBuf,
        message: String,
    },
    Invalid {
        path: PathBuf,
        source: ConfigValidationError,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoConfigDirectory => f.write_str("cannot determine XDG config directory"),
            Self::Read { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Write { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Serialize { path, message } => write!(f, "{}: {message}", path.display()),
            Self::Invalid { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::NoConfigDirectory => None,
            Self::Read { source, .. } => Some(source),
            Self::Write { source, .. } => Some(source),
            Self::Serialize { .. } => None,
            Self::Invalid { source, .. } => Some(source),
        }
    }
}

pub fn config_path() -> Result<PathBuf, ConfigError> {
    let config_root = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .ok_or(ConfigError::NoConfigDirectory)?;

    Ok(config_root.join("niri-dock").join("config.toml"))
}

pub fn load_user_config() -> Result<Config, ConfigError> {
    load_from_path(&config_path()?)
}

pub fn save_user_config(config: &Config) -> Result<(), ConfigError> {
    let path = config_path()?;
    config.validate().map_err(|source| ConfigError::Invalid {
        path: path.clone(),
        source,
    })?;
    let serialized = toml::to_string(config).map_err(|error| ConfigError::Serialize {
        path: path.clone(),
        message: error.to_string(),
    })?;
    let parent = path.parent().ok_or_else(|| ConfigError::Write {
        path: path.clone(),
        source: std::io::Error::other("config path has no parent directory"),
    })?;
    fs::create_dir_all(parent).map_err(|source| ConfigError::Write {
        path: parent.to_owned(),
        source,
    })?;

    back_up_unloadable(&path)?;

    let temporary = path.with_extension(format!("toml.{}.tmp", std::process::id()));
    fs::write(&temporary, serialized).map_err(|source| ConfigError::Write {
        path: temporary.clone(),
        source,
    })?;
    fs::rename(&temporary, &path).map_err(|source| {
        let _ = fs::remove_file(&temporary);
        ConfigError::Write {
            path: path.clone(),
            source,
        }
    })?;
    Ok(())
}

fn back_up_unloadable(path: &Path) -> Result<(), ConfigError> {
    if !path.exists() || load_from_path(path).is_ok() {
        return Ok(());
    }

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let backup = path.with_extension(format!("toml.{nonce}.bak"));
    fs::copy(path, &backup).map_err(|source| ConfigError::Write {
        path: backup,
        source,
    })?;
    Ok(())
}

pub fn load_from_path(path: &Path) -> Result<Config, ConfigError> {
    if !path.exists() {
        return Ok(Config::default());
    }

    let contents = fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_owned(),
        source,
    })?;
    Config::parse_and_validate(&contents).map_err(|source| ConfigError::Invalid {
        path: path.to_owned(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{ConfigError, back_up_unloadable, load_from_path};
    use crate::config::Config;

    fn unique_test_path() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX epoch")
            .as_nanos();
        std::env::temp_dir()
            .join(format!(
                "niri-dock-config-test-{}-{nonce}",
                std::process::id()
            ))
            .join("config.toml")
    }

    #[test]
    fn missing_file_uses_defaults_without_creating_it() {
        let path = unique_test_path();
        let config = load_from_path(&path).expect("missing config should use defaults");

        assert_eq!(config, Config::default());
        assert!(!path.exists());
    }

    #[test]
    fn invalid_file_reports_its_path_and_field() {
        let path = unique_test_path();
        fs::create_dir_all(path.parent().expect("test path has parent"))
            .expect("temporary directory should be created");
        fs::write(&path, "[dock]\nicon_size = 0\n").expect("test config should be written");

        let error = load_from_path(&path).expect_err("invalid config should fail validation");
        match error {
            ConfigError::Invalid {
                path: error_path,
                source,
            } => {
                assert_eq!(error_path, path);
                assert!(source.to_string().contains("dock.icon_size"));
            }
            other => panic!("expected a validation error, got {other}"),
        }

        fs::remove_dir_all(path.parent().expect("test path has parent"))
            .expect("temporary directory should be removed");
    }

    #[test]
    fn invalid_config_is_backed_up_before_replacement() {
        let path = unique_test_path();
        let parent = path.parent().expect("test path has parent");
        fs::create_dir_all(parent).expect("temporary directory should be created");
        let original = "[dock]\nicon_size = 0\n";
        fs::write(&path, original).expect("invalid config should be written");

        back_up_unloadable(&path).expect("invalid config should be backed up");

        let backup = fs::read_dir(parent)
            .expect("directory should be readable")
            .map(|entry| entry.expect("entry should be readable").path())
            .find(|file| file.extension().is_some_and(|ext| ext == "bak"))
            .expect("backup should exist");
        assert_eq!(
            fs::read_to_string(backup).expect("backup should be readable"),
            original
        );
        fs::remove_dir_all(parent).expect("temporary directory should be removed");
    }
}
