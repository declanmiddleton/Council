#!/bin/bash
set -e

echo "🔨 Building Council (Pure Rust Native)"
echo "======================================="

# Check Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed. Please install from https://rustup.rs/"
    exit 1
fi

echo "✓ Rust found: $(rustc --version)"

# Build all components
echo ""
echo "📦 Building Council workspace..."
cargo build --release

if [ $? -eq 0 ]; then
    echo "✓ Build successful"
else
    echo "❌ Build failed"
    exit 1
fi

# Show binaries
echo ""
echo "✅ Build complete!"
echo ""
echo "Binaries built:"
ls -lh target/release/council-gui 2>/dev/null | awk '{print "  GUI: " $5 " - target/release/council-gui"}'
ls -lh target/release/council 2>/dev/null | awk '{print "  Launcher: " $5 " - target/release/council"}'

echo ""
echo "To run Council:"
echo "  ./target/release/council-gui"
echo ""
echo "Or use the launcher:"
echo "  ./target/release/council"
