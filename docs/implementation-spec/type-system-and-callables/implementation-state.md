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
| `P3` | Module functions | 2c | [module-functions](module-functions.md) | — | PROPOSED | NOT_STARTED | UNVERIFIED |
| `P4` | `universe.typing` facades and runtime type values | 4, 5 | [type-values-runtime](type-values-runtime.md) | — | PROPOSED | NOT_STARTED | UNVERIFIED |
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
| `from … import` / `export (…)` grammar can import function families | P3 | open |
| `Option` is class-based (TDR-0006/0077), so it is not assumed static data | P2 | open |
| `Object.is(_)` overrides exist in Universe or the corpus (catch migration audit) | P5 | open |
| Generic-argument positions already accept call expressions (`Vector<Float, cells(…)>`) | P2 | open |
| Universe facades using `CompleteTypePack`/`TypePack`/`RecordFields` (migration list) | P1 | implementation migration open; normative Pack/Record surface is now resolved in structural-products.md and type-members.md |

## 6. Specification gaps blocking plans

| Gap | Owner spec | Blocks |
|---|---|---|
| SG-P1-1 … SG-P1-4 | [P1 plan](plans/P1-classifiers-kinds-and-packs.md) §11 | normative gaps resolved 2026-10-30 in `universe.md`, `type-level-domains.md`, `generic-constraints.md`, `structural-products.md`, and `type-members.md`; registry gate remains unrun |
| Conformance rows for type-tests §4.4, §28.1, §28.2; §35 diagnostics; cross-surface invariant | [Type Tests](../../specs/typing/type-tests.md) | normative closure applied 2026-10-30; P5 implementation and agreement gates remain |
| `&clamp(…)` lexical function references bound to the module value | `callables/references.md`, `callables/families.md` | P3 |
| Module-function holder in callable reflection | `callables/reflection.md` | P3 |
| Bytecodes `LoadTypeConst`, `TypeTestPlan`, `TypeTestValue`, `CallFunction` | `vm/bytecodes.md` | P3, P4, P5 |
| `ValueTag::TypeForm` and intern tables | `vm/values-and-objects.md` | P4 |
| Top-level `fn` and expression-position `module` in the grammar | lexical/grammar spec (owner to find) | P3 |
| Catalog entries: `domain.*` (incl. `invalid-classifier`, `unbound-reference`), `static.*`, `const.*`, `call.*`, `declaration.fn-not-top-level`, `declaration.sealed-type-protocol`, `type-test.invalid-target` runtime cases | diagnostics catalog | all |

## 7. Open questions (deferred by the decisions)

Variance-aware arrow kinds; implicit kind generalization; `reified` binders; surface
syntax for `exact(v)`; type identity across reload; Tier-0 bootstrap order of the
`Kind`/`TypeForm`/`Type` knot; `const` trait requirements; a shared deterministic
transcendental kernel; static-raise rendering; rows as `Values(UnorderedShape)`;
importing class-side selectors as bare names.

## 8. Working environment

- The inspected branch is `main` at `34271d9db016` (`feat: implement type domains and
  typing builtins`). P1 is in progress: `KindData`, `TypeData::TypeForm`, `type_form`,
  and `split_classifier` exist, while P1 pack migration and later phases remain open.
- The committed `TypingBuiltins::from_catalog` still reconstructs Universe module paths
  and declaration names before creating `DeclarationId`s. This does not satisfy the
  target canonical catalog/key association contract; resolve it in P1 T3 before claiming
  canonical identity work complete.
- The current worktree already contains user-owned AST, semantic, and Universe source
  edits. Preserve them; the specification-amendment task did not modify source files.
- This task changed documentation only. `git diff --check` and focused searches are the
  applicable checks; no Cargo tests or registry gate were run.
- The P3 package-root behavior-class superclass remains an unresolved normative conflict:
  TDR-0099 requires `Module⟨m⟩ is Module`, `functions.md` says direct subclass `Module`,
  while P3 must preserve package values as `Package` and the Universe source declares
  `Package is Module`. P3 T5 must wait for a normative decision before selecting the
  package-root superclass.
- When implementation resumes, inspect current tool scripts and live schema/opcode
  registries before choosing commands or numeric versions.

## Open consultation request

### Architectural consultation — P3 package-root behavior class

