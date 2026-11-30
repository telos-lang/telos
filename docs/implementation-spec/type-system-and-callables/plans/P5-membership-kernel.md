---
kind: implementation-plan
scope: TDR-0096 / TDR-0097 / TDR-0101 / TDR-0103 — P5 membership kernel
status: PROPOSED
completion: NOT_STARTED
verification: REPOSITORY_READ_AUDIT_ONLY
updated: 2026-10-30
repository: telos-lang/telos
branch: main
reference_commit: 3217b23c7b41e365a434be9c623a1b9bcac50870
phase: 6
---

# P5 — Certified unified membership kernel

## 0. Audit provenance and confidence

This plan is based on a live read-only GitHub connector audit of `telos-lang/telos`, default branch `main`, on 2026-10-30. Code-search links resolved to commit `3217b23c7b41e365a434be9c623a1b9bcac50870`; individual file blobs were fetched from the default branch. Reconfirm HEAD, free opcodes, portable formats and affected files at implementation time. **No code was changed and no tests were executed.** This is an implementation plan, not completion certification. References to planned P4 interfaces below are **proposed contracts**, not verified existing implementations.

**Amendment update:** The P4 plan is now present and integrated, but remains `PROPOSED / NOT_STARTED / UNVERIFIED`; P5 also remains not started. The P3 package-holder ancestry consultation is resolved normatively: ordinary-module holders inherit `Module`, package holders inherit `Package`, and `Package` inherits `Module`. Verify the implementation before relying on the hierarchy. TDR-0103 is now the accepted type-test surface decision. The audit observations below remain tied to the stated reference commit unless explicitly updated.

### Authority and reading order

1. Normative `docs/spec/lang/typing/type-tests.md`, `type-values.md`, `runtime-reflection.md`; `type/type.type-value.md`, `type.exact.md`, union/intersection/subtype/reflection-pattern specifications; objects/data/static-evaluation, callables, VM and artifact specifications.
2. Ratified TDR-0096, TDR-0097, TDR-0101 and TDR-0103; integrated amendments and corresponding implementation architecture.
3. Current P1–P3 plans and **P4 when actually present**; current implementation proves existence only, not semantics.

## 1. Objective and acceptance endpoint

One certified, bounded, type-algebra-derived membership plan relation must support compiled static `x is T`, runtime `x is t` where `t: Testable<B>`, `is not`, type patterns, catch/handler matching, `Testable.admits` / `narrow`, generic APIs constrained by `T |= TypeTest<B>`, reflection membership and static-evaluation agreement. `Testable<B>` remains the proper runtime refinement; `TypeTest<B>` is an orthogonal trait capability and never an existential value type. No selector dispatch, no reflective authority checks for deciding truth, no per-test allocation, no public descriptor materialization. Keep the three concepts separate: semantic membership *truth*, static ability to *prove* a proposition, and runtime availability of *complete evidence* to execute it.

```
closed normalized semantic type + context evidence
    → MembershipPlanCompiler → Plan | NotTestable(reason)
    → certified semantic DAG / stable references
    → portable executable plan pool (no process-local IDs)
    → validator + linker → runtime plan arena and cached lookup
    → bounded value_in_plan(value, plan) -> Bool
       ↳ static type test; runtime Testable; patterns; catch; admits/narrow; reflection
```

Do not create another runtime type algebra or allow the VM to decide semantic testability ad hoc. Compile-time proven `true`/`false` may skip runtime plan execution, but must preserve operand evaluation and exception behavior.

## 2. Verified baseline: precise patch anchors

