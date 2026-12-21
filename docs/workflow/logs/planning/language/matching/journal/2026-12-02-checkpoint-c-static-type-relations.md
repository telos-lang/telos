# 2026-12-02 — C1 / Checkpoint C static type-relation slice

## Scope and provenance

Preserved concurrent work in the dirty const-data worktree. At entry, the live
tree already contained aligned per-root certification ceilings (65,536 expanded
visits, depth 64), runtime expanded accounting and scoped record metadata fixes.
Existing receipts: r12-static-expanded 2/2, r12-runtime-expanded 2/2,
r11-symbol-record 1/1, record-metadata 3/3, scoped-record-metadata 1/1,
legacy-open-record-export 1/1, static-paired-budget 1/1. Logs:
`/tmp/telos-c1-<filter>-20261202.log`. These receipts are not new runs
or authorship claims for this continuation.

Concurrent ADT fixtures distinguish unqualified prelude None from unknown
user-defined variants (prelude-variant 3/3); existential elimination uses
Value rather than Object for Int and retains the negative bound test
(adt-existentials 8/8). Full ADT sweep not rerun.

## T16: partial static implementation

- `const_native.rs`: exact canonical TypeForm operation registrations for
  isSubtype(of) and isEquivalent(to); no generic value-equality fallback.
- `static_eval/const_native_cost.rs`: validated type-value operands and Bool
  result accounting.
- `static_eval/machine.rs`: checked denotation extraction and bounded proper
  type relation. Equivalence requires both subtype directions. Only definitive
  mismatch refutations become false; preserve unknown, blocked, dynamic,
  cancellation, budget and invalid outcomes. Meter relation/graph query steps
  as static fuel. Extracted private decision kernel for direct testing.
- `tests/semantic/integration/static_definition_bodies.rs`: retained strict
  source-driven ten-constant regression (nominal inheritance, top/bottom,
  generic equality, forwarded comparisons, union order and absorption).

Receipts:
- `/tmp/telos-c1-type-relation-const-native-20261202.log`: 8/8 existing native
  cost tests passed (before helper extraction).
- `/tmp/telos-c1-native-type-relation-kernel-20261202.log`: 1/1 passed
  (direction, equivalence, metering, cancellation and exhaustion).
- `/tmp/telos-c1-type-relation-static-20261202.log`: FAIL, all ten constants
  Invalid(UnsupportedExpression).
- `/tmp/telos-c1-type-relation-static-trace-20261202.log`: checked Dog.isSubtype
  expression is Ready but callable=None; no native selection. Do not bypass
  checked-call authority. Source fixture remains a failing regression, not an
  accepted test or a gate closure. Next: inspect the Kind::Type specialized
  inherent member set in the canonical baseline and full Universe image, trace
  carrier_dispatch_supertype and specialization admission; repair publication
  or selection with exact callable authority and rerun the regression.

## Ordered data body blocker

`defaulted_data_body_property_is_published_as_a_value_component` fails in parsing.
Per product/behavior.md and product/construction.md, ordered body components
are initialized structural state, not constructor parameters. Current Tuple
shape has a single contributions vector; DataComponentSyntax lacks an
initializer; semantic algebraic_declaration pushes every component into both
shape and constructor params. A parser-only fix would create wrong constructor
semantics. Need AST distinction, checked initializer authority and dependency
ordering, full component schema vs header parameter schema, static/runtime
construction, source-denied executable and metadata verification. Preserve
the failing test; no syntax workaround or schema changes here.

## Remaining gates

T14 exact-case metadata compatibility, T15 source-denied structural coverage,
T16 selected callable authority, general/higher-kinded equality, runtime
activation and canonical intersection contract remain open. No fresh Universe,
full G3/G4 or new all-target workspace certification. No performance benchmark
claim. No commits/staging; pre-existing staged entries preserved (17,
SHA256 af1a24fd2505b005dff30f78f1fc156f19e3f0e65106195ab9dddf3afc4cb4ee).

## Follow-up: canonical specialized member publication

