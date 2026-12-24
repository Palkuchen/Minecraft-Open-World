#!/usr/bin/env bash
# Starts the keeper, both levels and the proxy. Returns once all of them accept connections.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

for name in "${SERVICES[@]}"; do
    "$STAGE_DIR/scripts/service.sh" start "$name"
done
echo "Ready on 127.0.0.1:$PROXY_PORT"
