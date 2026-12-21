# Runtime materialization — resolve Universe bindings once

Date: 2026-12-12
Subplan: [Ticket 24](../../plans/optimization/compiler/incremental/24-resolve-universe-bindings-once.md)
Status: MEASURED_VERIFIED (identity/GC and source-free runtime qualification; independent production timing open)
Source: separate `perf/compiler-optimization` worktree at HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not merged into `feat/const-data`.
Evidence: [implementation report](results/debug-2026-12-12/tickets-22-28.md), [runtime identity](results/debug-2026-12-12/qualification/runtime-identity.log), [source-free regressions](results/debug-2026-12-12/opt22-24-source-free-runtime.log), [blocked canonical fixture](results/debug-2026-12-12/opt24-runtime.log).

## Implemented change

Three duplicate-resolution sites in `telos-core/src/modules/materialize.rs` and `telos-core/src/modules/context.rs` now resolve the complete canonical declaration once. The resulting VM-local ClassId is compared directly with `vm.universe.classes.none_class`, preserving the hidden None singleton and unresolved binding behavior. The redundant helper in `vm/associated.rs` was removed. The optional static declaration-identity index remains deferred until surviving lookup costs warrant it.

## Qualification

The original canonical linkage fixture failed during setup (Universe numbers source unavailable); it did not exercise the modified path. The alternative source-free Option-presence and subclass-override runtime tests both passed. The subsequent pinned-Universe test `optimization_universe_binding_identity_is_vm_local_and_gc_safe` passed: every static binding checked in two independent VMs before and after GC, including hidden None, wrong-module and foreign-project rejection. The previous blocked disposition is superseded.

Historical discovery observed 6,990 duplicate calls costing 288 ms; this is an opportunity bound, not an independently measured candidate saving. Ticket 24 stayed active in both matched workload arms, so none of the combined improvement is attributed independently to it.

## Remaining gates

Independent residual resolution timing, original canonical linkage fixture after source authority reconciliation, broader runtime parity and release qualification. No static index, release benchmark or clean baseline certification claimed. The temporary baseline compilation shim was restored. See [combined qualification](2026-12-12-compiler-matched-dependency-qualification.md).
