use std::fs;

use anyhow::{Context, Result, ensure};
use sqlx::{ConnectOptions, SqlitePool, migrate::Migrator, sqlite::SqliteConnectOptions};
use url::Url;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

pub struct DB {
    pub pool: SqlitePool,
}

impl DB {
    pub async fn new(database_url: &Url) -> Result<Self> {
        ensure!(
            database_url.scheme() == "sqlite",
            "database URL must use the sqlite scheme"
        );
        let options = SqliteConnectOptions::from_url(database_url)
            .context("invalid database URL")?
            .create_if_missing(true)
            .foreign_keys(true);
        if let Some(directory) = options
            .get_filename()
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
        {
            fs::create_dir_all(directory).context("failed to create database directory")?;
        }
        let pool = SqlitePool::connect_with(options)
            .await
            .context("failed to connect to database")?;
        MIGRATOR
            .run(&pool)
            .await
            .context("failed to migrate database")?;

        Ok(Self { pool })
    }
}
