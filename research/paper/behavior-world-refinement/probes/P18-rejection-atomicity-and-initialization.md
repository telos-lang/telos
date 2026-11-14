# P18 — Failed candidates, initialization, and resource exhaustion

**Status:** NOT RUN. A bounded Python private-staging/fault-injection model is authored in `model/staging.py`; production candidate construction, initialization isolation, and commit-path evidence remain required.

## Reasoning

“Validation failed” is not sufficient if parts of the candidate became visible first. A system that edits live dictionaries and increments an epoch afterward violates atomic publication even if it eventually restores most entries. The world law also does not promise rollback of arbitrary user I/O or external initialization effects.

## Current model artifact

The Python model now represents candidate construction as a `PrivateCandidate`
captured from one base epoch. `attempt_publication` exposes named private
stages for decode, relocation, body checking, route formation, guard
evaluation, certificate enumeration, reverse-index work, allocation,
initializer staging, commit comparison, and ownership transfer. Every injected
failure or cancellation returns the exact original published `Configuration`;
a stale generation is likewise non-mutating. Only the final
`publication_step` can replace authority.

`model/test_staging_model.py` authors controls for every modeled failure stage,
cancellation, stale generation, zero work budget, recovery after a failed
candidate, and one successful commit. None has been executed in this
continuation. This model does not claim rollback of external initializer effects
and does not emulate real allocator or lock behavior.

## Fault-injection matrix

Inject one failure at each candidate stage: artifact decode, canonical relocation, body checking, route formation, guard evaluation, certificate enumeration, reverse-index update, allocation, initializer staging, commit comparison, and final ownership transfer. Limit injection to test-controlled allocators/hooks; do not create uncontrolled disk/memory exhaustion on the workstation.

For every rejected attempt, compare the published root, effective routes, registry, reflection answers, cache validity, and current captures before/after. Staged IDs must not become callable merely because an allocation or registration occurred. Published world IDs are never reused. After rejection, a later valid candidate must still publish.

Test solver `Unknown`, explicit budget exhaustion, timeout, cancellation, malformed evidence, and a stale generation. All must have distinct structured outcomes and must not convert to compatibility. An expensive candidate must not hold the authority lock across arbitrary user code. Publication fairness/liveness is a separate measured property; the type-safety theorem alone permits starvation.

## Initialization boundary

Classify initializers as private candidate construction, visible heap mutation, or external effect. Admit only the classes supported by the staging protocol. Use an initializer that attempts to mutate a published behavior table and require rejection/isolation. Use a file/network-side-effect sentinel only in a controlled isolated fixture with explicit later execution authorization. If such effects are unsupported, reject before invoking the initializer. Never present unchanged dispatch state as proof that external effects were rolled back.

## Acceptance and evidence

PASS requires no partial behavior/registry visibility and defined rejection for every injected failure in the claimed support set. Save failure location, original/candidate roots, observer trace, diagnostic, resource counters, and cleanup outcome. A test-only mutant that installs one entry early must be observable to a barrier-controlled reader and fail.

A failed initialization that leaves externally visible effects is either outside the promised staging scope or a documented defect; classify it explicitly. Testing only the happy commit path cannot support atomicity claims.
