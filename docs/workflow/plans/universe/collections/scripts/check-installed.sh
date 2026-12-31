#!/usr/bin/env bash
# Exercise the working Universe, including changes outside the draft overlay.
set -euo pipefail
plan="$(cd "$(dirname "$0")/.." && pwd)"
root="$(cd "$plan/../../../../.." && pwd)"
cd "$root"
telos="${TELOS:-$root/target/debug/telos}"
archon="${ARCHON:-$root/target/debug/archon}"
cache="${COLLECTIONS_CACHE:-$root/target/collections}"
mkdir -p "$cache"
cache="$(cd "$cache" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/installed-collections.XXXXXX")"
trap 'rm -r "$work"' EXIT

export TELOS_UNIVERSE_LIVE_ROOT="$root/packages/universe/src"
export TELOS_UNIVERSE_STATE="$cache/.live-state"
unset TELOS_UNIVERSE_ARTIFACT TELOS_UNIVERSE_ARTIFACT_STRICT
if ! "$telos" --version --verbose | grep -q '^Universe: live$'; then
  echo 'Build telos with TELOS_UNIVERSE_SOURCE=live for the source checks.' >&2
  exit 2
fi

for probe in contracts longest ordered; do
  "$telos" dev run "$plan/probes/$probe" --release --plain
  echo "$probe passed from source"
done

mkdir -p "$work/toolchain/artifacts"
cp "$root/toolchain.toml" "$work/toolchain/"
artifact="$work/toolchain/artifacts/universe.telosc"
"$telos" universe build --state "$TELOS_UNIVERSE_STATE" --output "$artifact" --explain --plain

# Both compilation and execution must use the freshly emitted builtin image.
export TELOS_DENY_SOURCE_BOOTSTRAP=1 TELOS_UNIVERSE_LIVE_ROOT="$work/no-source"
for probe in contracts longest ordered; do
  name="${probe}_probe"
  if [[ "$probe" == contracts ]]; then name=collection_probe; fi
  if [[ "$probe" == ordered ]]; then name=ordered_collection_probe; fi
  "$telos" compile --package-root "$plan/probes/$probe/src" --name "$name" \
    --version 0.1.0 --entry main --universe "$artifact" --state "$cache/$name-state" \
    -o "$work/$name.telosc" --explain --plain
  "$telos" run --universe "$artifact" "$work/$name.telosc" --plain
  echo "$probe passed from artifacts"
done

# Keep the builtin identity. Asking Archon to link the Universe as an ordinary
# library would introduce a second copy of the iteration protocols.
project="$work/consumer"
tests="$project/tests/testing"
mkdir -p "$project/src" "$tests"
touch "$project/src/.telos"
sed 's/^name = "universe"$/name = "collection_tests"/;s/^namespace = "universe"$/namespace = "collection_tests"/' \
  packages/universe/Archon.toml > "$project/Archon.toml"
cp -R packages/universe/tests/testing/{support,collections} "$tests/"
printf 'expose .support\nexpose .collections\n' > "$tests/.telos"
"$archon" test --offline --toolchain "$work/toolchain" --manifest-path "$project/Archon.toml" \
  --test collections --plain | tee "$work/results"
grep -Eq 'collections: [1-9][0-9]* passed, 0 failed, 0 skipped, 0 filtered out' "$work/results"
