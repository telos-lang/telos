# G4 / W3 — source-denied native execution and additional call routes

## Disposition

Partial G4. Source-denied execution of public native Tuple.at and explicitly
specialized generic / bound-family routes is verified. Precise call-site
result authority, open/union receivers and the remaining G4 APIs are open.

## Retained implementation

- runtime_intrinsic.rs: requalify the fixed host projection against the
  current canonical baseline (all 51 intrinsic bindings and native keys).
  Source SHA-256 receipt:
  546c15de12b49a4e787e695684dd7e35c66c0ccfc11294ac41d4f60d391c564c.
  Catalog fingerprint: [103,10,7,233,53,53,86,18,204,163,0,210,36,203,75,130].
- VerifiedArtifactIntrinsicAuthority requires the exact artifact source
  provenance, compatibility source digest and catalog fingerprint, plus
  equality of the relocated callable registry to the fixed host projection.
  No imported arbitrary intrinsic binding is installed. Scoped thread-local
  lease restores the previous scope and masks an enclosing lease for an
  unmatched nested world. Scope guard cannot cross threads.
- canonical_artifact.rs: acquire scope for load validation and loaded
  artifact compilation. artifact/materialize.rs: acquire scope for VM
  bootstrap, retain verified token on VM. interpret.rs: scope run_compiled.
  vm/gc.rs: explicitly exclude the host-only authority token from guest roots.
- This is a receipt-scoped recovery, not arbitrary source-revision support.
  Unmatched artifacts retain the existing registry fallback. Other package
  executable APIs and worker-thread propagation have not been qualified.
- data_e2e.rs: explicit complete-pack generic lookup and direct bound-family
  invocation check exact common Option application on hits and misses.
  The bound route is not a contextual family-to-callable erasure test.

## Qualification

Initial focused reruns (before the unsuccessful open-lane experiment):
- /tmp/telos-g4-receipt-native-e2e2.log: ordinary native routes 2/2.
- /tmp/telos-g4-receipt-source-denied.log: source-denied routes 2/2.
- /tmp/telos-g4-generic-bound2.log: explicit generic and bound family 1/1.
- /tmp/telos-g4-receipt-final-qual.log: registry suite 5/5, semantic G4
  observations 4/4, explicit artifact source-denied native routes 3/3.
  The source-denied harness asserts zero canonical source-bootstrap builds.
  Count: 12 distinct focused passing tests; repeat route runs not double counted.

## Remaining blockers and withdrawn experiment

- Implicit complete-pack inference in module-level generic lookup fails
  type.generic.underconstrained; explicit generic module-function invocation
  syntax was interpreted as an unresolved type. Explicit class method
  specialization succeeds.
- Contextual conversion of a bound family into (Int) -> Option<Int | String>
  fails type.call.argument_mismatch. Direct invocation of the bound family
  succeeds.
- Open receiver (Int, *: String, ready: Bool) checks successfully but fails
  at native execution: Tuple at payload recipe is not reified. The repro is
  retained as an explicitly ignored integration test; run it by name with
  --ignored. A trial retaining open remainders in TupleFromPacks lane
  reconstruction did not fix it and was withdrawn. The failure may occur
  before that branch, in projected owner-pack acquisition/instantiation.
  Inspect exact environment bindings and recipe nodes before changing the
  reconstruction algorithm; do not substitute the physical receiver shape.
  Logs: /tmp/telos-g4-open-receiver.log and
  /tmp/telos-g4-open-receiver-fix.log.
- Union aggregate Option construction remains unqualified.
- V61 carries semantic candidates, not executable authority. Exact and
  dependent result publication still requires an authenticated site/key/
  receiver/native-arm result contract across checker, lowering, artifact
  validation/materialization and VM. Keep the broad result until the path
  is complete. Do not treat an existing proven return type as a certificate.
- Remaining typed get(Symbol), raising subscripts, Range slicing and
  first/last migration, full fixtures, GC/performance qualification are open.

No commit, staging, reset or cleanup. Existing worktree edits preserved.

Final retained-state reruns:
- /tmp/telos-g4-route-final.log: 3 passed, 0 failed, 1 explicitly ignored.
- /tmp/telos-g4-route-final-source-denied.log: 3 passed, 0 failed,
  1 explicitly ignored. Same three route tests; not additional distinct tests.
- git diff --check passed. No test processes remain running.
