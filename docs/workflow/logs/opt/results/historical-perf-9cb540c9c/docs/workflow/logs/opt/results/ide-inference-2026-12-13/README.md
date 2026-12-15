# IDE inference after a body edit

13 December 2026 · `perf/compiler-optimization` · `2419e4ca65` plus local changes

Start with [the release measurements](07-release-results.md). Warm edits
returned a correct hint in 142 ms on a single method and 251 ms in Semver
at the median. The largest saving came from the wait before semantic work.
The remaining delay is concentrated between the semantic batch starting
and the editor receiving a refresh.

## Reading order

1. [Report evaluation](01-report-evaluation.md) compares the supplied
   nine-package capture with the previous release matrix.
2. [Interactive plan](02-interactive-plan.md) sets out the original
   measurement boundaries and latency goals.
3. [Semantic profile](03-semantic-profile.md) identifies repeated
   signature work on a small local edit.
4. [Package incident](04-package-publication-incident.md) reproduces
   two failures at the module boundary.
5. [Implementation and verification](05-implementation-and-verification.md)
   describes the patch, replay commands and 17 passing focused tests.
6. [Image experiment and next steps](06-image-experiment-and-next-steps.md)
   records the failed constructor experiment and remaining decisions.
7. [Release measurements](07-release-results.md) separate scheduling,
   semantic reuse, warm edits, initial open and rapid input.

## Release evidence

| Build | SHA-256 prefix | Purpose |
|---|---|---|
| [Original](evidence/baseline-build.txt) | `2f99b3431d62` | Before editor changes |
| [Scheduling](evidence/candidate-build.txt) | `bae7c269e2e8` | Shorter wait, syntax ownership and cancellation reporting |
| [Combined](evidence/final-build.txt) | `fda914555be2` | Scheduling plus unchanged signature reuse |

The final release binary is in the compiler-optimization-release target.
The [summary](evidence/summary.txt) contains full hashes. Each comparison
has its own raw JSON under evidence. The initial pilots were excluded.
The first leaf pilot received the expected labels but its client sent an
invalid shutdown parameter. The corrected driver omits that parameter.

The final server still failed to open [Measure](evidence/measure-final.json)
and [Ecom](evidence/ecom-final.json) successfully. Each copy matched its
baseline inventory. Neither returned a current hint within the wait window.
These package failures and the separate debug image assertion remain open.
No compiler or extension setting was changed to hide them.

## Handoff

The editor changes are implemented and focused tested. The full campaign
and workspace release certification remain open. No deployment or VS Code
configuration change was made. Resolve the publication decisions before
assigning full-package edit budgets to Measure or Ecom. For already working
projects, profile the remaining baseline validation and changed method
work, then measure the extension host and rendered hint with the measured
executable selected.
