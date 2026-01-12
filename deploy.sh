#!/bin/bash

# Deploy script for periodic-file-cleaner

echo "Building static binary with musl..."
cargo build --release --target x86_64-unknown-linux-musl

if [ $? -ne 0 ]; then
    echo "Build failed!"
    echo ""
    echo "If you see a linker error, install musl-gcc:"
    echo "  sudo dnf install musl-gcc"
    exit 1
fi

echo ""
echo "Deploying periodic-file-cleaner to wolfgrid1@regions11.wolfterritories.org..."

scp target/x86_64-unknown-linux-musl/release/periodic-file-cleaner wolfgrid1@regions11.wolfterritories.org:/home/wolfgrid1/assetcache/

if [ $? -eq 0 ]; then
    echo "Deployment successful!"
else
    echo "Deployment failed!"
    exit 1
fi
