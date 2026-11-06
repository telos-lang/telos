# BUILDWORK-P0.C1 — Dispatch world implementation amendment

Status: advisory architecture; transaction and compatibility gates remain open.

## Gap in the supplied plan

`VM::install_method_binding` mutates published class exact/rest dictionaries and advances a cache generation for each installation. Lookups in `heap/class.rs` read those dictionaries directly. The generation invalidates an inline cache but is neither an immutable snapshot nor an atomic batch. GC traces methods through the current class maps; an `Rc` holding raw heap handles does not root them. Impl methods can be installed after class finalization, so `FinalizeClass` alone is not a batch commit boundary.

## Advisory architecture

- A VM-owned immutable world is the sole behavior authority. It holds per-class exact/rest maps, hierarchy information or references proven immutable, and coherent selector/base-name indexes. Class objects keep identity, fields and metaclass links; mutable class dictionaries cannot remain a second behavior authority. Persistent or copy-on-write storage is an implementation choice. Later route, guard, finality and proxy products join the same authority.
- Root enumeration traces the current world, a staged candidate and every in-flight send lease, including their class, method and metadata handles. Register leases before allocation or re-entry and release them on every error and unwind. Existing exact method and family handles may continue to trace their captured methods if those handles fully preserve the required semantics. Stale cache handles are never dereferenced.
- Every live send acquires the current world and passes it through exact lookup, rest fallback, miss handling and future behavior-sensitive steps. Nested sends and `Proceed` acquire the world current at their own boundary. Exact callable activation keeps its captured implementation, while sends in its body remain live.
- A logical update stages exact/rest maps and secondary indexes, roots the candidate, validates it, and publishes one new current-world reference and generation at a non-reentrant VM-safe point. On failure the prior world, indexes, cache generation and sacred-selector optimization state remain active. Move optimization updates into the commit. Bootstrap and generated/native installers use an unpublished builder or the same publication authority.
- In the absence of loaded-contract proof, reject updates to observable behavior unless preservation can be established. Do not assume that a new selector is compatible: exact/rest precedence, dNU, reflection and compiled assumptions can change. This conservative floor may reject updates accepted by the current REPL and requires migration guidance.

## Open decision: initialization and transaction scope

Individual method installation at its existing visibility boundary can preserve the behavior of initializer sends. It does not establish atomic publication of a whole multi-arm or module update. If initialization can execute user code that needs staged contributions, the staged view, visibility and effect rules need explicit definition. A table swap cannot roll back arbitrary user side effects. Do not claim whole-module failure atomicity, or choose a partial-visibility workaround, until this contract is specified.

Before implementation, define the transaction boundary and initializer visibility, loaded-contract dependency evidence and compatibility rules, GC leases through fibers and native re-entry, and migration of all live lookup and reflection paths. Include forced-GC retention of old worlds, failed candidate preservation, exact/rest lookup across re-entry, nested sends, frozen callables and unknown-compatibility rejection in focused verification. These tests are pending.
