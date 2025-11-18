mod collector;
mod metrics;
mod service;
mod telemetry;

use anyhow::Result;
use service::MonitoringService;
use std::env;
use std::time::Duration;
use tracing::{error, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "introspect=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_target(true))
        .init();

    info!("Starting Introspect System Monitoring Agent");

    let endpoint = env::var("TELEMETRY_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:8080/metrics".to_string());
    
    let collection_interval_secs = env::var("COLLECTION_INTERVAL_SECS")
        .unwrap_or_else(|_| "30".to_string())
        .parse::<u64>()
        .unwrap_or(30);

    info!("Configuration:");
    info!("  Endpoint: {}", endpoint);
    info!("  Collection interval: {}s", collection_interval_secs);

    let service = MonitoringService::new(
        endpoint,
        Duration::from_secs(collection_interval_secs),
    )?;

    if let Err(e) = service.run().await {
        error!("Service error: {}", e);
        return Err(e);
    }

    Ok(())
}
