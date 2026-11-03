# Measure law table and proof refinement

Status: **prototype report, branch `codex/proof-refinement`, uncommitted.**
Everything marked *verified* was run in this worktree against the branch
compiler. Everything marked *proposed* or *unrun* was not.

## 1. Problem and inventory

Measure attaches a nominal semantic kind (`Length`, `Energy`, `Torque`, …) to
each quantity. Multiplying or dividing two quantities must pick the result kind
from a law, while preserving distinctions that dimensions alone erase
(Energy/Torque, Frequency/Radioactivity, AbsorbedDose/EquivalentDose).

The original handoff counted 42 implementations, 22 laws (one invalid), an
82-direction closure, and two bugs. Those numbers describe an older tree. The
live Measure source is the uncommitted work in the `main` checkout, copied into
this worktree. Running `prototypes/law-table/tools/laws.py` against it gives
these results (*verified*):

| Quantity | Value |
|---|---|
| Kinds with `QuantityKind` | 40 |
| `ProductKind` impls | 53 |
| `QuotientKind` impls | 53 |
| Unordered product triples `(C, {A, B})` | 27 |
| Missing directions (forward, commuted, both quotients) | 0 |
| Dimensionally invalid laws | 0 |
| Witness parameter/return mismatches | 0 |

The two bugs named in the handoff are already fixed in that tree. The
`Density × Length` law now yields `AreaDensity`, and every witness method
matches its trait parameter. The five approved directions are present:
`Pressure × Area`, `Capacitance × Voltage`, `Inductance × ElectricCurrent`,
`Illuminance × Area`, and `CatalyticActivity × ElapsedTime`. No law relates
Energy to Torque, Frequency to Radioactivity, or AbsorbedDose to
EquivalentDose.

## 2. Telos capability baseline (this branch)

| Capability | Result | Evidence |
|---|---|---|
| Projection inside `if Conforms<…>` in a `type` body (P4) | **works** after the evaluator fix below | `proof_refinement::projection_in_proven_conformance_branch_checks_and_reduces` |
| Closed false `Equivalent<X, Y>` selects the next branch | **works** after the evaluator fix below | `closed_false_equivalence_selects_the_next_branch` |
| `if`-chain law table plus `ProductKind` fallback, evaluated closed | **works** | `law_table_resolver_covers_commuted_quotient_and_third_party_rows`; full 27-row generated table also checked |
| Iterating and subscripting a tuple-of-tuples type (P1/P2) | **fails**: "returned static term has kind a non-kinded value"; `law[i]` in type position is "unresolved type `law`" | probe runner |
| Type function in a method signature or where clause (P3) | **fails**: "generic method signature publication missing: DeclarationProduct(…)" | `models/table-in-signature.telos` |
| Type body that only throws (P5) | **rejected**: "static definition body has no type-form result of kind Type" | probe runner |
| Class-side `@class canonical` reached through a trait projection | **checks** | `canonical_kind_laws_need_no_witness_method` |
| Phantom kind (no stored kind value, class-side name) | **checks** | `models/phantom-kind.telos` through the fixture |
| Runtime execution through `telos dev run` | **blocked** (see §9) | — |

## 3. Proof-refining conditions

Semantics follow TDR-0106 (`docs/decisions/accepted/0106-…`) and the artifact
amendment. Branch state:

- **Fact model.** Positive, negative, and **prune-only** lanes now exist
  (`telos-semantic/src/proof_fact.rs`). The false side of `or`, including
  `(not P) or (not Q)`, and the right operand of `or`, which is checked under
  the left operand's false facts, produce only prune-only facts. No evidence
  consumer reads that lane. Joins keep a fact as prune-only when it holds on
  both paths but is evidence on at most one (*verified*: unit tests).
- **Source-free artifacts.** The V10 `ProofPredicate` operation round-trips.
  The same bytes labelled V9 are rejected, and so are a non-Bool result, an
  absent type, and a conformance goal with no trait surface (*verified*).
- **Closed evaluation.** `normalize_condition_type` now normalizes through
  exact canonical search only. A projection made closed by specialization
  resolves without consuming the branch witness; an open projection stays
  symbolic. This is sound without D7 because exact search does not depend on
  the branch.
