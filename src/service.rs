use crate::collector::MetricsCollector;
use crate::telemetry::TelemetrySender;
use anyhow::Result;
use std::time::Duration;
use tokio::time::interval;
use tracing::{error, info};

/// Background monitoring service
pub struct MonitoringService {
    collector: MetricsCollector,
    sender: TelemetrySender,
    collection_interval: Duration,
}

impl MonitoringService {
    pub fn new(endpoint: String, collection_interval: Duration) -> Result<Self> {
        Ok(Self {
            collector: MetricsCollector::new(),
            sender: TelemetrySender::new(endpoint)?,
            collection_interval,
        })
    }

    /// Run the monitoring service indefinitely
    pub async fn run(&self) -> Result<()> {
        info!(
            "Starting monitoring service (collection interval: {:?})",
            self.collection_interval
        );

        let mut ticker = interval(self.collection_interval);

        loop {
            ticker.tick().await;

            match self.collect_and_send().await {
                Ok(_) => {
                    info!("Successfully collected and sent metrics");
                }
                Err(e) => {
                    error!("Error in collection/send cycle: {}", e);
                    // Continue running despite errors
                }
            }
        }
    }

    async fn collect_and_send(&self) -> Result<()> {
        // Collect metrics
        let snapshot = self.collector.collect_snapshot().await?;

        // Send with retry logic
        self.sender.send_with_retry(&snapshot, 3).await?;

        Ok(())
    }

    /// Run a single collection and send cycle (useful for testing)
    #[allow(dead_code)]
    pub async fn run_once(&self) -> Result<()> {
        info!("Running single collection cycle");
        self.collect_and_send().await
    }
}