| Layer | Observed source anchor | Migration |
|---|---|---|
| Type test normative status | `docs/spec/lang/typing/type-tests.md` introductory implementation-status section | Marks nominal/union path implemented; generic, structural, exact cases deferred; catch still selector-based. Use later normative sections as authority. |
| Ledger | `docs/implementation-spec/type-system-and-callables/implementation-state.md` §2, §3, P5 row ~55 and phase 6 row ~70 | Record tasks/gates honestly and correct outstanding P4 dependency. |
| Existing kernel | `telos-core/src/typing/membership.rs`, `value_in_class_ancestry`, ~18 | Keep ancestry as one low-level plan primitive, not sole semantic relation. |
| Semantic-to-compiler lowering | `telos-core/src/modules/semantic_lowering.rs`, `ModuleLoweringSemantics.type_tests` ~675, `TypeTestLoweringSpec` ~684, `TypeTestLoweringOperation` ~693 | Replace fixed `Constant`/nominal lowering with semantic certified plan reference and runtime-Testable operand form. |
| Compiler | `telos-core/src/compiler/lib/expr.rs`, `Expr::TypeTest` ~2299 | Emit plan-index opcode or runtime-value opcode, respecting operand order. |
| Runtime bytecode | `telos-core/src/bytecode.rs`, `Bytecode::TypeTestClasses` ~537, manifest/index ~970 | New opcodes; eventually retire legacy variant and update all exhaustive maps. Existing `TypeTestClasses` is index 128 in this read, not a proposed new assignment. |
| VM executor | `telos-core/src/vm/dispatch.rs`, `TypeTestClasses` ~4194 | Current path materializes class operands using a `Vec` and runs ancestry; replace with allocation-free evaluator. |
| Portable instructions | `telos-compiler-artifact/src/executable/instruction.rs`, portable opcode manifest, `TypeTestClasses` tag **129** ~500 | Extend portable manifest with *new* stable tags; do not infer tag from internal Bytecode index. |
| Portable conversion | `telos-core/src/artifact/instruction.rs`, `TypeTestClasses` translations ~134/~313 | Add both directions of new opcodes; preserve exact operand domains. |
| Artifact validator | `telos-core/src/artifact/validate.rs`, `TypeTestClasses` ~1981 | Validate plan references, DAG safety, evidence and stack contract before executable materialization. |
| Handler control | `telos-core/src/vm/control.rs`, `ControlPhase::OnBody` ~75, `OnMatch` ~77, selector send ~415 | Stop sending `error.is(class)`; test directly against certified plan and maintain GC roots. |
| Handler primitive | `telos-core/src/primitive/block.rs`, `Closure.on(_,_)` ~337–374 | Replace class-shaped matcher acceptance with normative Testable-bound input and evidence. |
| Proper type algebra | `telos-semantic/src/types/store.rs` (`TypeData`), `telos-semantic/src/diagnostic.rs` | Normalize/close proper types; reuse existing canonical store and diagnostics. |
| Normative public value surface | `docs/spec/lang/typing/type-values.md`; `type/type.type-value.md`; TDR-0103 | Preserve `Testable<B>` identity and `.testable`, add `Testable<B> |= TypeTest<B>`, and keep runtime `is` RHS statically `Testable<B>`. Generic APIs may use concrete `T` with `T |= TypeTest<B>`; no existential trait value. |

