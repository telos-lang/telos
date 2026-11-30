# Typed-dispatch implementation architecture

Status: **implemented source slices**, const-data baseline `fdd3ccfce` plus
local changes, inspected 2026-11-30.

The [dispatch language specification](../../lang/dispatch/README.md) owns the
accepted semantics. This architecture describes the implementation that
exists today; it does not assert full conformance with that contract.

## Established kernel seams

The semantic route kernel in `telos-semantic/src/route_kernel.rs` separates
generic validation/inference from least-arm selection. The implemented
operations include `instantiate_route_generics`, `infer_route_generics`,
`select_least_arm`, `select_route_arm` and `resolve_dynamic_route`.
This establishes these shared operations, not universal consumer parity.

The VM ordinary `invoke_at` in `telos-core/src/vm/dispatch.rs` receives
evaluated receiver/arguments on the stack, then captures the dispatch world.
`telos-core/src/vm/send.rs::capture_dispatch_world_for_send_site` reuses the
bilateral operator frame's lease for its candidate sites, and otherwise
captures the current world. `dispatch_world.rs` implements captured method
rows. The current control regression
`bilateral_dispatch_world_lease_pins_one_world_until_the_operation_ends`
exercises this boundary.

The semantic database has exact module/selector route facts with explicit
`Absent` and `Present` products. The source query tests exercise changes
to absence/presence and unrelated entries. The persistence policy in
`telos-semantic/src/incremental/policy.rs` distinguishes incremental reuse
from canonical eligibility; open-world and unsupported canonical products
map to session-only persistence, subject to explicit policy exceptions.

See [implementation map](implementation-map.md) for inspected source owners.
Only established mechanisms are described here. Prospective requirements,
full verification matrices and unfinished architecture are in
[historical typed-dispatch planning](../../../implementation-spec/architecture-history/typed-dispatch/README.md).
