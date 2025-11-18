use crate::metrics::{
    LoadAverage, MemoryMetrics, NetworkMetrics, ProcessMetrics, SystemSnapshot,
};
use anyhow::Result;
use chrono::Utc;
use std::sync::Arc;
use sysinfo::{Networks, ProcessRefreshKind, System};
use tokio::sync::Mutex;
use tracing::{debug, info};

/// Multi-threaded system metrics collector
pub struct MetricsCollector {
    system: Arc<Mutex<System>>,
    networks: Arc<Mutex<Networks>>,
    hostname: String,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let hostname = System::host_name().unwrap_or_else(|| "unknown".to_string());
        
        Self {
            system: Arc::new(Mutex::new(System::new())),
            networks: Arc::new(Mutex::new(Networks::new_with_refreshed_list())),
            hostname,
        }
    }

    /// Collect all system metrics concurrently
    pub async fn collect_snapshot(&self) -> Result<SystemSnapshot> {
        info!("Starting metrics collection");

        // Spawn concurrent collection tasks
        let memory_task = self.collect_memory_metrics();
        let network_task = self.collect_network_metrics();
        let process_task = self.collect_process_metrics();
        let cpu_task = self.collect_cpu_info();
        let load_task = self.collect_load_average();

        // Wait for all collections to complete
        let (memory, networks, processes, cpu_count, load_average) = tokio::join!(
            memory_task,
            network_task,
            process_task,
            cpu_task,
            load_task
        );

        let snapshot = SystemSnapshot {
            timestamp: Utc::now(),
            hostname: self.hostname.clone(),
            memory: memory?,
            networks: networks?,
            processes: processes?,
            cpu_count: cpu_count?,
            load_average: load_average?,
        };

        info!(
            "Collected metrics: {} processes, {} network interfaces",
            snapshot.processes.len(),
            snapshot.networks.len()
        );

        Ok(snapshot)
    }

    async fn collect_memory_metrics(&self) -> Result<MemoryMetrics> {
        let system = self.system.clone();
        
        tokio::task::spawn_blocking(move || {
            let mut sys = system.blocking_lock();
            sys.refresh_memory();

            let total = sys.total_memory();
            let used = sys.used_memory();
            let available = sys.available_memory();
            let usage_percent = if total > 0 {
                (used as f32 / total as f32) * 100.0
            } else {
                0.0
            };

            debug!(
                "Memory: {:.2}% used ({} MB / {} MB)",
                usage_percent,
                used / 1024 / 1024,
                total / 1024 / 1024
            );

            MemoryMetrics {
                timestamp: Utc::now(),
                total_memory: total,
                used_memory: used,
                available_memory: available,
                total_swap: sys.total_swap(),
                used_swap: sys.used_swap(),
                memory_usage_percent: usage_percent,
            }
        })
        .await
        .map_err(|e| anyhow::anyhow!("Failed to collect memory metrics: {}", e))
    }

    async fn collect_network_metrics(&self) -> Result<Vec<NetworkMetrics>> {
        let networks = self.networks.clone();
        
        tokio::task::spawn_blocking(move || {
            let mut nets = networks.blocking_lock();
            nets.refresh();

            let metrics: Vec<NetworkMetrics> = nets
                .iter()
                .map(|(interface_name, data)| {
                    debug!(
                        "Network {}: RX {} bytes, TX {} bytes",
                        interface_name,
                        data.received(),
                        data.transmitted()
                    );

                    NetworkMetrics {
                        timestamp: Utc::now(),
                        interface_name: interface_name.clone(),
                        bytes_received: data.received(),
                        bytes_transmitted: data.transmitted(),
                        packets_received: data.packets_received(),
                        packets_transmitted: data.packets_transmitted(),
                        errors_on_received: data.errors_on_received(),
                        errors_on_transmitted: data.errors_on_transmitted(),
                    }
                })
                .collect();

            metrics
        })
        .await
        .map_err(|e| anyhow::anyhow!("Failed to collect network metrics: {}", e))
    }

    async fn collect_process_metrics(&self) -> Result<Vec<ProcessMetrics>> {
        let system = self.system.clone();
        
        tokio::task::spawn_blocking(move || {
            let mut sys = system.blocking_lock();
            // Only refresh CPU and memory - much lighter than everything()
            sys.refresh_processes_specifics(
                ProcessRefreshKind::new()
                    .with_cpu()
                    .with_memory()
                    .with_disk_usage(),
            );

            let mut metrics: Vec<ProcessMetrics> = sys
                .processes()
                .iter()
                .map(|(pid, process)| {
                    ProcessMetrics {
                        timestamp: Utc::now(),
                        pid: pid.as_u32(),
                        name: process.name().to_string(),
                        cpu_usage: process.cpu_usage(),
                        memory_usage: process.memory(),
                        virtual_memory: process.virtual_memory(),
                        status: format!("{:?}", process.status()),
                        disk_read_bytes: process.disk_usage().read_bytes,
                        disk_written_bytes: process.disk_usage().written_bytes,
                    }
                })
                .collect();

            // Sort by CPU usage and take top processes
            metrics.sort_by(|a, b| {
                b.cpu_usage
                    .partial_cmp(&a.cpu_usage)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

            // Limit to top 50 processes to avoid excessive data
            metrics.truncate(50);

            debug!("Collected {} process metrics", metrics.len());

            metrics
        })
        .await
        .map_err(|e| anyhow::anyhow!("Failed to collect process metrics: {}", e))
    }

    async fn collect_cpu_info(&self) -> Result<usize> {
        let system = self.system.clone();
        
        tokio::task::spawn_blocking(move || {
            let sys = system.blocking_lock();
            sys.cpus().len()
        })
        .await
        .map_err(|e| anyhow::anyhow!("Failed to collect CPU info: {}", e))
    }

    async fn collect_load_average(&self) -> Result<LoadAverage> {
        tokio::task::spawn_blocking(|| {
            let load = System::load_average();
            debug!(
                "Load average: {:.2}, {:.2}, {:.2}",
                load.one, load.five, load.fifteen
            );

            LoadAverage {
                one_minute: load.one,
                five_minutes: load.five,
                fifteen_minutes: load.fifteen,
            }
        })
        .await
        .map_err(|e| anyhow::anyhow!("Failed to collect load average: {}", e))
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}
