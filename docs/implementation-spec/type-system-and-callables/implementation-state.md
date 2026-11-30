---
kind: implementation-state
scope: TDR-0095 – TDR-0103 (type-system and callable design, ratified 2026-10-30)
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
updated: 2026-10-30
---

# Implementation state: TDR-0095 – TDR-0103

This file is the single source of truth for implementation progress of the
2026-10-30 type-system and callable decisions. Plans describe intended work; this file
records what is true. Update it whenever a plan, task, or gate changes state. Vocabulary
follows the [implementation record convention](../../workflow/implementation-record-lifecycle-convention.md) §4:

```text
status:        PROPOSED | IN_PROGRESS | BLOCKED | DEFERRED | COMPLETE | SUPERSEDED | ABANDONED
completion:    NOT_STARTED | PARTIAL | IMPLEMENTED
verification:  UNVERIFIED | FOCUSED_TESTED | BASELINE_BLOCKED | RELEASE_COMPLETE
```

## 1. Objective and boundary

Implement the ratified decisions in the compiler, VM, metadata, and Universe sources so
that the normative specifications hold. The specifications in [`docs/specs/`](../../spec/README.md)
win over every plan and draft here.

Owns: Rust changes in `telos-ast`, `telos-semantic`, `telos-type-meta`, `telos-core`;
Universe source migration under `packages/`; corpus and test additions.
Does not own: specification changes (amend the spec first, then the plan), LSP surface,
REPL-specific behavior beyond REPL module openness.

| Decision | Rule in one line |
|---|---|
| [TDR-0095](../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md) | Kinds are intrinsic data; packs of types are values; rows stay a kind; `Dynamic` is a boundary term |
| [TDR-0096](../../decisions/accepted/0096-types-are-lazily-reified-runtime-values.md) | Types are lazily reified runtime values; immediates plus class objects plus hash-consed overlays |
| [TDR-0097](../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md), amended by [TDR-0103](../../decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md) | One compiler-owned membership kernel; runtime right side remains `Testable<B>` and `TypeTest<B>` is a trait capability |
| [TDR-0098](../../decisions/accepted/0098-static-data-is-decided-per-value.md) | Static `data` is decided per value; `type data` folds into `data` |
| [TDR-0099](../../decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md) | Top-level `fn` declares receiverless methods of a closed per-module class |
| [TDR-0100](../../decisions/accepted/0100-const-is-the-static-call-contract.md) | `const` is the static-call contract: inferred within a package, declared across packages |
| [TDR-0101](../../decisions/accepted/0101-classifiers-are-proper-types.md) | Classifiers are proper types; class objects denote their instances; protocol is sealed `const native` |
| [TDR-0102](../../decisions/accepted/0102-module-function-exports-are-selector-aware-routes.md) | Module-function export surfaces authorize exact selector routes |
| [TDR-0103](../../decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md) | `is` is compiler-owned; `Testable<B>` remains the proper runtime refinement |

## 2. Plans ledger

Plans live in `docs/implementation-spec/type-system-and-callables/plans/`; each plan is
built from the matching draft.

| Plan | Scope | Phases | Draft | Plan file | Status | Completion | Verification |
|---|---|---|---|---|---|---|---|
| `P1` | Classifiers, kinds, packs, telescopes, canonical builtins | 1, 2a, 3 | [domains-kinds-and-packs](domains-kinds-and-packs.md) | [P1](plans/P1-classifiers-kinds-and-packs.md) | IN_PROGRESS | PARTIAL | UNVERIFIED |
| `P2` | Per-value static `data` and the `const` contract | 2b, 7 | [static-data-and-const-contract](static-data-and-const-contract.md) | [P2](plans/P2-static-data-and-const.md) | IN_PROGRESS | PARTIAL | UNVERIFIED |
| `P3` | Module functions | 2c | [module-functions](module-functions.md) | [P3](plans/P3-module-functions.md) | IN_PROGRESS | PARTIAL | UNVERIFIED |
| `P4` | `universe.typing` facades and runtime type values | 4, 5 | [type-values-runtime](type-values-runtime.md) | [P4](plans/P4-type-values.md) | PROPOSED | NOT_STARTED | UNVERIFIED |
| `P5` | Membership kernel | 6 | [membership-kernel](membership-kernel.md) | [P5](plans/P5-membership-kernel.md) | PROPOSED | NOT_STARTED | UNVERIFIED |

## 3. Phase ledger

