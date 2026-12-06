# Composable API implementation checkpoint — 2026-12-06

> **Historical checkpoint.** This file records the state of its implementation tranche at the time it was written. For the current package-local surface and verification status, use [HANDOFF.md](HANDOFF.md) and `scripts/verify.sh`.

This checkpoint describes changes in the temporary replacement package only.
The existing `packages/weave` and compiler sources are not part of this change.

## Implemented

- `src/layers.telos`: stateful targetless retry, memoization, circuit,
  rate-limit, quota and contract functions return reusable policies. Explicit
  clock adapters retain the supplied clock without sharing circuit/bucket
  state. Each direct overload selects a caller-approved protocol with
  `Proxy<S, T, I>`; resources explicitly passed by the caller remain shared.
- `src/composition.telos`: `Decorator<S>` with ordinary associated
  `Output`, binary `Composition<Outer, Inner>`, exact identity `weave(target)`,
  and generic `weave<S,T,D>(target, decorator)`. The composition constraint
  proves the inner output is the outer input. No dynamic list of decorators
  or erased intermediate is used. Policies attach during apply.
- `src/transform.telos`: direct and targetless mapped result functions.
  Direct functions use the explicit transforming constructor; mapped
  configurations conform to the same composition trait.
- `src/instruments.telos`: `Memoization<S>`, `Spy<S>`, `Recorder<S>`
  and `ReplayReport`. Existing replay semantics are retained; replay is active.
  The metadata sink is now `CallRecorder`; the existing spy interceptor is
  `SpyInterceptor`. `Budget` is exported and `revocable` provides explicit
  source selection and separate revocation authority. The old `grant.proxy`
  spelling is retained as a compatibility alias for `grant.target`.
- Existing compatibility callers explicitly attach policies; the service-stack
  example uses functional composition. `tests/composition_test.telos`
  adds seven statically registered `@test` cases discovered through the conventional test world.
- `probes/composition.telos` exercises the complete package. The independent
  `scripts/check/composition_core.py` gate builds a minimal temporary package
  from the actual generic algebra in `src/composition.telos`; it does not
  duplicate that algebra. The fixture producer adds ordinary and mapped custom
  decorators, and the consumer loads the producer artifact.

## Verification

Commands from the repository root:

```sh
cargo build -j 4 -p archon -p telos-cli
target/debug/archon check --toolchain . --manifest-path packages/weave-composable-api/Archon.toml --plain --diagnostic-detail compact
python3 packages/weave-composable-api/scripts/check/composition_core.py
target/debug/archon test --toolchain . --manifest-path packages/weave-composable-api/Archon.toml --kind test --plain --diagnostic-detail compact
```

The CLI build, library semantic check, and markers described below are
historical evidence from before the W30 attribute-driven test topology migration.
The current `--kind test` command above is the canonical replacement but has not
yet been rerun against that migrated topology. Both earlier independent artifact
and runtime markers passed:

```text
##probe isolated-composition pass
##probe isolated-mapped-composition pass
```

The full runtime target failed before running tests, during canonical artifact
publication:

```text
error[artifact.canonical_image.invalid]: canonical publication is incomplete:
io error: lowering projection error in ...:dispatch.multimethod:
generic evidence layout error: derived nested proof count 3 does not match source constraint count 1
```

A scratch package that omitted dispatch reproduced the identical diagnostic in
`fixtures.domain`. Neither of those modules was edited. This is not proof
that the unchanged branch baseline independently fails, but it identifies
a compiler-side publication gate beyond the tested minimal algebra. The check
in `telos-core/src/modules/semantic_lowering.rs` is
`project_derived_antecedent_slots`; do not bypass the count check or drop
generic evidence to publish the artifact.

The current compiler also misinterprets explicit generic unqualified
free-function calls such as `weave<Service>(...)` as type references. The
qualified call `W.weave<Service>(...)`, with
`import weave_composable_api as W`, works in the isolated artifact gate.
Explicit generic calls in the affected package examples and probes use that
spelling. The direct result wrappers no longer use an unqualified generic
helper call. No compiler fix was attempted.

The full package suite, the complete composition probe, the transformed
consumer suite and full service-stack example are **not runtime-certified**.
Run `scripts/verify.sh` after the canonical publication defect is repaired.
Its independent composition gate runs before full package verification.

## Remaining design work

Do not claim the entire architecture proposal is implemented. Typed exact-route
stub registration and strict mocks, command/event buses and typed discovery,
variadic multimethod registration, richer contract registration, Inspector
revision and domain reorganization remain separate implementation tasks.
The old builder remains until parity and source-free artifact verification.
Heterogeneous variadic composition remains gated on pack-fold evidence; binary
composition is intentional, not a fixed-arity series. Existing broad retry
and memoization factory spellings are retained for compatibility; policy
selection restrictions and richer functional overloads can be finalized in
the subsequent API tranche.

## Second tranche

See [PUBLIC-INSTRUMENTS-IMPLEMENTATION.md](PUBLIC-INSTRUMENTS-IMPLEMENTATION.md) for the implemented command/event buses, checked stubs and strict mocks, updated baseline evidence, and independent runtime verification. The remaining-work list above describes the first tranche checkpoint, not the current complete package state.

## Third tranche

See [CONTRACTS-INSPECTION-DISPATCH-IMPLEMENTATION.md](CONTRACTS-INSPECTION-DISPATCH-IMPLEMENTATION.md) for later checked contracts, Inspector and Pack multimethod implementation and current verification status. The remaining-work list in this earlier checkpoint is historical.
