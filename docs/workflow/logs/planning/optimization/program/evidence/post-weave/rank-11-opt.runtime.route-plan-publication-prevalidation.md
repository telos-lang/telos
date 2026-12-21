# Rank 11 — opt.runtime.route-plan-publication-prevalidation: Prevalidated Typed-Route Plans

- **Ticket:** `opt.runtime.route-plan-publication-prevalidation` (`docs/workflow/plans/optimization/program/`)
- **Status:** `IMPLEMENTED / MEASURED_VERIFIED`
- **Measured on:** `feat/const-data` (`7c441349ce+`)

## What Changed
1. Added `ValidatedRoutePlan`, `RuntimeRoutePredicate`, and `RoutePlanState` (`Pending | Ready(Arc<ValidatedRoutePlan>) | Invalid(&'static str)`) in `telos-core/src/method/object.rs`, with `FrozenMethodBinding` implementing manual `PartialEq`/`Eq`/`Hash` ignoring `plan`.
2. Added `compile_route_plan` in `telos-core/src/vm/dispatch.rs`, triggered when `Bytecode::RouteArmSlot` completes route arm population (`arm.is_complete()`), and republished to `DispatchWorld`.
3. Added `VM::select_route_plan` for zero-allocation, zero-sort typed-route selection over the prevalidated `ValidatedRoutePlan`, wired in `vm/send.rs` and `vm/interception.rs`.

## Verification & Counter Results
- Unit & integration tests:
  - `RUSTFLAGS='' cargo test -p telos-core --lib vm::dispatch::tests` -> passed.
  - `RUSTFLAGS='' cargo test -p telos-core --lib dispatch_world_capture_freezes_route_arm_membership` -> passed.
  - `RUSTFLAGS='' cargo test -p telos-core --test core typed_dispatch` -> 13 passed, 0 failed.
- Instrumented Ecom route counters (Phase 2):
  - `pricingEnterpriseBatch`: `route(sel=400000, sorts=0, scans=0, fast_hits=400000)` (**100% fast-plan hits**)
  - `pricingStressBatch`: `route(sel=4000000, sorts=0, scans=0, fast_hits=4000000)` (**100% fast-plan hits**)
  - `signedFiscalRoundingBatch`: `route(sel=351910, sorts=0, scans=0, fast_hits=351910)` (**100% fast-plan hits**)
