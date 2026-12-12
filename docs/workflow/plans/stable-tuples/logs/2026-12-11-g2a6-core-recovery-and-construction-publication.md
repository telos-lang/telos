# G2a6 continuation — core recovery and construction publication

Status: partial implementation / focused-tested. Full G2 and source-denied package qualification remain open.

## Live baseline

The shared worktree advanced to semantic world V59, including checked Tuple construction rows (V58) and open kinded lanes (V59). The prior six core compilation errors were no longer present. A fresh package-test build exposed eight nonexhaustive matches for the new lane nodes. Concurrent work is preserved; this log does not claim ownership or complete qualification of V58/V59.

## Changes

- `telos-core/src/modules/compile.rs`: collect fixed children and typed remainders of base and scoped open kinded lanes.
- `telos-core/src/typing/identity.rs`: relocate both fixed children and typed remainder edges in base/scoped identities, preserving tags and labels.
- `descriptor_plan.rs`, `membership.rs`, `relation.rs`, `inspect.rs` under `telos-core/src/typing/`: recognize the new kinds, retain proper-value descriptor/membership boundaries, reconstruct lanes through checked TypeStore constructors, and render them as kinded lane forms. Full runtime recipe/overlay specialization is not certified by this repair.
- `telos-semantic/src/checker/context.rs`: revoke staged/committed sequence and Tuple construction authority when contextual relation application, deferred-owner validation, expression publication or outcome synchronization invalidates the successful expression. Preserve independently valid authority. Added `late_blocked_relation_revokes_committed_tuple_construction`. No artifact validator weakening or lowering fallback.

## Verification

| Probe | Outcome |
| --- | --- |
| Fresh core package filter before lane repair | Compile failed: 8 nonexhaustive matches |
| Fresh core package filter after lane repair | Compiled; both tests failed during fresh Universe publication: Tuple construction root status Blocked(RecursiveFixpoint), causal Clean, empty contributions, range 10238..10240 |
| New checker regression | 1 passed |
| Adjacent open kinded lane normalization/reassembly | 2 passed |
| Open Tuple solver capture/reassembly | 1 passed |
| Existing exact immutable imported-definition owner guard | 1 passed |
| Fresh core package filter after checker repair | Compiled; both tests failed later during Universe executable capture: missing checked Tuple construction authority in universe:collection.mutable_bag, 2193..2244 |

Five distinct focused semantic unit tests passed in this continuation. The core filter contains `stable_tuple_static_key_demand_executes_source_denied_definition_chain` and `stable_tuple_static_key_demand_reuses_source_denied_constant_owner`; neither reached provider package construction. The original invalid-root wire-validation error no longer occurs in the fresh rerun. No existing Universe artifact was substituted.

Commands: `RUSTFLAGS='' RUST_MIN_STACK=16777216 cargo test -p telos-core --test core stable_tuple_static_key_demand_ -j 2 -- --nocapture`; `RUSTFLAGS='' RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib late_blocked_relation_revokes_committed_tuple_construction -j 2 -- --nocapture`; adjacent filters executed against the freshly built semantic unit binary.

Raw logs: `/tmp/telos-g2a6-definition-retry.EW9w3G`, `/tmp/telos-g2-core-open-lanes.UEsMvb`, `/tmp/telos-g2-late-construction-revoke.mIpVGe`, `/tmp/telos-g2-package-revoke.qwQs0z`.

## Next blocker

The source range in `packages/universe/src/collection/mutable_bag.telos` is the labeled Tuple in `right.append((value: other.rawAt(i), count: other.rawCountAt(i)))` (the list is `List<Dynamic>`). Diagnose the actual checker outcome and contribution dependencies for this expression, including contextual Dynamic checking and deferred-owner settlement. Do not manufacture a successful checked row, weaken portable validation, or recover construction authority from syntax in lowering. Restore sound checked publication and rerun both fresh Universe/package tests. Then establish imported static callable executable fingerprints and transitive dependency closure.

No commits, staging, pushes, existing Universe replacements or cleanup.