- **Closed Equivalent.** A `NotProven` result between two *rigid closed* types
  now evaluates to `false`. Rigid closed types are built only from
  nominal/class-object/unit/never constructors and applications of them; they
  contain no parameters, projections, or unions. Their canonical identity is
  their meaning, so this is a refutation, not a proof failure, and it is
  consistent with D8. Everything else still stays symbolic. Before this fix,
  any `if Equivalent<A, X>` chain stalled on its first non-matching row.
- **Still off (deliberate).** The checker's `effective_generic_evidence()`
  returns lexical evidence only, and `CONDITION_EVIDENCE_ESCAPE_CHECKED` is
  `false`. Branch witnesses are not consumed in open contexts until D7
  escape tracking lands. Precedents: Lean `if h : P`, GHC GADT matches,
  TypeScript/Kotlin narrowing, C++ `if constexpr`.

## 4. Law models compared

All three keep exact algebra and runtime dimension checks, with no registry
and no conversion graph.

**A. Explicit trait laws with witness methods (main today).**
`impl ProductKind<B> for A { type Output = C; productKind(_ other: B) -> C = C() }`
in each of 106 directions. `Quantity.*` requires `K |= ProductKind<R>` and
calls the witness. Open generic code works, and third-party laws are ordinary
impls. Costs: 4–5 lines per direction, and the witness-parameter bug class
(the parameter or return type can disagree with the trait arguments).

**B. Canonical kind (recommended next step, *verified* in the fixture).**
`QuantityKind` gains `@class canonical -> Self`, and every law shrinks to
`impl ProductKind<B> for A { type Output = C }`. `*` builds the result kind as
`(<K as ProductKind<R>>::Output).canonical`. This keeps model A's dispatch
surface, generic-caller story, and diagnostics. It removes 106 witness
methods and the whole witness-mismatch bug class, and it keeps the stored
`kind` field, so `dimension`/`name` stay instance members.

**C. Phantom kind (*verified* checking; runtime unrun).** `Quantity<K, N>`
stores no kind value. `name`/`dimension` become class-side (`K.kindName`).
This saves one field per quantity and an allocation per product, but changes
the data layout and every kind member. It is worth it only after the runtime
demo path works, so the cost can be measured.

**D. Closed `KindProduct`/`KindQuotient` table resolver (*verified* closed).**
`KindProduct<A, B>` checks the 27 standard rows forward and commuted, then
`Conforms<A, ProductKind<B>>`, then `Conforms<B, ProductKind<A>>`, then
throws `MissingKindLaw`. `models/generated-table.telos` is generated from the
live impls. It cannot yet be the operator surface: P3 blocks it, because a
generic method signature cannot form a where-clause over a static type
function. Today it is best used as a **single source of truth and validator**:
generate it, and check that every explicit impl agrees with it.

Ambiguity rule for D: a standard row wins over a fallback. If both
`A: ProductKind<B>` and `B: ProductKind<A>` exist for a non-square pair and
disagree, the resolver must throw rather than pick one. This is not yet in the
generated file and must be added before D becomes authoritative.

## 5. Usage

- **Standard law (model B):** `impl ProductKind<ElapsedTime> for Velocity { type Output = Length }`.
- **Third-party law:** the same form in the consumer package, for an owned
  kind (see `tests/projects/custom-units/src/grid.telos`). Under model D it
  is reached through the fallback lanes (*verified* for `GridCell × GridCell`).
- **Errors (*verified*):** assigning `length * length` to `Q<Volume>` gives
  `GenericInferenceConflict`. Multiplying two kinds with no law gives
  `GenericConstraintUnsatisfied: … does not conform to trait ProductKind`.

## 6. Type-safety analysis

- **Compile time:** the result kind of every product or quotient in concrete
  and generic code (A/B/C), and assignment to a wrong kind.
- **Runtime:** dimension agreement of each law (`InvalidSemanticLawError` in
  `Quantity.*` and `/`).
