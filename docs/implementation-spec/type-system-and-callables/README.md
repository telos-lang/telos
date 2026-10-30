# Type system and callables: implementation specification

**Status:** Not normative. The language semantics are owned by [`docs/specs/`](../../specs/README.md), and the decisions by [`docs/decisions/accepted/`](../../decisions/README.md). This folder holds the implementation drafts, the implementation plans, and the implementation state for [TDR-0095](../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md) through [TDR-0101](../../decisions/accepted/0101-classifiers-are-proper-types.md).

Authority order, highest first:

1. the normative specifications in `docs/specs/`;
2. the accepted decisions TDR-0095 … TDR-0101;
3. the plans in [`plans/`](plans/);
4. the drafts in this folder.

When a lower item disagrees with a higher one, the higher one wins and the lower one is corrected. When a plan needs a semantic change, the specification is amended first; a plan never carries a semantic change by itself.

Progress is tracked in one place: [implementation state](implementation-state.md).

## Layout

| File | Role |
|---|---|
| [implementation-state.md](implementation-state.md) | What is true now: plan and task status, gate evidence, pre-planning checks, specification gaps, update log |
| [plans/P1-classifiers-kinds-and-packs.md](plans/P1-classifiers-kinds-and-packs.md) | Classifier types, `KindData`, elaboration, canonical builtins, pack binders, telescopes, Tuple/Pack/Record facades |
| [plans/P2-static-data-and-const.md](plans/P2-static-data-and-const.md) | Per-value static `data`, static terms leave the type store, the `const` contract |
| [plans/P3-module-functions.md](plans/P3-module-functions.md) | Top-level `fn`, the per-module closed class, resolution, `CallFunction`, imports and exports |
| [plans/P4-type-values.md](plans/P4-type-values.md) | `universe.typing` facades, the shared type algebra, runtime type values |
| Plan not yet written; see [membership-kernel.md](membership-kernel.md) | `TypeTestPlan`, runtime right sides, type patterns, `catch` migration |
| [domains-kinds-and-packs.md](domains-kinds-and-packs.md) | Draft input to P1 |
| [static-data-and-const-contract.md](static-data-and-const-contract.md) | Draft input to P2 |
| [module-functions.md](module-functions.md) | Draft input to P3 |
| [type-values-runtime.md](type-values-runtime.md) | Draft input to P4 |
| [membership-kernel.md](membership-kernel.md) | Draft input to P5 |

## Drafts and their normative owners

| Draft | Decisions | Normative owners |
|---|---|---|
| [Domains, kinds, and packs](domains-kinds-and-packs.md) | TDR-0095, TDR-0101 | [Type-Level and Static Domains](../../specs/type-level-domains.md), [`type.kind`](../../specs/typing/type/type.kind.md) |
| [Type values at runtime](type-values-runtime.md) | TDR-0096, TDR-0101 | [Type Values](../../specs/typing/type-values.md), [`type.type-value`](../../specs/typing/type/type.type-value.md) |
| [Membership kernel](membership-kernel.md) | TDR-0097, TDR-0101 | [Type Tests](../../specs/typing/type-tests.md) |
| [Static data and the `const` contract](static-data-and-const-contract.md) | TDR-0098, TDR-0100 | [Static Evaluation](../../specs/static-evaluation.md), [`type.data`](../../specs/typing/type/type.data.md), [`type.static-value`](../../specs/typing/type/type.static-value.md) |
| [Module functions](module-functions.md) | TDR-0099 | [Module Functions](../../specs/callables/functions.md), [Dispatch](../../specs/callables/dispatch.md) |

## Shared architecture decisions

These decisions bind every plan. A plan cites them by number and does not restate them.

### AD-1. Classifiers are `TypeId`s; kinds stay interned `KindId`s

A classifier is a `TypeId` in the compiler's `TypeStore`. The proper type `Type` is the dedicated node `TypeData::TypeForm(KindId::TYPE)`, interned once at a fixed id beside `Never` and `Unit`. `TypeForm<k>` with a concrete `k` is always the dedicated node `TypeData::TypeForm(KindId)`; it is never an `Applied` node. The internal `StaticValueDomain { Kind, ValueType }` split is a query (`TypeStore::split_classifier`), never a constructor.

Kinds remain interned `KindId`s for speed: every type formation checks a kind. A `Kind` data value (the Universe declaration) and a `KindId` are two encodings of one entity. The conversion functions `kind_to_value` and `value_to_kind` are total on closed kinds, cost O(size of the kind), and are used only at reflection, static `match`, and elaboration boundaries. No hot path converts.

