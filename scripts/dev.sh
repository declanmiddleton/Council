#!/bin/bash
set -e

echo "🚀 Council Development Setup"
echo "=============================="

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed. Please install from https://rustup.rs/"
    exit 1
fi

echo "✓ Rust found: $(rustc --version)"

# Build backend
echo ""
echo "📦 Building Rust backend..."
cargo build

# Check if built successfully
if [ $? -eq 0 ]; then
    echo "✓ Backend built successfully"
else
    echo "❌ Backend build failed"
    exit 1
fi

# Start daemon in background
echo ""
echo "🔧 Starting Council daemon..."
./target/debug/council-daemon start &
DAEMON_PID=$!
echo "✓ Daemon started (PID: $DAEMON_PID)"

# Wait for daemon to be ready
echo "⏳ Waiting for daemon to be ready..."
sleep 2

# Check daemon status
if curl -s http://127.0.0.1:50051/api/stats > /dev/null; then
    echo "✓ Daemon is responding"
else
    echo "❌ Daemon is not responding"
    kill $DAEMON_PID 2>/dev/null
    exit 1
fi

# Check if Node.js is installed
if ! command -v npm &> /dev/null; then
    echo "⚠️  Node.js is not installed. Skipping GUI setup."
    echo "   Backend is running on http://127.0.0.1:50051"
    echo ""
    echo "To stop the daemon:"
    echo "  kill $DAEMON_PID"
    exit 0
fi

echo "✓ Node.js found: $(node --version)"

# Setup GUI
if [ ! -d "council-gui/node_modules" ]; then
    echo ""
    echo "📦 Installing GUI dependencies..."
    cd council-gui
    npm install
    cd ..
    echo "✓ GUI dependencies installed"
fi

echo ""
echo "✅ Council is ready!"
echo ""
echo "📊 Dashboard: http://127.0.0.1:3000 (if running GUI)"
echo "🔌 API: http://127.0.0.1:50051"
echo "📡 WebSocket: ws://127.0.0.1:50051/ws"
echo ""
echo "To start the GUI:"
echo "  cd council-gui && npm run dev"
echo ""
echo "To stop the daemon:"
echo "  kill $DAEMON_PID"
echo ""
echo "Happy hacking! 🎯"
