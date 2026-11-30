# ECOM-014 — Negative cases cannot yet produce approved regression results

- Priority: P1
- Status: Verification gate
- Owner area: Verification / harness
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

The harness performs a full positive package check first, so independent negative fixtures are blocked until all positive modules compile. expected-diagnostics.json is empty; candidate mode reports unapproved evidence rather than passing. The current harness matches marker line and reviewed semantic diagnostic code, not exact byte ranges or absence of additional errors. This is intentional incompleteness, not a compiler defect.
Evidence: `verification/run-negative.py`, `verification/expected-diagnostics.json`, `verification/README.md`. Depends on the P0 positive-package gates.

## Minimal probe or reproduction target

```text
python3 examples/ecom/verification/run-negative.py --archon /path/to/archon --toolchain /path/to/toolchain --candidates
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

After baseline success, review semantic codes and exact primary spans for every case; add reviewed expectations and strengthen strict matching to reject unrelated diagnostic cascades where required. For earlier discovery, use disposable isolated positive probes that do not import the full ecom library. Never classify a lexer error, dependency failure or crash as a passing semantic rejection.
