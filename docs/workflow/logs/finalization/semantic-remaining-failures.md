# Remaining semantic fixture failures

## Findings

The five failures from the [focused correction run](semantic-fixture-corrections.md)
fall into two groups. Four pass in a temporary probe that uses symbolic
linking. The constructor advisory failure remains reproducible and has an
identity mismatch in its producer path. No production implementation changes were retained. The constructor test now
queries the public factory identity, as its name and contract require.

| Historical rows | Finding | Evidence |
| --- | --- | --- |
| 1 | Constructor argument evidence is collected under the public factory, while the source index owns the initializer body under a different identity. | Instrumented the advisory call and binding paths. The call carries a known Product instance. The body summary contains no parameters. |
| 28–29 | Conservative runtime linking blocks the Future workspace before semantic analysis. | The module probe found 12 parsed sources and 5 linked modules. The runtime cycle is `concurrency.future` → `concurrency.subscription` → `system` → `concurrency.future`. |
| 46–47 | Conservative runtime linking also blocks the structural workspace. | The module probe found 68 parsed sources and 23 linked modules. The reported `any` prerequisite is one member of a larger runtime cycle. |

## Constructor advisory identity

The instrumented `Vessel(Product())` call resolves to class-side `call(_)`.
Its argument has the known `Product` instance shape. The observation's
transfer target is instance-side `call(_)`. The authored initializer body
and source-index entry use instance-side `init call(_)`.

The checker binds the body parameter using the public factory's
`CallableParameterId`. The probe observed class-side `call(_)` at index 0
on the body binding. The source index instead stores the parameter site under
instance-side `init call(_)` at index 0. The source index has no constructor
entry for the class-side identity.

The mismatch reaches `callable_parameter_bindings`, which looks up the source
entry using the binding's parameter identity. The lookup fails and the
published body summary has an empty parameter list. The call-contribution
writer also keys facts using `call.target` rather than the separate
`transfer_target`. The transfer target currently changes the side while
retaining `call`, which does not name the authored initializer body.

Relevant source locations

- [Body parameter binding](../../../../telos-semantic/src/checker/body.rs#L505)
  uses the declaration contract's parameters.
- [Constructor product and signature pairing](../../../../telos-semantic/src/session.rs#L8130)
  records the factory and initializer identities.
- [Source-index initializer collection](../../../../telos-semantic/src/source_index/builder.rs#L1877)
  registers the initializer body and its parameter sites.
- [Advisory transfer target](../../../../telos-semantic/src/session.rs#L20251),
  [call contribution writer](../../../../telos-semantic/src/advisory/flow.rs#L199),
  and [parameter-site lookup](../../../../telos-semantic/src/session.rs#L20817)
  show the three identity decisions.

The next correction needs an explicit use of the constructor product to pair
the public parameter contract with the authored body site. Decide which
canonical parameter identity owns each advisory product and use it consistently
for contribution, lookup and summary publication. Keep the factory/body
distinction and the Product-shape assertion. The test now queries class-side `call(_)`, the public factory identity. A
focused rerun still failed, and the factory had no advisory summary. The
identity mismatch remains in the producer path.

## Universe publication

The failing helpers use `SemanticWorkspaceSession::apply_module_mutations`.
The module session calls
[`link_component_interfaces_tolerant`](../../../../telos-modules/src/session.rs#L2686).
The [runtime linker](../../../../telos-modules/src/linker.rs#L1802)
blocks cyclic components and their runtime dependents. The semantic session
receives all parsed sources but only the surviving linked modules. Its
[declaration pass](../../../../telos-semantic/src/session.rs#L7640) or
[hierarchy pass](../../../../telos-semantic/src/session.rs#L7157) then requires a
linked module for a blocked source and fails.

The structural cycle's reported path runs through `any`, `behavior`,
`callable.legacy_family`, `reflect.routes`, `message`,
`diagnostic.type_error`, `reflect.type_descriptor`, `module`,
`attribute`, `callable.dispatch`, `selector`, and `traits` back to `any`.
The first missing module named in the semantic error is a consequence of
blocking. The Future probe similarly reports `concurrency.backoff` as blocked
without its own cycle diagnostic.

A temporary test harness used
[`ModuleLinker::link_semantic`](../../../../telos-modules/src/linker.rs#L925)
with the same parsed sources and resolved imports, then supplied the symbolic
product and its unfinalized compatibility projection to semantic analysis.
The exact four original behavioral tests passed with this harness, using
`RUST_MIN_STACK=33554432` and two test threads. The separate module probe
reported symbolic coverage of 12/12 and 68/68 sources.

This establishes a focused correction path for the test helpers. The
experimental harness was removed after the run. It used the compatibility
input's default import-product mode. Production workspace integration still
needs to retain the canonical import products and apply the appropriate phase
evidence before executable finalization. The probe makes no claim that the
runtime cycles can be executed.

## Verification and limits

The original five failures were reproduced with the original test helpers.
The final factory-identity assertion failed in a fresh focused run.
A temporary instrumented build captured the constructor call, body parameter
and source-index identities. A separate temporary symbolic-link harness ran
the four Future and structural tests with four passes. The temporary
instrumentation and harness edits were restored after building.

The earlier [Universe and native probes](semantic-fixture-corrections.md#shared-universe-probes)
remain separate findings. This investigation did not establish the cause of
the `cos`/`sin` resolution errors or the native catalog discrepancies. No
full semantic suite or executable Universe qualification was run.