**Repository evidence:** [`type-tests.md`](https://github.com/telos-lang/telos/blob/main/docs/specs/typing/type-tests.md), [`membership-kernel.md`](https://github.com/telos-lang/telos/blob/main/docs/implementation-spec/type-system-and-callables/membership-kernel.md), [`semantic_lowering.rs`](https://github.com/telos-lang/telos/blob/main/telos-core/src/modules/semantic_lowering.rs), [`dispatch.rs`](https://github.com/telos-lang/telos/blob/main/telos-core/src/vm/dispatch.rs), [`control.rs`](https://github.com/telos-lang/telos/blob/main/telos-core/src/vm/control.rs), [`instruction.rs`](https://github.com/telos-lang/telos/blob/main/telos-compiler-artifact/src/executable/instruction.rs).

## 3. Semantic closure and testability matrix

**Compiler rule:** `compile_plan(T, evidence)` is total as a compiler decision: `Plan(id)` or `NotTestable(reason)` (and distinct compiler-internal failure for cancellation/budgets). Never interpret absence of evidence as a runtime Boolean `false`. A static proof can decide membership even for a target lacking a general executable plan. The following matrix states conditional prerequisites, not claims that current P4 implements them.

| Closed target | Classification and canonical plan | Evidence / qualification |
|---|---|---|
| `Any` | Testable / `Always` | Every runtime value; no reification. |
| `Never` | Testable / `Never` | Always false; no reification. |
| Nominal `C` | Testable / `ClassAncestry(C)` | Sound nominal class hierarchy, including immediate/value representations where specified. |
| Class-object membership `Meta<C>` | Testable / `TypeValueSubtypeBound(C)` or verified equivalent | Check **the value is a class/type value** with bound; different from `v ∈ instances(C)`. Must honor `Meta<C> <: Testable<C>`. |
| `Type`, `SubtypeOf<B>`, `Testable<B>`, `AnyForm`, `TypeForm<K>` | Testable where canonical runtime type-value metadata/evidence suffice / `TypeValueCategory` and `TypeFormOfKind` | No reflective `shape` access; exact proper-type hierarchy and variance rules. `Testable` classification must query certified evidence, not a second predicate. |
| Concrete exact class/case | Conditional testable / `ExactCase` or exact-class primitive | Case/declaration identity and representation evidence required. |
| `exact(v)` | Conditional testable / `ExactValue` | Semantic exactness, **never** dynamic user-defined `==`; decide support by value category and stable representation. |
| Applied generic `G<A…>` | Conditional testable / `Applied` | Exact specialization identity on candidate; if erased, reject runtime-dependent test at compile/testable-construction time. Plain ancestry is not enough. |
| Closed tuple/product | Conditional testable / `Product` | Runtime arity, element access and evidence without arbitrary user dispatch or reflection. |
| Closed record | Conditional testable / `Record` | Canonical field/row layout and per-field checks; no authority-gated reflective shape. Open rows are not directly certifiable without a closed and sound runtime rule. |
| Union `A | B` | Testable iff every needed branch executable / `Union` | Normalize, share plan children, short-circuit. Static proofs may remove branches. |
| Intersection `A & B` | Testable iff each required predicate executable / `Intersection` | Normalize via P4 algebra, short-circuit and share nodes. |
| Callable signatures | **Not testable unless** P4/runtime has complete signature evidence; otherwise `NotTestable(CallableEvidence)` | Never mistake `Closure` class ancestry for callable signature membership. |
| Open type variables, `Self`, unresolved associated projections, symbolic packs | Invalid/open for runtime plan | Must be instantiated/resolved or rejected before certification. |
| `Dynamic` boundary, unresolved improper kind or malformed type | Invalid target | Not a proper target type. |

The exact classification for product, record, applied data, callable and exact-value subcategories is a **P4/P5 certification gate**. Record each implemented shape and missing-evidence diagnostic separately; do not advertise unconditional testability from the existence of a semantic `TypeData` variant.

### Evidence contract with P4

P4 must supply canonical runtime type identity with stable type category/kind; exact specialization/case information for any generic target claimed testable; compact tuple/record/data witness/layout evidence where claimed testable; normalized union/intersection representation; and a GC-safe overlay type-value representation. P5 requests a cheap `runtime_type_identity(value)` / `runtime_type_evidence(value)` internal accessor and a `get_or_build_certified_plan(typeValue)` cache, **without** forcing public descriptors. Do not extend public descriptor identity to hold plan state; use a side cache or private overlay field. P5's testability compiler is the source of both `.testable` success and execution plan construction.

## 4. Plan algebra, identity and validation

Proposed Rust-level design (names illustrative; land in dependency-safe shared metadata or semantic-neutral crate, not by making `telos-semantic` depend on `telos-core`):

```rust
// Semantic compiler representation (closed, normalized, certified before emission).
enum PlanNode {
    Always, Never,
    ClassAncestry(StableClassRef),
    ExactCase(StableCaseRef),
    TypeValueCategory(TypeValuePredicate),
    TypeFormOfKind(StableKindRef),
    ExactValue(PortableExactConstantRef),
    Applied { constructor: StableTypeRef, args: StableArgsRef, evidence: EvidenceMode },
    Product { shape: StableShapeRef, children: SmallChildRange },
    Record { row: StableRowRef, children: SmallChildRange },
    Union(SmallChildRange), Intersection(SmallChildRange),
}

enum CompileMembershipPlan {
    Plan(SemanticMembershipPlanId),
    NotTestable(MembershipEvidenceFailure),
}
```

Only add a `Callable` node if callable signature evidence is normatively complete. Do not serialize a Rust enum directly. Three distinct ID spaces: `SemanticMembershipPlanId` (compiler intern pool); `PortableMembershipPlanIndex` (artifact index); `RuntimeMembershipPlanId` (VM arena index). Stable declaration/type/case/kind references must be resolved and checked by the artifact loader; raw `TypeId`, `ClassId`, `ObjRef`, `CanonicalTypeId`, `MetadataPoolId` and VM arena IDs cannot cross the artifact boundary.

**Certification:** require closed normalized type, valid stable references, no unresolved generics/Self/projections, acyclic DAG, bounded node count/depth/fanout, valid child indices, known tags, validated constant recipes, explicit exact-specialization evidence mode, and bounded evaluator work. Use topological child order or explicit DFS cycle detection during loader validation. Set hard resource limits in the executable image validator, not just parser recursion. Fingerprint normalized DAG contents for deduplication; fingerprint must not depend on compiler allocation order or transient IDs.

## 5. Portable `.telosc` and VM design

- Add a versioned portable membership-plan table/pool to the executable image (`telos-compiler-artifact/src/executable/image.rs` and relevant codecs); add manifest declarations for `TypeTestPlan <u32 plan_index>` and `TypeTestValue` only after auditing current free tag space. The observed portable `TypeTestClasses` tag is **129**, while the in-memory variant index is **128**. Do **not** assert 130/131 are free without checking landing HEAD.
- Update `telos-core/src/artifact/instruction.rs` translations and `telos-core/src/artifact/validate.rs` domain/stack/ownership checks. Introduce a new format version if the serialized shape changes; never reinterpret an existing version. Old artifacts should either decode via explicitly versioned compatibility then canonicalize, or fail with an actionable incompatibility diagnostic; no silent legacy parallel authority.
- Link validated stable references once during loading. Materialize compact fixed-size runtime nodes and precomputed child ranges into a per-image/VM arena. The arena's lifetime must cover every executable reference; overlay type nodes are traced/rooted or retained via GC-safe owner handles.
- Runtime API `value_in_plan(vm, subject, RuntimeMembershipPlanId) -> bool` is the **only** runtime semantic membership evaluator. Evaluation is iterative with fixed/bounded stack or preallocated reusable VM scratch, short-circuits union/intersection and allocates nothing per test. Do not send any selector, allocate an argument array, build a public `TypeDescriptor` or call public reflection. Invalid/uncertified plans are rejected on load, not dynamically treated as false.
- Static targets compile subject once then certified `TypeTestPlan`; `is not` negates result after evaluation. Runtime targets compile LHS once then RHS once **in that order**, consuming `subject` and `Testable` according to a documented stack contract. Confirm the actual VM stack convention before adding opcodes. A proven static Boolean result still evaluates the subject; a runtime RHS must not be optimized away if it has effects without proof of equivalent behavior.
- Preserve `size_of::<Bytecode>() == 8` if that invariant remains current; add compile-time/CI check. Evaluate whether the new operand representation forces a packed index or auxiliary table.

## 6. Flow, patterns, handlers, reflection and exactness

**Flow:** Semantic checker classification produces `ProvenTrue`, `ProvenFalse`, `RuntimeDependent(plan)`, or `Unsupported` (plus internal failure). A positive branch for subject `A`, static target `B`, or runtime RHS `Testable<B>`, refines to canonical `A & B` using P4's intersection normalizer. Negative branch remains `A` absent a separately proven exclusion. Certify refinements only for stable bindings or kill facts across mutation/aliasing; integrate `if`, `while`, guards and Boolean short-circuit edges. A type-test expression must not be mistaken for an ordinary `is(_)` method call.

**Patterns:** Identify all type-pattern and exact-case pattern implementations (do not assume `Expr::TypeTest` covers them); compile their *acceptance* predicate into the same plan, then perform destructuring/binding as a distinct second operation. Exhaustiveness analysis remains semantic but must agree on type inclusion. Do not route ordinary value/collection pattern matching to the kernel unless it denotes type membership.

**Catch/handler:** The existing `Closure.on(_,_)` primitive supplies `ControlPhase::OnBody { class, handler }`; `ControlPhase::OnMatch` currently sends `error.is(class)` from `telos-core/src/vm/control.rs` ~415. Change the contract to certified `Testable<Error>` evidence/plan, retain all overlay evidence through traced control records, directly evaluate the incoming error and enter handler if true. Remove selector matching phase and reentrant VM send. Preserve existing unwind ordering, error propagation, stack cleanup, source locations and handler activation semantics. The canonical `Object.is(_)` and `Object.is!(_)` runtime methods are retired; migrate their semantic uses to infix `is`/`is not`, exact class identity, or an explicitly authorized reflection operation according to intent. User-defined selectors never define operator or catch semantics.

**Candidate membership decision, 2026-10-31:** The owner chose tuple-only,
override-immune behavior for existing `is in` and `is! in` forms. General
iterables and user-defined `is` methods do not determine these results. This
decision concerns candidate membership, which the type-test specification
§3.6 treats separately from semantic type membership. Locate or establish its
normative owner before claiming specification closure.

**Public capability:** `t.testable` returns `Some(t)` on *exactly* the same plan compiler's success, else `None`; preserve represented type identity and subtype bound. `t.admits(v)` performs kernel membership. `t.narrow(v)` returns `Some(original_v)` with refined type on success (no cloning/wrapping) else `None`. Class objects retain `Meta<C> <: Testable<C>`. `Testable<B> |= TypeTest<B>` is canonical; generic APIs may quantify concrete `T` under `T |= TypeTest<B>`. `Type`, `SubtypeOf<B>`, and `AnyForm` do not implicitly certify a runtime RHS; the operator requires static `Testable<B>` evidence.

**Exactness:** `ExactValue(v)` must use the semantic exactness law for each category. Audit `telos-semantic/src/types/store.rs`, value equality machinery, enum/data case identity and VM object identity; introduce an internal `semantic_exact_match(candidate, portableConstant)` that is not user-overridable. Numeric canonicalization, data/tuple/record structural exactness, and class object identity must be tested independently. No user `==` invocation.

**Reflection:** Classify reflection APIs by semantic meaning. Methods that answer type membership delegate to `value_in_plan`; unrelated collection `contains`, pattern methods and user `is` stay unrelated. Reflection authority protects disclosure of shape/metadata, not membership truth. Audit both privileged and RuntimePublic cache ordering.

**Static evaluation:** Reuse the **semantic plan algebra** and a static-value evidence adapter, rather than running a second independently defined membership interpreter. For closed materializable static `v` and closed testable `T`, prove `static(v is T) == runtime(materialize(v) is reify(T))`, when both are defined. Static prover may prove results without creating runtime plan objects; it must agree with plan semantics, not duplicate variant-specific rules.

## 7. Implementation task graph

Tasks are intentionally ordered so no temporary second membership authority survives closure. For **every** task, record changes, tests, ledger update, and a completion gate in its commit/PR.

| Task | Dependencies | Concrete implementation work | Completion gate |
|---|---|---|---|
| P5.1 Normative/legacy inventory | P1–P4 audit | Inventory legacy Object selectors, all Universe `.is(...)` call sites, handler, patterns, reflection, and static `is`; classify each call site for migration to infix membership, exact class identity, or authorized reflection; reconcile diagnostics and verify resolved package-holder ancestry | Written surface matrix with no ambiguous membership entrypoints or unexplained runtime selector uses. |
| P5.2 P4 contract certification | **P4 landed** | Verify exact generic specialization, canonical intersections, type values, overlays, kind identity, runtime tuple/record evidence; revise matrix | Every runtime-testable form has explicit complete evidence or documented NotTestable. |
| P5.3 Semantic plan DAG | P5.1–2 | Define semantic node algebra, interned IDs, normalizer hooks, stable reference projections in semantic/dependency-safe layer | Deterministic acyclic plan tests and golden plan identities. |
| P5.4 Compiler testability + diagnostics | P5.3 | Central `compile_membership_plan`; static proof distinction; code diagnostics; runtime RHS `Testable<B>` typing | Unsupported generic/structural/open forms rejected precisely, never guessed false. |
| P5.5 Portable codec/pool | P5.3–4 | Add versioned pool and portable stable references, encoding/decoding, artifact limits and validator | Corrupt/cyclic/oversized refs fail before execution; source-free round trip. |
| P5.6 Runtime arena/evaluator | P5.5 | Link plans; nonallocating evaluator in `typing/membership.rs`; provenance and overlay tracing | Nonallocating hot path, no selector, GC stress passes. |
| P5.7 Static target lowering | P5.4–6 | `Expr::TypeTest` → plan index; new bytecode; preserve always-true/false effects | Static nominal and union source/artifact parity. |
| P5.8 Runtime RHS lowering | P5.4–6 | `Testable<B>` check, left/right once order, `TypeTestValue` dispatch | Side effects and invalid-target diagnostics pass. |
| P5.9 Flow intersections | P5.2/4/7/8 | Positive `A & B`, conservative negatives, mutation invalidation and guards | Checker narrowing tests across all flow constructs. |
| P5.10 Type patterns | P5.6/9 | Reuse canonical acceptance plans, then destructure | Pattern membership parity, exact-case and generic evidence tests. |
| P5.11 Catch migration | P5.6/8 | Rewrite `Closure.on`, `ControlPhase`, tracing, direct evaluator | No `error.is(class)` send; override immunity and unwind tests. |
| P5.12 TypeTest + reflection | P5.6/8 | Same value `.testable`, `.admits`, `.narrow`; canonical `Testable<B> |= TypeTest<B>`; concrete generic `T |= TypeTest<B>` APIs; type value and capability-neutral entrypoints | Identity/bound/caching/authority tests; no existential `TypeTest<B>` type. |
| P5.13 Static evaluator bridge | P5.3/12 and P2 | Reuse semantic plan interpretation/proofs over static-value adapter | Static/runtime differential corpus green. |
| P5.14 Legacy retirement | P5.7–13 | Remove `TypeTestClasses` producer/consumer, legacy plan variants and membership selector assumptions; ensure canonical `Object.is` facade has no runtime selector/callable; migrate all semantic `.is(...)` sends and remove `Object.is!` | Search and build prove no live parallel authority or semantic selector sends. |
| P5.15 Release closure | All | Perf benchmarks, artifact compatibility, GC + corpus, docs/ledger, final CI | All release invariants green with reproducible commands/results. |

**Milestone gates:** G0 P4 evidence review; G1 one semantic plan compiler; G2 portable/validator; G3 nonallocating evaluator; G4 source runtime RHS and flow; G5 patterns/handlers/reflection; G6 artifact + static parity; G7 legacy deletion and release certification. P5.11 (handlers) is release blocking, not an optional follow-up.

## 8. Diagnostics: map existing canonical IDs before introducing new ones

Existing status references `type-test.invalid-target`, `type-test.runtime-test-unavailable`, `type-test.always-true`, `type-test.always-false`. Inventory the current `telos-semantic/src/diagnostic.rs` and normative §35 first. Report distinct cases: invalid non-proper/improper-kind RHS; runtime RHS `Type`/`SubtypeOf`/`AnyForm` lacking `Testable<B>`; open symbolic target; unsupported runtime structure/callable; missing applied-specialization evidence; invalid static type test; artifact invalid plan (loader error, not source diagnostic). Provide `.testable` suggestion only when safe and meaningful. Internal solver cancellation/timeout is not `NotTestable` and never yields `false`. Pin final IDs to the canonical registry; names in handoff are categories, not guaranteed currently allocated IDs.

## 9. Test and acceptance matrix

| Test suite | Required probes | Main locations |
|---|---|---|
| Semantic checking | `Any`, `Never`, nominal ancestry, disjoint classes, `Dynamic` subject, invalid `Dynamic` target, kind/class object and `TypeForm<K>`, `Meta<C>`, exact class/case/value, applied generic evidence/no evidence, tuple/record, union/intersection, nested DAG, callable testability boundary | `telos-semantic/tests/semantic/...`; semantic type test/diagnostic cases |
| Type test source/VM | One-time LHS and RHS with side effects, noncommutative order, `is not`, static proof side effects, exception propagation, `Type` rejected as RHS, positive `A & B`, negative branch conservative, mutation kills refinement | `telos-core/tests/core/...`; compile `Expr::TypeTest` probes |
| Patterns/handlers | Same result as `is`; pattern binds only after successful acceptance; no `Object.is` runtime method or reflective callable; no selector send can affect operator or catch; nested handlers, foreign errors, thrown-from-handler, unwind/finally | `telos-core/tests/core/...`; `vm/control.rs` tests |
| Testable/TypeTest/reflection | `.testable` preserves identity/bound; `Testable<B> |= TypeTest<B>`; concrete generic conformance works; no existential `TypeTest<B>` annotation; repeated `.admits` no new plan; `.narrow` preserves object; RuntimePublic/privileged cache-order parity | Type values and reflection tests |
| Artifact | Portable deterministic round-trip, source-free execution, invalid indices/tags/cycles/depth/fanout/truncated bytes, old-version rejection/migration | `telos-compiler-artifact` and `telos-core/src/artifact/validate.rs` tests |
| GC/perf | Overlay-backed plan survives GC/control activation; no temporary plan allocation; no `Vec` on hot loop; nominal fast path throughput and union short-circuit | VM heap/GC and benchmark harness |
| Static parity | Materialize each supported closed static type/value and compare static `is` vs runtime plan | P2 static evaluator and core integration |

Run focused `cargo test -p telos-semantic ...`, `cargo test -p telos-compiler-artifact ...`, and `cargo test -p telos-core ...` with existing repo-supported filters; discover exact test targets with `cargo test -- --list` before citing commands as verified. Run formatting/clippy/workspace suites and corpus integration before final release. A full Universe VM startup may be expensive: use already validated artifact/cache workflows where available, but never treat an unvalidated artifact as evidence.

## 10. Performance, memory and safety gates

- Zero heap allocations in an **already materialized** plan membership evaluation; instrument an allocation-counting test and explicitly include nominal, nested union/intersection, and repeated runtime Testable cases. Plan construction may allocate outside the hot path.
- Static nominal path avoids selector, argument vector, runtime type-object reification and reflection; retain compact ancestry optimization **inside** canonical evaluator if needed.
- Plan cache keys use canonical type identity and evidence mode, not authority level or raw semantic-store index. Cache misses may build a plan once; repeated invocation must not rebuild it. Cache must not turn partial evidence into false or mix incompatible type specializations.
- Bound artifact decoding, graph nodes, depth/fanout, and runtime work; avoid recursive call-stack growth on user-supplied compound types. Measure hot-branch overhead against existing `TypeTestClasses` but do not preserve legacy semantics to win a benchmark.
- Verify tracing: `ControlPhase` and overlay type values retain `ObjRef`/type-evidence owners; no naked arena index may outlive arena and no stale post-GC handles are dereferenced.
- Validate bytecode ABI size and stack effects explicitly; malformed plan artifacts may never reach VM execution.

## 11. Risk register / decisions requiring resolution

| Risk | Severity | Mitigation / owner |
|---|---|---|
| P4 exists but runtime plan/evidence contract is not implemented | **Blocker** | P4 owner must land and verify representation guarantees before P5.2. |
| Package-holder ancestry decision is resolved, implementation unverified | **Verify-first** | Confirm module/package holder superclass selection before certifying ancestry for package values. |
| Legacy `Object.is` call sites remain across Universe sources | **Critical** | P5.1 classifies and migrates every call site before the canonical facade is treated as complete. |
| Generic erasure produces misleading negative tests | Critical | Compile evidence proof, reject testability if unavailable; no runtime fallback `false`. |
| Exact semantic matching routed through user equality | Critical | Internal exactness primitive per value category; override-attack tests. |
| Handler control retains old selector send | Critical | Remove `OnMatch` send and certify direct plan/trace path. |
| Artifact migration changes existing tag meanings | Critical | New version/new tags; explicit compatibility policy. |
| Reflection metadata security leaks via kernel | High | Kernel sees private canonical metadata only; no public `shape`; authority-independent truth. |
| GC invalidates overlay plan references | High | Tracing/ownership tests before handler migration. |
| Recursive plan evaluator unbounded | High | Validator limits + iterative/fixed scratch evaluator. |
| Overeager callable/structural testability | High | Fail closed pending complete evidence, documented matrix. |
| Frontend refinements outlive mutation | High | Stable-place/SSA invalidation, branch control-flow tests. |

## 12. Answers to the fifteen audit questions

1. **Location:** Semantic plan builder belongs with `telos-semantic` type algebra; stable *portable schema* belongs in dependency-neutral `telos-compiler-artifact` (or common type-metadata crate), linked runtime evaluator in `telos-core/src/typing/membership.rs`. No semantic→runtime dependency.
2. **Shared nodes:** Share conceptual algebra, **not** compiler-local Rust IDs. Explicit semantic→portable projection is safer than serializing compiler intern nodes.
3. **Runtime evidence:** P4's plan now exists, but its implementation has not started and no runtime evidence contract is verified. Require P4 to establish generic, data, tuple, record, enum-case and type-value evidence shape before marking those forms testable.
4. **GC overlay:** Type value owns/roots overlay plan and embedded values; use side-table/arena with stable owner tracing. Add GC stress for catch and repeated Testable access.
5. **Flow structure:** `telos-core/src/modules/semantic_lowering.rs` carries type test lowering but is not necessarily semantic flow authority; inspect checker flow state on implementation. Attach `A & B` via canonical semantic type store and checker-certified branch refinements, not compiler-side reconstruction.
6. **Patterns:** Not fully inventoried in read-only search; perform exhaustive `Expr::Match`, pattern lowering, data/variant extraction search and build a path matrix in P5.1. This is explicitly an unresolved audit subtask.
7. **Handlers:** Verified `telos-core/src/vm/control.rs` ~415 sends `error.is(class)`; `primitive/block.rs` ~337 owns accepted matcher shape.
8. **Overrides and migration:** TDR-0103 retires the canonical runtime `Object.is(_)` / `Object.is!(_)` methods. The source facade has been updated, but the checker bootstrap and many Universe `.is(...)` call sites remain legacy implementation state. P5.1 must inventory all call sites and determine whether each is semantic membership, exact class identity, or an authority-checked reflection query; do not treat the facade as implemented merely because the source declaration exists.
9. **Opcode/schema free values:** Existing in-memory `TypeTestClasses` index 128; portable `TypeTestClasses` tag 129. Free slots/schema versions **not certified**; allocate at landing with exhaustive manifest check.
10. **Evaluator stack:** Prefer iterative evaluator with bounded reusable scratch/fixed local storage; choose based on validated max depth and observed VM frame conventions. The allocator gate is mandatory.
11. **Exactness primitive:** No verified general internal primitive in this audit; P5.2 must map exactness laws to existing numeric/data/tuple/record/identity machinery and implement a single internal entrypoint if absent. Never substitute user equality.
12. **Testable ontology:** Use §3 matrix; dynamic decisions for structural/callable/exact/applied forms gated on complete P4 evidence.
13. **Callable:** `NotTestable` until signature evidence is demonstrably total; merely callable runtime class is insufficient.
14. **Record/Tuple:** Internal shape/slot evidence plus field/element plans; reject if private layout cannot be checked without selector/reflection.
15. **Static membership:** P2 bridge uses shared semantic plan/prover with a static-value evidence adapter, and differential tests ensure runtime agreement; specific P2 code hooks require audit at implementation.

## 13. Release invariants and definition of done

**Release-blocking:** `P5-ONE-KERNEL`, `P5-RUNTIME-RHS-TESTABLE`, `P5-EVAL-ONCE`, `P5-POSITIVE-INTERSECTION`, `P5-NEGATIVE-SOUND`, `P5-EXACT-NOT-EQUALITY`, `P5-APPLIED-EVIDENCE`, `P5-MISSING-EVIDENCE-NOT-FALSE`, `P5-NO-SELECTOR-IS`, `P5-NO-RUNTIME-OBJECT-IS`, `P5-HANDLERS-KERNEL`, `P5-TESTABLE-SAME-VALUE`, `P5-TYPETEST-CONFORMANCE`, `P5-NO-EXISTENTIAL-TYPETEST`, `P5-PORTABLE`, `P5-CERTIFIED`, `P5-NO-ALLOC-HOT`, `P5-STATIC-RUNTIME-AGREEMENT`, `P5-AUTHORITY-NEUTRAL`.

The surface invariants are:

```text
P5-NO-RUNTIME-OBJECT-IS
    The canonical Object facade creates no executable Method, selector,
    callable-reference target, or reflection entry; Object.is! is absent.

P5-TYPETEST-CONFORMANCE
    Testable<B> |= TypeTest<B>; generic capability APIs quantify concrete T.

P5-NO-EXISTENTIAL-TYPETEST
    TypeTest<B> is not used as a proper type or existential annotation.
```

Close only after: (a) P4 evidence/invariants actually landed; (b) all normative membership surfaces are traced to canonical plan; (c) both `.telos` source and source-free artifacts pass the test matrix; (d) malformed plans fail before VM dispatch; (e) no runtime `Object.is`/`Object.is!` Method or semantic `is` selector send remains, and user-defined methods cannot affect the operator; (f) zero-allocation and GC stress gates pass; (g) `TypeTestClasses` no longer exists as a live semantic producer/consumer; (h) documentation, diagnostic registry and implementation-state ledger are updated to **verified** completion with actual commands and results. Do not mark `COMPLETE` merely because plan documentation is written.

## 14. P2/P3/P4 sequencing and next implementer handoff

P2 supplies static closed-value semantics and static plan agreement. P3's module/package holder ancestry rule is resolved normatively and must be verified in implementation. P4 supplies type values, canonical intersection, and generic evidence; its plan exists but is not implemented. Start P5.1 as a focused inventory and migration classification, then make P5.2 a hard prerequisite before writing general plan or VM code. Land P5.3–6 infrastructure; migrate source `is`, runtime RHS, flow, pattern, catch, public/reflection and static evaluation; only then remove legacy opcodes and handler selector semantics and certify release. Every PR must report exact edited files, changed types, artifact compatibility, test commands, runtime allocation evidence, and invariant closures.
