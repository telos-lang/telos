---
kind: implementation-state
scope: TDR-0095 – TDR-0101 (type-system and callable design, ratified 2026-10-30)
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
updated: 2026-10-30
---

# Implementation state: TDR-0095 – TDR-0101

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
that the normative specifications hold. The specifications in [`docs/specs/`](../../specs/README.md)
win over every plan and draft here.

Owns: Rust changes in `telos-ast`, `telos-semantic`, `telos-type-meta`, `telos-core`;
Universe source migration under `packages/`; corpus and test additions.
Does not own: specification changes (amend the spec first, then the plan), LSP surface,
REPL-specific behavior beyond REPL module openness.

| Decision | Rule in one line |
|---|---|
| [TDR-0095](../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md) | Kinds are intrinsic data; packs of types are values; rows stay a kind; `Dynamic` is a boundary term |
| [TDR-0096](../../decisions/accepted/0096-types-are-lazily-reified-runtime-values.md) | Types are lazily reified runtime values; immediates plus class objects plus hash-consed overlays |
| [TDR-0097](../../decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md) | One membership kernel behind every `is`-like surface; runtime right side must be `Testable<B>` |
| [TDR-0098](../../decisions/accepted/0098-static-data-is-decided-per-value.md) | Static `data` is decided per value; `type data` folds into `data` |
| [TDR-0099](../../decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md) | Top-level `fn` declares receiverless methods of a closed per-module class |
| [TDR-0100](../../decisions/accepted/0100-const-is-the-static-call-contract.md) | `const` is the static-call contract: inferred within a package, declared across packages |
| [TDR-0101](../../decisions/accepted/0101-classifiers-are-proper-types.md) | Classifiers are proper types; class objects denote their instances; protocol is sealed `const native` |

## 2. Plans ledger

Plan files go in `docs/implementation-spec/plans/`, one per row; replace `—` with the
link when a plan is written. Each plan is built from the matching draft.

| Plan | Scope | Phases | Draft | Plan file | Status | Completion | Verification |
|---|---|---|---|---|---|---|---|
| `P1` | Classifiers, kinds, packs, telescopes, canonical builtins | 1, 2a, 3 | [domains-kinds-and-packs](domains-kinds-and-packs.md) | [P1](plans/P1-classifiers-kinds-and-packs.md) | IN_PROGRESS | PARTIAL | UNVERIFIED |
| `P2` | Per-value static `data` and the `const` contract | 2b, 7 | [static-data-and-const-contract](static-data-and-const-contract.md) | [P2](plans/P2-static-data-and-const.md) | PROPOSED | NOT_STARTED | UNVERIFIED |
| `P3` | Module functions | 2c | [module-functions](module-functions.md) | [P3](plans/P3-module-functions.md) | PROPOSED | NOT_STARTED | UNVERIFIED |
| `P4` | `universe.typing` facades and runtime type values | 4, 5 | [type-values-runtime](type-values-runtime.md) | [P4](plans/P4-type-values.md) | PROPOSED | NOT_STARTED | UNVERIFIED |
| `P5` | Membership kernel | 6 | [membership-kernel](membership-kernel.md) | — | PROPOSED | NOT_STARTED | UNVERIFIED |

## 3. Phase ledger

