# Live source and artifact baseline

2026-12-01, feat/const-data, HEAD d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8.
Existing debug binary reports built 2026-12-01T07:11:02Z, live Universe.

- Artifact-backed minimal package check: exit 4, `error[artifact.limit.exceeded]: unsupported semantic world schema`. See semantic-probes-latest.txt (includes artifact SHA-256). No iterator source was checked.
- `target/debug/telos dev check --source 'let value: Int = 1' --plain`: still running at elapsed 2:23 with 100% CPU and no diagnostic/result; terminated only the owned probe process. Not a semantic rejection; no claim of a hang or completed bootstrap.
- `target/debug/telos verify artifacts/universe.telosc --plain`: container valid, 7 sections; external authorization not checked. Container validity does not prove semantic schema compatibility.
- Installed `~/.local/bin/telos` wrapper reports release binary missing. No replacement binary was built to avoid interfering with active compiler work.

Next: use a mutually compatible compiler and Universe artifact, re-run `scripts/run-semantic-probes.sh`, review actual diagnostics. Do not downgrade artifact schema, bypass evidence or change unrelated code to get a green baseline.
