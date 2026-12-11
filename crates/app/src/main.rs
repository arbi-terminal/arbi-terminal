#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use anyhow::Context;
use app::{config, logging};
use backend::assembly::Backend;
use frontend::frontend::Frontend;
use std::{process::ExitCode, time::Duration};
use tokio::time::timeout;
use tracing::{error, info, warn};

const BACKEND_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);

fn main() -> ExitCode {
    let config = match config::Config::new() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("Application configuration failed: {error:#}");
            return ExitCode::FAILURE;
        }
    };
    let _logging = match logging::init(&config) {
        Ok(guard) => guard,
        Err(error) => {
            eprintln!("Logging initialization failed: {error:#}");
            return ExitCode::FAILURE;
        }
    };

    info!("Runtime threads: {}", num_cpus::get());
    let startup = (|| -> anyhow::Result<_> {
        let runtime = tokio::runtime::Runtime::new().context("failed to create Tokio runtime")?;
        let mut backend = runtime
            .block_on(Backend::new(&config.database_url, &config.log_dir_url))
            .context("failed to initialize backend")?;
        let shutdown_handle = backend
            .shutdown_handle()
            .context("backend shutdown handle is unavailable")?;
        Ok((runtime, backend, shutdown_handle))
    })();
    let (runtime, backend, shutdown_handle) = match startup {
        Ok(startup) => startup,
        Err(error) => {
            error!(error = %format_args!("{error:#}"), "Application initialization failed");
            eprintln!("Application initialization failed. See the log for details.");
            return ExitCode::FAILURE;
        }
    };

    let backend_api = backend.ui_controller.clone();
    info!("Backend starting");
    let backend_task = runtime.spawn(backend.run());
    let backend_abort = backend_task.abort_handle();
    let mut backend_monitor = runtime.spawn(async move {
        let result = backend_task
            .await
            .context("backend task failed")
            .and_then(|result| result);
        match &result {
            Ok(()) => info!("Backend stopped"),
            Err(error) => error!(error = %format_args!("{error:#}"), "Backend failed"),
        }
        result
    });

    info!("Frontend starting");
    Frontend::new(backend_api).run();
    info!("Frontend stopped");

    shutdown_handle.shutdown();
    runtime.block_on(async {
        match timeout(BACKEND_SHUTDOWN_TIMEOUT, &mut backend_monitor).await {
            Ok(Ok(Ok(()))) => ExitCode::SUCCESS,
            Ok(Ok(Err(_))) => {
                eprintln!("Backend failed. See the log for details.");
                ExitCode::FAILURE
            }
            Ok(Err(error)) => {
                error!(%error, "Backend monitor failed");
                eprintln!("Backend monitor failed. See the log for details.");
                ExitCode::FAILURE
            }
            Err(_) => {
                warn!("Backend shutdown timed out; aborting");
                backend_abort.abort();
                if let Err(error) = backend_monitor.await {
                    error!(%error, "Backend monitor failed");
                }
                eprintln!("Backend shutdown timed out. See the log for details.");
                ExitCode::FAILURE
            }
        }
    })
}
