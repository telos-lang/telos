#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../../../../.." && pwd)"
cd "$ROOT"
echo "timestamp_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "root=$ROOT"
echo "branch=$(git branch --show-current)"
echo "head=$(git rev-parse HEAD)"
echo "upstream=$(git rev-parse --abbrev-ref --symbolic-full-name '@{upstream}' 2>/dev/null || echo unavailable)"
echo "upstream_head=$(git rev-parse --verify '@{upstream}' 2>/dev/null || echo unavailable)"
echo "rustc=$(rustc --version 2>/dev/null || echo unavailable)"
echo "telos=$(target/debug/telos --version 2>/dev/null | head -1 || echo unavailable)"
echo
echo "[git-status-summary]"
git status --short | awk '{ c[substr($0,1,2)]++ } END { for (k in c) printf "%s %d\n", k, c[k] }' | sort
echo
echo "[relevant-recent-commits]"
git log --oneline -15 -- packages/universe/src/collection telos-core/src/primitive telos-core/src/heap docs/spec/lang/traits docs/spec/lang/dispatch/worlds.md
echo
echo "[available-binaries]"
for p in target/debug/telos target/debug/telos-perf artifacts/universe.telosc; do
  if [[ -e "$p" ]]; then ls -lh "$p"; else echo "missing $p"; fi
done
