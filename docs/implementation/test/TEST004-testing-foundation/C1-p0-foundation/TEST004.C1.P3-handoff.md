# TEST004.C1.P3 Handoff

- Any package with `tests/source/**/fixture.toml` is automatically discovered and run by `archon test` (`--lane source` or default `--lane all`).
- `[[assert]]` in `fixture.toml` is reserved and currently rejected as unsupported in P0.
