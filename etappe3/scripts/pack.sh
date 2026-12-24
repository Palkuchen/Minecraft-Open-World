#!/usr/bin/env bash
# Packs everything friends.sh needs, so that the target computer neither builds nor needs Git.
# usage: pack.sh OUTPUT.tar.gz
source "$(dirname "${BASH_SOURCE[0]}")/world.sh"

readonly OUTPUT="$(realpath "${1:?usage: pack.sh OUTPUT.tar.gz}")"
readonly NAME=freunde-linux
readonly FILES=(
    etappe1/portal/scripts/common.sh
    etappe1/portal/versions.env
    etappe1/portal/config/pack.mcmeta
    etappe1/portal/config/overworld.json
    etappe3/scripts/world.sh
    etappe3/scripts/friends.sh
    etappe3/config/friends.toml
)

require_programs
staging="$(mktemp -d)"
trap 'rm -rf "$staging"' EXIT
mkdir "$staging/$NAME"
(cd "$REPO_DIR" && cp --parents "${FILES[@]}" "$staging/$NAME")
cp "$PUMPKIN" "$staging/$NAME/pumpkin"
cp "$PLUGIN" "$staging/$NAME/combat_plugin.wasm"
cat > "$staging/$NAME/friends.sh" <<'LAUNCHER'
#!/usr/bin/env bash
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export PUMPKIN="$here/pumpkin" PLUGIN="$here/combat_plugin.wasm" RUNTIME_DIR="$here/daten"
exec "$here/etappe3/scripts/friends.sh" "$@"
LAUNCHER
chmod +x "$staging/$NAME/friends.sh"
tar --owner=0 --group=0 -czf "$OUTPUT" -C "$staging" "$NAME"
echo "$OUTPUT"
