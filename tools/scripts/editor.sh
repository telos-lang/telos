#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

usage() {
  cat <<'USAGE'
Usage: scripts/editor.sh <lane>

Lanes:
  lsp         Run all telos-lsp unit + integration tests
  telos-vscode Build telos-lsp, then run VS Code extension-host tests
  all          Run lsp then telos-vscode
  vsix        Build/package the VS Code extension as an installable VSIX
USAGE
}

lane="${1:-}"
case "$lane" in
  lsp)
    cargo test -p telos-lsp
    ;;
  telos-vscode)
    cargo build -p telos-lsp
    npm --prefix tools/telos-vscode test
    ;;
  all)
    cargo test -p telos-lsp
    cargo build -p telos-lsp
    npm --prefix tools/telos-vscode test
    ;;
  vsix)
    npm --prefix tools/telos-vscode run vsix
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