- **By construction (B):** no witness-method mismatch is possible.
- **Gaps:** dimension validation is not static. The `Dimension` operations
  are not const-eligible here (P7 unrun), so `tools/laws.py` is the only
  static check. Commuted and inverse directions are still declared manually
  in A/B; D derives them but is closed. Generic callers must discharge
  `<K as ProductKind<R>>::Output |= QuantityKind`. The handoff's "LawDomain"
  rule is not implemented.

## 7. Ergonomics

| Model | Declarations for the 27 standard triples |
|---|---|
| A (today) | 106 impls, about 500 lines |
| B | 106 one-line impls plus 40 `canonical` members |
| D | 27 table rows (generated); fallbacks for third parties only |

Diagnostics for A/B are the checker's ordinary constraint messages. D's
missing-law report is the static `throw`, and P5 shows its call-site report
needs work.

## 8. Performance

Model B removes a virtual witness call per product but keeps one kind
allocation (`canonical` constructs a fresh unit value) and the runtime
dimension check. Model C removes both the field and the allocation. Model D
costs static evaluation per distinct `(A, B)` pair, about 108 closed
`Equivalent` checks in the worst case. Those checks are memoizable, and P9
(budget at scale) is unrun.

## 9. Probe matrix and implied compiler work

| Probe | Result | Compiler work implied |
|---|---|---|
| P1 tuple-table iteration | fail | type-level iteration and subscripting of type tuples |
| P2 `Equivalent<law[i], A>` | fail | same as P1 |
| P3 type function in a signature | fail | generic-signature formation over static definitions |
| P4 projection in a proven branch | **pass** (closed) | D7 to extend to open contexts |
| P5 throw-only type body | rejected | allow `Never`-typed static bodies; better call-site report |
| P6 runtime `KindProduct<K,R>.canonical` | unrun | depends on P3 |
| P7 const Dimension validation | unrun | const-eligible `Dimension` operations (ADR 0100) |
| P8 `const *` | **pass** after the checker fix below | an evidenced projection used as a class-side receiver must type as itself, like a type parameter |
| P9 budget | unrun | — |
| P10 cross-package resolver | unrun | — |

**Runtime demonstration is blocked in this worktree.** The branch CLI is built
with live Universe from this checkout, and that Universe fails prelude
resolution (`unresolved name None/Some/IndexError` in `collections/array`)
once a program reaches collections or strings. The handoff reports the same
failure with the base CLI. The branch now desugars expression-bodied members;
the parser regression passes, but this alone does not establish that the full
Measure package parses or runs. The Universe resolution fix remains unverified.
Measure's source was adapted to this branch's syntax: declaration heads
`Self.name` became `@class name`, callable `self` declarations became `call`,
and four line breaks before expression-body `=` were removed. A fresh debug
CLI parses all 87 source, test, and example files. Its package check emits 339
Universe diagnostics and 23 Measure diagnostics: 16 foreign-conformance
ownership errors, four unsatisfied generic constraints, and three non-static
`const` errors. These results do not establish that model B works end to end.
Some failures may cascade from Universe; the ownership errors identify laws
declared outside both the trait and target owner modules.
Moving these laws to target owners introduces imports back to modules that
already depend on those owners. The Universe specification notes that ordinary
imports carry runtime dependency edges, so a cyclic reorganization needs a
validated design rather than a mechanical move.

### Package-level resolution (second pass)

The package check reported 23 Measure diagnostics. Two architectural causes
explain them, and fixing both removes all 23 (the 339 base-Universe errors are
unchanged):

1. **Law ownership (16 `impl.target.foreign`, plus 4 cascaded
   `type.generic.constraint_unsatisfied` in `main.telos`).** `impl.md` requires
   a conformance to live in the trait's or the target's owner module, and the
   spec marks broadening that boundary as a deliberate language change. A law
   triple `C = A × B` needs impls whose `Self` is `A`, `B`, and `C`, so
   whenever the three kinds live in different modules, each module would have
   to import the others. That is an import cycle, and ordinary imports carry
   runtime edges. Placing the laws in `algebra/kind.telos` would invert the
   layering. **Decision:** the standard kinds are one closed algebra, so they
   and their laws live in one module again: `src/standard/kinds.telos`,
   divided into domain sections. Its public exports are unchanged, and every
   importer already used the `kinds` root.
