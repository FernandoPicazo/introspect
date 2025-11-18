use crate::metrics::SystemSnapshot;
use anyhow::Result;
use reqwest::Client;
use std::time::Duration;
use tracing::{error, info, warn};

/// Telemetry sender for shipping metrics to remote endpoints
pub struct TelemetrySender {
    client: Client,
    endpoint: String,
}

impl TelemetrySender {
    pub fn new(endpoint: String) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;

        info!("Initialized telemetry sender with endpoint: {}", endpoint);

        Ok(Self { client, endpoint })
    }

    /// Send system snapshot to the configured endpoint
    pub async fn send_snapshot(&self, snapshot: &SystemSnapshot) -> Result<()> {
        info!("Sending telemetry snapshot to {}", self.endpoint);

        match self
            .client
            .post(&self.endpoint)
            .json(snapshot)
            .send()
            .await
        {
            Ok(response) => {
                if response.status().is_success() {
                    info!("Successfully sent telemetry (status: {})", response.status());
                    Ok(())
                } else {
                    warn!(
                        "Telemetry endpoint returned non-success status: {}",
                        response.status()
                    );
                    Err(anyhow::anyhow!(
                        "HTTP error: {}",
                        response.status()
                    ))
                }
            }
            Err(e) => {
                error!("Failed to send telemetry: {}", e);
                Err(anyhow::anyhow!("Failed to send telemetry: {}", e))
            }
        }
    }

    /// Send snapshot with retry logic
    pub async fn send_with_retry(
        &self,
        snapshot: &SystemSnapshot,
        max_retries: u32,
    ) -> Result<()> {
        let mut attempts = 0;

        loop {
            match self.send_snapshot(snapshot).await {
                Ok(_) => return Ok(()),
                Err(e) => {
                    attempts += 1;
                    if attempts >= max_retries {
                        error!("Failed to send telemetry after {} attempts", attempts);
                        return Err(e);
                    }

                    let backoff = Duration::from_secs(2u64.pow(attempts));
                    warn!(
                        "Retry {}/{} after {}s due to error: {}",
                        attempts,
                        max_retries,
                        backoff.as_secs(),
                        e
                    );
                    tokio::time::sleep(backoff).await;
                }
            }
        }
    }
}
