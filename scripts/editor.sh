#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

usage() {
  cat <<'USAGE'
Usage: scripts/editor.sh <lane>

Lanes:
  lsp         Run all telos-lsp unit + integration tests
  vstelos   Build telos-lsp, then run VS Code extension-host tests
  all         Run lsp then vstelos
  vsix        Build/package the VS Code extension as an installable VSIX
USAGE
}

lane="${1:-}"
case "$lane" in
  lsp)
    cargo test -p telos-lsp
    ;;
  vstelos)
    cargo build -p telos-lsp
    npm --prefix tools/vstelos test
    ;;
  all)
    cargo test -p telos-lsp
    cargo build -p telos-lsp
    npm --prefix tools/vstelos test
    ;;
  vsix)
    npm --prefix tools/vstelos run vsix
    ;;
  -h|--help|"")
    usage
    ;;
  *)
    echo "unknown editor test lane: $lane" >&2
    usage >&2
    exit 2
    ;;
esac