2. **`const *` (3 `const.body-not-static`).** The checker typed a projection
   type-form expression (`<K as ProductKind<R>>::Output`) as the universal
   `Class` value, so `where <K as ProductKind<R>>::Output |= QuantityKind`
   never matched and the `.canonical` send was left Dynamic. A type-parameter
   receiver (`K.canonical`) was already typed as itself and resolved through
   assumed evidence. **Fix:** in `checker/expression.rs`, an
   `AssociatedProjection` or `TypeMemberProjection` type form is now
   established as its own type, exactly like a type parameter. The class-side
   send then resolves through `resolve_assumed_trait_target`, and lowering
   records an abstract-requirement dispatch, which ADR-0100 allows to stay
   residual until specialization. Regression:
   `proof_refinement::const_product_reaches_projected_canonical_statically`.

## 10. Verification run in this worktree

- `cargo check --locked -j 2 --workspace --tests`: passes after updating a
  `telos-core` test initializer to the new assumed-evidence origin.
- `cargo test --locked -j 2 -p telos-ast --test integration expression_bodied`:
  one test passes. After the compatibility rewrites in §9, a fresh debug CLI
  parser sweep found no failures among 87 Measure files.
- The first release CLI rebuild reused an older parser from the shared target
  directory. Its parser results are invalid; the debug CLI was rebuilt after
  forcing the parser crate to rebuild.
- Proof fact, flow, control, generic evidence, and projection unit tests:
  37 pass.
- `telos-compiler-artifact`: all pass except two associated-denotation and
  behavioral-family authority tests. Both also fail at base `74d6ff508`
  (23 passed, 2 failed).
- New: the V10 proof-predicate wire test and 5 `proof_refinement` integration
  tests pass.
- The `static` filter of the semantic suite has the same 43 named failures
  at base `74d6ff508` and in the prior branch run; the base run had 192 passes.
- `qualified_projection` selects one passing parser test; `type_lambda`
  selects five passing tests. The five proof-refinement integration tests pass.

### Second pass (projection receiver fix, kinds consolidation)

- Debug CLI rebuilt after the `checker/expression.rs` projection-receiver
  change. `telos dev check --diagnostic-format json packages/measure` gives
  **0 Measure-local diagnostics** (previously 23) plus the 339 pre-existing
  base-Universe `name.unresolved` diagnostics.
- `tools/laws.py packages/measure` against `src/standard/kinds.telos`:
  40 kinds, 106 laws, 27 triples, 0 missing, 0 invalid.
- `proof_refinement::const_product_reaches_projected_canonical_statically`
  was added; the toy const model checks with no diagnostics.

### Third pass (full `const` coverage, compile-time validation, 3-part proof)

- **`const` Coverage:**
  - `src/dimension/dimension.telos`: `@class const one`, `@class const base`,
    all arithmetic/queries (`isDimensionless`, `*`, `/`, `**`, `equivalent`,
    `exponent(of:)`), and private reduction helpers declared `const`.
  - `src/exact/rational.telos`: `@class const` constructors, queries, operators
    (`+`, `-`, `*`, `/`, `**`, `compare`, `<`, `<=`, `>`, `>=`), and static
    `const isEqualTo(_ other: Rational) -> Bool` declared `const`.
  - `src/algebra/scalar.telos`: `impl QuantityScalar for Rational` (all 6 methods)
    declared `const`.
  - `src/unit/expression.telos`: `@class const define`, unit operators (`*`, `/`, `**`,
    `scaled`, `equivalent`), and `UnitLike`, `ExactStructuralUnit` impls declared `const`.
  - `src/quantity/quantity.telos`: `@class const reference`, `const magnitude`,
    arithmetic (`+`, `-`, `scaled`, `divided`, `ratio`, `compare`, inequalities),
    and cross-kind `*`/`/` declared `const`.
  - `src/quantity/point.telos`: `@class const reference`, affine methods (`advanced`,
    `retreated`, `compare`, `in`), and `magnitude` declared `const`.
  - `src/unit/linear.telos` and `src/unit/affine.telos`: unit operations and
    `ExactUnitFor`/`ExactPointUnitFor` impls declared `const`.
  - `src/standard/kinds.telos`: All 40 kinds declared with `@class const canonical`,
    and all 41 `const dimension -> Dimension = ...` declared `const` (enabling
    cross-package static dimensional queries under ADR-0100 §2).
  - `src/standard/si/mechanics.telos`: `@class const work` and `@class const torque`
    declared `const`.
