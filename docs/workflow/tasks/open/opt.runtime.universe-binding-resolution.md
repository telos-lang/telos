---
ticket_code: T0203
---

# opt.runtime.universe-binding-resolution — Resolve Universe bindings once

State: **OPEN**  
Priority: **P1**  
Proposals: [24](../../plans/optimization/compiler/incremental/24-resolve-universe-bindings-once.md)

## Implemented scope

Export and linked-read paths resolve the exact declaration once and compare the result with the VM-local none_class. Historical focused identity and GC tests passed. No static declaration index is installed.

## Remaining acceptance

Measure residual lookup cost independently and reconcile the original linkage fixture before broader qualification. Add a static full-identity index only if measured benefit warrants it, retaining first-match and VM-local behavior. Release remains open.

## Source and evidence

- [`resolve_universe_declaration_class`](../../../../telos-core/src/vm/associated.rs)
- [`telos-core/src/modules/materialize.rs`](../../../../telos-core/src/modules/materialize.rs)
- [`optimization_universe_binding_identity_is_vm_local_and_gc_safe`](../../../../telos-core/src/typing/loader.rs)

Historical focused evidence is recorded in [runtime-resolve-universe-bindings-once](../../logs/opt/2026-12-12-runtime-resolve-universe-bindings-once.md). These results came from the separate optimization worktree and include the limitations described in those records. The live source was inspected for this reconciliation. No tests or builds were run.

## Ownership

This ticket owns the scoped implementation and remaining acceptance above. Coordinate broader compilation and release qualification with [qualification baseline](opt.compile.qualification-baseline.md). Preserve the existing source, identity, authority and failure contracts.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 24 · Universe binding resolution

Retain one resolution per export or linked-read declaration and compare the returned class with the requesting VM’s none_class. Preserve misses, hidden singleton behavior and fallible write order. A static identity index remains conditional on material residual cost; preserve first match and full module/project identity without global VM handles.

**Acceptance**

Compare every binding, wrong-module namesakes, foreign projects, missing keys and hidden singleton across VMs and GC. Preserve ordered slots, first errors, allocation limits and source-denied behavior. Measure linkage and cold command time.

[Planning record](../../plans/optimization/compiler/incremental/24-resolve-universe-bindings-once.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/24-resolve-universe-bindings-once.md)

Source entry points to recheck

- [telos-core/src/modules/materialize.rs](../../../../telos-core/src/modules/materialize.rs)
- [telos-core/src/vm/associated.rs](../../../../telos-core/src/vm/associated.rs)
- [telos-semantic/src/core_surface/identity.rs](../../../../telos-semantic/src/core_surface/identity.rs)
- [telos-core/tests/core/modules/linking.rs](../../../../telos-core/tests/core/modules/linking.rs)
- [telos-core/tests/core/modules/parity.rs](../../../../telos-core/tests/core/modules/parity.rs)
- [telos-native-meta/src/universe.rs](../../../../telos-native-meta/src/universe.rs)
