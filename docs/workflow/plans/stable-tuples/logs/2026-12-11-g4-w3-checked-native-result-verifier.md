# G4 / W3 — defensive precise native-result verification

## Disposition

Partial G4. Runtime checking and exact carrier construction are implemented
and focused-tested. The public at(Int) declaration still returns broad
Option<Element>. This tranche does not authorize ordinary precise results,
does not attach a descriptor to a send, and changes no wire schemas.

## Implementation

- primitive/tuple.rs: extract construct_reified_tuple_at_result from the
  broad native recipe path. It retains the exact canonical applied Option
  recipe, verifies its single proper payload term and defensive membership,
  and constructs Some/None directly. No retagging.
- TupleAtCheckedResultRecipes contains receiver recipe, durable key term,
  payload recipe and result recipe. It is not a certificate of semantic or
  executable provenance. tuple_at_with_checked_result is crate-private
  and currently consumed by tests only, not native dispatch.
- The checked verifier roots receiver/key first, reifies the static key
  independently using the active caller environment, compares full Int
  magnitude to the actual runtime operand, requires positive membership in
  the checked receiver bound, and replays G3 integer calculus against that
  bound. Independently instantiated payload must be canonically equal to
  the recomputed payload, including on a miss. Uninhabited/undecided
  receiver authority is rejected. Physical lookup occurs once; presence
  must agree with guaranteed/impossible facts. Root selected payload before
  exact Option construction; truncate temp roots on every normal return
  and error. No recipe fallback, widening or value-derived specialization.
- typing/environment.rs: reuse the same integer static term resolver for
  dependent value bindings and exact terms. Refactor canonical Tuple
  observation instantiation to preserve presence in addition to the
  payload. Existing type projection wrapper preserves its former behavior
  (including Never for uninhabited); checked execution rejects absence of
  presence evidence. Both use the same adapter, calculus, and overlay
  transaction. No duplicate lookup algorithm.
- Runtime defensive verification is intentionally conservative and currently
  repeats membership/calculus work; it uses the existing runtime projection
  budget and is not performance/GC-stress qualified.

## Tests

typing/membership.rs stable_tuple_g4_checked_native_result_rejects_inconsistent_operands_and_recipes:
9 successful executions (8 table rows plus dependent template): widened
closed receiver, negative dependent key, huge boxed Int miss, ordinary
miss, common union hit/miss, conditional open lane hit/miss, and dependent
receiver/payload/Option recipes. Exact enclosing application checked
semantically, not through display text.
9 rejected executions: mismatched key even when both keys miss, forged
consistent payload and Option on miss, wrong payload on hit, mismatched
Option payload, receiver outside its bound, uninhabited bound, Float
key, wrong signed result, missing dependent value binding. Temp root
depth is checked throughout.

- /tmp/telos-g4-checked-native-check.log: cargo check -p telos-core passes.
- /tmp/telos-g4-checked-native-unit2.log: 4/4 G4 core unit tests.
- /tmp/telos-g4-checked-native-projection.log: 1/1 dependent At recipe test.
- /tmp/telos-g4-checked-native-core.log: 5/5 public native/package tests.
- /tmp/telos-g4-checked-native-source-denied.log: same 5 integration tests
  rerun with explicit admitted Universe artifact and source denial.
  These test existing broad native/public paths, not ordinary precise
  source dispatch.
- git diff --check passes. No full suite or performance certification.

## Next mandatory implementation boundary

Do not add another candidate product or activate this helper by inspecting
a proven return type or selector alone. Carry an explicit native-result
site descriptor associated with callable-owned expression identity.
Use existing checked V61 observation and canonical callable signature
revision, exact Native ABI row, semantic receiver and key term, and
payload/result recipe roots. A narrow first vertical slice may use direct
canonical at with literal key and stable checked receiver, but must
authenticate operand producers, not only a range or expression ordinal.

Project at semantic lowering, bind to the exact executable send
instruction, persist in a versioned executable schema, and require
admission against the current composed semantic prefix. Reuse canonical
callable-local ordinal export and existing producer/CFG proof framework
(case_provenance.rs is the precedent); validate the recipe identities and
native selected arm. Ensure no missing/downgraded precise site can execute
under a broad result contract. Distinguish source evidence from
RelocatedCandidate. Native activation must pass caller lexical type/value
environment, not substitute physical receiver shape or assume the callee
owner environment contains all dependent bindings. Route and interception
behavior must remain unchanged; unsupported route must not silently
execute the wrong return application.

Only then enable ordinary precise publication at apply_non_generic_callable
before result/rigid/expected/boundary publication; use one coherent
checker+lowering+artifact+runtime tranche. Extend to generic/open/union
routes and remaining G4 APIs subsequently. Runtime guard success alone
does not authenticate original checked source or bytecode site.

No staging, commit, reset or cleanup. Existing edits preserved.
