use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents system-wide memory metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryMetrics {
    pub timestamp: DateTime<Utc>,
    pub total_memory: u64,
    pub used_memory: u64,
    pub available_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64,
    pub memory_usage_percent: f32,
}

/// Represents network interface metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkMetrics {
    pub timestamp: DateTime<Utc>,
    pub interface_name: String,
    pub bytes_received: u64,
    pub bytes_transmitted: u64,
    pub packets_received: u64,
    pub packets_transmitted: u64,
    pub errors_on_received: u64,
    pub errors_on_transmitted: u64,
}

/// Represents individual process metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessMetrics {
    pub timestamp: DateTime<Utc>,
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_usage: u64,
    pub virtual_memory: u64,
    pub status: String,
    pub disk_read_bytes: u64,
    pub disk_written_bytes: u64,
}

/// Aggregate system metrics snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub timestamp: DateTime<Utc>,
    pub hostname: String,
    pub memory: MemoryMetrics,
    pub networks: Vec<NetworkMetrics>,
    pub processes: Vec<ProcessMetrics>,
    pub cpu_count: usize,
    pub load_average: LoadAverage,
}

/// System load average
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadAverage {
    pub one_minute: f64,
    pub five_minutes: f64,
    pub fifteen_minutes: f64,
}

impl SystemSnapshot {
    #[allow(dead_code)]
    pub fn new(hostname: String) -> Self {
        Self {
            timestamp: Utc::now(),
            hostname,
            memory: MemoryMetrics {
                timestamp: Utc::now(),
                total_memory: 0,
                used_memory: 0,
                available_memory: 0,
                total_swap: 0,
                used_swap: 0,
                memory_usage_percent: 0.0,
            },
            networks: Vec::new(),
            processes: Vec::new(),
            cpu_count: 0,
            load_average: LoadAverage {
                one_minute: 0.0,
                five_minutes: 0.0,
                fifteen_minutes: 0.0,
            },
        }
    }
}