- **Compile-Time Law Validation (P7):**
  - Created `src/standard/validation.telos` containing `type ValidateKindLaws: Bool`
    evaluating all 106 standard law directions statically.
  - Published `const kindLawsValid: Bool = ValidateKindLaws<>` in `main.telos`.
  - Evaluates all dimensional equivalences at compile time; any dimensional mismatch
    triggers a compile-time static error (`static.raise`).
- **Final 3-Part Proof:**
  - **Part A (Clean Compilation):** `packages/measure/tests/projects/static-proof`
    checks cleanly with 0 non-Universe diagnostics (13 static constants covering
    algebra, conversion, affine points, and law validation).
  - **Part B (Discriminating Negatives):**
    - `static-proof-wrong-value.telos`: verifies compile-time failure with exact
      diagnostic `[static.raise]` when expected value is mathematically wrong.
    - `static-proof-wrong-law.telos`: verifies compile-time failure with exact
      diagnostic `[static.raise]` when an unsound dimensional law is declared.
    - `static-proof-missing-law.telos`: verifies compile-time failure with exact
      diagnostic `[type.generic.constraint_unsatisfied]` when an un-declared product
      (`kg * kg`) is attempted.
  - **Part C (Static Reduction & Exact Constants / Runtime Truth):**
    - Verified in `telos-core/tests/core/modules/measure_probes.rs` via
      `static_proof_project_reduces_statically_with_exact_values`: all 13 static
      constants evaluate to `StaticEvalOutcome::Reduced` with exact rational values.
    - Full whole-program bytecode generation and VM execution are blocked by the
      pre-existing 339 Universe baseline `name.unresolved` errors (present at base
      `74d6ff508`), because `ProgramCompiler::compile_analyzed` aborts on semantic
      diagnostics. Compile-time static evaluation and reduction are completely
      unblocked and proven.

## 11. Future work

E1 instance chains (`else where` alternatives); E2 inverse keys and functional
dependencies, to derive quotients from products; E3 static predicates in trait
contracts; D5 v2 optional constraints (proposed ADR in
`docs/decisions/proposed/`). Rejected: free-standing negative constraints and
specialization.

## 12. Migration plan

**Step 2 is implemented but not package-verified in this worktree (model B).** `QuantityKind` declares
`@class canonical -> Self`. `ProductKind`/`QuotientKind` declare only
`type Output`. `Quantity.*` and `/` build the result kind as
`(<K as ProductKind<R>>::Output).canonical`. All 106 standard laws are
one-line impls, and all 40 kinds publish `canonical`; the same rewrite covers
`tests/projects/custom-units`, `examples/custom-grid-domain.telos`, and
`docs/extending-measure.md`. `tools/laws.py` now also reports any kind that
lacks `canonical`. New runtime cases cover `km / h -> Velocity` and the
approved `Pressure × Area -> Force` direction. To parse Measure here, the
branch parser now desugars an `-> T = expr` member body into a one-expression
block. The custom-units-consumer and static-algebra projects contain no old
`productKind` or `quotientKind` references.

1. Land the compiler pieces in this branch (prune-only lane, V10 operation,
   closed exact normalization, rigid-closed Equivalent) after independent
   review. Reconcile V10 with main's separate V10 work.
2. Move Measure from model A to model B: add `@class canonical`, delete the
   witness methods, and switch `Quantity.*`/`/` to `.canonical`. This is a
   mechanical rewrite of `src/standard/kinds/*` and two operators.
3. Generate the model D table from the impls in CI, and fail on any
   disagreement or ambiguity. This makes the table authoritative without
   needing P3.
4. Once P3 and D7 land, decide whether D replaces the explicit impls as the
   operator surface. Revisit C after runtime measurements exist.
