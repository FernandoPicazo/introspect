use askama::Template;
use axum::{
    extract::{Json, State},
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, Level};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MemoryMetrics {
    timestamp: String,
    total_memory: u64,
    used_memory: u64,
    available_memory: u64,
    total_swap: u64,
    used_swap: u64,
    memory_usage_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct NetworkMetrics {
    timestamp: String,
    interface_name: String,
    bytes_received: u64,
    bytes_transmitted: u64,
    packets_received: u64,
    packets_transmitted: u64,
    errors_on_received: u64,
    errors_on_transmitted: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProcessMetrics {
    timestamp: String,
    pid: u32,
    name: String,
    cpu_usage: f32,
    memory_usage: u64,
    virtual_memory: u64,
    status: String,
    disk_read_bytes: u64,
    disk_written_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LoadAverage {
    one_minute: f64,
    five_minutes: f64,
    fifteen_minutes: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SystemSnapshot {
    timestamp: String,
    hostname: String,
    cpu_count: usize,
    memory: MemoryMetrics,
    networks: Vec<NetworkMetrics>,
    processes: Vec<ProcessMetrics>,
    load_average: LoadAverage,
}

#[derive(Clone)]
struct AppState {
    latest_snapshot: Arc<RwLock<Option<SystemSnapshot>>>,
    total_snapshots: Arc<RwLock<usize>>,
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    latest_snapshot: Option<SystemSnapshot>,
    total_snapshots: usize,
}

mod filters {
    pub fn format_bytes(bytes: &u64) -> askama::Result<String> {
        const KB: u64 = 1024;
        const MB: u64 = KB * 1024;
        const GB: u64 = MB * 1024;
        const TB: u64 = GB * 1024;

        let result = if *bytes >= TB {
            format!("{:.2} TB", *bytes as f64 / TB as f64)
        } else if *bytes >= GB {
            format!("{:.2} GB", *bytes as f64 / GB as f64)
        } else if *bytes >= MB {
            format!("{:.2} MB", *bytes as f64 / MB as f64)
        } else if *bytes >= KB {
            format!("{:.2} KB", *bytes as f64 / KB as f64)
        } else {
            format!("{} B", bytes)
        };
        
        Ok(result)
    }

    pub fn format_number(num: &u64) -> askama::Result<String> {
        let s = num.to_string();
        let mut result = String::new();
        let chars: Vec<char> = s.chars().collect();
        
        for (i, c) in chars.iter().enumerate() {
            if i > 0 && (chars.len() - i) % 3 == 0 {
                result.push(',');
            }
            result.push(*c);
        }
        
        Ok(result)
    }

    pub fn round(value: &f32, precision: usize) -> askama::Result<String> {
        Ok(format!("{:.precision$}", value, precision = precision))
    }
    
    pub fn round_f64(value: &f64, precision: usize) -> askama::Result<String> {
        Ok(format!("{:.precision$}", value, precision = precision))
    }
}

async fn receive_metrics(
    State(state): State<AppState>,
    Json(payload): Json<SystemSnapshot>,
) -> impl IntoResponse {
    info!("═══════════════════════════════════════════════════");
    info!("Received metrics from: {}", payload.hostname);
    info!("Timestamp: {}", payload.timestamp);
    info!("CPU Count: {}", payload.cpu_count);
    info!("Processes: {}", payload.processes.len());
    info!("Network Interfaces: {}", payload.networks.len());
    info!(
        "Memory: {:.1}% used ({} MB / {} MB)",
        payload.memory.memory_usage_percent,
        payload.memory.used_memory / 1024 / 1024,
        payload.memory.total_memory / 1024 / 1024
    );

    if !payload.processes.is_empty() {
        info!("Top 5 processes:");
        for (i, proc) in payload.processes.iter().take(5).enumerate() {
            info!(
                "  {}. {} (PID {}) - CPU: {:.1}%, Mem: {} MB",
                i + 1,
                proc.name,
                proc.pid,
                proc.cpu_usage,
                proc.memory_usage / 1024 / 1024
            );
        }
    }

    info!("═══════════════════════════════════════════════════");

    // Store the latest snapshot
    {
        let mut snapshot = state.latest_snapshot.write().await;
        *snapshot = Some(payload);
    }

    // Increment total count
    {
        let mut total = state.total_snapshots.write().await;
        *total += 1;
    }

    "OK"
}

async fn show_dashboard(State(state): State<AppState>) -> impl IntoResponse {
    let latest_snapshot = state.latest_snapshot.read().await.clone();
    let total_snapshots = *state.total_snapshots.read().await;

    let template = DashboardTemplate {
        latest_snapshot,
        total_snapshots,
    };

    Html(template.render().unwrap())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    let state = AppState {
        latest_snapshot: Arc::new(RwLock::new(None)),
        total_snapshots: Arc::new(RwLock::new(0)),
    };

    let app = Router::new()
        .route("/", get(show_dashboard))
        .route("/metrics", post(receive_metrics))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    info!("Test server listening on http://{}", addr);
    info!("Dashboard available at http://{}/", addr);
    info!("Metrics endpoint at http://{}/metrics", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
