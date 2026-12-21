# C1 — checked const-native type union (2026-12-01)

## Implemented

- Canonical TypeForm union callable registration, operand validation, shared
  query/static fuel charging and cancellation, and canonical TypeStore union
  normalization. The reduced result is a plain Type value, never implicitly
  a certified TestCarrier.
- Proper-kind dispatch projection from refined type-value carriers to the
  exact declaration-owned TypeForm<Kind::Type> conditional impl head. The
  kind is verified against the canonical singleton variant.
- Checked union expression upper-bound refinement to SubtypeOf<L | R>,
  derived from actual operand evidence rather than the contextual expectation.
- Native conditional impl provenance lookup for bodyless native signatures;
  lookup requires exact callable identity, expected impl when supplied, and
  rejects ambiguous matches. Existing body-backed source impl checks retained.
- Combined source-denied regression now uses a parameterized negative type
  pattern, rather than an impossible pattern on a statically known Bool.
  Provider artifact assertions require both exported carrier options to
  contain a certified TestCarrier.

## Verification

- Semantic crate check passed.
- Static membership unit tests: 17/17 passed.
- Combined source-denied fixture progressed from provider UnsupportedOperation,
  through initializer type mismatch and missing native conditional impl layout,
  to successful provider build and V37 carrier/pattern publication. Both
  MIXED_TEST_OPT and DYNAMIC_BOX_OPT reduce to Some with a TestCarrier payload;
  both exported result types are applied Option nodes.
- Consumer compilation remains blocked: DYNAMIC_BOX_OPT's Some pattern has
  no declaration-backed owner, the pattern variable is unresolved, and two
  uses of the resulting boxTest fail runtime target classification. The
  prior impossible-pattern error is gone. No VM success is claimed.
- Scoped diff check passed. Existing staged changes left untouched.

## Remaining

Investigate imported binding/type evidence for Option<TestOf<Any>>; do not
replace the failing unqualified pattern with an annotation or qualified
pattern merely to bypass the diagnostic. Then verify complete consumer
execution and static-to-runtime materialization. Semantic artifact admission
must independently certify imported TestCarrier evidence; this work did not
close that trust-boundary gap. Full-Universe overlay SuppressedDependency,
static-definition operational matching portability and TASK-0457 remain open.
Runtime execution of value-level TypeForm union and other kinded native
operations has not been independently certified. No closure of C1 or
TASK-0458 is claimed.

Existing source-denied runtime carrier/is regression: 1/1 passed.
