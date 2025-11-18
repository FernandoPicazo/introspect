# Introspect - System Monitoring Agent

A simple system monitoring agent built in Rust that collects process, network, and memory metrics and sends telemetry to a local endpoint.

## Features

- **Multi-threaded Data Collection**: Concurrent collection of system metrics using Tokio async runtime
- **Comprehensive Metrics**: 
  - Process metrics (CPU, memory, disk I/O)
  - Network interface statistics
  - Memory usage and swap
  - System load averages
- **Structured Logging**: Built-in tracing for debugging and monitoring

## Architecture Overview

### Modules

- **metrics**: Data structures for system metrics with JSON serialization
- **collector**: Multi-threaded metric collection using `sysinfo`
- **telemetry**: HTTP client for sending metrics to endpoints
- **service**: Background service orchestration

### Technologies

- **tokio**: Async runtime for concurrent operations
- **sysinfo**: Cross-platform system information gathering
- **tracing**: Structured logging and instrumentation
- **serde**: Serialization/deserialization
- **reqwest**: HTTP client for telemetry

## Building

```bash
cargo build --release
```

## Running
<!-- Add instructions for running dashboard -->

### Environment Variables

- `TELEMETRY_ENDPOINT`: Endpoint URL for sending metrics (default: `http://localhost:8080/metrics`)
- `COLLECTION_INTERVAL_SECS`: Collection interval in seconds (default: `30`)
- `RUST_LOG`: Log level (default: `introspect=info`)

### Execution

```bash
# With defaults
cargo run --release

# With custom configuration
TELEMETRY_ENDPOINT=http://myserver:9000/api/metrics \
COLLECTION_INTERVAL_SECS=60 \
RUST_LOG=introspect=debug \
cargo run --release
```

## Metrics Format

The agent sends JSON payloads with the following structure:

```json
{
  "timestamp": "2025-11-16T12:00:00Z",
  "hostname": "server-01",
  "cpu_count": 8,
  "load_average": {
    "one_minute": 1.5,
    "five_minutes": 1.8,
    "fifteen_minutes": 2.1
  },
  "memory": {
    "timestamp": "2025-11-16T12:00:00Z",
    "total_memory": 16777216000,
    "used_memory": 8388608000,
    "available_memory": 8388608000,
    "total_swap": 4194304000,
    "used_swap": 0,
    "memory_usage_percent": 50.0
  },
  "networks": [
    {
      "timestamp": "2025-11-16T12:00:00Z",
      "interface_name": "eth0",
      "bytes_received": 1234567890,
      "bytes_transmitted": 987654321,
      "packets_received": 5000000,
      "packets_transmitted": 4000000,
      "errors_on_received": 0,
      "errors_on_transmitted": 0
    }
  ],
  "processes": [
    {
      "timestamp": "2025-11-16T12:00:00Z",
      "pid": 1234,
      "name": "firefox",
      "cpu_usage": 5.5,
      "memory_usage": 524288000,
      "virtual_memory": 1048576000,
      "status": "Running",
      "disk_read_bytes": 10485760,
      "disk_written_bytes": 5242880
    }
  ]
}
```

