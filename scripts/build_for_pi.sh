#!/bin/bash

# Cross-compilation script for Raspberry Pi
# Build rs_raspi_web for ARM64 architecture

set -e

echo "🛠️  Building rs_raspi_web for Raspberry Pi..."

# Check if the ARM64 target is installed
if ! rustup target list --installed | grep -q "aarch64-unknown-linux-gnu"; then
    echo "📦 Installing ARM64 target for Raspberry Pi..."
    rustup target add aarch64-unknown-linux-gnu
fi

# Set up cross-compilation environment
export CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc
export CXX_aarch64_unknown_linux_gnu=aarch64-linux-gnu-g++

# Build for Raspberry Pi (ARM64 architecture)
echo "🔨 Cross-compiling for Raspberry Pi (aarch64-unknown-linux-gnu)..."
cargo build --release --target aarch64-unknown-linux-gnu

# Check if build was successful
if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
    echo "📁 Binary location: target/aarch64-unknown-linux-gnu/release/rs_raspi_web"
    echo ""
    echo "📋 Deployment Instructions:"
    echo "1. Copy the binary to your Raspberry Pi:"
    echo "   scp target/aarch64-unknown-linux-gnu/release/rs_raspi_web pi@<PI_IP>:~/"
    echo ""
    echo "2. On the Raspberry Pi, make it executable and run:"
    echo "   chmod +x rs_raspi_web"
    echo "   ./rs_raspi_web"
    echo ""
    echo "3. Access the web application:"
    echo "   Main page: http://<PI_IP>:3000"
    echo "   API test:  http://<PI_IP>:3000/api/hello"
    echo "   Status:    http://<PI_IP>:3000/status"
    echo ""
    echo "💡 Replace <PI_IP> with your Raspberry Pi's actual IP address"
else
    echo "❌ Build failed!"
    echo "💡 Make sure you have the ARM64 cross-compilation toolchain installed:"
    echo "   brew install aarch64-unknown-linux-gnu (macOS)"
    echo "   sudo apt install gcc-aarch64-linux-gnu (Ubuntu/Debian)"
    exit 1
fi