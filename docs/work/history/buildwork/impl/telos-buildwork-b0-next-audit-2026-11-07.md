# Telos Buildwork B0 — implementation and requirements audit

**Repository:** [`telos-lang/telos`](https://github.com/telos-lang/telos)  
**Audited branch:** `next`  
**Pinned HEAD:** [`dcf9b2f99416bcada45a31dc5c770300663f0c2e`](https://github.com/telos-lang/telos/commit/dcf9b2f99416bcada45a31dc5c770300663f0c2e)  
**B0 baseline:** [`c578b21e24ac1d19e81bfd741ac7f99decf219b0`](https://github.com/telos-lang/telos/commit/c578b21e24ac1d19e81bfd741ac7f99decf219b0)  
**Audit date:** 2026-11-07  
**Assessment:** **PARTIAL — NOT READY TO CLOSE B0 OR BEGIN B1 AS A CERTIFIED DEPENDENCY**  
**Evidence type:** read-only connected-GitHub source inspection, commit comparison, uploaded B0 plan, and recorded checkpoint results. **No post-change compilation or test execution was performed for this audit.**

## 1. Executive assessment

The two commits on `next` establish meaningful foundational work for **B0.1** (bodyless intrinsic type forms), **B0.2** (initial final-member syntax and semantic checking), and **B0.3** (syntax, partial elaboration, and focused tests for supertraits). They touch the appropriate compiler layers: AST/parser, canonical declaration records, checker, conformance evidence, artifact contracts, source indexing, compiler integration, Universe type forms, specifications and regression tests. They are not merely parser scaffolding.

Nevertheless, the **actual implementation is materially incomplete** against the committed [B0 execution plan](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/work/history/buildwork/impl/telos-buildwork-b0-implementation-plan.md). **B0.4 dispatchable existentials** and **B0.5 combined conformance blocks** do not have the required AST/parser representations. **B0.6 naming migration** is plainly unfinished; the Universe still declares `Testable`/`TypeTest` rather than `TestOf`/`Narrow`, and no iterator/core-trait migration files occur in the two-commit diff. **B0.7 acceptance** is not established: the checked-in Universe artifact has not been regenerated in this diff, the checkpoint has no current passing acceptance results, and a source-denied artifact bootstrap failure is expressly recorded as a pre-existing baseline blocker.

More significantly, three **semantic correctness / persistence faults** are visible in the work that *has* landed:

1. **Finality and dual intrinsic/native provenance are lost on artifact round-trip.** The semantic signature has `is_final`/`is_intrinsic`; the portable `CallableSignatureRecordV1` does not. Its importer explicitly sets `is_final: false`, and reconstructs `is_intrinsic` only from the mutually exclusive implementation-kind enum. A source-final native member therefore can become non-final after artifact import.
2. **The new supertrait closure and the artifact exporter disagree about requirement ownership.** Elaboration inserts inherited `TraitRequirementId`s (owned by the ancestor) into the child surface, but export requires every member's `requirement.owner == child declaration`. A child with an inherited requirement is thus subject to an explicit export rejection. In addition, no direct/transitive supertrait graph is serialized in `TraitSurfaceRecordV1`.
3. **A generic supertrait evidence path ignores type arguments.** It admits a goal by matching supertrait declaration and subject, without checking that the instantiated supertrait arguments equal the goal's arguments. This can infer `Parent<String>` from `Child<Int>` when only `Parent<Int>` follows. The newly added negative regression test should expose the defect if exercised on this exact code path; **its current execution status is unknown**.

**Disposition:** keep `LANG011.C1.P1` `IN_PROGRESS / PARTIAL`; classify B0 as **implementation incomplete with identified semantic blockers**. Do not treat the commit message “implement B0 language foundations” as gate evidence.

## 2. Provenance, authority and audit limits

### 2.1 Sources

The principal requirement source is the user-supplied `telos-buildwork-b0-implementation-plan.md` (1,604 lines), now also committed at [`docs/work/history/buildwork/impl/telos-buildwork-b0-implementation-plan.md`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/work/history/buildwork/impl/telos-buildwork-b0-implementation-plan.md). Its exit definition requires complete parser/AST, semantic evidence, compiler/Universe integration, artifact-only bootstrap, tooling, and tests. B0 explicitly excludes implementing B1 error values and the B2 class tower.

The [checkpoint](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/implementation/LANG011-buildwork-b0-foundations/C1-b0-language-foundations/CHECKPOINT.md#L73-L113) states `status: IN_PROGRESS`, `completion: PARTIAL`, `verification: BASELINE_BLOCKED`. The associated [P1 record](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/implementation/LANG011-buildwork-b0-foundations/C1-b0-language-foundations/LANG011.C1.P1-b0-implementation.md) likewise says the current implementation has **not been verified** against acceptance gates.

The [future Buildwork proposals](https://github.com/telos-lang/telos/tree/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/work/history/buildwork/ratified) specify the intended direction, but do not automatically supersede present normative [`docs/specs`](https://github.com/telos-lang/telos/tree/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/specs). This distinction is critical when evaluating whether source semantics were actually adopted.

### 2.2 Change inventory

Compared with B0 starting commit `c578b21e…`, `next` is **2 commits ahead**, changing **88 paths**. The implementation commit is [`b845b34e372b73adfeca2266d054ad7ad4410a3e`](https://github.com/telos-lang/telos/commit/b845b34e372b73adfeca2266d054ad7ad4410a3e) (“buildwork: implement B0 language foundations”), followed by [`dcf9b2f99416bcada45a31dc5c770300663f0c2e`](https://github.com/telos-lang/telos/commit/dcf9b2f99416bcada45a31dc5c770300663f0c2e) (“spec: define B0 modifier and finality rules”). The changed paths include `telos-ast`, `telos-semantic`, `telos-compiler-artifact`, `telos-core`, `telos-lsp`, `telos-modules`, Universe type sources, and selected specs/tests. **No `artifacts/universe.telosc` update appears in the comparison.** This proves *absence from this change set*, not whether someone built a temporary artifact locally.

### 2.3 Evidence grading

**Confirmed source defect** means a visible code branch or missing representation conflicts with a stated requirement. **Confirmed requirement gap** means the required feature is absent from the inspected source/wire shape or necessary adoption document. **Likely defect** means a source path strongly implies the failure but a focused executable probe is still recommended. **Unverified gate** means the source cannot establish a pass/fail without running the appropriate toolchain and bootstrap test. The report does **not** convert historical baseline test results into current-HEAD results.

The available audit environment could read the connected GitHub repository but could not obtain a local repository checkout or execute its compiler. Consequently, all B0.7 gates remain **unverified post-change** unless explicitly evidenced by a recorded current-HEAD run (none was found in the B0 checkpoint).

## 3. B0 feature completion matrix

| Scope | What landed | Critical missing work | Verdict |
|---|---|---|---|
| **B0.0 — baseline** | Exact starting revision, artifact digest/schema, baseline source build, previous failures and owners recorded | Current-HEAD results, updated artifact provenance, clean final checkpoint | **Baseline recorded; no final certification** |
| **B0.1 — `intrinsic type`** | `StaticDefinitionBody::Intrinsic`; classless nominal declaration creation; changed Universe forms; some parser/semantic and incremental tests | Full source/artifact acceptance, bodyless/alias/diagnostic edge matrix, no semantic-loss proof across old readers | **Substantial implementation; not gate-complete** |
| **B0.2 — `final`, `intrinsic native`** | Modifier token/order/AST flags, signature flags, subclass/inherent/trait final diagnostics, focused tests | **Artifact loses finality and combined provenance**; sanctioned intrinsic/native runtime behavior and complete negative matrix unverified | **Implemented in source; persistence unsound** |
| **B0.3 — supertraits** | `trait Child |= Parent + Other`; graph fields; closure algorithm; evidence path; several tests | **Generic argument check unsound**; **artifact export owner conflict**; no serialized graph; incomplete collision/substitution semantics | **Partial and blocked** |
| **B0.4 — `any Tr`** | No dedicated existential annotation form or parser branch located | AST, type-store node, dispatchability, packing, subtyping, evidence, runtime trait sends, tests, artifacts/spec adoption | **Not implemented** |
| **B0.5 — combined `impl`** | Existing single-head impl retained | `impl A + B for C` parser/AST and per-trait expansion, coherence, witnesses, source provenance and tests | **Not implemented** |
| **B0.6 — naming** | `BoundType` and bodyless type-form source edits | Required `TestOf`/`Narrow`, core traits, iterators and implementation names, compiler-known identities, docs and tests | **Not implemented as required** |
| **B0.7 — certification** | Artifact schema work for classless shells, limited metadata/LSP updates | Correct semantic wire contracts; fresh Universe artifact; artifact-only bootstrap; current parser/semantic/core/build/tooling gates | **Not certified** |

The distinction between B0.1 and B0.4/B0.5 is important: there is real new classless declaration machinery, but an existential type or combined conformance cannot be supplied by an incidental refactoring of existing forms.

## 4. Blocking findings: detailed analysis

### F-01 — P0: `any Tr` is not a supported type form

**Evidence:** [`telos-ast/src/ast.rs` `TypeAnnotationExpr`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-ast/src/ast.rs#L1054-L1120) has Reference, Application, ExactEnumCase, Union, Tuple, Callable, Unit, SelfType, projections, Record, TypeLambda, etc., but no existential variant. [`parse_type_atom`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-ast/src/parser.rs#L3612-L3667) accepts a parenthesized form, record, or identifier; it contains no `any` prefix parser. [`docs/spec/lang/objects/traits.md`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/specs/objects/traits.md#L995-L1005) still declares trait existentials undefined. The live [`type-values.md`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/specs/typing/type-values.md#L70-L89) explicitly disallows trait applications as first-class values.

**Effect:** `type AnyError = any Error`—the B1 acceptance fixture—cannot be expressed as a bona fide Telos type using the present syntax. A pre-existing `ExistentialEscape` analysis diagnostic is about local inference escape; it is **not** evidence of `any Tr` type support.

**Remedy:** add a distinct AST type form `Existential { trait_requirement, range }`; a canonical type-store node with trait identity, type arguments and valid associated specializations; well-formedness/dispatchability checks; `T |= Tr` → `T <: any Tr`, `any Child <: any Parent` when elaborated supertraits justify it, and `any Tr |= Tr` only for dispatchable traits; concrete runtime evidence and witness lookup; no `Dynamic` fallback; and artifact round-trip tests. Precisely define **object safety** including `Self` positions, class-side requirements, associated type witnesses, generic methods and defaults. Do not imply object-safe dispatch merely from the word `trait`.

### F-02 — P0: combined conformance grammar and semantics are absent

**Evidence:** [`ImplKind::Conformance`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-ast/src/ast.rs#L837-L860) still contains **one** `trait_ref: TypeAnnotation`. [`parse_impl`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-ast/src/parser.rs#L5482-L5520) parses one `first_head`, then tests directly for `for`; there is no `+`-separated conformance-head list. The source's conformance model is keyed by one [`ResolvedConformanceHead.trait_ref`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/impls.rs#L516-L549).

**Effect:** the syntax `impl Error + ArgumentFailure for ArgumentError { ... }` is not implemented; no independent conformance products or per-trait coherence exist for a shared source body.

**Remedy:** represent one source group with ordered trait heads and original spans; lower each to a distinct canonical conformance head retaining a *shared* source-impl provenance identifier; resolve equivalent requirements across traits without duplicate callable emission; handle associated bindings with qualified owner identity; check orphan/coherence/overlap independently. Explicitly reject duplicate or contradictory heads. Preserve original diagnostics and formatter/LSP declaration mapping.

### F-03 — P0: `final` disappears when importing semantic artifacts

**Evidence:** live [`CallableSemanticSignature`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/signature.rs) and parser/member AST retain `is_final`. [`CallableSignatureRecordV1`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-compiler-artifact/src/semantic/world.rs#L211-L230) has **no final/intrinsic flags**. [`export_callable_signature`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/artifact/export.rs#L3497-L3605) emits implementation kind and ordinary native metadata but not finality. [`import_callable_signature`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/artifact/import.rs#L3760-L3792) reconstructs:

```rust
static_call_contract: import_static_call_contract(&record.static_call_contract),
is_final: false,
is_intrinsic: matches!(implementation, ImplementationKind::Intrinsic),
```

The second line is a **semantic downgrade**. The third also loses `intrinsic` on a declaration represented as `ImplementationKind::Native` with a separate intrinsic flag (the intended `intrinsic native` case).

**Effect:** subclass/conformance checks, direct/final binding decisions, and later proxy finality can disagree between a source-built semantic image and its source-free imported equivalent. Merely increasing the schema from V11 to V12 for other changes does not fix a record that omits these fields.

**Remedy:** introduce versioned wire fields for `is_final` and `is_intrinsic`, or a canonical modifier bitset with explicit validated combinations; preserve both on export/import and every query root that carries a signature; reject or deliberately migrate older artifacts that cannot prove finality, rather than defaulting to false. Prefer a new semantic-world schema revision and explicit compatibility floor, with hostile-artifact validation for impossible flags. Add source→artifact→import assertions for a final method, final trait default, intrinsic-only facade, native-only method and sanctioned dual-owned intrinsic/native member.

### F-04 — P0: inherited trait requirements conflict with the artifact export invariant

**Evidence:** [`elaborate_supertrait_closures`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/traits.rs#L879-L960) inserts ancestor entries into a child by `new_surface.members.insert(req_id.clone(), member.clone())`; `req_id.owner` remains the ancestor trait. Yet [`export` of trait surfaces](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/artifact/export.rs#L5100-L5130) expressly rejects `&requirement.owner != decl_id` and also expects the callable owner/signature to be the currently exported declaration. These assumptions are mutually incompatible whenever an ancestor supplies an effective member.

**Minimal source example:**

```telos
trait Parent { ping() -> Int }
trait Child |= Parent { pong() -> Int }
```

After elaboration, the effective `Child` surface contains `Parent.ping` with its parent owner. If the exporter sees the elaborated surface, its owner check rejects the inherited entry. This is a **code-derived failure prediction**; a fresh artifact export test is necessary to record the actual diagnostic on this branch.

**Remedy:** make one representation authoritative: store **declared requirements** under their declaring trait and **inherited effective requirements** as owner-preserving references with a separate effective-view index, or encode a specific `inherited_from` provenance rather than rewriting ownership. Export either declared-only surfaces **plus graph and deterministic elaboration** on import, or export both graph and explicit checked effective closure. Do not copy ancestor callable identities into child-owned record slots. Test direct, transitive, diamond and cross-module inheritance from an imported artifact.

### F-05 — P0: generic supertrait proof omits argument equality

**Evidence:** [`telos-semantic/src/generic_evidence.rs` lines 1237–1245](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/generic_evidence.rs#L1237-L1245) returns `Proven` when `supertrait.declaration == key.trait_ref.declaration` and the subjects agree. It does not compare `supertrait.arguments` (after substitution) with `key.trait_ref.arguments`.

**Counterexample:**

```telos
trait Parent<T: Type> {}
trait Child<T: Type> |= Parent<T> {}
class Carrier {}
impl Child<Int> for Carrier {}

// Legitimate: Carrier |= Parent<Int>
// Invalid:    Carrier |= Parent<String>
```

The direct branch is capable of proving the invalid second goal because it considers the name `Parent` sufficient. It is not rescued by the subsequent generic-constraint path: the early return precedes that path. [`generic_supertrait_evidence_preserves_parent_arguments`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/tests/semantic/capabilities/supertraits.rs#L101-L159) already contains precisely the **negative** `Parent<String>` case. Its presence is positive coverage intent, not evidence it currently passes.

**Remedy:** instantiate each declared `Child<A...> |= Parent<F(A...)>` edge through the actual `Child` application using canonical type substitution, then require exact canonical `TraitRef` equivalence, including all generic arguments/associated specializations. Preserve `Unknown`/`Blocked` states instead of manufacturing a proof when substitution is unresolved. Extend tests to `Parent<List<Int>>`, multiple parameters, differently instantiated diamonds and unrelated same-head applications.

### F-06 — P1: supertrait requirement/default and associated-type collision handling is first-wins

**Evidence:** [`elaborate_supertrait_closures`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/traits.rs#L929-L956) tests only selector + dispatch side before inserting an inherited callable requirement, and only associated **name** before inserting an associated type. On collision, it simply skips later entries. No signature compatibility, generic instantiation, requirement provenance reconciliation or default ambiguity is checked there.

**Counterexamples needing policy:**

```telos
trait A { item() -> Int = 1 }
trait B { item() -> String = "s" }
trait C |= A + B {} // must not arbitrarily choose whichever is visited first
```

```telos
trait A { type Item: Type }
trait B { type Item: Kind }
trait C |= A + B {} // must diagnose or require explicit owner qualification
```

**Effect:** trait declaration order can determine effective method type/default when the nominal trait algebra requires an explicit conflict rule. Silent first-wins is not coherent evidence and may produce bad code generation or import nondeterminism.

**Remedy:** construct keyed groups of inherited requirements; compare canonical specialized callable signatures and associated domains; deduplicate *identical* origins for diamonds; diagnose incompatible signatures, conflicting provided defaults and ambiguous associated bindings; record deterministic provenance. The plan itself requires these decisions in §10.6, but they have not been implemented in this closure algorithm.

### F-07 — P1: supertrait closure copies unspecialized ancestor requirements

**Evidence:** the same loop obtains ancestor surfaces by declaration and copies `member.clone()` and `assoc_req.clone()`. It does not substitute an edge such as `Parent<List<T>>` into each inherited signature while elaborating `Child<T>`. [`TraitSurface.direct_supertraits`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/traits.rs#L439-L459) records a `TraitRef`, but that metadata is not applied to the cloned signature or associated requirement.

**Effect/risk:** for `Parent<U> { get() -> U }` and `Child<T> |= Parent<List<T>>`, the effective child contract must require `get() -> List<T>`, not a free parameter owned by `Parent`. The observed copier does not itself establish this. A later resolver might specialize some queries, so the *end-to-end* bug needs a targeted typed fixture. However, the current closure representation and provenance are insufficient to make source/artifact parity self-evident.

**Remedy:** retain parent-origin member IDs and instantiate their signature **at use sites** through the canonical edge-substitution chain, or build well-scoped, substituted effective members with explicit origin and dependency metadata. Test both member dispatch and associated binding under nested generic edges, not merely the type-argument evidence test with an empty parent trait.

### F-08 — P1: no supertrait graph in the portable trait record

**Evidence:** live `TraitSurface` stores [`direct_supertraits` and `transitive_supertraits`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/traits.rs#L439-L459). [`TraitSurfaceRecordV1`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-compiler-artifact/src/semantic/world.rs#L1498-L1506) stores declaration, generic signature, header source, members, associated types and diagnostics—**no graph edges**. [`export_trait_surfaces`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/artifact/export.rs#L5163-L5174) accordingly writes no graph.

**Effect:** an image-backed semantic session cannot reconstruct declared supertrait implications from this record alone. This is independent of the inherited-member owner conflict: even an empty trait with `trait Child |= Parent {}` has a meaningful evidence edge absent from the wire.

**Remedy:** serialize direct canonical `TraitRef`s with their type arguments, or serialize another stable graph product that is loaded before evidence inference. Recompute transitive closure deterministically, with cycle and collision verification, after import; do not persist unchecked or process-local type IDs. Add import-only generic evidence tests.

### F-09 — P1: the prescribed B0.6 naming migration is incomplete

**Evidence:** [`packages/universe/src/typing/types.telos` lines 18–39](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/packages/universe/src/typing/types.telos#L18-L39) still declares and exports `Testable<B>` and `TypeTest<B>`, with an `impl TypeTest<B> for Testable<B>`. The current [`type-values.md` specification](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/specs/typing/type-values.md#L37-L100) uses the same old forms. The diff changed no iterator source module or core-trait declaration file needed for the plan's `Addable`→`Add`, `Iterable`→`Iterate`, `Iterator`→`Iter`, `-Iterator`→`-Iter`, etc.

**Required rename ledger from plan §13:**

| Old | Intended new | Audited status |
|---|---|---|
| `Addable`, `Subtractable`, `Multipliable`, `Negatable` | `Add`, `Sub`, `Mul`, `Neg` | No corresponding source migration in this diff |
| `IntegerPower` | `Pow` | No corresponding source migration |
| `Iterable`, `Iterator`, `IterableSupport` | `Iterate`, `Iter`, `IterSupport` | No iterator migration in this diff |
| `RealEmbeddable`, `BasisRealizable` | `EmbedReal`, `RealizeBasis` | No corresponding source migration |
| `Testable`, `TypeTest` | `TestOf`, `Narrow` | **Old exported names directly confirmed** |
| `*Iterator` concrete implementation names | `*Iter` | No corresponding migration in this diff |

**Remedy:** perform a repository-wide *symbol inventory* that distinguishes executable source from historical docs; update all Universe declarations, imports, all project packages/tests/fixtures, compiler-known IDs, native registry entries, serializer metadata, generators, documentation and tooling in a coordinated but bisectable cut. Do not introduce two canonical trait/type identities under an old alias unless an explicit compatibility policy authorizes it. Confirm the actual proposed semantic contract before treating all renames as mechanical (see §7.3).

### F-10 — P1: current owning specifications explicitly contradict new language behavior

**Evidence:** current [`docs/spec/lang/objects/traits.md` §Boundaries](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/specs/objects/traits.md#L995-L1005) expressly says there is no trait inheritance/supertrait mechanism, no `any Trait` equivalent; earlier it says `TypeTest<B>` cannot be used as an existential annotation ([lines 90–98](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/specs/objects/traits.md#L90-L98)). [`docs/spec/lang/objects/impl.md`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/specs/objects/impl.md#L118-L145) documents one trait per conformance and does not adopt combined blocks. In contrast, [`source-declarations.md`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/specs/source-declarations.md#L9-L41) now adopts final and independent intrinsic/native meanings, while [`type-level-domains.md`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/specs/type-level-domains.md#L90-L107) adopts bodyless intrinsic type declarations.

**Effect:** different spec owners describe mutually incompatible languages. This is an adoption defect, not proof that future Buildwork proposal documents are themselves invalid. B0's stated contract requires deliberate, limited amendments to *all* affected current owners.

**Remedy:** amend trait, impl, type formation, type values, source declaration, native/intrinsic implementation, iteration/core traits and terminology owners in lockstep with each feature; update examples, invalid-program sections, diagnostic catalogs and cross-links. Explicitly label deferred B2/B3/B7 rules instead of copying entire Buildwork proposals prematurely.

### F-11 — P1: source-only tests for B0.2/B0.3 do not prove artifact/runtime contracts

**Evidence:** newly added [`final_declarations.rs`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/tests/semantic/capabilities/final_declarations.rs) checks signature flag and a handful of local overwrite cases. Newly added [`supertraits.rs`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/tests/semantic/capabilities/supertraits.rs) checks direct/transitive inheritance, generic assumption evidence, cycles and a non-conflicting diamond. No B0.4/B0.5 tests could be identified in the new test additions. No new artifact round-trip test for finality or graph closure occurs in the two-commit diff, although the artifact test file received some unrelated/structural changes.

**Effect:** even a passing local semantic test suite could miss the source-free semantic losses in F-03/F-04/F-08, runtime native-route differences, and cross-module authority/collision defects.

**Remedy:** add three layers of fixtures for every capability: (a) parser and semantic contract, (b) imported/serialized contract equality, and (c) runtime execution where semantics require it. Where test harnesses use a synthetic Universe, include one canonical Universe source-driven counterpart.

### F-12 — P1: no B0.7 completion evidence; pre-existing source-denied blocker remains

**Evidence:** the [checkpoint baseline ledger](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/implementation/LANG011-buildwork-b0-foundations/C1-b0-language-foundations/CHECKPOINT.md#L73-L94) reports a pre-B0 Universe source build of 181 modules **passing** and a fresh-artifact source-denied test **failing** because the runner invoked `UniverseSourceProvider::source_text` while source was denied. Parser baseline was **364 passed, 1 failed, 1 ignored**, with a lexer failure on `2iq`. These are historical *starting-state* results, not current-HEAD results. The checkpoint [lines 97–113](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/implementation/LANG011-buildwork-b0-foundations/C1-b0-language-foundations/CHECKPOINT.md#L97-L113) explicitly says no B0 acceptance gate is claimed. `artifacts/universe.telosc` is unchanged by the compared commits.

**Effect:** neither fresh canonical source bootstrap nor source-denied artifact bootstrap has demonstrated success for the current implementation. The known source-denied failure must not be mislabeled as introduced by B0, but it remains a *hard exit blocker* under the B0 plan.

**Remedy:** independently fix and verify source-denied artifact bootstrap under its actual owner; avoid using that issue to waive the B0 gate. Then regenerate the canonical artifact with exact commit and digest; run source bootstrap and source-denied compilation in isolated clean processes; record command, exit code, source-denial enforcement, output artifact SHA-256, schema/ABI identity and test counts in the checkpoint.

### F-13 — P2: syntax/provenance and B0.2 dual-owned behavior require stronger proof

The modifier parser has meaningful work: [`parse_declaration_modifiers`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-ast/src/parser.rs#L4910-L5055) recognizes `final` and maintains separate `is_intrinsic`; it allows `intrinsic native` by changing `implementation` to `Native`. [`CallableSyntaxRef`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/checker/declaration_signature.rs#L293-L314) feeds these flags into semantic signatures. This is a sound **direction** of representation design.

What is **not established** is a sanctioned member such as the future `Behavior#>>` compiling through both forms—operator lowering and native runtime method—with *one identity* and agreement of results. The current `final_declarations.rs` tests do not cover dual ownership. Also inspect rejection of arbitrary `intrinsic native` on unapproved members, illegal bodyless `final` trait requirements, final getter/setter/index pairs, class-side final overrides, finality through a supertrait and `final` under generic specializations. These are required semantic checks, not merely parser spelling tests.

### F-14 — P2: lifecycle metadata has a repository identity typo

[`docs/implementation/LANG011-buildwork-b0-foundations/PROGRAM.md` line 8](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/docs/implementation/LANG011-buildwork-b0-foundations/PROGRAM.md#L1-L10) says `repository: aureat/telos-lang`, whereas the actual audited repository is `telos-lang/telos`. Correct this to keep automation/citation provenance unambiguous; it is **not** a semantic blocker.

## 5. Positive implementation findings

### 5.1 Genuine bodyless intrinsic forms

The source AST introduces `StaticDefinitionBody::Intrinsic`; the parser accepts a missing static definition body only when the declaration is intrinsic ([parser lines 1799–1845](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-ast/src/parser.rs#L1799-L1845)). The canonical declaration table defines [`classless_intrinsic_type`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/declarations.rs#L215-L242), which allocates a nominal form and deliberately stores `class_object_type: None`. The Universe baseline predeclaration path also constructs classless forms ([canonical_baseline lines 189–253](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/canonical_baseline.rs#L189-L253)). Existing static-definition evaluation deliberately excludes these bodyless declarations ([static_definition lines 494–497](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/static_definition.rs#L494-L497)), which is correct if the declaration table is the unique owner.

The [`bodyless_intrinsic_types_publish_classless_nominal_declarations` test](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/tests/semantic/integration/workspace.rs#L103-L143) checks `Opaque`, applied `Form<Int>`, absence of class-object projection and absence from static aliases/definitions. This is substantive coverage. The portable [`DeclarationShellV2`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-compiler-artifact/src/semantic/aggregates.rs#L60-L103) now allows an optional `class_object_type` under semantic-world V12. That is a useful persistence foundation, although it needs current-HEAD round-trip and compatibility tests.

### 5.2 Initial finality in canonical source semantics

The checker explicitly rejects an override of an ancestor-final member ([`checker/declaration.rs` lines 17–79](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-semantic/src/checker/declaration.rs#L17-L79)). Focused regression tests cover source signature propagation, subclass override, inherent impl replacement, trait final native declaration, attempted conformance replacement and inherent member conflict. The implementation correctly treats finality as a property of a member, not a final class. **These successes exist only at the inspected source-semantic level until F-03 is repaired.**

### 5.3 Initial supertrait graph and non-conflicting inheritance

`TraitDef.supertraits` and `TraitSurface` direct/transitive fields are present. The parser accepts `trait Bottom |= Left + Right` ([parser lines 5585–5622](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/telos-ast/src/parser.rs#L5585-L5622)); cycle traversal, closure and requirement inheritance exist; source tests cover direct, transitive, self/mutual cycle and identical diamond inheritance. The major issue is not a missing graph *concept*, but a failure to make this graph **instantiation-correct, collision-safe, artifact-portable and proof-safe**.

### 5.4 Work was confined largely to the B0 boundary

The compared diff does not claim to have migrated B1 error classes or rewritten B2 `Any`/`Value`/`Data`/`SumData` ontology. [`packages/universe/src/typing/types.telos`](https://github.com/telos-lang/telos/blob/dcf9b2f99416bcada45a31dc5c770300663f0c2e/packages/universe/src/typing/types.telos#L3-L37) appropriately still declares `Any` as an intrinsic type for this phase; B2 later converts it to a root class. This staged separation is consistent with the B0 out-of-scope list. It should not be mistaken for success on the unimplemented B0 core renames.

## 6. Requirements for completing each B0 subphase

### B0.0 — baseline/control-plane requirements

- Pin `next` and exact artifact build input SHA, and distinguish `main` divergence from the original no-divergence starting snapshot.
- Correct the program metadata repository identity and update lifecycle status using **executed** checks, not implementation-commit labels.
- Record current compiler/native/semantic schema numbers, compiler executable build revision, artifact hash, test environment and known baseline exceptions.
- Classify the source-denied failure under a named owner and acceptance dependency; preserve the original pre-B0 failure as historical evidence.

**Exit:** a reproducible, clean, revision-pinned B0 evaluation environment and a checkpoint ledger that separates baseline failures from regressions.

### B0.1 — intrinsic type completion

- Preserve declaration identity, generic application/kind formation, binding ownership, static evaluation and diagnostic precision across source and artifact import.
- Reject ordinary bodyless `type X`, inappropriate bodies/modifiers on intrinsic type classifiers, duplicate/redefined declarations, uninhabited or badly kinded applications, class instantiation and class-only member operations.
- Check the specialized `intrinsic type Type`, `Any`, `Never`, `TypeForm`, `AnyForm`, `SubtypeOf`, `Testable` (pre-rename), `Meta` and `BoundType` forms without pulling B2 changes forward.
- Audit remaining `intrinsic type data` compatibility facades; classify rather than blindly delete compiler-owned pack/row forms.
- Run source and image-backed semantic tests for the same nominal identities, and incremental remove/re-add tests against stale class-object projections.

**Exit:** no manufactured runtime class or class-object type for a bodyless intrinsic classifier and identical declaration semantics after artifact round-trip.

### B0.2 — finality and modifier completion

- Persist `is_final` independently of runtime implementation kind; persist `is_intrinsic` even when the runtime mechanism is native.
- Make illegal combinations fail explicitly, especially unsanctioned dual ownership and bodyless final requirements. Define native trait-provided defaults without treating an arbitrary missing body as an executable implementation.
- Check instance/class sides separately, including getters/setters/indexers, inherited effective members, generic classes, traits, supertraits and combined conformance splits.
- Ensure semantic fingerprints, inherited indexes, source metadata, and every emitted runtime/native dispatch record retain finality when necessary.
- Define devirtualization only to the extent B0 can prove; DispatchWorld and interceptors remain future phases, but B0 must not give incorrect guarantees that silently survive unsafe dynamic publication.

**Exit:** source and artifact agree about finality, intrinsic ownership, native route existence, and final override prohibitions.

### B0.3 — supertraits completion

- Canonicalize fully instantiated trait applications at each direct edge; preserve generic arguments, associated specializations, source ranges and declaration provenance.
- Reject cycles at declaration/instantiation level under bounded queries; canonicalize a diamond without accidentally suppressing an incompatible repeated application.
- For each inherited member/associated binding, form the effective requirement under the correct edge substitution. Retain the *declaring* owner separately from the child effective-surface view.
- Reconcile same-selector methods, provided defaults and associated names by explicit compatibility/ambiguity rules. Do not first-win silently.
- Repair generic evidence: compare substituted trait refs, not trait declarations alone. Validate negative evidence and fail-closed blocked/unknown queries.
- Version and serialize supertrait edges and provenance; import them before recomputing evidence and effective surfaces; validate cross-module ownership.
- Add incrementality and artifact-only tests for graph modifications, diamond edges, changed generic arguments and default conflicts.

**Exit:** direct/transitive/diamond conformance evidence is sound and reproduces identically after artifact bootstrap.

### B0.4 — existential completion

- Add `any Tr` syntax and canonical semantic type representation; reject unsupported dispatchable-trait contracts with precise diagnostics.
- Specify packing/coercion: existential `any Tr` remains the underlying value semantically, while the runtime carrier/evidence mechanism is private to implementation.
- Preserve witness selection for trait methods and defaults; no `Dynamic` downcast or untyped message send. Respect the nominal trait conformance law and generic specializations.
- Define existential `<:`/conformance relations including supertraits, and disallow arbitrary unrelated trait evidence leakage.
- Establish portable runtime evidence identity without prematurely committing the future B3 exact-reification ABI. If B1 cannot execute `AnyError` on this substrate, do not close B0.
- Add positive/negative, generic, nested, return/store, runtime dispatch and artifact tests.

**Exit:** the B1 `AnyError` skeleton can store, pass, return and call the `Error` trait requirements through `any Error` without relying on `Dynamic`.

### B0.5 — combined conformance completion

- Parse and represent ordered `impl A + B for C` trait heads with one source block and distinct canonical conformance products.
- Reuse shared method bodies only after checking each requirement signature and dispatch-side identity; keep independent conformance coherence and witness selection.
- Resolve association of same-name associated types across different traits, with qualified syntax or diagnostics based on an adopted owner specification.
- Preserve provenance, source span, incremental dependency edges, portable artifact IDs and compatibility with existing single-trait code.
- Check finality through each split conformance and detect duplicate head/conflicting prior impls deterministically.

**Exit:** two independent trait proofs and executable witnesses arise from one source block, with no synthetic intersection-trait identity.

### B0.6 — rename completion

- Apply the complete rename ledger in §4/F-09, checking not just source text but canonical declaration references, compiler/native catalogs, ABI metadata, package exports, tests, docs and tools.
- Distinguish an actual semantic redesign from a pure rename: `Narrow` is not automatically an identical contract to `TypeTest`, and `Iterate` may have broader ownership than `Iterable`.
- Decide whether temporary compatibility aliases exist. They must not introduce duplicate semantic identities, and they need removal owners/dates.
- Verify no active references to old identities after migration, except explicitly audited compatibility points.

**Exit:** exactly one recognized identity per new capability/form, and canonical Universe plus dependent packages compile under the new vocabulary.

### B0.7 — toolchain, artifacts and gate closure

- Implement/review LSP semantic tokenization and hover for `final` and `any`, source-index graph for supertraits, navigation and document rendering for combined impls, and formatter/printer round-trips if supported.
- Bump and validate *all* affected wire schemas/ABI identities. A schema increase by itself is insufficient; check actual field fidelity under source→wire→import.
- Regenerate the canonical Universe artifact via the repository's established builder. Record exact source commit, digest, compiler version and artifact version.
- Run isolated source build, fresh artifact build, and source-denied compilation in a distinct process with source truly unavailable; do not use cached source fallback as an apparent pass.
- Compare live/imported semantic products and dispatch behavior for a fixed B0 fixture corpus.

**Exit:** a complete checkpoint with recorded passing commands/outputs and explicit no-go regression policy. **The current source-denied pre-existing failure cannot be waived while retaining the stated B0 exit contract.**

## 7. Gaps and ambiguities in the original B0 plan itself

### 7.1 The plan puts artifact certification too late in the dependency chain

The original sequence groups source-free bootstrap under B0.7, but finality and supertrait edges materially alter the **semantic authority** persisted in artifacts during B0.2/B0.3. F-03/F-04/F-08 show the consequence: schema representation is changed enough to support classless shells, but not upgraded consistently for adjacent new features. The corrected plan should require a **source→artifact→import micro-gate after every semantic subphase**, reserving B0.7 for full integration and independent-process certification. Failure of a portable semantic product should block the next dependent subphase.

### 7.2 Supertraits require an explicit effective-surface ownership model

The plan asks for a supertrait graph, closure and collisions but does not normatively choose between materializing inherited requirements into children and retaining inherited **references to ancestor-owned requirements**. That ambiguity became a real exporter incompatibility. The implementation contract must define three distinct identities: `(declaring trait, source requirement)`, `(specialized requirement in applied child environment)`, and `(selected witness for an exact conformer)`. They can reference one another, but must not be collapsed. A portable graph, provenance and deterministic elaboration are mandatory.

### 7.3 “Mechanical naming migration” is an unsafe blanket classification

The plan §13 calls all renames mechanical. Some are: `MappedIterator`→`MappedIter` is largely an identifier change, subject to public API migration. Others potentially change contracts: proposed `Narrow<B>` has a default `admits` in terms of `narrow`, while the current `TypeTest<B>` form declares both as requirements; `Iterate` is intended to subsume the old iteration/`IntoIterator` distinction. The plan must **separate identity/spelling changes from law, trait-member and call-surface changes**. For non-isomorphic contracts, specify migrations and tests rather than relying on search-and-replace.

### 7.4 Existential scope needs an executable B1-oriented object-safety contract

The plan says reject unsupported `Self` argument positions, class-side requirements and unsatisfied associated types, but does not fully pin the semantics of generic trait methods, provided trait defaults, associated type specializations and static-only members under `any Tr`. An implementer could choose an insufficient predicate and only discover B1 breakage when `AnyError` tries to raise or report causes. Before implementation, ratify a small table: legal member shapes, prohibited member shapes, required witness data and runtime dispatch behavior, using `Error` and `Narrow<B>` as concrete counterexamples/test fixtures. This is distinct from B3's future exact descriptor representation.

### 7.5 Supertrait evidence must be parameter-aware, not name-aware

The plan correctly says evidence implication must preserve generic arguments, but its checklist does not give a formal proof rule. Add:

```text
Given C<α...> |= P<F(α...)> as a declared supertrait edge,
and evidence v: S |= C<A...>,
then derive S |= P<F(A...)> only after canonical substitution and
satisfaction of P's full instantiated requirements.

Never derive S |= P<B...> from equality of P's declaration head alone.
```

Where the solver cannot reduce all type terms, it must preserve a symbolic obligation or return Blocked/Unknown, not a proof.

### 7.6 Finality, native body provision and compiler-owned operators need three separate flags

The current plan separates `intrinsic`/`native` metadata in principle, but the phrase “final provided member” still requires a definition of **provided executable body** for a native trait member and a sanctioned intrinsic-with-no-runtime-route operator. The source shape `final native raise() -> Never` needs an actual canonical native implementation, not simply a `default_present` boolean. Specify native catalog registration, runtime route presence, operator facade absence, and artifact representation as independent invariants. Reject unsupported `intrinsic native` combinations in semantic analysis even if the parser can tokenize them.

### 7.7 Combined impls need a source-group identity and associated-binding qualification policy

The plan suggests a list of heads but under-specifies how the compiler and debugger represent one implementation source body used by multiple trait conformance products. Define a stable *group* identity distinct from the per-trait `ImplId`, so source indexing, diagnostic deduplication, incremental fingerprints, code-emission ownership and artifact relocation can all agree. Make the behavior of `type Item = ...` when both traits declare `Item` explicit: either allow `A::Item = ...`/`B::Item = ...` or reject with a precise unresolved-ownership diagnostic until the grammar is ratified.

### 7.8 Native/artifact ABI compatibility policy must be a first-class design decision

The B0 plan says “bump schema if required” but does not specify which old versions may still be read, which old metadata can be upgraded losslessly, or how a source-free process determines semantic incompatibility. Add a **compatibility matrix** by schema: unchanged source name aliases versus changed semantic records versus removed primitive identities. Especially for `final` and supertraits, **unknown metadata must fail closed**. Do not reconstruct a missing `is_final` flag as false or a missing graph as empty, because both grant incorrect replacement/evidence behavior.

### 7.9 Certification is structurally blocked by a pre-existing failure

The B0 plan mandates source-denied success, but the starting checkpoint documents a failing source-denied runner. The plan should explicitly name this as a **cross-program prerequisite**, identify the responsible artifact/bootstrap owner, and isolate it from B0 source regressions. It should *not* weaken the exit gate; instead it should run the fix in parallel with B0 feature work, so the final phase does not discover a known blocker too late.

### 7.10 The B0→B1 acceptance fixture needs a test-owned minimal Universe

The plan's sample B1 `Error` skeleton is appropriately illustrative, but it risks accidentally testing B1 semantics—raised envelopes, `Result` migration, class-tower placement—rather than B0 language substrate. Add a standalone fixture under a disposable module with `trait ErrorLike`, `any ErrorLike`, a `final native` provided member backed by a test catalog, a grouping supertrait, and a combined impl. Verify parsing, formal conformance, existential dispatch and artifact-only execution. The **real** B1 error migration then consumes these already-certified language mechanisms without becoming the first integration test.

### 7.11 Scope of `final` across later DispatchWorld/proxy phases

B0 can enforce ordinary source redefinitions without implementing `DispatchWorld`; nevertheless its signed metadata, native route identity and finality proof must be future-compatible. The plan should explicitly state that B0 does **not** claim to implement future interception bypass, world publication compatibility, or direct-binding guards. It should preserve enough information for those later phases and avoid assuming current source-level flags alone enforce runtime policy.

### 7.12 Benchmark and incremental evidence are under-specified

The plan has an incremental section but no clear baseline budgets for new trait closure/evidence operations. Require stable fixture counts and recomputation metrics for supertrait graph updates, deep/diamond inheritance, generic argument changes and combined impl splits. The goal is not optimization at B0, but detecting accidental quadratic walks, unbounded DFS on cycles, repeated source reads and invalidation that leaks old proofs.

## 8. Recommended corrected implementation sequence

The sequence below preserves B0's semantics and downstream boundaries while moving persistence checks earlier:

| Order | Action | Required exit artifact / proof |
|---|---|---|
| **R0** | Freeze `next` HEAD, current specs, baseline blockers, checkpoint | Reproducible baseline and source/artifact gate inventory |
| **R1** | Repair **B0.3 correctness**: substitute generic supertrait refs, reconcile requirement/default/associated collisions, preserve owner provenance | Negative generic proof test, conflict tests, checked diamond tests |
| **R2** | Repair **portable contracts** for B0.1–B0.3: final/intrinsic flags, supertrait edges, effective views and schema compatibility | Source→artifact→import parity for classless forms, final, generic supertraits |
| **R3** | Finish **B0.2 runtime semantics** for sanctioned `final intrinsic native` and native trait defaults | Source and artifact runtime tests, illegal-combination tests |
| **R4** | Ratify and implement **B0.5 combined conformance** on stabilized conformance/requirement ownership | Per-trait coherence and witness tests, group provenance and artifact parity |
| **R5** | Ratify and implement **B0.4 existentials** on stabilized trait/evidence semantics | `any ErrorLike` packs, dispatches, stays non-Dynamic, persists correctly |
| **R6** | Perform **B0.6 naming/capability cut** with separate pure-rename and semantics-changing ledger | No old active names, one builtin identity, package/spec/tooling consistency |
| **R7** | Fix source-denied pre-existing blocker if not already repaired; regenerate Universe and execute **B0.7 integration suite** | Fresh canonical artifact hash, source and artifact-only test logs, gate ledger |
| **R8** | Close checkpoint only after all requirements pass | Completed plan record with exact code revision, commands, counts and explicit exceptions |

R4 before R5 follows the plan's pragmatic rationale that conformance identity/owner products should settle before existential evidence packaging. R1 and R2 are **not optional refactoring**: they repair defects already introduced by partial B0.

## 9. Specific regression suite to add

The following are *proposed tests*, not executed test outcomes. They should be implemented as fixture files in the repository's existing test structure, not treated as an alternate compiler specification.

### 9.1 Generic supertraits and collisions

```telos
trait Parent<T: Type> { get() -> T }
trait Child<U: Type> |= Parent<List<U>> {}
class Holder {}
impl Child<Int> for Holder { get() -> List<Int> { [1] } }

// Positive: Holder |= Parent<List<Int>>; get() -> List<Int>.
// Negative: Holder !|= Parent<List<String>> and !|= Parent<Int>.
```

```telos
trait A { choose() -> Int = 1 }
trait B { choose() -> String = "bad" }
trait C |= A + B {} // ERROR: incompatible inherited selector contract/default
```

Add one generic diamond where two paths reach `Parent<Int>` (valid deduplication) and another where they reach `Parent<Int>` and `Parent<String>` (distinct obligations; no name-only coalescing).

### 9.2 Finality and artifact-import equivalence

```telos
class Base { final ping() -> Int = 1 }
class Sub is Base { ping() -> Int = 2 } // ERROR, from source and imported Base
```

```telos
trait Base { final native ping() -> Int }
trait Child |= Base {}
class Implementation {}
impl Child for Implementation { ping() -> Int = 2 } // ERROR after source and artifact import
```

Test import/export of both `is_final = true` and `is_intrinsic = true` for a supported dual-owned native member; test old artifacts lacking the new fields are rejected where required.

### 9.3 Existentials and combined conformances

```telos
trait Named { name -> String }
trait Numbered { number -> Int }
data Both(name: String, number: Int)
impl Named + Numbered for Both {}

let n: any Named = Both("a", 1)
let x = n.name
// x : String, underlying value remains Both, no Dynamic dispatch
```

A separate negative `any NonDispatchable` fixture must exercise associated types, unsupported `Self` parameter positions, class-side requirements and generic methods according to the ratified dispatchability predicate.

### 9.4 Artifact and incremental cases

| Test | Required assertion |
|---|---|
| Source/import classless `intrinsic type Form<T>` | Identical nominal declaration identity and kind, `class_object_type == None` |
| Source/import final native member | Finality and both provenance flags equal; same override diagnostics |
| Child trait imported from another module | Parent evidence, requirements and defaults available without source reads |
| Generic child evidence | Positive exact parent specialization; negative foreign argument specialization |
| Combined impl artifact | Two canonical conformance products from one source block |
| Existential artifact | Existential type node/witness survives without Dynamic erasure |
| Change parent generic argument | Dependent proof invalidates; unrelated proofs remain cached |
| Change final modifier | Old imported signature cannot keep unsafe no-final state |
| Corrupt/remove semantic flags | Validation fails closed; no silent default-to-false |
| Source-free fresh process | Zero reads of Universe source through all code paths |

## 10. Suggested validation commands and evidence discipline

These are **commands to execute**, not commands claimed to have passed in this audit. Use repository guidance for `-j`, test-worker limits and stack size; avoid heavy unrestricted parallelism if the project environment is constrained.

```bash
# Revision identity and working state
git rev-parse HEAD
git status --short
git log --oneline --max-count=5

# Focused parser and semantic tests; use actual existing test target names
RUSTFLAGS='' cargo test -p telos-ast
RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::supertraits
RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::final_declarations
RUSTFLAGS='' cargo test -p telos-compiler-artifact

# Broader release gates
RUSTFLAGS='' cargo test -p telos-semantic
RUSTFLAGS='' cargo test -p telos-core
RUSTFLAGS='' cargo build --workspace --all-targets

# Representative canonical source build; use an isolated fresh state/output.
# Substitute controlled temporary directory values, not production artifacts.
target/debug/telos universe build --state "$B0_TMP/state" \
  --output "$B0_TMP/universe.telosc" --fresh --explain

# The checkpoint's recorded source-denied test command, pointed at the fresh artifact.
TELOS_UNIVERSE_TELOSC_FOR_TEST="$B0_TMP/universe.telosc" RUSTFLAGS='' \
  cargo test -p telos-core --test core \
  modules_canonical_artifact::fresh_process_source_denied_artifact_compilation -- --nocapture
```

Do not infer the source-denied gate passed merely because a VM instance can start using a cached artifact. The test must reject any attempt to consult `UniverseSourceProvider::source_text`. Capture all results as `<commit, command, environment, exit, counts, logs/artifact hash>`.

## 11. Prioritized actionable checklist

### Must resolve before B0 closure — P0

- [ ] Implement the `any Tr` AST/type-store/dispatchability/existential evidence/runtime/import pipeline (F-01).
- [ ] Implement combined conformance source syntax and independent semantic products (F-02).
- [ ] Serialize and restore `is_final` and dual intrinsic/native provenance without semantic downgrade (F-03).
- [ ] Eliminate inherited-requirement export owner mismatch and serialize/reconstruct the supertrait graph (F-04/F-08).
- [ ] Correct parameter-aware supertrait proof (F-05), and run its existing negative test.
- [ ] Record end-to-end current-HEAD source and source-denied artifact success, including a freshly generated artifact (F-12).

### Must resolve for B0's promised semantic quality — P1

- [ ] Replace silent inherited signature/associated-type first-wins with coherent diagnostics (F-06).
- [ ] Prove substitution of generic ancestor requirements/defaults in effective child views (F-07).
- [ ] Complete every B0.6 rename and semantic migration, including compiler-native IDs (F-09).
- [ ] Adopt supertrait, existential and combined impl semantics in their current owning specs and update obsolete text (F-10).
- [ ] Add artifact-only and cross-module tests rather than solely local semantic tests (F-11).
- [ ] Prove sanctioned `intrinsic native` executable-route agreement and illegal-combination behavior (F-13).
- [ ] Classify and version schema/ABI compatibility for old artifacts lacking new semantic facts.

### Documentation and subsequent hardening — P2

- [ ] Correct the program repository field (F-14).
- [ ] Add exact source/wire contract matrix and micro-gates to the B0 implementation plan.
- [ ] Separate true renames from new trait laws/API surface changes.
- [ ] Specify a bounded, decidable dispatchability predicate for `any Tr`.
- [ ] Specify source-group identity/owner-qualified associated types in combined impls.
- [ ] Record incremental invalidation/complexity metrics and LSP/document rendering checks.

## 12. Closure decision

**Do not close B0 at `dcf9b2f99416bcada45a31dc5c770300663f0c2e`.** B0.1 is a credible foundation; B0.2 and B0.3 have real source-semantic progress but demonstrable persistence/proof defects; B0.4–B0.6 remain unfulfilled; B0.7 lacks current acceptance evidence. The current checkpoint's partial status is appropriate, though its blocker ledger should now include F-01–F-09 rather than only the old source-denied baseline failure.

The fastest safe path to B1 is **not** to start migrating `Error` prematurely. First make the existing supertrait and finality semantics portable and sound; then land combined conformances and an executable `any ErrorLike` substrate; then complete naming and source/artifact certification. B1 should be a consumer of a proven foundation, not the testbed for completing one.

---

**Reference convention:** all GitHub source links in this report are pinned to commit `dcf9b2f99416bcada45a31dc5c770300663f0c2e` to preserve reproducibility. Line anchors identify the inspected locations; the report distinguishes code-derived failures from unexecuted tests and inferred downstream risks.
