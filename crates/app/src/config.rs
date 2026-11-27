//! Application paths and settings.

use std::{fs, io::ErrorKind, num::NonZeroUsize, path::Path};

use anyhow::{Context, Result, anyhow, ensure};
use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use url::Url;

const APPLICATION_NAME: &str = "trading-terminal";
const DATABASE_NAME: &str = "trading-terminal.sqlite";
pub(super) const LOG_FILE_PREFIX: &str = APPLICATION_NAME;
pub(super) const LOG_FILE_SUFFIX: &str = "log";

pub struct Config {
    pub database_url: Url,
    pub log_dir_url: Url,
    pub(super) logging: LoggingConfig,
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct LoggingConfig {
    pub filter: String,
    /// Maximum number of log files retained by the rolling appender.
    pub max_log_files: NonZeroUsize,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            filter: "info".to_owned(),
            max_log_files: NonZeroUsize::new(14).expect("14 is nonzero"),
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct FileConfig {
    logging: LoggingConfig,
}

impl Config {
    pub fn new() -> Result<Self> {
        let config_dir = dirs::config_dir()
            .context("unable to determine config directory")?
            .join(APPLICATION_NAME);
        let data_dir = dirs::data_local_dir()
            .context("unable to determine local data directory")?
            .join(APPLICATION_NAME);

        #[cfg(target_os = "windows")]
        let (config_dir, data_dir, log_dir) = (
            config_dir.join("config"),
            data_dir.join("data"),
            data_dir.join("logs"),
        );

        #[cfg(target_os = "macos")]
        let log_dir = dirs::home_dir()
            .context("unable to determine home directory")?
            .join("Library/Logs")
            .join(APPLICATION_NAME);

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let log_dir = dirs::state_dir()
            .context("unable to determine state directory")?
            .join(APPLICATION_NAME)
            .join("logs");

        ensure!(
            config_dir.is_absolute() && data_dir.is_absolute() && log_dir.is_absolute(),
            "application directories must be absolute"
        );
        let config_file = config_dir.join("config.toml");
        let file_config = match fs::read_to_string(&config_file) {
            Ok(contents) => toml::from_str::<FileConfig>(&contents)
                .context("failed to parse application config")?,
            Err(error) if error.kind() == ErrorKind::NotFound => FileConfig::default(),
            Err(error) => return Err(error).context("failed to read application config"),
        };
        let database_dir = data_dir.join("db");
        let log_dir_url = Url::from_directory_path(&log_dir).map_err(|()| {
            anyhow!(
                "failed to build URL for log directory {}",
                log_dir.display()
            )
        })?;
        Ok(Self {
            database_url: database_url(&database_dir.join(DATABASE_NAME))?,
            log_dir_url,
            logging: file_config.logging,
        })
    }
}

fn database_url(path: &Path) -> Result<Url> {
    // SQLx percent-decodes the filename. Encode separators as well so Url
    // preserves the path without interpreting it as a URL hierarchy.
    const PATH_ENCODE_SET: &AsciiSet = &CONTROLS
        .add(b' ')
        .add(b'"')
        .add(b'#')
        .add(b'%')
        .add(b'<')
        .add(b'>')
        .add(b'?')
        .add(b'/')
        .add(b'\\')
        .add(b'`')
        .add(b'{')
        .add(b'}');
    let path = path.to_str().context("database path must be valid UTF-8")?;
    Url::parse(&format!(
        "sqlite:{}",
        utf8_percent_encode(path, PATH_ENCODE_SET)
    ))
    .context("failed to build database URL")
}
