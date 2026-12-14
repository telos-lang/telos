# Gap between diagnostics and hint refresh

Date: 2026-12-14

The direct LSP driver timestamps server messages with one monotonic client
clock. For each edit, this report measures the interval from the last
`textDocument/publishDiagnostics` message received before
`workspace/inlayHint/refresh` to receipt of that refresh. It excludes the time
from snapshot commit to the final diagnostic and does not measure editor paint.

## Paired release candidate

The release comparison candidate was `ac576c51af5e2f9e5d46a708f16a9955ccd5c84452cf3c12b722c8b8e566876f`.
Each fixture contributed 30 warm edits, 15 in each of two candidate sessions.
The first edit after open was excluded, matching the release latency report.

| Fixture | Samples | Median (ms) | P95 (ms) | Maximum (ms) |
| --- | ---: | ---: | ---: | ---: |
| Leaf | 30 | 0.031 | 0.111 | 2.416 |
| 64 siblings | 30 | 0.031 | 0.108 | 0.113 |
| Rational | 30 | 0.034 | 0.069 | 0.085 |
| Semver | 30 | 0.030 | 0.093 | 0.107 |

The 2.416 ms maximum was one leaf sample. The other 119 samples were at or
below 0.113 ms.

## Current candidate confirmation

After the provider-identity correction, candidate
`44cba19743d0101ad3bcdbfbc6ae6a6e894139c5b20b8a7253ff8554a4ca65e4` completed
one open, 16 edits and one burst sample. All 18 returned the expected
alternating `Int` and `Bool` labels. The 15 warm edits had a
last-diagnostic-to-refresh gap of 0.029 ms at the median and 0.043 ms at the
P95 and maximum. Raw samples are in
[`provider-fix-package-pilots/leaf.json`](provider-fix-package-pilots/leaf.json).

## Diagnostic fan-out

A temporary package fixture opened one provider and zero, four or nineteen
consumers. The consumers each returned `Int` from the provider. The edit changed
the provider method's return type to `String`, preserving all imports while
changing the consumers' formal diagnostics. Exact source checks passed before
and after the edit in every case.

| Open documents | Consumer diagnostic items | Change to refresh (ms) | First consumer diagnostic to final diagnostic (ms) | Final diagnostic to refresh (ms) |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0 | 158.830 | — | 0.074 |
| 5 | 4 | 165.914 | 0.058 | 0.009 |
| 20 | 95 | 214.046 | 1.000 | 0.009 |

The five-document case sent diagnostics to four consumers. The twenty-document
case sent five `type.return.mismatch` diagnostics to each of nineteen
consumers. The table uses one run per document count, so it is a timing probe,
not a latency distribution. The current candidate is
`44cba19743d0101ad3bcdbfbc6ae6a6e894139c5b20b8a7253ff8554a4ca65e4`; the raw
events and generated source hashes are in
[`provider-fix-package-pilots/diagnostics-fanout-type-change-candidate.json`](provider-fix-package-pilots/diagnostics-fanout-type-change-candidate.json).

An earlier fixture removed the imported `Provider` declaration. Both the
preserved release control and the current candidate then reported
`Semantic(Blocked(SuppressedDependency))` and produced no refresh. Those runs
are retained in
[`diagnostics-fanout-control.json`](provider-fix-package-pilots/diagnostics-fanout-control.json),
[`diagnostics-fanout-unresolved-imports.json`](provider-fix-package-pilots/diagnostics-fanout-unresolved-imports.json)
and use the same release candidate and control hashes recorded in the release
report. That fixture was excluded from timing; the signature-change fixture
keeps imports resolved and exercises the diagnostic fan-out path.

## Interpretation

For one, five and twenty open documents, the refresh arrived within 0.074 ms of
the final diagnostics message. At twenty documents, diagnostics for the
nineteen consumers spanned 1.000 ms. This shows little time available to save
by moving refresh ahead of the diagnostic loop in this fixture. The trace does
not timestamp snapshot commit directly, and it does not measure editor paint.
No refresh-order change is supported by these measurements.
