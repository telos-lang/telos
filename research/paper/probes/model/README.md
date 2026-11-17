# Shared finite reference model

The Python modules in this directory form a common research model for both papers. They are not the Telos implementation.

## Module strata

### Shared dispatch kernel

`core.py`, `semantic.py`, `checker.py`, `projection.py`, and related generators encode the finite typed-dispatch substrate: exact types, route arms, unique-least selection, call domains, result monotonicity, structural certificates, and reference checking.

### Set-theoretic region route oracle

`regions.py` is standalone. It models Boolean regions (top, bottom, atom, union, intersection, complement) over a finite exact-tag universe, with two independent layers: a rule layer mirroring `formal/RegionRouteCore.v` (MEET, DISTINCT, MONOTONE admission; least-arm selection; enumerated call check) and a brute-force oracle deciding coherence over explicit runtime tuple sets. `test_regions_model.py` checks that every rule-admitted route set is oracle-coherent (exhaustive one-slot, sampled two-slot), that selection agrees with the oracle, that additive publication keeps checked calls, that removing any admission rule admits an incoherent route set, and that the explicit-meet rule is conservative. The calculus is specified in `docs/formal/typed-dispatch-core.md`. These tests were executed on 2026-11-17.

### Behavior-world extension

`machine.py`, `incremental.py`, `retention.py`, `reclamation.py`, `history.py`, and associated modules model P1 concerns: immutable/current worlds, publication, retained dependencies, code/body linkage, mixed-world execution, incremental validation, and lifetime.

### Interception extension

`interception.py` adds P3-only concepts on top of the shared kernel: Site/Arm keys, machine-constructed invocation evidence, mapped-route correspondence, arm-indexed Rekey, Proceed reselection, stack chains, finality/rest boundaries, finite result-transform/join witnesses, and analysis of safe versus exact concrete caller-Result representations. `interception_examples.py` contains the canonical admitted site-only counterexample fixture. `interception_machine.py` adds the fixed-surface Stub/Handler/Target/Done operational layer and delegates every source/target selection back to the shared selector. It contains the bounded `StackHandoffState` entry relation and an arbitrary-depth `StackMachineState` driver. The ordinary stack driver suspends outer handlers across nested Proceed, enters each next layer with Site equal to the previous selected Arm, and unwinds inner completion results back through the suspended handlers while checking every enclosing Arm bound. `interception_transformed_stack.py` adds static transformed-link boundary checks, and `interception_transformed_stack_machine.py` adds a separate result-only operational driver that permits mapped frames while requiring every child caller-visible result to refine the enclosing retained source Arm before resumption. The parent then applies its own mapped HandlerBound independently; transformed stacking is staged rather than assumed to be generic function composition. These modules must not implement a second route selector.

`proxy.py` predates the P3 split and models bounded fixed-shape forwarding/`Proceed` for the behavior-world paper. P3 should reuse only the parts whose semantics agree with the typed-interception specification; otherwise the interception extension owns the stricter rule.

## Authority rule

The model distinguishes:

- declarative/static premises;
- independently computed reference selection;
- hypothetical unsound rules used only for negative witnesses;
- positive dual-index construction.

Do not create an `InvocationEvidence` directly in a paper example and then treat its invariants as tested. Production correspondence must show that the compiler/runtime derives it from the actual selected arm.

`interception_live_proceed.py` composes P3 escaped Proceed with the shared P1 finite publication registry: a live capability registers an Arm-derived `CallCert`, accepted later worlds preserve it, and invocation performs fresh target selection in `MachineState.current`. `test_interception_live_proceed.py` covers compatible new specialization, incompatible publication rejection, dependency retention, and compatible body replacement.

`interception_runtime_rekey.py` models the missing production result-only Rekey construction using compiler-certified result-map derivation plus a pre-lowered mapped-result recipe bound to the actual source Arm. Runtime construction no longer scans a normalized target surface or trusts handler return typing as authority. A separate `audit_rekey_against_normalized_surface` oracle can compare the constructed key with semantic target arms for evidence purposes; row order, wrong/missing/ambiguous/final target arms remain audit failures rather than minting authority. `test_interception_runtime_rekey.py` also rejects Site-result substitution, derivation mismatch, non-result-map derivations, and non-intercepted source keys.

`test_interception_result_representation.py` contains authored controls showing that a broad nominal caller Result can be preservation-safe while imprecise, and that a narrowed one-branch caller can have an exact nominal representation. `test_interception_transformed_stack.py` and `test_interception_transformed_stack_machine.py` cover static and operational transformed-stack boundaries, including rejection of a child mapped result that widens the enclosing Proceed source-Arm result. `interception_production_bridge.py` mirrors the audited production `RuntimeCallKey`/`InterceptionCall` structure and refuses to promote mapped handler correspondence without an explicit runtime Rekey-result witness; its controls also record the current Arm-pack representation drift.

`gen_route_fixture.py` encodes single-inheritance class trees in the region model (every class is one exact tag; a nominal type is the atom of its inheriting tags) and writes oracle verdicts for nominal and union route sets to `telos-semantic/tests/fixtures/route_oracle_differential.json`. The Rust test `telos-semantic/tests/semantic/capabilities/route_oracle_differential.rs` replays them against `form_declared_route_set` and `apply_route`: soundness directions are asserted, completeness gaps are counted and pinned. `test_route_fixture.py` fails when the committed fixture is stale; regenerate with `python3 -m model.gen_route_fixture`.

## Execution status

New interception source introduced by the paper reorganization is authored but not run. Existing historical execution claims, where any, remain documented under the behavior-world paper's moved status files.