### AD-2. Type and static-value stores are paired siblings

After P2, the `TypeStore` holds no static terms. A static value argument in a type (`Vector<Float, 3>`, `Matrix<Layout::RowMajor>`, `exact(v)`) is a `StaticValueId` into the paired `StaticValueStore`. The stores receive one opaque process-local `SemanticStorePairId` when constructed as a pair; every cross-store operation validates both the concrete store identity and pair before accepting an id. Clones that preserve lineage copy the pair id, while independent worlds receive a fresh one. Artifact loading relocates both graphs into an explicitly created pair. Pair ids are neither serialized nor fingerprinted. Both stores hash-cons, so id equality is canonical identity within one lineage. A value argument is 4 bytes, so `StaticArgument` stays 8 bytes and `Copy`.

### AD-3. Builtin classifiers have one identity table

`TypingBuiltins` holds the `DeclarationId` of every builtin classifier (`Any`, `Never`, `Type`, `Kind`, `Parameter`, `BinderMode`, `BoundType`, `TypeForm`, `AnyForm`, `SubtypeOf`, `Testable`, `Meta`, `Boundary`, `TypeShape`, `Argument`). It is built once from the canonical Universe declaration catalog through its canonical key/declaration associations, validated at Tier 0 (a missing declaration fails the Universe build), and passed by reference. It does not reconstruct module paths or names. `UniverseKey` is an association key, not semantic identity. Prelude, typing builtins, native/runtime associations, and tooling consume the same catalog records. Source names resolve through ordinary lexical and prelude lookup to a `DeclarationId`; only then is that id compared with the table. No parser, resolver, or runtime path compares spellings.

### AD-4. One type algebra, two node graphs

Union and intersection normalization, the closed-form subtype and equivalence decision, testability classification, and kind-checked application are written once, in `telos-type-meta::algebra`, generic over a `TypeGraph` trait. The compiler's `TypeStore` (also used by the static evaluator) and the VM's `RuntimeTypeArena` implement the trait. `TypeStore::union`, the new `TypeStore::intersection`, and the closed-operand fast path of `types/relation.rs` delegate to the algebra. The open-type relation solver (inference variables, rows, evidence) stays in `telos-semantic` and calls the algebra for closed sub-problems. An agreement test runs both graphs over one generated corpus. Plan [P4](plans/P4-type-values.md) §5.3 owns the trait. Deterministic primitive kernels shared by `const native` static evaluation and VM adapters live below both in a small crate such as `telos-const-kernel`; the authorization registry and `CallableId` mapping remain in `telos-semantic`. Type algebra remains in `telos-type-meta`, not in the primitive kernel crate.

### AD-5. Type values: class objects, immediates, overlays

| Form | Representation | Allocation |
|---|---|---|
| non-generic nominal type | its class object (`ValueTag::Obj`) | none |
| type known at compile time | `ValueTag::TypeForm` (tag 14), payload = `CanonicalTypeId` (u32) into the VM's immortal `TypeInternTable` | none after the first intern |
| type built at runtime | heap `Object::Typing` with `TypingPayload::Overlay`, hash-consed by fingerprint | one per distinct live form |

`==` compares semantic identity: equal tag and payload or equal object is the fast path; otherwise canonical `Fingerprint128` equality, confirmed structurally when fingerprints are equal. `hash` is the low 64 bits of the fingerprint. The overlay intern table is not a GC root; it is pruned after every collection.

### AD-6. One membership kernel

Every membership surface evaluates a `TypeTestPlan` through `typing::membership::value_in_plan`. The checker builds plans as part of certification and stores them in a per-module plan pool in the semantic artifact; bytecode refers to a plan by `u16` index. Runtime type values attach their plan lazily to their intern entry. No surface sends `is(_)`.

### AD-7. Bytecode budget

`size_of::<Bytecode>() == 8` stays true. Today it is only documented (`chunk.rs:506`); the first landing that adds an opcode (P3 T6) adds `const _: () = assert!(std::mem::size_of::<Bytecode>() == 8);` to `telos-core/src/bytecode.rs`. At each landing, inspect the live opcode enum, histogram, and artifact codec and allocate the next unused opcode index; do not reserve numeric indices in advance. Append the opcode to `BYTECODE_NAMES`. Planned opcodes are `CallFunction` (P3), `LoadTypeConst` (P4), `TypeTestPlan` and `TypeTestValue` (P5). Every new opcode gets a disassembler row, an artifact instruction codec row (`telos-core/src/artifact/instruction.rs`), an artifact validator rule (`telos-core/src/artifact/validate.rs`), and a [VM bytecode spec](../../specs/vm/bytecodes.md) row before it lands.