The baseline formed inherent impl heads before the linked resolver could
resolve const singleton enum arguments. Tracing TypeForm<Kind::Type> showed
AnnotationUnresolved for Type, followed by ImplTargetNotNominal; its
conditional member set was empty. Separate structural declaration formation
from impl formation in canonical_baseline.rs, publishing the completed data
and enum tables to the linked resolver between the phases. This uses existing
canonical resolver APIs and retains exact checked callable selection.

The resulting conditional member set contains isSubtype(of),
isEquivalent(to), |(_), and &(_). The new independent regression
canonical_baseline_publishes_proper_type_native_members asserts publication
and all five nominal/generic direct boolean results; it passes (1/1,
five checked values, no error diagnostics). The original ten-constant
regression remains strict and fails on bottom, top, forwarded, unionEqual
and unionAbsorbed. Publication alone does not settle structural or kinded
receiver classification, alias readiness, intersection evaluation or runtime
activation. Investigate checked descriptor/carrier formation and alias
availability before changing selection or adding reification paths.

Receipts:
- /tmp/telos-c1-type-relation-member-census-20261202.log
- /tmp/telos-c1-type-relation-baseline-trace-20261202.log
- /tmp/telos-c1-type-relation-baseline-publication-20261202.log (full fixture FAIL)
- /tmp/telos-c1-type-relation-direct-regression-20261202.log (PASS)

No schema change, no staging or commits. T16, C1, G3 and G4 remain open.

## Follow-up: receiver classification and portable regression

The previous remote editing call 5bd5de82-22f3-4304-9dc5-412736bdead2
returned terminal Timeout (no response from device). Read-only verification
showed the attempted expression changes were absent. A new guarded edit
applied the receiver corrections successfully.

- types/annotation.rs: canonical Type alias resolves to type_classifier()
  in both ordinary and scoped type formation, before alias-body publication.
- checker/expression.rs: Any, Never and Type are recognized by canonical
  declaration identity and retain their exact denotation; kinded static-body
  parameter reads use TypeForm of the parameter kind as value classifier
  while retaining the parameter form as the denotation.
- checker/context.rs: preserve assumed class-side conformance selection for
  symbolic parameter denotations, before descriptor member fallback.
- static_definition_bodies.rs: the original ten-case fixture now passes.
  Replaced temporary failure traces with explicit checked callable and
  canonical program assertions (assertions added after initial green run).
- static_callable_artifact.rs: added
  portable_static_type_relations_execute_without_source, checking exported
  definitions, source-denied consumer evaluation, ten exact Boolean values,
  and source-denied executable installation/output. No schema changes.

Receipts:
- /tmp/telos-c1-type-relation-baseline-immutability-20261202.log: PASS (1/1).
- /tmp/telos-c1-type-relation-receiver-trace-20261202.log: pre-fix failures.
- /tmp/telos-c1-type-relation-receiver-fix-20261202.log: PASS (1/1; 10 values).
- /tmp/telos-c1-type-relation-static-definition-sweep-20261202.log: PASS (23/23).
- /tmp/telos-c1-type-relation-portable-20261202.log: test compiled; fresh
  Universe path /tmp/telos-c1-type-relations-fresh-20261202.telosc.
  Read the final receipt before claiming any source-denied verification.

T16 static subtype/equivalence source slice is focused-tested. General
higher-kinded equality, intersection, direct runtime type operations, dynamic
dispatch and first-class activation remain open. C1/G3/G4 remain open.
No staging or commits. Pre-existing staged entries 17, fingerprint
af1a24fd2505b005dff30f78f1fc156f19e3f0e65106195ab9dddf3afc4cb4ee.

### Final receipt: source-denied lowering blocker

Fresh full Universe artifact built and loaded successfully:
`/tmp/telos-c1-type-relations-fresh-20261202.telosc` (42,090,856 bytes).
Provider artifact construction succeeds, but IsSub/IsEq are missing from
its static_definitions table. The core regression fails before provider
source removal; no source-denied consumer result is claimed.

