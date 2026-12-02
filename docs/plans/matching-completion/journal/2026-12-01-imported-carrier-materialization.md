# C1 — imported carrier binding and materialization (2026-12-01)

## Root causes and changes

The combined source-denied fixture exported a correct reduced
DYNAMIC_BOX_OPT product with Option<TestOf<Any>>, but its ordinary module
binding state contained Unknown(DynamicMessageSend). A checked applied
generic type value retained the erased origin's ClassObject as its current
type in a validated SubtypeOf binding. The ordinary module checker then
attempted to dispatch asTest on an unsaturated class origin.

- In checker/statement.rs, a proven SubtypeOf declaration contract is
  retained for an applied type expression whose value classifier is still
  ClassObject. The binding uses the carrier classifier; its initializer
  retains the checked denotation for reduction and lowering.
- In checker/context.rs, generic class-object descriptor fallback can
  project to SubtypeOf<applied form> only from a proper, matching checked
  applied denotation, not a guessed specialization. No TestOf proof is
  acquired automatically.
- The combined provider and consumer then compiled and loaded, but VM
  materialization failed with "static TypeValue has no ground runtime
  witness": strict recipe instantiation rejected explicit Dynamic slots.
- Introduced a distinct GroundReified instantiation mode for materializing
  type values. It retains explicit Dynamic argument slots but shares strict
  missing-binding, Self, and projection checks with Ground. Ordinary ground
  membership/call recipes retain their previous strict policy. Actual
  TestCarrier materialization still requires runtime certification.
- Persistent test evidence retains the nominal origin class of a certified
  applied target, in addition to ordinary nominal roots.

## Verified

- Combined source-denied pattern + const-carrier integration: 1/1 passed,
  including exact captured VM output, with provider and consumer sources
  deleted. Cached isolated canonical Universe artifact used; no Universe
  source changes.
- Strict/reified ground-recipe unit tests: 3/3 passed.
- Existing source-denied runtime carrier/is regression: 1/1 passed.
- Static membership tests: 17/17 passed.
- Scoped diff check passed. All 17 pre-existing staged entries preserved.

## Remaining

Semantic artifact import must independently validate certified TestCarrier
payloads before publication. Runtime certification at materialization does
not cover imported static evaluation. The standalone transaction and
dependency-prefix semantic import paths require common bounded authority
checking and negative tampered-artifact tests. Direct applied type-value
operation bounds involving Dynamic still need dedicated runtime coverage;
strict ordinary recipe instantiation was intentionally not weakened.
Full-Universe overlay SuppressedDependency, operational static-callable
type-value lowering/matching portability, expanded carrier fragments, and
TASK-0457 remain open. Do not close TASK-0458/C1 on the focused success.
