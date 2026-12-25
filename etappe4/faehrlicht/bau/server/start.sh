#!/usr/bin/env bash
# Starts the tour. Join 127.0.0.1 with Minecraft 26.4, Ctrl+C stops the server.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
exec ./pumpkin
