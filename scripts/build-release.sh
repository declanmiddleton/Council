#!/bin/bash
set -e

echo "🔨 Building Council Release"
echo "==========================="

# Build backend
echo ""
echo "📦 Building optimized backend..."
cargo build --release

if [ $? -eq 0 ]; then
    echo "✓ Backend built: target/release/council-daemon"
    echo "✓ CLI built: target/release/council"
else
    echo "❌ Backend build failed"
    exit 1
fi

# Build GUI if Node.js is available
if command -v npm &> /dev/null; then
    echo ""
    echo "📦 Building GUI..."
    cd council-gui
    
    # Install dependencies if needed
    if [ ! -d "node_modules" ]; then
        echo "Installing dependencies..."
        npm install
    fi
    
    # Build Next.js
    npm run build
    
    if [ $? -eq 0 ]; then
        echo "✓ GUI built: council-gui/out/"
    else
        echo "❌ GUI build failed"
        exit 1
    fi
    
    cd ..
else
    echo "⚠️  Node.js not found, skipping GUI build"
fi

# Create distribution directory
echo ""
echo "📦 Creating distribution..."
mkdir -p dist/council
cp target/release/council-daemon dist/council/
cp target/release/council dist/council/
cp README.md dist/council/
cp LICENSE dist/council/

# Strip binaries (Linux/macOS)
if command -v strip &> /dev/null; then
    strip dist/council/council-daemon
    strip dist/council/council
    echo "✓ Binaries stripped"
fi

# Get version and platform
VERSION="0.1.0"
PLATFORM=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH=$(uname -m)

# Create archive
cd dist
tar czf "council-v${VERSION}-${PLATFORM}-${ARCH}.tar.gz" council/
cd ..

echo ""
echo "✅ Release built successfully!"
echo ""
echo "📦 Binary: dist/council/"
echo "📦 Archive: dist/council-v${VERSION}-${PLATFORM}-${ARCH}.tar.gz"
echo ""
echo "Size:"
ls -lh target/release/council-daemon | awk '{print "  Backend: " $5}'
ls -lh target/release/council | awk '{print "  CLI: " $5}'
ls -lh dist/*.tar.gz | awk '{print "  Archive: " $5}'
