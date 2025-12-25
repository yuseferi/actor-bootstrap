# 🌐 Network Connectivity Monitor

A cross-platform GUI application built with Rust that monitors network connectivity by pinging 1.1.1.1 (Cloudflare DNS) and logs the response times.

## Features

- **Real-time Monitoring**: Continuously pings 1.1.1.1 every second
- **Visual Feedback**: Clean GUI with status indicators and color-coded results
- **Statistics Dashboard**: View success rate, average latency, and connection statistics
- **Log History**: Displays the most recent 100 ping results with timestamps
- **Cross-platform**: Works on Windows, macOS, and Linux

## Screenshots

The application displays:
- Current monitoring status (Running/Stopped)
- Control buttons (Start, Stop, Clear)
- Real-time statistics including:
  - Total pings sent
  - Successful/failed ping count
  - Success rate percentage
  - Average latency
- Scrollable log of recent ping results with timestamps

## Requirements

### System Requirements

- **Rust**: Version 1.70 or higher
- **Operating System**: Windows, macOS, or Linux

### Permissions

On Linux and macOS, ICMP ping requires elevated privileges. You have two options:

**Option 1: Run with sudo (recommended for testing)**
```bash
sudo cargo run --release
```

**Option 2: Set capabilities on the binary (Linux only)**
```bash
cargo build --release
sudo setcap cap_net_raw+ep target/release/ping-monitor
./target/release/ping-monitor
```

On Windows, running as Administrator may be required depending on your system configuration.

## Installation

### Clone and Build

```bash
# Navigate to the ping-monitor-rust directory
cd ping-monitor-rust

# Build the project
cargo build --release

# Run the application
cargo run --release
```

### Dependencies

The project uses the following main dependencies:

- **eframe/egui**: Cross-platform GUI framework
- **surge-ping**: ICMP ping implementation
- **tokio**: Async runtime for handling ping operations
- **chrono**: Date and time handling for timestamps

All dependencies will be automatically downloaded and compiled by Cargo.

## Usage

1. **Start the Application**
   ```bash
   cargo run --release
   ```

2. **Begin Monitoring**
   - Click the "▶ Start Monitoring" button
   - The application will begin pinging 1.1.1.1 every second
   - Results will appear in the log below

3. **View Statistics**
   - Monitor the statistics panel for real-time metrics
   - Successful pings show latency in milliseconds
   - Failed pings display error messages

4. **Control Monitoring**
   - **Stop**: Click "⏹ Stop Monitoring" to pause pinging
   - **Clear**: Click "🗑 Clear Log" to clear all results and reset statistics

## Technical Details

### Architecture

- **GUI Framework**: Built with egui/eframe for native performance and cross-platform compatibility
- **Async Operations**: Uses Tokio runtime for non-blocking ping operations
- **Thread Safety**: Employs Arc<Mutex<T>> for safe concurrent access to shared state
- **ICMP Protocol**: Implements raw ICMP ping using surge-ping library

### Target

- **Default Target**: 1.1.1.1 (Cloudflare DNS)
- **Ping Interval**: 1 second
- **Results Buffer**: Keeps the most recent 100 ping results

### Performance

- Optimized release builds with LTO (Link Time Optimization)
- Minimal CPU usage during monitoring
- Low memory footprint
- Efficient GUI rendering with egui

## Troubleshooting

### Permission Denied Errors

If you encounter "Operation not permitted" or similar errors:

1. **Linux/macOS**: Run with `sudo` or set capabilities (see Requirements section)
2. **Windows**: Run as Administrator

### Build Errors

If you encounter build errors:

```bash
# Update Rust toolchain
rustup update

# Clean and rebuild
cargo clean
cargo build --release
```

### Network Errors

If pings consistently fail:
- Check your internet connection
- Verify firewall settings allow ICMP traffic
- Ensure 1.1.1.1 is accessible from your network

## Configuration

To modify the target IP or ping interval, edit the constants in [`src/main.rs`](src/main.rs:8):

```rust
const TARGET_IP: &str = "1.1.1.1";
const PING_INTERVAL: Duration = Duration::from_secs(1);
```

## Building for Distribution

### Optimized Release Build

```bash
cargo build --release
```

The binary will be available at `target/release/ping-monitor` (or `ping-monitor.exe` on Windows).

### Cross-compilation

For cross-platform builds, you can use tools like:
- `cross`: Cross-compilation made easy
- Platform-specific toolchains

## License

This project is licensed under the Apache License 2.0 - see the [LICENSE](../LICENSE) file for details.

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

## Related Projects

This application is part of the [Actor Bootstrap](https://github.com/actorapp/actor-bootstrap) repository, which provides templates for building applications with the Actor platform.

## Acknowledgments

- Built with [egui](https://github.com/emilk/egui) - an easy-to-use immediate mode GUI library
- Uses [surge-ping](https://github.com/kolapapa/surge-ping) for ICMP ping implementation
- Powered by [Tokio](https://tokio.rs/) async runtime
