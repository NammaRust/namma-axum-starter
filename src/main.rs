mod app;
mod config;
mod error;
mod middleware;
mod response;
mod routes;

use anyhow::{Context, Result};
use app::create_app;
use config::Config;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::from_env().context("failed to load application configuration")?;
    init_tracing(&config.rust_log);

    let address = config.address();
    let listener = TcpListener::bind(&address)
        .await
        .with_context(|| format!("failed to bind server to {address}"))?;

    info!(%address, "server listening");

    axum::serve(listener, create_app())
        .await
        .context("server failed")?;

    Ok(())
}

fn init_tracing(default_filter: &str) {
    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));

    tracing_subscriber::fmt().with_env_filter(env_filter).init();
}
