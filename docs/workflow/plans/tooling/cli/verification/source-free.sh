#!/bin/sh
# Run from the workspace root after building archon and telos.
set -eu
bin=${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}/debug
root=$(pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/demo/src" "$work/only"
cp packages/cli/examples/derived-cli/src/.telos packages/cli/examples/derived-cli/src/main.telos "$work/demo/src/"
sed "s|path = \"../..\"|path = \"$root/packages/cli\"|" packages/cli/examples/derived-cli/Archon.toml >"$work/demo/Archon.toml"
"$bin/archon" build --toolchain . --manifest-path "$work/demo/Archon.toml" --offline
cp "$work/demo/.telos/build/debug/derived_cli_demo-0.1.0.telosc" "$work/only/app.telosc"
rm -rf "$work/demo"
cd "$work/only"
"$bin/telos" inspect app.telosc cli >human
grep -q 'CLI Schema (v2)' human
grep -q 'main::AppCmd.Greet' human
"$bin/telos" inspect app.telosc cli --format json >report.json
python3 -c 'import json; r=json.load(open("report.json")); assert r["topic"]=="cli" and r["schema"]=="telos.artifact-inspection/v1"'
for tool in archon telos; do
    for shell in bash zsh fish powershell; do
        "$bin/$tool" cli completions app.telosc --shell "$shell" --target AppCmd >"$tool-$shell"
        grep -q greet "$tool-$shell"
    done
    for fmt in markdown man; do
        "$bin/$tool" cli doc app.telosc --target AppCmd --format "$fmt" >"$tool-$fmt"
        grep -q greet "$tool-$fmt"
    done
    "$bin/$tool" cli diff app.telosc app.telosc --fail-on-breaking >"$tool-diff"
    grep -q 'no CLI schema changes' "$tool-diff"
done
for kind in bash zsh fish powershell markdown man diff; do
    cmp "archon-$kind" "telos-$kind"
done
bash -n telos-bash

# Source-free registered command invocation via prebuilt artifact.
cd "$root"
mkdir -p "$work/reg/src"
cp packages/cli/examples/registered-commands/src/.telos packages/cli/examples/registered-commands/src/handlers.telos packages/cli/examples/registered-commands/src/main.telos "$work/reg/src/"
sed "s|path = \"../..\"|path = \"$root/packages/cli\"|" packages/cli/examples/registered-commands/Archon.toml >"$work/reg/Archon.toml"
"$bin/archon" build --toolchain . --manifest-path "$work/reg/Archon.toml" --offline
cp "$work/reg/.telos/build/debug/registered_commands-0.1.0.telosc" "$work/only/reg.telosc"
if [ ! -f "$root/packages/cli/.telos/build/debug/cli-0.1.0.telosc" ]; then
    "$bin/archon" build --toolchain . --manifest-path "$root/packages/cli/Archon.toml" --offline
fi
cp "$root/packages/cli/.telos/build/debug/cli-0.1.0.telosc" "$work/only/cli.telosc"
rm -rf "$work/reg"
cd "$work/only"
"$bin/telos" run --universe "$root/artifacts/universe.telosc" --with-artifact cli.telosc reg.telosc -- greet --name Telos >reg-out
grep -q 'Hello, Telos' reg-out

# Changed-artifact diff exits non-zero under --fail-on-breaking or reports changes.
"$bin/telos" cli diff app.telosc reg.telosc --format json >diff-cross.json
python3 -c 'import json; r=json.load(open("diff-cross.json")); assert "changes" in r and "breaking_count" in r'