### AD-8. Artifact schemas move once per landing

Each landing that changes an encoded shape bumps exactly the schemas it changes and regenerates the committed Universe artifact (`artifacts/universe.telosc`). Readers reject older schemas, as they already do for semantic-world payloads. The planned bumps:

| Landing | Schema | From → to |
|---|---|---|
| P1 phase 1 (kinds over classifiers) | `TYPE_METADATA_SCHEMA_VERSION` ([`telos-type-meta/src/header.rs:19`](../../../telos-type-meta/src/header.rs)); `TYPE_GRAPH_SCHEMA` ([`telos-compiler-artifact/src/semantic/type_store.rs:7`](../../../telos-compiler-artifact/src/semantic/type_store.rs)); `SEMANTIC_WORLD` section schema | next free number at landing |
| P2 phase 2b (static values leave types) | type metadata; type graph; static-value graph; `SEMANTIC_WORLD` section | next free number |
| P3 phase 2c (module functions) | `MODULE_WORLD`; `EXECUTABLE` | choose the next schema version at landing after inspecting the live constants and accepted readers |
| P1 phase 3 (bound references) | type metadata; type graph; `SEMANTIC_WORLD` section | next free number |
| P4 phase 5 (type values) | `EXECUTABLE` (type constants, `LoadTypeConst`) | next free number |
| P5 phase 6 (plans) | `SEMANTIC_WORLD` section (plan pool); `EXECUTABLE` (plan opcodes) | next free number |
| P2 phase 7 (`const`) | new section `STATIC_BODIES`; `SEMANTIC_WORLD` section (static-use records) | choose an unused section tag and schema version at landing after inspecting the live artifact format |

"Next free number" is assigned when the landing merges, because P1 and P3 can land in either order. The state file records the number actually used.

### AD-9. Gate commands

`scripts/test.sh` is deleted from the working tree. `tools/scripts/test.sh` is untracked and resolves its root to `tools/` (`cd "$(dirname "${BASH_SOURCE[0]}")/.."`), so every lane that runs the Universe preflight looks for `tools/packages/universe/.telos` and fails; `tools/scripts/verify.sh` has the same root error. Neither script is cited. Plans cite the Cargo commands those lanes wrap, run from the repository root:

| Gate name | Commands |
|---|---|
| `preflight` | `cargo run -q -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc` |
| `ast` | `cargo test -p telos-ast --test integration` |
| `semantic` | `cargo test -p telos-semantic` |
| `type-meta` | `cargo test -p telos-type-meta` |
| `artifact` | `cargo test -p telos-compiler-artifact` |
| `core` | `preflight`, then `cargo test -p telos-core` |
| `core-integration` | `preflight`, then `cargo test -p telos-core --test core` |
| `invariants` | `preflight`, then `cargo test -p telos-core --test core invariants` |
| `lang <label>` | `preflight`, then `cargo test -p telos-core --test language-corpus <label>` |
| `incremental` | `preflight`, then `cargo test -p telos-core --test incremental` |
| `allocation` | `preflight`, then `cargo test -p telos-core --test artifact-allocation --features allocation-diagnostics` |
| `lsp` | `preflight`, then `cargo test -p telos-lsp` |
| `repl` | `preflight`, then `cargo test -p telos-repl --test repl_phase_b` |
| `native-surface` | `cargo run -p telos-native-surface-gen -- --root . --check` |
| `registry` | `python3 docs/specs/typing/tools/validate_registry.py` |
| `docs` | `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p <each touched crate>` |
| `workspace` | `native-surface`, `preflight`, `cargo test --workspace`, `cargo test --workspace --doc`, `cargo clippy --workspace --all-targets` |
| `bench-vm <names>` | `./benchmarks/vm/run.sh <names>` against [`benchmarks/vm/BASELINE.md`](../../../benchmarks/vm/BASELINE.md) |
| `bench-criterion <filter>` | `cargo bench -p telos-core --features benchmarks --bench vm_bench -- <filter>` |

If the scripts are repaired later, the state file records the new entry point; the plans keep the underlying commands.

### AD-10. Documentation and diagnostics

