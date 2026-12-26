#!/usr/bin/env bash
# Builds the worlds of both levels. Existing levels keep their copy until testserver.sh reset.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

# The places in config/level-b.toml belong to this landscape.
SEED=7

work="$(mktemp -d)"
trap 'rm -rf "${work:?}"' EXIT
(cd "$REPO_DIR" && cargo build --release -p landscape -p map-tool)
node "$REPO_DIR/etappe4/faehrlicht/bau/tools/build.js" --world "$work/town"
"$REPO_DIR/target/release/landscape" "$SEED" "$work/landscape"
mkdir -p "$WORLDS_DIR"
for name in town landscape; do
    rm -rf "${WORLDS_DIR:?}/$name"
    "$REPO_DIR/target/release/map-tool" import "$work/$name" "$WORLDS_DIR/$name"
    mkdir -p "$WORLDS_DIR/$name/datapacks"
    cp -r "$REPO_DIR/etappe4/landscape/datapack" "$WORLDS_DIR/$name/datapacks/evening"
done
