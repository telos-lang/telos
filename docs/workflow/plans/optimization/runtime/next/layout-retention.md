# Admission and release of layout entries

[Capacity replay](layout-census.md#t14-replay-the-policy) · [Patch order](layout-patches.md#storage-boundary) · [Negative tests](runtime-correctness.md#mandatory-cases-for-layout-reuse)

**Current decision.** The runtime typing owner can price an empty-result entry using the existing fallible identity clone. The ordered environment still lacks a defensible byte charge. If G1 favors only nonempty results, the owner will report the opportunity and stop before storage unless the [ordered proof](#ordered-environments) succeeds. No existing allocation limit will change.

## T2.1. Set the lifetime

The [registry](../../../../../../telos-core/src/typing/registry.rs#L101) derives `Clone` and `Default`. Give the private field an empty default and a cold clone. The [isolated expectation path](../../../../../../telos-core/src/vm/expectation_observer.rs#L130) can clone the registry and append a pool without changing the VM. Neither operation may copy entries back or retire the original table. Only the VM's resolver will fill a table.

The empty trial will use a single optional boxed table. The table will contain the private budget and 64 optional owned keys. Occupancy alone will encode the positive fact. The registry field, including any padding change, will be measured separately from the proposed **262,144 requested heap bytes**. The VM will own at most one such allocation tree. A miss on an ineligible call will leave a cold registry unallocated.

1. Put the destructive reset at [`advance_binding_recipe_epoch`](../../../../../../telos-core/src/typing/registry.rs#L388) after enumerating all callers. Today these are [pool append](../../../../../../telos-core/src/typing/registry.rs#L153), [accepted publication](../../../../../../telos-core/src/typing/registry.rs#L394), [nominal binding](../../../../../../telos-core/src/typing/registry.rs#L452) and [module registration](../../../../../../telos-core/src/typing/registry.rs#L479). Drop the entire optional box there. The epoch value alone will never grant a hit.
2. Keep publication validation ahead of the reset. Rejection must leave the current state as it was on entry to that operation. Any earlier successful append keeps its reset. Do not reset twice for declaration registration delegated to module registration.
3. Carry the actual aggregate selection branch through [resolution](../../../../../../telos-core/src/typing/runtime_conformance.rs#L1264). Immediately before a probe or a fill require the still-active publication and compare its **already initialized** `composed.get()` to the local selected Arc. Never initialize the cell as a side effect of eligibility. A pool fallback sharing the same Arc will fail the branch test.
4. Keep the lookup, original build, surface read and fill free of callbacks or unrelated registry mutation. If that interval can be interrupted, decline the fill and consult on the lifetime before enabling it. Recheck method references, owner projection and activation every time. They change independently of the four resets.

The table will own no snapshot, module scope, method handle, runtime type, GC root, witness, caller projection, proof result or world. Diagnostic products will have their own lifetime and byte account. The shadow observer will use its reference only to compare results and will release it on the same reset.

## T2.2. Admit one positive result

The resolver owner will keep the original [preconditions and error order](layout-authority.md#resolver-order). At the builder position the next action will depend on the probe.

| Probe | Action in the enabled copy |
|---|---|
| Bypass or unequal occupied bucket | Build once and use the original result. Skip all fill-only work. |
| Exact hit | Check the current instance trait surface. If absent, return the current validated projected ID, including a valid `EMPTY`. Unexpected presence will disable the entry, take the untouched build path before guest effects and fail the comparison. |
| Vacant bucket or no table | Build once. Propagate a builder error as today. After the ordinary surface check, only the successful early-return branch can attempt an empty fill. Return the original projection even if the fill declines. |

For that last branch, check the selected snapshot's `callable_definitions.get(&id)` and require `definition.callable == id`. An origin of `PrimaryDeclaration` will qualify. For `InherentImpl(impl_id)` reuse [`inherent_impl_domain_for_callable`](../../../../../../telos-core/src/modules/compile.rs#L1840) with `Some(impl_id)` and require a unique match. Count that extra search. Exclude an inherent origin entirely if the G1 model cannot repay the search. A missing definition, native-only signature, `ConformanceWitness` or ambiguous domain will decline. Never infer a successful builder outcome from these tests.

The G2 copy will take each decision in shadow and **always** execute the original builder. Full product and provenance comparison will precede any future use. No hit flag will change the result in shadow. The [first discrepancy rule](runtime-correctness.md#shadow-contract) takes precedence over any gain.

## T2.3. Price the empty result

Use a private [`AllocationBudget`](../../../../../../telos-type-meta/src/allocation.rs#L35). The measure is cumulative allocator-requested bytes for committed fills during one table lifetime. It deliberately charges any temporary request inside a successful budgeted clone. Separately record failed attempts, transient peaks, allocator overhead and retained live bytes. No charge will come from an artifact load or a guest budget.

| Storage | Existing path to use | Audit before admission |
|---|---|---|
| Table and inline slots | [Budgeted box](../../../../../../telos-type-meta/src/allocation.rs#L132) over the actual table type | Include padding, budget and all 64 key slots once. Do not charge the inline `CallableId` twice. |
| Callable | [Identity clone](../../../../../../telos-semantic/src/identity.rs#L646) | Preserve side, local, selector kind, named base or subscript, slot sequence and every label. Compare the clone by full equality. |
| Owner | [Owner dispatch](../../../../../../telos-semantic/src/identity.rs#L396), [variant](../../../../../../telos-semantic/src/identity.rs#L203), [impl](../../../../../../telos-semantic/src/identity.rs#L350) | Include the second selector for a variant. Count the impl's module even when a different owner has identical spelling. |
| Declaration and module | [Name](../../../../../../telos-modules/src/declaration.rs#L29), [project and components](../../../../../../telos-modules/src/identity.rs#L434) | Project identity is inline here. Charge the component array, every component spelling and declaration name. Invalid component conversion will decline. |
| Allocator detail | [Strings and vectors](../../../../../../telos-type-meta/src/allocation.rs#L66), [boxed slices](../../../../../../telos-type-meta/src/allocation.rs#L165) | Check growth, any shrink request and all release paths on the pinned toolchain. A hidden infallible extra request will block admission for that shape. |

For a first fill, start a temporary ledger at 262,144. Allocate the fixed table through its fallible box operation, debit it once and keep it unpublished. Initialize the table's own ledger from the remaining balance. For a later fill, use the existing ledger. In either case, stage the key with `child(remaining)` and `clone_with_allocation_budget`. Check equality, vacancy and unchanged authority. Commit the child only once the owned key can move into the slot without allocation. Publish a new table only with its first key.

An exhausted, overflowed, failed or unaccounted operation will drop the staged value and any unpublished table. No error from optional storage will replace a guest result. The original table will have the same occupants and remaining allowance. Count this work even when no resident byte changes. After every successful fill, table charge plus committed child charges plus remaining bytes must equal the initial allowance. After reset, the table and all key allocations must be gone.

## Ordered environments

The [environment](../../../../../../telos-semantic/src/generic_evidence.rs#L554) owns constraints, conformance origins, equivalence sets, refinements and [two slot containers](../../../../../../telos-semantic/src/generic_evidence.rs#L296). [Term and constraint cloning](../../../../../../telos-semantic/src/types/parameter.rs#L258) covers only a subset. The public accessors do not account for the private maps, transitive payloads or tree nodes. A count of slots, serialized bytes or a single allocation trace cannot enforce a hard cap.

Before planning a production move or borrow, the owner will need a conservative pre-insertion charge for **every** retained allocation, including container nodes and any shared payload whose lifetime would extend. It must use an existing reviewed representation, preserve full equality and end all borrows before overlay commit, materialization, reentry or collection. Failure of any condition will keep the ordered path on the original builder. Adding a semantic cache, allocator contract or lifetime change would require a separate decision. An empty-only trial still needs its own G1 margin.

## G2 and G3. Prove the bound

* In [registry tests](../../../../../../telos-core/src/typing/registry.rs#L665) use a private capacity and budget override. Price one known key in isolation, then try the exact table-plus-key charge and one byte less. Repeat with a second key in another bucket. Check failed first fill leaves no allocation and failed later fill preserves the first hit. Force a collision and an oversized nested label. Both cases must preserve the original outcome.
* Populate unique buckets, then present a 65th distinct key. Distinguish collision from budget exhaustion. Exercise every reset independently, same-anchor republication, invalid publication with and without an earlier append, clone and source masking. After each transition verify actual cold or warm behavior against [the replay](layout-census.md#worked-replay).
* Trace host allocation and free events in a separate process through repeated fill, reset, refill and VM drop. Record charged, live and peak bytes after every transition. Exclude observer storage explicitly. Compare snapshot strong counts at matched points after temporary borrows end and verify captured-world behavior in the [replacement fixture](runtime-correctness.md#mandatory-cases-for-layout-reuse). An unexplained allocation or a different error will block release timing. So will a new root or an entry that survives retirement.
