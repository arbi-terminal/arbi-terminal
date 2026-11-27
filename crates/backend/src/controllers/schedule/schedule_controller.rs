use anyhow::{Context, Result};
use cron::Schedule;
use std::str::FromStr;
use std::sync::Arc;
use tokio::time::{Duration, sleep};
use tracing::info;

use crate::core::api::service::Service;

pub struct ScheduleController {
    service: Arc<dyn Service>,
}

impl ScheduleController {
    pub fn new(service: Arc<dyn Service>) -> Self {
        Self { service }
    }

    async fn update_assets_job(&self) {
        info!("update_assets_job started");

        let _ = self.service.update_assets().await;

        info!("update_assets_job finished");
    }

    pub async fn run(&self) -> Result<()> {
        // On startup
        sleep(Duration::from_secs(10)).await;
        self.update_assets_job().await;

        //                 sec  min   hour   day of month   month   day of week   year
        //let expression = "0   30   9,12,15     1,15       May-Aug  Mon,Wed,Fri  2018/2";

        // Fire every 15 minutes
        let expression = "0 */15 * * * * *";
        let schedule = Schedule::from_str(expression).context("invalid asset update schedule")?;
        let events = schedule.upcoming(chrono::Utc);

        for e in events {
            let now = chrono::Utc::now();
            let delay = (e - now).to_std().unwrap_or(Duration::ZERO);

            sleep(delay).await;

            self.update_assets_job().await;
        }

        anyhow::bail!("schedule event stream is empty")
    }
}
