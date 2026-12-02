# Applied membership evidence and certification boundary

Status: applied membership failure handling implemented and focused-tested.
Concrete/mixed generic total certification is not complete. C1 / TASK-0458 remain open.

## Normative constraint

docs/spec/lang/typing/type-tests.md sections 8.3, 8.4, 10.2, 10.3, 31.3,
TT-I04 and TT-I07 distinguish complete membership evidence from an erased
origin. TestOf must be total, and the language does not require every generic
parameter to carry a runtime witness by default.

## Implementation

- In typing/membership.rs, unwrap existential subjects and check related
  applied nominal families for specialization evidence before comparing
  their runtime type using the canonical subtype relation. Bare same-origin
  classes and descendants without proper declared superclass-template
  evidence no longer acquire a negative result from erasure.
- Refutations in a related family require ground precise runtime recipes.
  Dynamic slots and unresolved terms are not interpreted as contradictory
  type arguments. All-Dynamic target ancestry retains its existing total
  behavior.
- In typing/relation.rs, preserve incomplete subtype refutations (cycle,
  depth, custom failures) as unavailable in the runtime adapter, rather than
  blindly translating every Refuted outcome into false.
- Keep concrete/mixed TestOf admission restricted until an authoritative
  total specialization-coverage contract exists. Successful subject-specific
  tests alone do not prove totality.

## Verification

- Kernel applied_membership_preserves_missing_specialization_as_unavailable:
  PASS; bare/erased instances unavailable, exact matching and mismatching
  instances decided, all-Dynamic target still works, concrete total admission
  still refused, unavailable cannot become a Boolean.
- Generic source-free package test: PASS.
- Combined source-denied carrier and pattern test, extended with actual
  Box<Int> vs Box<String>, unrelated Int, List<Int> vs List<String> reified
  membership: PASS, using the fresh Universe artifact from the previous
  continuation.
- Semantic-session const carrier overlay integration: still FAILS at
  apply_module_mutations, Semantic(Blocked(SuppressedDependency)). Existing
  TELOS_SEMANTIC_REPLAY_TRACE produced no additional owner diagnostics.
- git diff --check passed, all 17 staged entries preserved.

Logs:
- /tmp/telos-c1-generic-evidence.log
- /tmp/telos-c1-generic-evidence-package.log
- /tmp/telos-c1-generic-evidence-combined.log
- /tmp/telos-c1-overlay-replay.log

## Next requirements

An explicit representation/coverage proof for all instances and subclass
construction paths of a generic declaration (including native and erased
boundary paths) is required before certifying concrete/mixed TestOf targets.
Audit multi-hop superclass-template projection, nested wildcard terms,
and totality across native containers; do not broaden admission based on
nominal origin or merely successful subject-specific tests. Preserve
incomplete branches in composite subtype proofs as a separate follow-up.
The semantic overlay publication failure, structural reification and portable
static callable/matching work also remain open.
