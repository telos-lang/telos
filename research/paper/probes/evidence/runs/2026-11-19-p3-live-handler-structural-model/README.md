# 2026-11-19 P3 model run: live handler + structural promised surface

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | semantic/model, bounded standalone controls |
| source revision | `e158e651f0c7878fb5a45231fca969d5d79c67b4` on branch `next` |
| execution environment | Python 3.13.5, stdlib `unittest`, sequential |
| status | **CHECKED_MODEL (bounded subset)** |
| tests | 12 |
| failures | 0 |
| errors | 0 |
| skipped | 0 |

## Scope

This run checks two production-facing semantic distinctions that had preregistered production experiments but no independent post-ratification executable model:

1. **PROXY-HANDLER-LIVE / TI-P4** — a proxy retains semantic handler requirement identity, not the implementation body active when the proxy is created. Each intercepted send resolves that requirement in the current handler world.
2. **Structural promised-surface TI-P1d** — initial interception selection is bounded by structural promised surface `S`; hidden-target extra routes and more-specific arms cannot become the initial intercepted Arm merely because the target implements them. A later `Proceed` is a separate target send and may select a more-specific hidden-target arm only under the retained source-arm contract.

## Observed result

```text
Ran 12 tests in 0.010s

OK

tests=12 failures=0 errors=0 skipped=0
```

The checked negative controls distinguish:

- creation-time frozen handler body vs current-world semantic requirement resolution;
- semantic requirement identity vs selector-text lookup;
- hidden-target initial selection vs selection from promised structural `S`;
- permitted later target specialization vs result widening beyond the retained source Arm.

## Exact-source procedure

Direct repository cloning is unavailable in the isolated sandbox because `github.com` DNS resolution is blocked. The four source/test files were therefore reconstructed from exact GitHub connector contents. Each local Git blob SHA-1 was recomputed before execution and matched the current `next` blob identity exactly. SHA-256 identities are in `source-manifest.txt`.

An initial harness attempt failed before importing the tests because the synthetic package namespace was stale. That attempt is **not** evidence. The recorded result above is the clean rerun after installing a fresh package namespace; all 12 actual tests executed and passed.

## Promotion boundary

This is model evidence only. It does **not** promote:

- TI-P4 production status: the production subclass handler override is still not observed;
- TI-P1d production status beyond the existing nominal-`S` implementation evidence: the structural-`S` production experiment is still required;
- any parent TI-P1 production claim.

The preregistered production experiments remain:

- `future-experiments/live-handler-override.json`;
- `future-experiments/structural-surface-selection.json`.

No Cargo, Coq, benchmark, full Python suite, or GitHub Actions workflow was run.