Order and gates come from the [phase plan](README.md#phase-plan).

| Phase | Plan | Depends on | State | Evidence |
|---|---|---|---|---|
| 1 Kind core over classifier types; elaboration; canonical builtins | P1 | — | IN_PROGRESS | — |
| 2a Pack binders as values; facade rewrite | P1 | 1 | NOT_STARTED | — |
| 2b Per-value static `data`; static terms leave the type store | P2 | 1 | NOT_STARTED | — |
| 2c Module functions | P3 | — | NOT_STARTED | — |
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
- Type and static-value stores are paired at construction; pair identity is process-local
  and never serialized or fingerprinted (P2 AD-2).
- `const native` results agree bit-exactly between compile time and runtime
  (TDR-0100 CONST-AGREEMENT).

## 5. Pre-planning checks

Verify before the affected plan is written. Record the answer here.

| Check | Affects | Result |
|---|---|---|
| `from … import` / `export (…)` grammar can import function families | P3 | RESOLVED — existing AST represents named import/export items and aliases; semantic function-family linking remains P3 work |
| `Option` static-data assumption | P2 | RESOLVED — current `Option<T>` is `native data`; static eligibility is determined per constructor and arguments under TDR-0098 |
| `Object.is(_)` overrides exist in Universe or the corpus (catch migration audit) | P5 | A known override exists in [`examples/symbolic/src/torture.telos`](../../../examples/symbolic/src/torture.telos); ordinary `.is(_)` remains a method, while `is` and `catch` use the membership kernel. P5 retains the final corpus regression audit |
| Generic-argument positions already accept call expressions (`Vector<Float, cells(…)>`) | P2 | Confirmed gap — current parser lookahead admits literals, symbols, and negated numeric literals, not general calls; P2 owns the extension |
| Universe facades using `CompleteTypePack`/`TypePack`/`RecordFields` (migration list) | P1 | implementation migration open; normative Pack/Record surface is now resolved in structural-products.md and type-members.md |

## 6. Specification gaps and tracked closure gates

| Gap | Owner spec | Blocks |
|---|---|---|
| SG-P1-1 … SG-P1-4 | [P1 plan](plans/P1-classifiers-kinds-and-packs.md) §11 | normative gaps resolved 2026-10-30 in `universe.md`, `type-level-domains.md`, `generic-constraints.md`, `structural-products.md`, and `type-members.md`; registry gate remains unrun |
| Conformance rows for type-tests §4.4, §28.1, §28.2; §35 diagnostics; cross-surface invariant | [Type Tests](../../specs/typing/type-tests.md) | normative closure applied 2026-10-30; P5 implementation and agreement gates remain |
| Kind-aware module-holder ancestry, lexical `&clamp(…)`, module-function reflection, qualified dispatch, and `CallFunction` validation | `callables/functions.md`, `references.md`, `families.md`, `reflection.md`, `dispatch.md`, `vm/bytecodes.md` | Normative closure applied; P3 implementation remains, including root/nested package ancestry and artifact round-trip tests. P3 T5 is unblocked. |
| `LoadTypeConst`, `TypeTestPlan`, `TypeTestValue` bytecode contracts | `vm/bytecodes.md` | P4 and P5; `CallFunction` is specified for P3 |
| `ValueTag::TypeForm` and intern tables | `vm/values-and-objects.md` | P4 |
| Top-level `fn` and expression-position `module` grammar | [Module Functions](../../specs/callables/functions.md) §§Declaration and Calls | Normative grammar already specified; parser implementation belongs to P3 |
| Catalog entries: `domain.*` (including `invalid-classifier`, `unbound-reference`), `static.*`, `const.*`, `call.*`, `declaration.fn-not-top-level`, `declaration.sealed-type-protocol`, `type-test.invalid-target` runtime cases | diagnostics catalog | Catalog closure remains across P1–P5; track as implementation/documentation work, not an established semantic conflict |

## 7. Open questions (deferred by the decisions)

Variance-aware arrow kinds; implicit kind generalization; `reified` binders; surface
syntax for `exact(v)`; type identity across reload; Tier-0 bootstrap order of the
`Kind`/`TypeForm`/`Type` knot; `const` trait requirements; a shared deterministic
transcendental kernel; static-raise rendering; rows as `Values(UnorderedShape)`;
importing class-side selectors as bare names.

## 8. Working environment

- Current branch and revision are `main` at `3217b23c7b41e365a434be9c623a1b9bcac50870`
  (`feat: implement classifiers and argument fitting`). Earlier plan baselines at
  `34271d9db016` remain historical audit points, not descriptions of the current tree.
  P1 is in progress: `KindData`, `TypeData::TypeForm`, `type_form`, and
  `split_classifier` exist, while P1 pack migration and later phases remain open.
- The committed `TypingBuiltins::from_catalog` still reconstructs Universe module paths
  and declaration names before creating `DeclarationId`s. This does not satisfy the
  target canonical catalog/key association contract; resolve it in P1 T3 before claiming
  canonical identity work complete.
- The worktree contains unrelated in-progress AST and semantic source edits plus the
  user-provided untracked P4 plan. Preserve them. This amendment pass changes planning and
  specification documents only; it does not implement P3 or alter those source edits.
- The P3 package-holder conflict is resolved normatively: `ModuleKind::Module` holders
  directly inherit `Module`, and `ModuleKind::Package` holders directly inherit
  `Package`. TDR-0099 remains unchanged because `Package` inherits `Module`. P3 T5 is
  unblocked; root-package, nested-package, ordinary-module, membership, reflection, cache,
  and artifact tests remain implementation gates.
- P3 remains `PROPOSED` / `NOT_STARTED` / `UNVERIFIED`; no runtime implementation or
  Cargo verification is claimed. This pass uses documentation checks only.
- When implementation resumes, inspect current tool scripts and live schema/opcode
  registries before choosing commands or numeric versions.

## 9. Consultations and remaining architectural questions

### Resolved consultation — P3 package behavior-class ancestry

**Status:** RESOLVED — the normative amendment and P3 T5 plan update are applied.

**Decision:** The direct superclass of the canonical synthetic holder `Module⟨m⟩` is
selected from `ModuleKind`: `ModuleKind::Module` maps to `Module`, and
`ModuleKind::Package` maps to `Package`. The rule covers all package-kind modules,
including nested package roots. Because `Package` inherits `Module`, every holder remains a
subclass of `Module`; package holders also remain subclasses of `Package`.

The holder and callable identities are unchanged. Module functions remain receiverless at
the language level, with no source `self` or `super`. TDR-0099 is unchanged. The normative
owner is [Module Functions](../../specs/callables/functions.md#the-module-class); P3 T5
owns the implementation and conformance tests. T5 is unblocked, but no implementation or
verification is claimed.

### Inline consultation request — P4/P5 residual specification closure

**Status:** DRAFTED — awaiting architectural review; not sent to another task.

#### Identity and scope

- Program: Type system and callables
- Work: P4 runtime type values and P5 membership kernel planning
- Repository: `/Users/altunhasanli/telos-lang/telos`
- Current workspace: `main` at `3217b23c7b41e365a434be9c623a1b9bcac50870`
- This request does not reopen the resolved P3 package-holder decision or any accepted TDR.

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

- [Type Values](../../specs/typing/type-values.md) §§3–8 defines class objects, closed
  type values, the protocol, authority-filtered shape, and identity independently of
  authority (`RT-OBSERVATION-AUTHORITY`, `RT-IDENTITY-AUTHORITY-INDEPENDENT`).
- [Runtime Typing Reflection](../../specs/typing/runtime-reflection.md) §§3, 6 requires
  authority checks at observation time and authority-neutral or appropriately keyed
  caches.
- [Type Tests](../../specs/typing/type-tests.md) owns common runtime membership behavior.
- [VM Bytecodes](../../specs/vm/bytecodes.md) now describes validated `CallFunction`
  targets; remaining type-value and membership opcodes still need their own closure.
- [Module Functions](../../specs/callables/functions.md) already specifies top-level
  `fn` and the expression-position `module`; those are parser implementation work, not
  open grammar questions.

#### Current hypothesis and alternatives

The P3 issue was a genuine normative conflict and is closed. The remaining P4/P5 rows may
be a mixture of already-resolved semantics, missing VM-internal contracts, and ordinary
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

| Date | Change |
|---|---|
| 2026-10-30 | P1 remains IN_PROGRESS/PARTIAL/UNVERIFIED; integrated the P3 kind-aware holder decision, closed resolved P3 specification gaps, corrected pre-planning checks, and drafted a focused P4/P5 residual-closure consultation. P3 implementation and P1 registry verification remain outstanding. |
