# 🍓 rs_raspi_web

> A beautiful, lightweight Rust web application optimized for 64-bit Raspberry Pi devices with Korean language support.

<div align="center">

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![Raspberry Pi](https://img.shields.io/badge/-RaspberryPi-C51A4A?style=for-the-badge&logo=Raspberry-Pi)
![Linux](https://img.shields.io/badge/Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust Version](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![Architecture](https://img.shields.io/badge/arch-ARM64-blue.svg)](https://en.wikipedia.org/wiki/ARM64)

</div>

## ✨ Features

- 🎨 **Beautiful Korean Interface** - Stunning gradient design with real-time clock
- 🚀 **High Performance** - Built with Rust and Axum for maximum efficiency  
- 📱 **Responsive Design** - Perfect on mobile and desktop devices
- 🌐 **Network Accessible** - Binds to 0.0.0.0:3000 for external access
- 🔧 **Easy Deployment** - Cross-compile from macOS/Linux or build directly on Pi
- 📊 **System Monitoring** - Real-time system status and information
- 🛡️ **ARM64 Optimized** - Native performance on modern Raspberry Pi models
- 💾 **Minimal Resources** - Only ~2-3MB memory usage

## 🎯 Supported Devices

This application is optimized for 64-bit ARM (AArch64) architecture:

- **Raspberry Pi 3** (with 64-bit OS)
- **Raspberry Pi 4** 
- **Raspberry Pi 5**
- **Raspberry Pi Zero 2 W**

## 🚀 Quick Start

### Option 1: Automated Build and Deploy

```bash
# 1. Clone the repository
git clone https://github.com/USERNAME/rs_raspi_web.git
cd rs_raspi_web

# 2. Build for Raspberry Pi
./scripts/build_for_pi.sh

# 3. Deploy to Raspberry Pi
./scripts/deploy_to_pi.sh [username] [pi_ip]

# Example:
./scripts/deploy_to_pi.sh pi 192.168.1.100
```

### Option 2: Manual Build and Deploy

```bash
# 1. Install ARM64 target
rustup target add aarch64-unknown-linux-gnu

# 2. Build for Raspberry Pi
cargo build --release --target aarch64-unknown-linux-gnu

# 3. Copy to Raspberry Pi
scp target/aarch64-unknown-linux-gnu/release/rs_raspi_web pi@<PI_IP>:~/

# 4. Run on Raspberry Pi
ssh pi@<PI_IP>
chmod +x rs_raspi_web
./rs_raspi_web
```

### Option 3: Build Directly on Raspberry Pi

```bash
# 1. Install Rust on Raspberry Pi
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# 2. Copy source code and build
scp -r . pi@<PI_IP>:~/rs_raspi_web
ssh pi@<PI_IP>
cd rs_raspi_web
cargo build --release
./target/release/rs_raspi_web
```

## 🌐 Access Your Application

Once running, access your web application at:

- **Main Page**: `http://<PI_IP>:3000`
- **API Test**: `http://<PI_IP>:3000/api/hello`  
- **System Status**: `http://<PI_IP>:3000/status`

## 🏗️ Architecture

```mermaid
graph TB
    A[Client Browser] --> B[Axum Web Server]
    B --> C[Korean Hello World UI]
    B --> D[JSON API Endpoints]
    B --> E[System Status Monitor]
    C --> F[Real-time Clock]
    D --> G[Hello API Response]
    E --> H[System Information]
```

## 🔧 Tech Stack

- **Language**: Rust 2021 Edition
- **Web Framework**: [Axum](https://github.com/tokio-rs/axum) 0.8.4
- **Async Runtime**: [Tokio](https://tokio.rs/)
- **HTTP Server**: [Hyper](https://hyper.rs/)
- **Static File Serving**: Tower-HTTP
- **Target Architecture**: AArch64 (ARM64)

## 📊 Performance

- **Memory Usage**: ~2-3MB
- **CPU Usage**: Near 0% when idle
- **Startup Time**: <1 second
- **Binary Size**: ~2.3MB (optimized)
- **Network Throughput**: Excellent for IoT applications

## 🔍 API Reference

### GET `/`
Main \"Hello World\" page with Korean interface and real-time features

### GET `/api/hello`
```json
{
  \"message\": \"Hello from Raspberry Pi!\",
  \"status\": \"success\",
  \"server\": \"Rust Axum\",
  \"korean_message\": \"라즈베리파이에서 안녕하세요!\",
  \"project\": \"rs_raspi_web\"
}
```

### GET `/status`
Comprehensive system status page with monitoring information

## ⚙️ Configuration

### Change Port
Edit `src/main.rs`:
```rust
let addr = SocketAddr::from(([0, 0, 0, 0], 8080)); // Change from 3000 to 8080
```

### Auto-Start on Boot
```bash
sudo tee /etc/systemd/system/rs_raspi_web.service > /dev/null <<EOF
[Unit]
Description=rs_raspi_web - Raspberry Pi Web Application
After=network.target

[Service]
Type=simple
User=pi
WorkingDirectory=/home/pi
ExecStart=/home/pi/rs_raspi_web
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
EOF

sudo systemctl enable rs_raspi_web.service
sudo systemctl start rs_raspi_web.service
```

## 🛠️ Development

### Prerequisites
- Rust 1.70 or later
- ARM64 cross-compilation toolchain (for cross-compiling)

### Local Development
```bash
# Run locally for testing
cargo run

# Build release version
cargo build --release

# Cross-compile for Raspberry Pi
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```

### Project Structure
```
rs_raspi_web/
├── src/
│   └── main.rs              # Main application code
├── scripts/
│   ├── build_for_pi.sh      # Cross-compilation script
│   └── deploy_to_pi.sh      # Deployment script
├── docs/
│   └── README.md            # Additional documentation
├── .cargo/
│   └── config.toml          # Cross-compilation config
├── .github/
│   └── workflows/           # GitHub Actions
├── Cargo.toml               # Project configuration
└── README.md                # This file
```

## 🤝 Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built with [Rust](https://www.rust-lang.org/) and [Axum](https://github.com/tokio-rs/axum)
- Optimized for [Raspberry Pi](https://www.raspberrypi.org/) ARM64 architecture
- Korean language interface for international accessibility

---

<div align=\"center\">

**Made with ❤️ using Rust and Axum for Raspberry Pi**

[⭐ Star this project](https://github.com/USERNAME/rs_raspi_web) if you find it useful!

</div>