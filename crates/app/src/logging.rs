//! File subscriber with daily UTC rotation and a limit on retained files.

use std::fs;

use anyhow::{Context, Result, anyhow};
use tracing_appender::{
    non_blocking::{NonBlockingBuilder, WorkerGuard},
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::EnvFilter;

use crate::config::{Config, LOG_FILE_PREFIX, LOG_FILE_SUFFIX};

/// Hold the returned guard until the UI, backend, and runtime have stopped.
#[must_use = "the guard keeps the buffered log writer alive"]
pub fn init(config: &Config) -> Result<WorkerGuard> {
    let filter = EnvFilter::try_new(&config.logging.filter).context("invalid logging.filter")?;
    let log_dir = config
        .log_dir_url
        .to_file_path()
        .map_err(|()| anyhow!("invalid log directory URL"))?;
    fs::create_dir_all(&log_dir).context("failed to create log directory")?;
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(LOG_FILE_PREFIX)
        .filename_suffix(LOG_FILE_SUFFIX)
        .max_log_files(config.logging.max_log_files.get())
        .build(&log_dir)
        .context("failed to create log file")?;
    let (writer, writer_guard) = NonBlockingBuilder::default().lossy(false).finish(appender);
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(false)
        .with_writer(writer)
        .try_init()
        .map_err(anyhow::Error::from_boxed)
        .context("failed to initialize logging")?;
    Ok(writer_guard)
}
