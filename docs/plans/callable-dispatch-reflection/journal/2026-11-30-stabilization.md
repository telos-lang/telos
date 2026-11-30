# Implementation stabilization — 2026-11-30

Worktree: `const-data`, branch `feat/const-data`, initial HEAD `2a52ffec1`. Existing dirty changes were preserved; no staging, committing or resetting.

## Implemented

- Propagated `MakeUnboundFamily.callable` from lowering through executable image encoding/decoding, heap allocation and VM activation. Exact checked contextual acquisition authorizes invocation; non-contextual acquisition does not. Reject callable-pattern bytecode and mismatched semantic acquisition evidence at artifact validation.
- Reconciled static-evaluator type-member projection paths with canonical `StaticValueData::Type`, `StaticInt`, and intrinsic signature kinds. Published the checked projection map in the static body, initialized new fixture fields, migrated exhaustive semantic-resolution and operational-node test consumers.
- Strengthened runtime opcode assertions for ordinary and contextual unbound acquisition; added true/false executable round trips.

## Verification

- `cargo check --workspace --all-targets`: passed.
- Executable image codec suite: 40 passed, zero failures (including schema 20 and callable flag).
- `cargo test -p telos-core --test core unbound_family -- --nocapture`: passed (1 contextual getter/method execution test, not the separate `unbound_exact_family_binds_without_capturing_a_receiver` test).
- Runtime test rebuilt `artifacts/universe.telosc` due to stale native catalog fingerprint; refresh left intact.
- Scoped `git diff --check`: passed.
- Full Family runtime suite: **49 passed, 0 failed**, in 20.13 s, with all `.cargo/config.toml` environment settings (including live Universe, artifact/state paths and 32 MiB stack). Both unbound tests passed.
- Initial direct invocations bypassed Cargo configuration: default stack aborted, and stack-only rerun produced 47 failures from fallback Universe semantic bootstrap. Those are invalid configured baselines, not reproduced with the full repository environment.
- Reproduce with `cargo test -p telos-core --test core execution_family_runtime -- --test-threads=4`.
- Logs: `/tmp/telos-family-stabilize-check6.log`, `/tmp/telos-family-stabilize-codec.log`, `/tmp/telos-family-stabilize-runtime.log`, `/tmp/telos-family-stabilize-family-suite-configured.log`.

## Remaining obligations (not certified)

1. `FAM-UNBOUND-AS-FUNCTION`: support provably covered multi-arm exact-selector route sets; existing checker admits the single-member case only.
2. Retain receiver-domain evidence `S` in the executable unbound capability and validate Dynamic/native binding and callable activation against it. Static typing alone does not protect erased entry points.
3. `AFAM-OWNER-TYPED`, `AFAM-REFERENCE-PATTERN`: persist original applied owner and selector specification in canonical lowering/artifacts; current reflection reconstructs from entries and cannot faithfully distinguish all empty, singleton pattern and specialized generic cases.
4. Preserve exact acquisition selectors (including exact rest specialization) and symbolic rest selector domains in `behavioral_family_protocol_fragment`; current projection groups declaration selectors into exact-only closed rows.
5. Complete the producer for `checked_static_type_member_projections`; map plumbing and operational evaluation exist but no producer was found in this inspection.
6. Finish typed/dynamic/frozen Family and Method/reflective authority migration under the plan checkpoints. A passing Rust build is not a conformance certification.
