#!/usr/bin/env bash
# Builds both binaries, starts the server, runs the client against it, and
# stops the server. Set REPRO_PORT to use a port other than 38917.
set -euo pipefail
cd "$(dirname "$0")"

echo "Building the server (with the \`server\` feature) and the client (without it)..."
cargo build --quiet --bin server --features server
cargo build --quiet --bin client

target/debug/server > target/server.log 2>&1 &
server_pid=$!
trap 'kill "$server_pid" 2>/dev/null || true' EXIT

for _ in $(seq 1 100); do
    grep -q listening target/server.log 2>/dev/null && break
    sleep 0.1
done
if ! grep -q listening target/server.log; then
    echo "The server didn't start (is port ${REPRO_PORT:-38917} in use?):" >&2
    cat target/server.log >&2
    exit 1
fi

echo
target/debug/client
