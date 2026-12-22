---
ticket_code: T0201
---

# opt.runtime.pool-callable-candidate-index — Index callable candidates per metadata pool

State: **OPEN**  
Priority: **P1**  
Proposals: [22](../../plans/optimization/compiler/incremental/22-index-metadata-callables-by-pool.md)

## Implemented scope

LoadedSemanticMetadata lazily builds PoolCallableIndex for Pool 0 and checks exact bundle identity. Binding uses sorted unique row ordinals and retains the full-scan fallback. Recorded matched debug qualification covers actual bootstrap and focused parity.

## Remaining acceptance

Measure retained index allocation and budget, qualify other pools if justified, and complete metadata determinism and release gates. Preserve ordered duplicate rows, live method dictionaries and nonzero-pool fallback.

## Source and evidence

- [`PoolCallableIndex`](../../../../telos-core/src/typing/loader.rs)
- [`bind_declaration_method_semantics`](../../../../telos-core/src/modules/materialize.rs)
- [`register_pool_indexes_declarations_callables_and_fields`](../../../../telos-core/src/typing/registry.rs)

Historical focused evidence is recorded in [runtime-index-metadata-callables-by-pool](../../logs/opt/2026-12-12-runtime-index-metadata-callables-by-pool.md). These results came from the separate optimization worktree and include the limitations described in those records. The live source was inspected for this reconciliation. No tests or builds were run.

## Ownership

This ticket owns the scoped implementation and remaining acceptance above. Coordinate broader compilation and release qualification with [qualification baseline](opt.compile.qualification-baseline.md). Preserve the existing source, identity, authority and failure contracts.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 22 · Metadata callable candidates

Preserve the implemented pool-local index for exact callable and declaration identities, union candidate ordinals in original order and deduplicate ordinals only. Preserve instance/class/inherent precedence, live dictionaries, both binding passes and full-scan fallback. Charge construction and retained memory.

**Acceptance**

Compare ordered candidates, methods and side tables for overlapping sets, duplicates, aliases, shadowing, route heads and rest methods. Check first errors, allocation limits and unchanged heap on failure. Measure bootstrap and command cost after construction; retire the index if its material consumer disappears.

[Planning record](../../plans/optimization/compiler/incremental/22-index-metadata-callables-by-pool.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/22-index-metadata-callables-by-pool.md)

Source entry points to recheck

- [telos-core/src/artifact/materialize.rs](../../../../telos-core/src/artifact/materialize.rs)
- [telos-core/src/modules/materialize.rs](../../../../telos-core/src/modules/materialize.rs)
- [telos-core/src/typing/loader.rs](../../../../telos-core/src/typing/loader.rs)
- [telos-core/src/typing/registry.rs](../../../../telos-core/src/typing/registry.rs)
- [telos-core/tests/core/modules/attribute_artifact_equivalence.rs](../../../../telos-core/tests/core/modules/attribute_artifact_equivalence.rs)
- [telos-core/tests/core/modules/package_chain.rs](../../../../telos-core/tests/core/modules/package_chain.rs)
- [telos-core/tests/core/modules/universe.rs](../../../../telos-core/tests/core/modules/universe.rs)
