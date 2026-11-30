# Typed-dispatch implementation map

Status: **non-normative source inspection**, 2026-11-30. Baseline
`fdd3ccfce` plus the dirty const-data worktree. This is not a certification
receipt; source inspection does not establish end-to-end conformance.

The current architecture index describes established mechanisms. This map
replaces the older branch-specific source maps as the starting point for
locating the following verified implementation seams. Unlisted areas are
not certified by omission.

| Concern | Current source seam | Observed evidence / limit |
|---|---|---|
| Route selection | `telos-semantic/src/route_kernel.rs` | `select_least_arm`, `select_route_arm`, `resolve_dynamic_route`; shared-kernel existence, not proof of universal consumer parity. |
| Fixed / inferred generic state | `telos-semantic/src/route_kernel.rs` | `instantiate_route_generics`, `infer_route_generics`; separate operations. |
| World capture | `telos-core/src/vm/dispatch.rs`, `telos-core/src/vm/send.rs` | `invoke_at` captures after receiver/arguments occupy the stack; bilateral candidate capture can reuse the frame/site lease. |
| World representation | `telos-core/src/vm/dispatch_world.rs` | Captured method rows and replacement/recapture paths; complete hierarchy/publication certification not inferred. |
| Negative module-route dependencies | `telos-semantic/src/db/product.rs`, `db/query.rs`, `db/fingerprint.rs` | `ModuleBehaviorRouteFact::{Absent, Present}` and query tests; does not prove all receiver-relative route dependencies have migrated. |
| Persistence policy | `telos-semantic/src/incremental/policy.rs` | Open-world/unsupported canonical query persistence maps to session-only incremental persistence. |
| Unordered product coordinates | `telos-core/src/product/shape.rs`, `product/layout.rs` | Record keys canonicalized separately from source order; layout components sorted by logical index. |
| Product hashing | `telos-core/src/primitive/object.rs` | Structural hash traverses logical layout coordinates. This is supporting source evidence for the coordinate-order rule; source/record/artifact parity is not test-certified here. |

## Migration limits

The historical [typed-dispatch packet](../../../work/history/buildwork/arch/typed-dispatch/README.md)
and [dispatch/reflection packet](../../../work/history/buildwork/arch/dispatch-reflection/README.md)
remain non-normative research, proposed amendments and implementation history.
Their older maps must not be treated as current code inventories.

Full route-consumer parity, descriptor/view lifetime,
portable capability provenance, generated mediation, and end-to-end incremental
and source-free parity need independent verification. Do not infer them from
the presence of a nearby implementation type or test name.