`TELOS_STATIC_PROGRAM_TRACE=1` against the fresh image reproduces the cause:
artifact/operational.rs::lower_expr_with_path rejects checked MethodCall
for IsSub and IsEq as unsupported. artifact/export.rs then excludes
definitions lacking canonical_program. This is a separate portable lowering
gap, not a failure of the now-passing source evaluator.

The semantic fixture uses a product request that does not publish canonical
programs, so the attempted canonical_program assertion was removed from
that fixture; the actual exact-native selection assertions were retained.
The source-denied core fixture owns the portable publication gate.

Receipts:
- /tmp/telos-c1-type-relation-authority-sweep-20261202.log: PASS 23/23
  with exact-native selection assertions.
- /tmp/telos-c1-type-relation-portable-20261202.log: FAIL (provider missing
  IsSub) after successful fresh Universe construction.
- /tmp/telos-c1-type-relation-portable-trace-20261202.log: FAIL, explicit
  unsupported MethodCall for both definitions (6.35 s using fresh image).

Next: implement an explicitly versioned portable native relation operation
or general portable static-definition call authority. A narrowly scoped
compiler-owned binary relation operation could reuse existing binary
operand traversal, but its tags must be gated by a new semantic-world
schema (current V39); it must consume exact checked CallableId selection,
reuse the existing bounded native kernel and meter the same work.
Do not lower these methods to ProofPredicate: that path has distinct
symbolic residual/equivalence semantics and a different failure policy.
Do not reuse the fresh V39 image to certify a future changed schema.
No semantic-world or executable ABI change made in this continuation.

## V40 portable relation lowering

Resolved the source-denied publication blocker. StaticBinaryOp and
StaticBinaryOpV1 now carry TypeSubtype and TypeEquivalent, preserving
existing operand traversal and all old tags; wire tags 19 and 20 require
semantic-world V40. Import reconstructs the same operations. The
operational lowerer recognizes the exact checked ConstNativeRegistry
callable, requires ready/clean, non-trait dispatch, one ordinary labeled
argument and no method type arguments. A final guard restricts the label
to static syntax so computed label effects cannot be erased.

Canonical evaluation calls the same charge_const_native_operation and
eval_const_native_type_relation as source native sends. No ProofPredicate
substitution, unmetered relation or extra TypeStore representation.
Artifact directory writers now publish the semantic payload schema
(previously hardcoded V20); executable attachment preserves the actual
semantic payload prefix. No executable schema or ABI bump.

Receipts:
- /tmp/telos-c1-v40-semantic-20261202.log: PASS focused regression.
- /tmp/telos-c1-v40-semantic-sweep-20261202.log: PASS 23/23, including
  direct canonical lowering of IsSub and IsEq.
- /tmp/telos-c1-v40-wire-focused-20261202.log: PASS V40 operation
  round trip and V39 rejection for both tags.
- /tmp/telos-c1-v40-portable-20261202.log: PASS 1/1, fresh full Universe
  built at /tmp/telos-c1-type-relations-v40-fresh-20261202.telosc
  (42,090,856 bytes), both provider definitions published, source-denied
  consumer reduction of ten Booleans and source-denied VM output verified.
  Fresh run 120.41 s (171.40 s including compilation).
- /tmp/telos-c1-v40-wire-20261202.log: initial broad round-trip suite
  20/23; corrected the new test fixture and hardcoded directory schema.
  Existing legacy V17 fixture rewrites a current payload as V17 and fails
  with item budget exceeded; do not attribute that fixture to new tags.
- /tmp/telos-c1-v40-canonical-evaluation-20261202.log: final semantic
  sweep includes added direct canonical evaluation/metering assertions
  and static-labeled operand guard. Check final receipt.

T16 portable subtype/equivalence slice verified; static general equality,
intersection, runtime relation operations and dynamic/first-class
activation remain open. No overall G3/G4 certification. Staged fingerprint
af1a24fd2505b005dff30f78f1fc156f19e3f0e65106195ab9dddf3afc4cb4ee,
17 staged entries unchanged. No staging or commits.

