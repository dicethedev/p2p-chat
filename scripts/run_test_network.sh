#!/bin/bash
# Example: Start a 5-peer test network

echo "Starting P2P Test Network..."
echo ""

# Build first
echo "Building..."
cargo build --release

echo ""
echo "Starting peers..."
echo ""

# Start bootstrap
echo "Terminal 1: Bootstrap Node (Port 8080)"
echo "Run: cargo run --release -- listen -p 8080 -u Bootstrap"
echo ""

# Instructions for other peers
echo "Open 4 more terminals and run:"
echo ""
echo "Terminal 2: cargo run --release -- listen -p 8081 -u Alice --bootstrap 127.0.0.1:8080"
echo "Terminal 3: cargo run --release -- listen -p 8082 -u Bob --bootstrap 127.0.0.1:8080"
echo "Terminal 4: cargo run --release -- listen -p 8083 -u Carol --bootstrap 127.0.0.1:8080,127.0.0.1:8081"
echo "Terminal 5: cargo run --release -- listen -p 8084 -u Dave --bootstrap 127.0.0.1:8082"
echo ""
echo "Then send messages from any peer - they'll reach everyone!"
echo ""
echo "Commands to try:"
echo "  /peers    - See connected peers"
echo "  /stats    - See network statistics"
echo "  /history  - View message history"
echo "  /help     - See all commands"