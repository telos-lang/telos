# Rank 16 — opt.call.bound-exact-call-fast-path Verification & `InvokeAssociatedFamilyPack` Host-Alloc Removal

- **Ticket:** `opt.call.bound-exact-call-fast-path` (`docs/workflow/tasks/open/opt.call.bound-exact-call-fast-path.md`)
- **Status:** `opt.call.bound-exact-call-fast-path` `DEFERRED_ZERO_ECOM_HITS` / `InvokeAssociatedFamilyPack` `IMPLEMENTED`
- **Measured on:** `feat/const-data` (`7c441349ce+`)

## `opt.call.bound-exact-call-fast-path` Ecom Trace Gate Result
Phase 2 instrumented Ecom counters (`--features opcode-histogram,runtime-counters,perf-observability`) across all 3 stress benchmarks (`pricingEnterpriseBatch`, `pricingStressBatch`, `signedFiscalRoundingBatch`):
- `callable(exact_fam=0, pat_fam=0, bound=0, method_fam=0, decode=0, lookup=0, proxy_rest=0)`
- `opt.call.bound-exact-call-fast-path` targets `FamilyObject` activation via `Function.call`. Because the Ecom stress workloads record **0** `FamilyObject` / `BoundMethod` / `MethodFamily` calls, `opt.call.bound-exact-call-fast-path` is deferred until a Family-heavy workload justifies it.

## `InvokeAssociatedFamilyPack` Cleanup (`signedFiscalRoundingBatch`: 150,000 calls)
While `FamilyObject` had 0 hits, `Bytecode::InvokeAssociatedFamilyPack` retired 150,000 times in `signedFiscalRoundingBatch` and previously:
1. cloned the entire `ExecutableFamilyCandidateSet` on every call;
2. allocated `Vec<SelectorSlot>`, owned `String`s for every label, and `Box<[SelectorSlot]>` to construct a temporary `FamilyOperationShape`.

Updated `Bytecode::InvokeAssociatedFamilyPack` in `telos-core/src/vm/dispatch.rs` to borrow `candidate_set` and match `candidate.operation` directly against `(positionals.len(), &labels)` with zero heap allocations.