Final hardened receipts:
- /tmp/telos-c1-v40-canonical-evaluation-20261202.log: PASS 23/23;
  includes six direct canonical relation evaluations and positive native
  cost attribution, plus the static-labeled operand guard.
- /tmp/telos-c1-v40-wire-final-20261202.log: 22/23; only the legacy
  V17 fabricated downgrade fixture fails. Complete container round-trip
  and both new V40 tags pass.
- /tmp/telos-c1-v40-portable-final-20261202.log: PASS 1/1 after final
  hardening, using the freshly generated V40 Universe (10.85 s).

## V25 direct runtime type relations

Implemented the parameterized runtime operation for subtype/equivalence.
Executable schema V25, portable bytecode ABI V15, wire opcode 154 with
closed operand tags 0 (Subtype) and 1 (Equivalent). Existing union opcode
153 and V24/ABI14 remain valid. Capture chooses minimum required schema;
image/prototype gates reject old schemas, stack validation requires two
operands and produces one, operand codec rejects unknown tags. Opcode
manifest has 154 variants and histogram retains all existing indices.

Compiler consumes exact checked conditional invocation selection, not
method spelling. VM grounds descriptors in their owning runtime context,
rejects invalid/foreign overlay operands, and uses a single RuntimeTypes
adapter, hierarchy and bounded QueryBudget across the two directions of
equivalence. Only definitive refutations become false; incomplete proofs
produce an unavailable error. Ground recipe admission rejects erased or
unresolved arguments. No dynamic-send or first-class activation claim.

Expanded integration probe exposed missing Any/Never runtime reification
roots (semantic denotations existed). Added both to the existing
reifiable_type_form_root projection; the complete recipe path is reused.
No new runtime descriptor representation.

Receipts:
- /tmp/telos-c1-v25-runtime-20261202.log: PASS 6/6 focused core unit tests
  including old union validation/normalization, V25 stack/schema gates,
  top/bottom, descriptor equivalence and invalid operand rejection.
- /tmp/telos-c1-v25-portable-runtime-20261202.log: PASS source-denied
  provider/consumer runtime relations, nine outputs, V25/ABI15 verified.
- /tmp/telos-c1-v25-runtime-hardened-20261202.log: initial expanded probe
  FAIL (missing Any/Never reification).
- /tmp/telos-c1-v25-runtime-top-bottom-20261202.log: PASS after root fix,
  fourteen outputs including top/bottom and an ordinary user method
  with the same isSubtype selector; both sources removed.
- /tmp/telos-c1-v25-opcode-wire-20261202.log: PASS 4/4, full 154-opcode
  round-trip manifest and invalid operation tag rejection.
- /tmp/telos-c1-v25-static-type-regressions-20261202.log: prior static
  type value/relation package-chain regression sweep; check final receipt.

The runtime integration uses the verified fresh V40 Universe artifact
from the preceding continuation and generates new V25 provider/consumer
artifacts. Fresh Universe regeneration with this executable change is
not claimed. Runtime relation adapter still reconstructs its canonical
hierarchy for each operation; the two equivalence directions share it.
No performance benchmark or cache optimization claimed.

T16 direct runtime proper-type comparisons and versioning focused-tested.
General intersection needs a canonical representation/reduction decision
under docs/spec/lang/typing/type/type.intersection.md (greatest lower bound;
no forced eager normalization). No intersection node exists in the current
TypeData; do not approximate undecided overlaps as Never. General TypeForm
equality, dynamic sends, first-class Method/Family activation remain open.
G3/G4 and stale V17 wire fixture remain open. Staged 17 entries unchanged,
fingerprint af1a24fd2505b005dff30f78f1fc156f19e3f0e65106195ab9dddf3afc4cb4ee.
No commits.

Final regression receipt: /tmp/telos-c1-v25-static-type-regressions-20261202.log PASS 2/2 (22.63 s); both prior portable static type-value and type-relation chains remain green.