Every new Rust module starts with a `//!` doc and `#![deny(missing_docs)]`, so the lint enforces the rustdoc obligation locally even though the crate roots do not yet declare `missing_docs` ([Rust documentation guidelines](../../workflow/rust-documentation-guidelines.md)). Every new public item in an existing module gets a `///` doc, including fields and variants. Every new diagnostic code is added to `DiagnosticCode` in [`telos-semantic/src/diagnostic.rs`](../../../telos-semantic/src/diagnostic.rs) with both string mappings (`as_str` and `from_str`) and a catalog entry before the first test that expects it.

## Phase plan

Dependencies run downward. Phases on one row can proceed in parallel because they touch different subsystems.

| Phase | Plan | Unit | Depends on | Exit gate |
|---|---|---|---|---|
| 1 | P1 | Kind core over classifier types; classifier elaboration; canonical builtin resolution | — | P1 G1–G3: `semantic`, `core`, `invariants`; a grep gate proves no spelling-based builtin resolution remains |
| 2c | P3 | Module functions: parser, module class, resolution, lowering, imports | — | P3 G1–G5: `numerics.special` migrated to `fn`; `lang dispatch`, `lang functions`, `lang module-functions` pass |
| 2a | P1 | Pack binders as values; Tuple/Pack/Record facade rewrite | 1 | P1 G4–G5: `lang` pack corpus output unchanged; old spellings rewritten |
| 2b | P2 | Per-value static `data`; `type data` folds into `data`; static terms leave the type store | 1 | P2 G1–G4: `type data` corpus rewritten; cold and incremental results agree |
| 3 | P1 | Telescopes; `Kind::Bound` and `BoundType` | 1, 2b | P1 G6–G7: `Const`/`Apply`/`Arity`/`Proxy` corpus; closed kinds round-trip through metadata |
| 4 | P4 | `universe.typing` facades (incl. `Meta`, `BoundType`); shared algebra; `reflection.typing` slimmed | 1, 2a, 2b | P4 G1–G3: Universe canonical-source tests; algebra agreement |
| 5 | P4 | Runtime type values: `ValueTag::TypeForm`, interning, lazy constants, sealed `const native` protocol, class objects as instance types | 4 | P4 G4–G7: round trip, `==`/`hash` stability, zero allocation for compile-time types |
| 6 | P5 | Membership kernel: plans, runtime right side with `A & B`, type patterns, `catch` migration | 5 | P5 G1–G6: deferred type-test diagnostics shrink; flow-refinement corpus |
| 7 | P2 | `const` contract: eligibility query, static calls, `const native` registry, static IR in `.telosc` | 2b, 2c, 6 | P2 G5–G10: static corpus (calls, closures, raise, agreement); budget determinism |

Phases 1 and 2c start first. Phases 2a, 2b, and 2c are independent of one another. Phase 7 needs module functions (2c) only for `const fn`; `const` methods on `data` can land with 2b if phase 7 is split (P2 §9).

## Cross-cutting risks

| Risk | Where | Mitigation |
|---|---|---|
| Artifact format churn | `KindNode`, static-value encoding, static IR, executable constants | AD-8: one bump per landing; the committed Universe artifact is regenerated in the same commit |
| Bootstrap knot (`Kind`/`TypeForm`/`Type`) | Universe Tier 0 | AD-3: identities seeded primordially from the declaration catalog before ordinary loading; reflection never unrolls the knot |
| Corpus breakage from removed spellings | Universe sources, tests, examples, LSP fixtures | One migration commit per landing rewrites every old spelling; each plan lists the files |
| `catch` behavior change | handler selection no longer dispatches `is(_)` | P5 audit: the only `is(_)` overrides are `examples/symbolic/src/torture.telos:109` and the fixture `classes/is_override_single_method.telos`; neither steers a handler |
| Float agreement | `const native` | Admit only bit-exact operations; transcendental functions stay non-`const` |
| Name-resolution change for unqualified calls | module functions | Step 2 consults only the closed function set by exact selector; the ambiguity error keeps behavior explicit |
| Hot-path regressions | send, `is`, constant load | Bench gates in P3 (`bare_send`, `arith_send`), P4 (type constant loop), P5 (`is` loop); budget: no regression above 2% on the cited benchmarks |
| Committed artifact in a dirty tree | `artifacts/universe.telosc` is already modified in the working tree by unrelated work | Regenerate with `preflight` and stage it only in the commit of the landing that changed a schema |