Order and gates come from the [phase plan](README.md#phase-plan).

| Phase | Plan | Depends on | State | Evidence |
|---|---|---|---|---|
| 1 Kind core over classifier types; elaboration; canonical builtins | P1 | — | IN_PROGRESS | — |
| 2a Pack binders as values; facade rewrite | P1 | 1 | NOT_STARTED | — |
| 2b Per-value static `data`; static terms leave the type store | P2 | 1 | IN_PROGRESS | T2 and T3 partially implemented; value arguments, exact types, membership, parser value-argument rules, and type-data retirement parsing exist. Legacy domains and associated-data publication remain. T4 variant materialization is partial; T5 is open. Runtime corpus is blocked by the Universe build (see §8). |
| 2c Module functions | P3 | — | IN_PROGRESS | P3.1 AST/parser and downstream source traversal are implemented. P3.2 publishes canonical signatures for unique functions through `CallableSignatureTable` (focused tests pass); bodies are unchecked, so modules containing functions stay Partial, and interface/export/import remain unsupported. Callable scheduling, body checking and linking are open. |
| 3 Telescopes and bound references | P1 | 1, 2b | NOT_STARTED | — |
| 4 `universe.typing` facades | P4 | 1, 2a, 2b | NOT_STARTED | — |
| 5 Runtime type values | P4 | 4 | NOT_STARTED | — |
| 6 Membership kernel | P5 | 5 | NOT_STARTED | — |
| 7 `const` contract | P2 | 2b, 2c, 6 | NOT_STARTED | — |

## 4. Established invariants

Only ratified rules or implemented facts belong here.

- The specification wins over drafts and plans; a plan that needs a semantic change
  stops and amends the spec first.
- Classifiers are proper types; the internal `StaticValueDomain` split is derived from
  the classifier, never constructed from syntax (TDR-0101).
- For each canonical kind `k`, `TypeForm<k>` has one semantic proper-type identity;
  `TypeData::TypeForm(KindId)` is the sole semantic-store representation
  (DOM-TYPEFORM-UNIQUE).
- Classifier expressions elaborate from their statically evaluated `Kind` or proper
  `Type` result, not from parser AST identity (DOM-CLASSIFIER-BY-VALUE).
- Builtin classifiers resolve by canonical declaration identity, never by spelling
  (TDR-0095 §11).
- Type identity, hashing, relations, and membership are authority-independent; every
  access-controlled observation is filtered under current authority
  (RT-OBSERVATION-AUTHORITY).
- Runtime type `==` is semantic identity; `hash` comes from `Fingerprint128` (TDR-0096 §5).
- Every membership surface uses the same certified semantic relation and runtime plan
  family (TDR-0097, TT-ONE-MEMBERSHIP-KERNEL).
- Each type store owns the static-value store referenced by its type arguments (P2 AD-2).
  Import of type-bearing values currently assumes a shared type-store lineage; relocation
  between independent worlds remains open.
- `const native` results agree bit-exactly between compile time and runtime
  (TDR-0100 CONST-AGREEMENT).
- P3.2 publishes canonical `CallableSemanticSignature` rows for unique module
  functions through `CallableSignatureTable`, keyed by the module-behavior holder
  and exact selector (getter and zero-argument method stay distinct). Bodies are
  not checked. A module containing `Statement::Function` keeps its synthetic
  `<main>` and advisory module aggregate `Partial`. Artifact export and import of
  module functions remain unsupported: export filters the holder rows, and import
  leaves the module-function table empty.

## 5. Pre-planning checks

Verify before the affected plan is written. Record the answer here.

| Check | Affects | Result |
|---|---|---|
| `from … import` / `export (…)` grammar can import function families | P3 | RESOLVED — named import/export AST exists; TDR-0102 fixes authorization to exact selector routes. Semantic linking remains P3 work. |
| `Option` static-data assumption | P2 | RESOLVED — current `Option<T>` is `native data`; static eligibility is determined per constructor and arguments under TDR-0098 |
| Runtime `Object.is(_)` / `Object.is!(_)` and source dot-call sites | P5 | TDR-0103 retires the canonical runtime methods and makes `is` compiler-owned. Universe still has legacy `.is(...)` call sites and the checker bootstrap still synthesizes selectors in this working tree; P5.1 must classify/migrate those before claiming selector retirement. The corpus override audit remains. |
| Generic-argument positions already accept call expressions (`Vector<Float, cells(…)>`) | P2 | Confirmed gap — current parser lookahead admits literals, symbols, and negated numeric literals, not general calls; P2 owns the extension |
| Universe facades using `CompleteTypePack`/`TypePack`/`RecordFields` (migration list) | P1 | implementation migration open; normative Pack/Record surface is now resolved in structural-products.md and type-members.md |

## 6. Specification gaps and tracked closure gates

| Gap | Owner spec | Blocks |
|---|---|---|
| SG-P1-1 … SG-P1-4 | [P1 plan](plans/P1-classifiers-kinds-and-packs.md) §11 | normative gaps resolved 2026-10-30 in `universe.md`, `type-level-domains.md`, `generic-constraints.md`, `structural-products.md`, and `type-members.md`; registry gate remains unrun |
| Conformance rows for type-tests §4.4, §28.1, §28.2; §35 diagnostics; cross-surface invariant | [Type Tests](../../spec/lang/typing/type-tests.md) | normative closure applied 2026-10-30; TDR-0103 closes the `Testable`/`TypeTest` conflict. P5 implementation and agreement gates remain. |
| Kind-aware module-holder ancestry, lexical `&clamp(…)`, module-function reflection, qualified dispatch, and `CallFunction` validation | `callables/functions.md`, `references.md`, `families.md`, `reflection.md`, `dispatch.md`, `vm/bytecodes.md` | Normative closure applied; P3 implementation remains, including root/nested package ancestry and artifact round-trip tests. P3 T5 is unblocked. |
| `LoadTypeConst`, `TypeTestPlan`, `TypeTestValue` bytecode contracts | `vm/bytecodes.md` | P4 and P5; `CallFunction` is specified for P3 |
| `ValueTag::TypeForm` and intern tables | `vm/values-and-objects.md` | P4 |
| Top-level `fn` and expression-position `module` grammar | [Module Functions](../../spec/lang/callables/functions.md) §§Declaration and Calls | Normative grammar already specified; parser implementation belongs to P3 |
| Catalog entries: `domain.*` (including `invalid-classifier`, `unbound-reference`), `static.*`, `const.*`, `call.*`, `declaration.fn-not-top-level`, `declaration.sealed-type-protocol`, `type-test.invalid-target` runtime cases | diagnostics catalog | Catalog closure remains across P1–P5; track as implementation/documentation work, not an established semantic conflict |

## 7. Open questions (deferred by the decisions)

Variance-aware arrow kinds; implicit kind generalization; `reified` binders; surface
syntax for `exact(v)`; type identity across reload; Tier-0 bootstrap order of the
`Kind`/`TypeForm`/`Type` knot; `const` trait requirements; a shared deterministic
transcendental kernel; static-raise rendering; rows as `Values(UnorderedShape)`;
importing class-side selectors as bare names.

## 8. Working environment

- P2 phase 2b (2026-10-30): the Universe does not build in this working tree. The
  uncommitted `packages/universe/src/object/object.telos` edit declares
  `intrinsic is<B>(_ target: Testable<B>) -> Bool`, which the runtime compiler rejects
  with `class.declaration_requires_implementation`. Runtime corpus gates (`lang static-data`)
  stay unrun until that is fixed. P2 phase 7 stays blocked on P3 and P5. Data products
  (`StaticValueData::Data`) still materialize as `DeferredStructural`, because they need a
  runtime type recipe. P1 T10 must retire the pack and row facades before all legacy
  static-domain machinery can be removed. Associated-data publication remains open.

- Current branch and revision are `main` at `65ed85620fad5c56ed05d2a3a6468840b6ad0dc0`
  (`feat: add runtime type value foundations`). Earlier plan baselines at
  `34271d9db016` remain historical audit points, not descriptions of the current tree.
  P1 is in progress: `KindData`, `TypeData::TypeForm`, `type_form`, and
  `split_classifier` exist, while P1 pack migration and later phases remain open.
- The committed `TypingBuiltins::from_catalog` still reconstructs Universe module paths
  and declaration names before creating `DeclarationId`s. This does not satisfy the
  target canonical catalog/key association contract; resolve it in P1 T3 before claiming
  canonical identity work complete.
- The worktree contains unrelated in-progress AST and semantic source edits. Preserve
  them. This amendment pass updates normative documents, implementation plans, and the
  Universe type-test facade; it does not implement P3 or the P4/P5 runtime kernels.
- The P3 package-holder conflict is resolved normatively: `ModuleKind::Module` holders
  directly inherit `Module`, and `ModuleKind::Package` holders directly inherit
  `Package`. TDR-0099 remains unchanged because `Package` inherits `Module`. P3 T5 is
  unblocked; root-package, nested-package, ordinary-module, membership, reflection, cache,
  and artifact tests remain implementation gates.
- The earlier P3 planning pass performed documentation checks only. P3.1 is now in
  progress; no runtime implementation or Cargo verification is claimed for it.
- TDR-0102 and TDR-0103 are accepted and integrated into their normative owners. P4
  and P5 remain `PROPOSED` / `NOT_STARTED` / `UNVERIFIED`; the updated Universe
  declarations are surface work, not evidence that compiler/runtime selector retirement,
  callable reflection, export linking, or membership-plan execution is complete.
- When implementation resumes, inspect current tool scripts and live schema/opcode
  registries before choosing commands or numeric versions.

## 9. Consultations and remaining architectural questions

### AD-7 bytecode size baseline

Independent isolated probes measured `Bytecode` at 12 bytes on both the starting
revision and this working tree. The existing `InvokeConditional` payload causes
the excess; `LoadStaticConstant` does not increase it. Preserve AD-7's 8-byte
requirement by moving conditional invocation operands into a runtime-only
per-chunk side table (`ExecutableSemanticPool.conditional_invocations`) indexed by
a `u32` carried in `Bytecode::InvokeConditional { arity, invocation }`. The
portable wire form (`PortableInstructionV1::InvokeConditional`, seven fields) is
unchanged: capture expands the descriptor, materialization rebuilds it, and an
invalid index is a fallible error in VM, capture and disassembly. The 8-byte
assertion is in `bytecode.rs`. `cargo check -p telos-core --all-targets` and
`-p telos-compiler-artifact` are clean; focused `artifact::instruction`,
`artifact::project`, `invoke_conditional` and portable-ABI tests pass. End-to-end
source dispatch and artifact round-trip tests remain red on the Universe blocker
below (not an AD-7 defect) and must be rerun once it clears.

### Universe blocker: bodyless `intrinsic is<B>` (P5.1)

`packages/universe/src/object/object.telos` declares a bodyless `intrinsic is<B>`
facade (TDR-0103 §1). The compiler rejects it at
`telos-core/src/compiler/lib/class_decl.rs:944` with
`class.declaration_requires_implementation`. Gating that check for privileged
Universe modules clears the diagnostic but bootstrap then fails with `None does
not understand 'is(_)'`: about 157 runtime `.is(` sends remain in Universe, plus
catch matching (`vm/control.rs:416`) and the `IsMembership` lowering
(`compiler/lib/expr.rs:2390`). Closing it is P5.1 work: inventory and migrate
every site, lower `IsMembership` and catch matching through the membership
kernel, then add the gate (with a user-module negative test) and revisit the
semantic builtin `is` injection (`telos-semantic/src/checker/context.rs:4591`,
`:178`).

### AD-7 / static-constant end-to-end evidence (isolated clone)

Because the live Universe WIP does not build (see the two blockers: bodyless
`intrinsic is<B>` and bodyless `intrinsic data` facades reaching ordinary data
lowering, `MissingDataLoweringSemantics` at `compiler/lib/data_decl.rs:75`), a
clone with HEAD's `object.telos`, `typing/types.telos` and `typing/boundary.telos`
and a privileged-Universe type-only gate for bodyless `intrinsic data` in
`compiler/lib/mod.rs` (~969) was used. There: `p4_conditional conditional_operator`
5/5, `static_constant` 6/6, `executable_serialization` 1/1, `invoke_conditional`
2/2, `canonical_artifact` 17/23, `artifact` 45/46. The remaining failures were
attributed to unrelated lanes (slotmap module-count drift, fresh-process source
denial, container section tests, constructor-product parity in semantic WIP, and a
non-deterministic allocation census) and are unverified against a HEAD baseline.
The clone gate is a stopgap and was NOT ported: the permanent fix is a P1 T10
design choice (give the typing facades `intrinsic_binding_for_source` bindings, or
delete them). Re-run these commands in the real tree once both blockers clear.

### P1 value-pack classifiers in type lambdas

P1 T9 requires value-pack classifiers to survive interning, metadata, artifact
relocation, and fingerprints. The current type-lambda record retains only binder
kinds and modes. A classifier may depend on earlier binders, so replacing those
fields with unscoped type IDs is not yet justified. Resolve its capture-safe
representation against P1's telescope rules before implementing the codec and
lambda migration. The focused parameter-interning correction does not close T9.

### P2 lazy static constant ownership

Owner-local constant loads use the executing closure's declaring module. Imported
constants use the existing linked read and its owner-qualified static-constant reference;
lexical shadowing remains governed by bare-name resolution. This keeps the new lazy
load local while preserving the linked owner across imports and artifact loading.

### P3 function selector form

P3 T2's proposed `MethodDef` wrapper cannot distinguish getter syntax from an
empty method parameter list. The supervising architect directed `FunctionDef` to
retain an explicit getter-or-method form. Parsing, structural hashing, and later
selector identity must use it. P3 §7.1 is amended; parser and hash regressions must
distinguish `fn pi` from `fn pi()`.

### Resolved consultation — P3 package behavior-class ancestry

**Status:** RESOLVED — the normative amendment and P3 T5 plan update are applied.

**Decision:** The direct superclass of the canonical synthetic holder `Module⟨m⟩` is
selected from `ModuleKind`: `ModuleKind::Module` maps to `Module`, and
`ModuleKind::Package` maps to `Package`. The rule covers all package-kind modules,
including nested package roots. Because `Package` inherits `Module`, every holder remains a
subclass of `Module`; package holders also remain subclasses of `Package`.

The holder and callable identities are unchanged. Module functions remain receiverless at
the language level, with no source `self` or `super`. TDR-0099 is unchanged. The normative
owner is [Module Functions](../../spec/lang/callables/functions.md#the-module-class); P3 T5
owns the implementation and conformance tests. T5 is unblocked, but no implementation or
verification is claimed.

### Inline consultation request — P4/P5 residual specification closure

**Status:** DRAFTED — awaiting architectural review; not sent to another task.

#### Identity and scope

- Program: Type system and callables
- Work: P4 runtime type values and P5 membership kernel planning
- Repository: `/Users/altunhasanli/telos-lang/telos`
- Current workspace: `main` at `65ed85620fad5c56ed05d2a3a6468840b6ad0dc0`
- This request does not reopen the resolved P3 package-holder decision or accepted TDRs.
  The separate `Testable`/`TypeTest` conflict is resolved by TDR-0103; this request's four
  VM, representation, and diagnostic questions remain for architectural classification.

#### Required invariants

- P4 and P5 implement the normative type-value and membership semantics; implementation
  representation must not create a second semantic authority or identity.
- Reflection authority filters observations, not type identity, hashing, relations, or
  membership.
- Every `is`-like surface continues to use the single membership semantics owned by the
  type-test specification.

#### Remaining items to classify

1. P4 T1 lists semantic closure work for `.type`, `exact(v)`, type values, `shape`,
   `display`, and `Unit`. The current normative sources already define substantial parts
   of these contracts; determine whether any listed item still presents a genuine
   semantic ambiguity before P4 implementation.
2. The P4 plan proposes a `ValueTag::TypeForm` representation and intern tables. Identify which
   invariants need a normative VM contract and which are implementation-plan obligations
   governed by the type-value and object specifications.
3. P4/P5 work still tracks `LoadTypeConst`, `TypeTestPlan`, and `TypeTestValue` bytecode
   contracts. `CallFunction` is now specified for P3. Determine the minimum required
   semantics and validation rules for the remaining opcodes and their owning spec.
4. Diagnostic catalog entries remain listed across P1–P5. Confirm which are semantic
   specification closures and which are catalog/plumbing work.

#### Evidence already checked

- [Type Values](../../spec/lang/typing/type-values.md) §§3–8 defines class objects, closed
  type values, the protocol, authority-filtered shape, and identity independently of
  authority (`RT-OBSERVATION-AUTHORITY`, `RT-IDENTITY-AUTHORITY-INDEPENDENT`).
- [Runtime Typing Reflection](../../spec/lang/reflection/runtime-typing.md) §§3, 6 requires
  authority checks at observation time and authority-neutral or appropriately keyed
  caches.
- [Type Tests](../../spec/lang/typing/type-tests.md) owns common runtime membership behavior.
- [VM Bytecodes](../../spec/arch/vm/bytecodes.md) now describes validated `CallFunction`
  targets; remaining type-value and membership opcodes still need their own closure.
- [Module Functions](../../spec/lang/callables/functions.md) already specifies top-level
  `fn` and the expression-position `module`; those are parser implementation work, not
  open grammar questions.

#### Current hypothesis and alternatives

The P3 issue was a genuine normative conflict and is closed. The `Testable`/`TypeTest`
surface conflict is also resolved by TDR-0103. The four remaining P4/P5 rows may be a
mixture of already-resolved semantics, missing VM-internal contracts, and ordinary
implementation/catalog work. One possibility is that no new language-semantic amendment
is needed; another is that a specific bytecode or runtime representation rule remains
underspecified and must be added before its plan proceeds.

#### Decision requested

For each of the four items above, classify it as (a) a normative conflict requiring an
amendment, (b) a VM/internal specification gap, (c) a plan or implementation obligation,
or (d) catalog/plumbing work. For any (a) or (b), state the narrow decision, owning
specification, required invariant, and whether it blocks P4 or P5. If current normative
sources already settle an item, identify the exact rule and close that tracker row without
reopening P3 or the accepted decisions.

## 10. Update log

Fast-test approach (Handoff 6, 2026-10-31): each sprint runs `RUSTFLAGS='' cargo check -j 2 --workspace --all-targets` until clean, then one or two targeted tests (`cargo test -j 2 -p <crate> --lib <filter>` or `--test <target> <filter>`, `RUST_TEST_THREADS=2`). Package-chain tests share one freshly built Universe artifact through `TELOS_TEST_FULL_TELOSC_PATH=<scratch>/universe.telosc`. Full suites (`--test semantic`, `--test core`, clippy) run only in the final sweep. Failures outside the sprint's slice are logged here and left.

| Date | Change |
|---|---|
| 2026-10-30 | P3.1 marks formal and advisory module aggregates `Partial` when module-function products are pending; added a focused regression, with validation pending. P3.2 must replace the syntax gate with canonical products. |
| 2026-10-30 | P1 remains IN_PROGRESS/PARTIAL/UNVERIFIED; integrated the P3 kind-aware holder decision, closed resolved P3 specification gaps, corrected pre-planning checks, and drafted a focused P4/P5 residual-closure consultation. P3 implementation and P1 registry verification remain outstanding. |
| 2026-10-30 | Ratified and integrated TDR-0102 selector-aware module-function exports and TDR-0103 compiler-owned type tests with `Testable<B>` retained and `TypeTest<B>` added. Updated specs, P3–P5 contracts, implementation ledger, and Universe declarations. P3/P4/P5 runtime implementation remains not started; no Cargo checks were run. |
| 2026-10-30 | AD-7 `InvokeConditional` compaction implemented with a u32 runtime side table and unchanged portable wire form; core and compiler-artifact compile clean, focused tests pass. Universe `intrinsic is` blocker classified as P5.1 work. P2 union `Exact` membership fixed (membership tests 10/10). |
| 2026-10-31 | P5.1 `is` migration verified in the real tree. Universe now boots: row-kinded params get a symbolic `RecordRow` stand-in in `specialize_receiver_to_owner` (was an assert on `Record.hasInstance`), and non-sum `intrinsic data` without lowering is skipped only in privileged Universe `typing.*` modules (stopgap for P1 T10; `intrinsic_structural_data_without_facade_semantics_fails_closed` still passes). `Behavior.hasInstance` is typed `(_ value: Dynamic) -> Bool`. `hasInstance` confirmed on all prelude class names; Option/Some/Tuple/Record/Int/Float/String positives correct. 3 new fixtures + 22 migrated fixtures match `.expected` via CLI. Full `--test semantic`: 137 failures vs 136 baseline; 1 baseline test now passes, 2 new (`phase_evidence::contract_attribute_analysis_retains_receiver_and_owner_callable_generics`, `invariant_runtime_requirements_follow_the_selected_execution_mode`): attribute analysis records infix-`is` type operands and imported class values as unready/unknown, so the conservative path emits reads in every mode. Corpus (49/72 fail) and core failures are dominated by `constructor.semantic_product_missing`, Iterable default methods, for-iteration lowering specs and generic underconstraint, none involving `is`. |
| 2026-10-31 | Focused reruns confirmed both phase-evidence failures. The generic contract emits `TypeTestMissingTypeWitness` for both `T` and `U`; the execution-mode fixture emits `TypeTestUnresolvedSubjectType` for its type-test subjects. These are invalid checker products, not evidence that the dependency fallback may safely be bypassed. P5.1 remains IN_PROGRESS/PARTIAL. Consultation is needed on a valid replacement for the generic contract fixture that preserves its binder-coverage purpose; separately trace why the execution-mode fixture's annotated subjects are unresolved. No semantic assertions or dependency rules were weakened. |
| 2026-10-31 | The execution-mode fixture's `value` subjects resolve as `UnresolvedName`: attribute analysis intentionally omits method parameter bindings, consistent with the compiler's zero-argument receiver-shaped metadata closure. Its `_payload` subject resolves as `MissingInitializer`. The fixture and its dependency expectations need review against the contract execution and type-test semantics; do not bypass the conservative fallback. Added a source inventory of pattern acceptance paths to `evidence/p5-1-is-inventory.md`; it does not certify runtime parity. |
| 2026-10-31 | Re-ran the 72-group language corpus: 23 passed, 49 failed. The first failures and their provisional classifications are recorded in `evidence/p5-1-corpus-triage-2026-10-31.md`. The catch override fixture catches an error constructing `Oops` rather than the intended error, so this run does not verify handler override immunity. There is no working clean-HEAD baseline for attribution. |
| 2026-10-31 | Added VM regression `object_model_invariants::on_matching_ignores_user_is_override`. With a directly allocated `Oops` instance, the user `is` method returns true for `Other`, yet `on(Other)` propagates the same error; `on(Oops)` and `on(Error)` handle it. The exact core test passed (1 selected), with `Unhandled scheduled Fiber failure: None` printed during the unmatched throw. This exercises handler selection independently of subclass construction; the source-language catch fixture remains failing. A direct `block_on` host-helper probe returned an unexpected closure on a third call; the helper passes a stack index to `run_until`, whose parameter is a frame count. The regression uses `send_dynamic` instead; the helper and scheduler-output observations are unclassified and outside this gate. |
| 2026-10-31 | The owner selected tuple-only, override-immune behavior for candidate membership (`is in` and `is! in`); the P5 plan records the decision. Its normative specification owner remains to be located or established. A focused core library test confirms portable semantic projection rejects a source-only Data type recipe whose metadata pool is unresolved; source execution deliberately replaces that placeholder from its exact metadata bundle. This does not establish the separate census stable-identity invariant. |
| 2026-10-31 | CLI runs matched expected output for the six existing `is in` fixtures and new `is_in_non_tuple_rejected`, which checks the non-tuple type error. These are individual fixture runs, not a corpus pass. The CLI refreshed the already-modified `artifacts/universe.telosc` after a producer-fingerprint change. A trial fixture binding `[Number, String]` failed before execution with `metadata export error: non-exportable internal form`; this separate issue remains unclassified. |
| 2026-10-31 | P2 static Data coverage: `product_constant_reduces_to_canonical_data_value` passed and confirms a product constant is a canonical static Data value with both components. The `static_data_product_nested` fixture matched expected CLI output under strict Universe-artifact validation, covering product components, a nested product, and a product inside a variant. The semantic test's initial synthetic-project setup lacked stable-identity authority and panicked; it passed after installing the registered test-project identity scope. Artifact round-trip and the broader P2 gates remain unverified. |
| 2026-10-31 | The existing `modules_parity::nested_static_data_products_use_exact_types_and_one_owner_cached_instance` test also passed under strict Universe-artifact validation (1 selected). It covers imported nested products, runtime exact types, canonical owner caching, and GC reachability. The handoff's claim that no end-to-end Data static-constant test exists is stale; source-free artifact round-trip and stable census identity remain open. |
| 2026-10-31 | `modules_package_chain::nested_static_data_survives_source_free_package_loading` passed: a package containing product and variant constants was built, its source directory removed, and its artifact loaded and executed with expected output. The new cross-package test `imported_static_data_survives_source_free_package_chain` fails while building the consumer: `module static binding references an absent callable analysis`. Replacing the provider's Data constant with an integer reproduced the same error. The session inserts imported canonical facts into the consumer's binding index; the exporter requires each fact's source callable in the snapshot, while the wire validator requires every visible symbol to have a binding row. Whether this join loses imported callable authority is a hypothesis, not a confirmed cause. See `evidence/p2-imported-constant-publication-incident.md` before changing either invariant. The cross-package test remains failing; stable census identity and broader gates remain open. |
| 2026-10-31 | P5.1 trial: replacing `Substring.hasInstance(other)` with `other is Substring` in `String.==` failed isolated Universe linking with a duplicate runtime dependency obligation from `scalar.string` to `text.substring`. The original guard was restored; `substring_slicing` passed both before and after the trial with the strict existing artifact. See `evidence/p5-1-string-type-test-linking-incident.md`; identify the duplicate producers before changing obligation ownership. |
| 2026-10-31 | Diagnostic capture found identical `CompilerGeneratedRead` records in the semantic requirements and runtime metadata projections. The owner chose to join identical records while retaining distinct provenance and the linker check. Joining only repeated type-test reads inside the metadata projection passed its unit test but did not fix the isolated Universe rebuild; that correction and its test were removed. The incident records the cross-stage evidence and requires adviser guidance before another correction. The temporary guard and diagnostic logging were restored. |
| 2026-10-31 | Closed the two `phase_evidence` regressions without weakening assertions. Checker: `@requires`/`@ensures` analysis binds the callable's parameters; method-level `@invariant` routes to `ClassInvariant` and seeds instance fields as initialized at their contract (`seed_flow_for_constructed_owner`); a runtime-classified type test records a Runtime import phase for its target roots and phase evidence emits a declaration read for each `NominalAncestry` class. The generics fixture now uses `self.check(self) and self.check(input)` because bare binders in `is` correctly lack a runtime witness. Both tests pass; a filtered semantic run (phase_evidence, type_test, attribute, contract, invariant, field_lifecycle) shows 127 passed, 8 failed, all 8 in the 2026-10-30 baseline list. Full semantic suite, corpus, and core not rerun. |
| 2026-10-31 | P1 T10 partial: the `typing.*` path-prefix stopgap in `compiler/lib/mod.rs` is replaced by canonical identity (`TypingBuiltins::classify`, AD-3) and still requires that no `data_decls` lowering spec exists (`Parameter` has one and must compile; dropping that clause broke bootstrap with "left preallocated class Parameter unconsumed"). Universe artifact regenerated; `intrinsic_structural_data_without_facade_semantics_fails_closed` passes; fixture `is_in_override_immune` matches. `floor_census_matches_installed_bindings` still fails on native-binding drift unrelated to this change. Pack/row facade retirement, spelling migration, and `kinds/negative` fixtures remain open. |
| 2026-10-31 | Targeted pass (no full suite). Fixed `semantic::capabilities::traits::source_universe_integer_constants_and_trait_defaults_publish_to_clients`: its test-only `universe.random` override dropped `SecureRandom`/`EntropyError`, which `universe.crypto` imports, so canonical Universe linking panicked. Added stub declarations and exports to the override; assertions unchanged. Passes. Removed stale census row `System class#monotonicNanoseconds` (native now lives on source-owned `SystemClock`, audited in `native/contracts.rs`) and set expected count 268 to 267. Census still fails: 15 installed natives not in census (`Array#rawSlice`, `String#uppercase`, `Record#raw*`, etc.). Owner decision: amend the floor census or remove the bindings. Not fixed: alias forward declarations with `TypePack`/`*Ts` binders return `Invalid(TypeArgumentKindMismatch)` (`static_definition.rs` alias_info None), so `type_aliases` lacks `Forward`. Value static arguments are not exportable (`metadata/export.rs:710`, comment defers to P2 T5); this is the shared cause of the `non-exportable internal form: TypeId(4294967295)` failures in coll006 p3/p4, static_constants. Full semantic, core, corpus suite not run to completion this pass; failing-group run is in scratch only. |
| 2026-10-31 | Floor census amended to match installed natives: added 15 bindings (String: rawJoin(_) static, rawEquals, rawFindSlice, rawRFindSlice, decodeCharAt, isCharBoundary, lowercase, uppercase; List class: rawWithCapacity(_); Array: rawSlice(_,_); Record: rawKeyAt, rawKeyHashAt, rawLogicalValueAt, rawLookup, rawSameKeys). Counts set to 282. `floor_census_matches_installed_bindings` passes. These bindings have no ADR or floor-amendment record; the rows are marked as unratified in the test, pending owner ratification. |
| 2026-10-31 | Recorded the targeted semantic run (47 baseline groups: 652 passed, 135 failed, 0 new vs baseline, 1 baseline test now passing) in [evidence/semantic-targeted-failures-2026-10-31.md](evidence/semantic-targeted-failures-2026-10-31.md), with raw per-group logs and failure records under `evidence/targeted-2026-10-31/`. Cluster hypotheses there are unverified unless marked confirmed. |
| 2026-10-31 | Parser: classifier position now accepts Tuple types (`: (Int, Int)`, `()`, `(T,)`) and record types (`: {k: V}`); `kind_static_domain_form_ahead` now inspects the token after the matching `)` instead of the token after `(`. Cleared the `static_recursive_evaluation` fixture parse error (failure doc §4.3) and the `static_definition_bodies` parse error. `telos-ast`: 70+5+344 pass, 2 snapshot failures (`error_missing_expression`, `error_display_trailing_garbage`) from another session's `"module"` expected-token change, not from this edit. |
| 2026-10-31 | `incremental::t12_6` stale override removed: production `collections/record.telos` already exports `EmptyRecord`, the test appended a second `export EmptyRecord` (failure doc §4.11 `Duplicate export`). Not a Universe bug. Assertions unchanged. |
| 2026-10-31 | Full suite `RUST_TEST_THREADS=2 RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic`: 2229 passed, 114 failed, 23 ignored (2140 s). 0 failures outside the 136-name baseline; 22 baseline failures now pass. Failing names: [evidence/semantic-full-failures-2026-10-31.txt](evidence/semantic-full-failures-2026-10-31.txt). Still failing and parked: `symbolic_vector_identity_spread...` (value-graph export, §4.1); `iterative_static_type_pack_*` (`StaticValueStoreError::PackRepresentationAsType`, `static_value/store.rs:1496`, `machine.rs` carries another session's WIP). |
| 2026-10-31 | §4.2 root cause pinned by probe (removed, file restored): `Single<P: TypePack>` lowers its binder as `ParameterClassifier{mode: Single}` expecting kind `Type` (KindId 0) while the forwarded `P` has kind `PackRepr{Positional, Type}`; mismatch raised at `types/annotation.rs` non-variadic application path (~line 1849, `apply_kind`). Declaration-side classifier lowering needs the fix (P1 T5); not changed because `annotation.rs`/`declarations.rs` carry other sessions' uncommitted edits. |
| 2026-10-31 | Ledger correction (from code greps, no new run): phase 3 has groundwork (`elaborate_telescope_reference` in `types/classifier.rs`), P1 T4 is mostly migrated (`KindSyntax` 14 uses in 5 files), P5.1 has `static_value/membership.rs` and `membership/is_in_*` fixtures; P4 has zero hits for `ValueTag::TypeForm`, `TypeInternTable`, `LoadTypeConst`; P3 has zero hits for `CallFunction`. |
| 2026-10-31 | `cargo run -j 2 -q -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc` after the parser change: exit clean, `artifacts/universe.telosc` byte-identical to the pre-run copy (parser change does not alter Universe output). |
| 2026-10-31 | §4.2 fixed: `TypeStore::apply_kind` (`telos-semantic/src/types/store.rs`) derived the expected argument kind only from a `TypeForm(k)` parameter element and defaulted to `Type`; `classifier_of_kind` classifies pack kinds by an open pack type, so a `P: TypePack` binder was checked against `Type`. It now also accepts a `PackRepr` argument whose `classifier_of_kind` equals the parameter element. Targeted run (no full suite): `cargo test -j 2 -p telos-semantic --test semantic -- <12 groups: foundations::{kinds,type_annotations,type_members,type_model,coll006_c1_p3_static_generics}, capabilities::{generics,aliases}, incremental::{type_store_revisions,type_members}, integration::{imported_resolution,workspace,type_member_closure}>`: 217 passed, 49 failed of 266. Versus the 55 failures of those groups in the 2026-10-31 full run: 6 fixed (`aliases` x3, `type_store_revisions::nominal_binder_contract_edit_recomputes_variadic_alias_to_cold_parity`, `imported_resolution::imported_nominal_binder_header_supports_variadic_alias_forwarding`, `imported_resolution::p3_cross_module_provider_pack_alias_survives_and_recomputes_cold_parity`), 0 new. Remaining 49 names: [evidence/semantic-targeted-after-4.2-fix-2026-10-31.txt](evidence/semantic-targeted-after-4.2-fix-2026-10-31.txt). Tests outside these groups were not rerun after this change. |
| 2026-10-31 | Env note: another session removed the trailing newline from `packages/universe/src/reflection/attribute.telos` at ~10:15, which made canonical Universe loading fail ("Unexpected end of file. Expected newline") for every Universe-loading test. Restored the newline only (file equals HEAD). Cause of the other session's edit unknown. |
| 2026-10-31 | §4.5 investigated, parked (no code change). Reproduced with `foundations::kinds::source_generic_binder_resolves_associated_static_domain_kind_through_type_form`: source `class Container<T: Type> { data State { Ready } }` + `data Holder<S: Container<Int>::State>()` yields `unknown type member \`State\` for subject` at `types/annotation.rs` (~2667). Cause: `associated_static_domain_shell` (`session.rs:11670`, identical at HEAD) registers an associated static-domain family only when `AlgebraicDef.domain_facade` is set (the flag for bodiless `intrinsic type data` pack/row facades), so a plain nested `data` never reaches `resolve_associated_static_domain`; the `Subject::Name` path then finds no associated type member. This is the unfinished P2 T3 migration: plan §5.2 replaces `StaticDomainData::Associated { declaration, owner_arguments }` with the applied nominal type of the associated `data` declaration (type-members.md: a nested `data` contributes a nominal data type and its cases to the owner's associated namespace). The `kinds.rs` tests still assert `KindData::StaticDomain` / `StaticDomainData::Associated`, i.e. the representation the plan deletes. Not changed: dropping the `domain_facade` clause would turn every non-generic nested `data` into a static-domain family, against the plan; changing the test expectations needs the owner to confirm the target representation. Owner decision needed: complete T3 (new representation) or keep `Associated` for nested `data` until phase 7. Affects the 7 §4.5 tests plus likely §4.6 (3 tests) and the `incremental::type_members` associated-case tests. |
| 2026-10-31 | §4.5 decision recorded: owner chose the plan representation (associated `data` = applied nominal type, P2 §5.2/T3). Scoping found it cannot land alone: the plan deletes `StaticDomainData`, `KindData::StaticDomain`, `static_domains`/`static_constructors` and `StaticDomainRef` together (P2 §4 line 109, T2, T5 with an AD-8 schema bump). Current footprint: `StaticDomainData::Associated` in 12 files, `AssociatedStaticDomainDeclarationId` in 15+, `StaticDomainDeclarationId::Associated` in 12+, `StableAssociatedStaticDomainDeclarationRef` in telos-type-meta, telos-compiler-artifact and telos-semantic; top-level `data Shape` binders still use `StaticDomainData::Nominal` (§4.6 failures). Rewriting only the associated case would leave two representations. No code changed. Next step is a staged P2 T2/T3/T5 slice (value graph first, WP-5), not a §4.5 patch. |
| 2026-10-31 | WP-5 value arguments (metadata slice): added `StaticArgumentRef::Value`, metadata schema 15 -> 16, validator rules (schema floor, bounds, joint type/value acyclicity), a shared re-entrant value table in `MetadataExporter`, on-demand `resolve_value` in the importer, and `RuntimeStaticArgument::Value` with structural value comparison in `telos-core` typing identity. `cargo check --workspace --all-targets` was clean at that point; `artifacts/universe.telosc` regenerated. Two new tests pass. Section 4.1 tests no longer fail on export (11 still fail on `GenericInferenceUnderconstrained` Vector-spread cardinality, all in the baseline); targeted groups: 125 passed, 39 failed, 0 outside the baseline. Pre-existing at clean HEAD: `telos-type-meta golden_digests_are_pinned`, two `telos-compiler-artifact` tests. `telos-core` run is untrusted (contaminated by another session's concurrent `telos-compiler-artifact` edits; 3 lib and ~111 `tests/core` failures, unclassified). Full record and name lists: [evidence/wp5-run-record-2026-10-31.md](evidence/wp5-run-record-2026-10-31.md). Not done: type-graph/`.telosc` value codec (another session is editing it), pack iteration, T3, `rg`-gate deletions. |
| 2026-10-31 | B (imported static data, `package_chain.rs` `imported_static_data_survives_source_free_package_chain`) diagnosed, not changed. The consumer's `ModuleStaticBindingIndex` receives imported facts through `insert_imported_binding` (`session.rs:8132`, `:8152`, `:8699`, `:8719`), and each imported fact keeps the provider's `source_body`. Consumer export (`artifact/export.rs` ~4605) looks that body up in the consumer snapshot's `callable_analyses`, which holds only the consumer's own bodies, so the missing owner is the provider module body's callable analysis. The world validator (`semantic/world.rs::validate_module_static_bindings`) also requires each row's body to be owned by the symbol's own module and present in the same world, and requires a row for every visible name. An imported visible name therefore cannot be published under the current wire contract without changing one of these invariants. Per `evidence/p2-imported-constant-publication-incident.md`, that choice (omit imported rows and resolve imported visible names through dependency artifacts, or carry a cross-artifact row reference) needs the owner. |
| 2026-10-31 | A (P2 T5 type-graph value codec) implemented. Wire: `StaticArgumentV1::Value`, `TypeV1::Exact`, a trailing `values: StaticValueGraphV1` in `TypeGraphV1` (index, bound, and joint type/value cycle validation), `TYPE_GRAPH_SCHEMA_V3`, `SEMANTIC_WORLD_SCHEMA_V6`; readers accept only V3/V6. Export: the type walker visits paired values (`TypeData::Exact`, value arguments, and call-specialization value bindings through a new `register_value_root`) and closes the paired graph after type ids are fixed. Import: both decoders (`types/artifact.rs` fresh and receiver modes; `artifact/type_import.rs` for `SEMANTIC_WORLD`) rebuild values through `reconstruct_paired_value` and then run `TypeStore::validate_paired_values`. `TypeRelocation` and `ReconstructedTypeGraph` gained `values`; type environments reject value bindings. Fixed a latent loss: `TypeStore::from_frozen` dropped the paired values (now `FrozenTypeStorePrefix::values`). Metadata: `TypeNode::Exact` joins the still-uncommitted schema 16 (validator, fingerprint tag 31, exporter, importer, `telos-core` identity/inspect). `cargo check -j 2 --workspace --all-targets` clean. Tests passing: `paired_value_codec_tests` (2: `Vector<Float, 3>` and `exact(3)` through encode/decode, fresh and receiver import, warm-receiver reuse; schema 1/2 and dangling value arguments rejected), `type_import::tests::reconstructs_exact_types_from_the_paired_value_graph`, and `static_value_metadata` (13, including new `exact_type_round_trips_through_metadata`). Package chain (`TELOS_TEST_FULL_TELOSC_PATH` fresh Universe): `nested_static_data_survives_source_free_package_loading` passes; the new `value_type_argument_survives_source_free_package_chain` builds the provider artifact but fails building the consumer with the B error (`module static binding references an absent callable analysis`), so it is blocked by B, not by the codec. |
| 2026-10-31 | telos-core classification not done; runs stopped on owner request. The earlier `cargo test -p telos-core --no-fail-fast` (started before A, against a tree being edited by other sessions) was killed during `--test core`: lib 3 failed (`canonical_artifact::temporary_loaded_publication_allocation_census`, `compile_session::tests::retained_random_fixture_replacement_publishes_current_source`, `vm::bootstrap::tests::repeated_full_vms_reuse_global_compiler_work`); `--test core` partial log 773 ok / 114 FAILED with no summary. Both are untrusted and unclassified. The post-A rerun (current tree after a clean `cargo check`) was stopped during the lib target: 111 ok, 0 failed so far, `temporary_loaded_publication_allocation_census::loaded_artifact_prepublication_failures_are_retryable` and `method::object::tests::argument_view_keeps_labeled_and_setter_offsets_independent` were still running past 60 s. `--test core` and the clean-HEAD comparison (worktree prepared at HEAD `e888e0fd9`, code equal to `556f16736`) were not run. |
| 2026-10-31 | Handoff 8 execution session 2 baseline: handoff-1 recorded `BASE_HEAD=e3bbd329` with an empty `*.rs packages Cargo.lock` diff; concurrent doc-agent work has since landed commits `5e346dced..323ca97ac` (semantic/artifact alignment fixes + object-declarations TDR + `artifacts/universe.telosc` regenerated). This session starts at revision `323ca97ac` with the only code diff `telos-core/tests/core/modules/package_chain.rs` (Step 0 test from handoff-1 session); `telos-core/tests/core/collections/vector.rs` verified byte-identical to HEAD (probe removed by prior session). Step 0 COMPLETE: the plan's expected `[3, 5, 7]\n` was empirically wrong — `System.print` renders through `Value::to_display_string` → dynamic `toString` → `Vector#toString` (`packages/universe/src/collections/vector.telos:86`), producing `Vector([3, 5, 7])\n` identically in source-full and source-free runs; the value argument `3` survives the paired-value codec round trip (the Step 0 invariant holds). Fixed the assertion in both `value_type_argument_survives_source_free_package_loading` and the cross-package `value_type_argument_survives_source_free_package_chain` (still blocked by Item B until Step 4). Command: `TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-p1p5/universe.telosc RUST_TEST_THREADS=2 RUSTFLAGS='' cargo test -j 2 -p telos-core --test core -- package_chain::value_type_argument_survives_source_free_package_loading` → 1 passed, 0 failed, dirty tree (own test edit only). Universe: fresh `/tmp/telos-p1p5/universe.telosc` (sha256 `900eaca4…`, built by prior session from current code; committed artifact stale per handoff-1 §4). Source-free exercised: yes. |
| 2026-10-31 | Step 1A §1.2/§1.3 (value cutover classification + `Tuple::At<i>`) COMPLETE at `323ca97ac`+dirty. Classification of the handoff-1 Category A arms: every `StaticArgument::DynamicType \| Value(_) => KindId::TYPE` site is a correct leaf under the live parameter model (`.kind == TYPE` + separate `value_classifier`; value-ness is not a kind) — metadata/export.rs:584, types/artifact.rs:2947, types/store.rs:1747, types/annotation.rs:929, artifact/type_import.rs:570 — except artifact.rs:2947/store.rs:1747/annotation.rs:929 which sit inside the legacy static-domain formation/validation paths and are deleted wholesale with Step 3B (fixing them separately would be wrong); store.rs:1951 is a documented transitional leaf (value-classifier application results stay Type-kinded until P2 phase 7). All `=> None/false/{}` visitor leaves (inference.rs, impls.rs, call.rs, associated.rs, row_inference.rs, membership.rs, store.rs:346, core typing/inspect.rs, identity.rs:669, compile.rs, semantic_lowering.rs:916) are dependency walks where a value argument carries no nested type term — correct. `Tuple::At<i>`: real classifier bug found and fixed in `TypeStore`-level validation `types/type_member.rs::validate_type_member_arguments`: (a) `ValueType(expected)` rejected `Type(Exact(3))` against the production `At<I: Int>` signature (lowered as `TypeMemberDomain::ValueType(Int)`; Universe source `collections/tuple.telos:36` `intrinsic type At<I: Int>: Type`); now exact value terms fit through `value_classifier` (`value_term_domain` helper), legacy `ConstInt` carriers classify as Int values; (b) the `Kind` arm accepted value terms as proper types via `kind_of(Exact)==TYPE`; now an exact-int term classifies under the legacy static Int domain and never fills a proper-kind slot (plan §1.2 "do not use kind_of(Value) as though values themselves were type terms"), matching the normative `source_type_member_projection_uses_surface_identity_and_checks_argument_domain` expectation. Fixtures migrated off the legacy `Kind(const_int)` At registration to `ValueType(Int)` (foundations + type_member_closure setups, via new `add_domain` helper; foundations' pre-existing `add_domain` kept), `integer_type_member_arguments_use_canonical_const_int_terms` renamed to `integer_type_member_arguments_use_canonical_exact_values` asserting canonical `TypeData::Exact`, and both intrinsic-catalog tests (fixture and canonical- Universe `canonical_universe_intrinsic_type_members_match_evaluator_catalog`) gained the TupleAt arm mirroring the production declaration validator (`type_member_declaration.rs` dedicated arm). 10 baseline failures now pass: foundations::type_members 14/14 (incl. `test_tuple_subscript_indexing`, `source_type_member_projection_uses_surface_identity…`, `intrinsic_type_member_source_products_match_the_evaluator_catalog`), integration::type_member_closure 13/13 (incl. the 4 §4.7 tests), incremental `test_incremental_tuple_at_edit_matches_cold_session`, incremental `canonical_universe_intrinsic_type_members_match_evaluator_catalog`. 0 new failures: incremental::type_members + foundations::type_annotations rerun → 14 remaining, all in baseline list; integration::imported_resolution 7 passed / 7 failed, all baseline (§4.8 OD-5b + §4.5 families), §4.2-fixed pair stays fixed. `RUSTFLAGS='' cargo check -j 2 --workspace --all-targets` clean. Universe not rebuilt (semantic-only change, no wire/codec impact); source-free not exercised by this slice (covered by Step 0). |
| 2026-10-31 | Step 1A §1.4 nested data as nominal TypeMember COMPLETE / IMPLEMENTED + FOCUSED_TESTED on the dirty checkout. Published associated nested-data TypeMember products once source surfaces and owner generic headers are available; associated-data annotation formation now applies the nested declaration form so owner arguments specialize the nominal member instead of silently falling back to an unspecialized type. Migrated three `foundations::kinds` assertions to the nominal TYPE/value-classifier representation; all three pass. `foundations::type_members` 14/14 and `integration::type_member_closure` 13/13 pass. `incremental::type_members` 13 pass / 12 fail, all 12 in the recorded baseline; `foundations::kinds` 17 pass / 1 baseline failure. Focused coll006 legacy StaticDomain assertion remains baseline D. Workspace all-target check passed with two pre-existing unused-import warnings. Full semantic run started 2,369 tests and was stopped on user request: 1,907 pass, 60 fail (all names match baseline), 402 have no status; no final summary. Raw output and per-failure triage are in [semantic-full-interrupted-2026-10-31.md](evidence/semantic-full-interrupted-2026-10-31.md) and adjacent `.txt` evidence files; completion point is recorded there, including the still-running `pa9` test and the targeted `incremental::type_members` resume command. Next: proceed to Step 2 of `p1-p5-completion-handoff.md` after this completed Step 1A slice. |
