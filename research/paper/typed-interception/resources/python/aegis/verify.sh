#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
uv sync --locked --python 3.12
uv run --no-sync ruff check .
uv run --no-sync ruff format --check .
uv run --no-sync python -m aegis
uv run --no-sync pytest -q
uv run --no-sync mypy
uv run --no-sync pyright
uv run --no-sync python tools/verify_typing.py
