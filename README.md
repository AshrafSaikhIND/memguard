# memguard-runtime

A memory-aware runtime and shared model server supervisor for macOS (Apple Silicon), wrapping `llama-server` with real-time memory telemetry, lifecycle management, and pressure-spike benchmarking.

## Overview

Running local LLMs alongside everyday workloads on unified-memory machines requires active awareness of system memory pressure and process physical footprint. `memguard-runtime` monitors macOS memory telemetry and manages the `llama-server` process lifecycle to prevent swap thrashing and out-of-memory kills.

## Architecture

This repository is structured as a Cargo workspace:

```text
memguard-runtime/
├── Cargo.toml                  # Workspace configuration
├── crates/
│   ├── memguard-probe/         # macOS memory telemetry (proc_pid_rusage, sysctlbyname)
│   └── memguard-supervisor/    # llama-server lifecycle, IPC, and signal handling
└── bench/                      # Memory pressure spikes and latency benchmarks
```

### Workspace Crates

- **`memguard-probe`**: Collects system memory pressure levels and per-process physical memory footprint (`ri_phys_footprint`) using native macOS system calls.
- **`memguard-supervisor`**: Manages spawning, health monitoring, graceful shutdown, and memory-guarded throttling/restarts for `llama-server`.
- **`bench`**: Reproduces memory pressure spikes and measures inference latency and recovery behavior under load.

## Prerequisites

- **OS**: macOS (Apple Silicon recommended)
- **Toolchain**: Rust (`edition = "2024"`) via [rustup](https://rustup.rs/)
- **Inference Backend**: `llama-server` (`llama.cpp`) available on your `PATH` or configured via environment variables

## Quick Start

Check and build all workspace members:

```bash
cargo check --workspace --all-targets
cargo build --release --workspace
```

Run tests and lints:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
```

Run the supervisor:

```bash
cargo run -p memguard-supervisor
```

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
