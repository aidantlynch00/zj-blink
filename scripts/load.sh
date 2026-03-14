#!/bin/sh
# This script builds the zellij plugin and loads it in zellij, skipping the
# plugin cache, for the purpose of development. This script is meant to be run
# from the project root.
set -e

if [ -n "$1" ] && [ "$1" = "release" ]; then
    cargo build --release --features tracing
    zellij plugin --skip-plugin-cache -- file:target/wasm32-wasip1/release/zj-blink.wasm
else
    cargo build --features tracing
    zellij plugin --skip-plugin-cache -- file:target/wasm32-wasip1/debug/zj-blink.wasm
fi