#### 1. Identity

- Program: Type system and callables
- Checkpoint: shared implementation state; no numbered checkpoint is recorded here
- Plan/task: P3 module functions, T5 runtime behavior-class materialization
- Repository: `/Users/altunhasanli/telos-lang/telos`
- Branch and revision: `main`, `34271d9db016436b3c311e56dee6b4d0f2866292`

#### 2. Escalation trigger

RED trigger 16 applies: the accepted decision, normative callable specification, and
implementation plan leave conflicting superclass requirements. Trigger 11 also applies:
the plausible resolutions change observable package type membership in different ways.

#### 3. Required invariants

- A module function is held by one stable per-module behavior class and has no language-level
  `self` or `super`.
- Module values remain instances whose class carries their function methods.
- `m is Module` remains true for module and package values.
- Package values retain their `Package` classification if the behavior-class migration is
  expected to preserve current package behavior.

#### 4. Expected architecture

TDR-0099 requires `Module⟨m⟩ is Module`. The current `functions.md` wording makes every
`Module⟨m⟩` a **direct** subclass of `Module`. P3 also requires package roots to remain
`Package`, and the current Universe source declares `Package is Module`. The VM currently
selects `Module` or `Package` from `ModuleKind`; P3 proposes replacing that selection with a
per-module behavior-class handle.

#### 5. Observed conflict

A package behavior class that subclasses `Package` remains a `Module`, but is not a direct
subclass of `Module`. A behavior class that directly subclasses `Module` does not inherit
from `Package`. The specifications do not define a package-root exception to the direct
superclass rule.

#### 6. Minimal reproduction

Not applicable. This is a specification conflict, not a runtime failure; resolving it by
testing one implementation would prematurely choose the user-visible type semantics.

#### 7. Relevant source path

```text
ModuleKind
  -> current Value::class selects Module or Package
  -> P3 behavior_class replaces that selection
  -> synthetic superclass determines `is Module` / `is Package`
```

#### 8. Scoped change

The amendment integration marked P3 T5 as blocked on this decision. No source code or
accepted decision was changed to select a superclass.

#### 9. Evidence

- [TDR-0099](../../decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md#holder-a-closed-class-per-module) says `Module⟨m⟩ is Module`.
- [Callable functions](../../specs/callables/functions.md#the-module-class) says each holder is a direct subclass of `Module`.
- [Universe `Package` declaration](../../../packages/universe/src/reflection/package-object.telos#L11) declares `Package is Module`.
- [VM object model](../../specs/vm/values-and-objects.md#48-heap-object-class-mapping) selects `Module` or `Package` according to `ModuleKind`.
- [P3 plan](plans/P3-module-functions.md#102-preserve-module-versus-package-classification) requires package values to remain `Package` and `Module`.

#### 10. Implementer's hypothesis

Preserving package ancestry likely requires a package-root behavior class to subclass
`Package`, which satisfies TDR-0099's `is Module` relation through inheritance. That would
require narrowing or revising the direct-subclass rule in the normative callable
specification. This is a hypothesis, not an adopted decision.

#### 11. Alternative hypotheses

- Keep every behavior class a direct subclass of `Module` and revise the P3 package
  classification requirement or define another canonical way to preserve `Package`.
- Permit a package-root behavior class to subclass `Package`, with a normative exception
  to the direct-`Module` superclass rule.

#### 12. Attempts already made

No architecture experiment was made. The P3 plan and implementation draft now identify the
conflict and stop T5 before superclass selection.

#### 13. Why local authority is insufficient

The choice affects public subtype membership, `Value::class`, dispatch inheritance, and
the accepted TDR-0099 contract. The current implementation and plan cannot override the
normative specification, and the specification does not define the package-root case.

#### 14. Decision requested

Choose the package-root behavior-class superclass and state whether the rule applies to
only the root package or every runtime value classified as `ModuleKind::Package`. Identify
the normative owner(s) to amend so P3 T5 can proceed without changing package membership
silently.

**Status:** Awaiting architectural clarification. P3 T5 remains stopped on this question.

## 9. Update log

| Date | Change |
|---|---|
| 2026-10-30 | P1 remains IN_PROGRESS/PARTIAL/UNVERIFIED; type-system/callables specification integration is complete, while implementation and registry verification remain outstanding. |
