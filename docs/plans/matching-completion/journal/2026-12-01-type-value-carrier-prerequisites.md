# 2026-12-01 — Structural membership and type-value carrier prerequisites

## Status

Implemented and focused tested semantic slices. Runtime-selected TestOf<B>
membership (type-tests §4.4/§28.1) remains open; no runtime RHS opcode,
witness construction, or positive branch authority was invented. V36 unchanged.

## Structural membership / H13

- The bounded openness traversal now follows tuple/pack typed tails,
  record rows (including applied row arguments), surface exact/rest arms and
  projection tails, callable signatures, exact cases, packs/compositions,
  Family members, existential trait arguments/associated types and static
  algebraic arguments. Visited type/row identities are deduplicated under
  the caller's budget and cancellation token.
- Top-level missing type IDs and nonproper membership targets fail explicitly;
  the traversal also fails explicitly for missing nested type IDs.
- Blocked product and unresolved variant-pattern authorities preserve the
  blocking reason, including BudgetExceeded, rather than collapsing it to
  Symbolic.

## Runtime RHS audit and lexical authority

- The current TypeTestExpr holds a TypeAnnotation and parse_is uses
  parse_type_form. A bare lexical binding can be disambiguated at checker
  time. It now takes precedence over a shadowed static declaration rather
  than falling through to unrelated type-name membership. Existing static
  binding formation is retained.
- The checker extracts canonical TestOf/Meta bounds, but deliberately
  diagnoses unavailable executable evidence for a runtime carrier. Ordinary
  runtime values cannot be used as type forms. No TypeTestAnalysis or
  flow authority is published for those rejected sites.
- Universe declares TypeForm, SubtypeOf, TestOf, Meta and their native
  operations; inspection of the runtime primitive/native registration and
  compiler path did not find a complete TestOf witness/admission and
  runtime RHS execution lane. The non-normative migration-status claim
  needs implementation verification, not assumed correctness.
- The lightweight single-module Fixture omits the full Universe declaration
  index; initial explicit carrier source fixture yielded 0 expected
  unavailable diagnostics. Replaced this with a canonical identity unit
  test and source regressions for lexical shadowing and ordinary runtime
  values; this does not certify full-Universe source carrier formation.

## Canonical carrier lattice

- types/classifier.rs: TypeValueCarrier recognizes proper TypeForm, AnyForm,
  SubtypeOf, TestOf and Meta by canonical identity. The spelling prefilter
  is only a hot-path exclusion; same-spelled user declarations never acquire
  intrinsic identity.
- types/relation.rs: bounded subtype relation implements the proper-carrier
  strength hierarchy and bound covariance. Meta<C> <: TestOf<C> <:
  SubtypeOf<C> <: Type <: AnyForm; Type and SubtypeOf<Any> are mutually
  subtype-related. Non-Type TypeForm<K> retains invariant kind identity and
  admits AnyForm. Non-generic class-object type uses its interned instance
  type as the Meta bound; generic origins without an interned proper nominal
  form conservatively use Any. Exact proper denotations can prove SubtypeOf
  bound membership without granting a TestOf witness.
- Static reified-value membership uses canonical carrier identity and the
  bounded denotation relation. For TestOf/Meta, a successful bound proof
  without representation evidence remains Unknown; a refuted bound stays
  NotMember. Higher-kinded entities do not inhabit proper-type carriers.

## Verification observed

- Structural membership intermediate suite: 22/22 (3.54s); final membership
  suite including reified carrier membership: 23/23 (5.43s).
- Canonical carrier identity helper: 1/1 (0.10s, before shared helper refactor).
- Checker type-test source regressions: 4/4 (3.69s, before lattice).
- Intermediate canonical membership integration: 3/3 (3.41s).
- Intermediate static_type_ filter: 13/13 (9.68s).
- Intermediate type_pattern filter: 13/13 (9.89s).
- Broad semantic::adts::matching: 202 passed, 0 failed, 7 ignored (95.77s),
  before carrier lattice change. Initial direct-binary run overflowed the
  default worker stack; the Cargo-configured 32 MiB stack run passed.
- Final type_value_lattice and class_object_type_refines_testable_instance_bound:
  1/1 each (0.14s, 0.13s).
- Latest combined compilation, relation and semantic gates and source-free
  core reruns are recorded below when observed.
- Scoped diff --check clean; 14 preexisting staged CLI renames preserved.

## Remaining

1. TASK-0458: Complete runtime carrier representation/admission (closed proper target,
   bound proof, total membership capability, viewer/authority); bridge public
   asTest/admits/narrow to the one membership kernel. No blanket Narrow
   witness or target-bound-only approximation.
2. Make runtime RHS an explicit checked target variant containing the exact
   lexical binding/read identity and canonical bound. Evaluate subject then
   RHS exactly once; use bound for positive refinement only. Cover negation
   and type patterns without leaking exact runtime target into static facts.
3. Extend executable instruction and semantic proof formats with explicit
   schema gates, validation, relocation, source-denied execution and
   allocation rollback. Static-definition match still has no owner-local
   pattern table (callables have one); generalize it rather than introducing
   an independent match algorithm.
4. Canonical interning identity SubtypeOf<Any> == Type, full generic class
   instance-family bound, exact TestOf/Meta evidence, union carrier targets,
   runtime subtype/descriptor parity, static type-value binding resolution
   and runtime RHS source formation with complete Universe remain open.
5. Substitution/classifier allocation budgeting, all dependent static domain
   and kind traversal, residual identity and TASK-0457 remain open.

No staging or commits. No intentional regeneration of repository Universe.
