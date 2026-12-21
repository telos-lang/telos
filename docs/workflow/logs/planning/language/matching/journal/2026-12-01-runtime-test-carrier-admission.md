# C1 continuation — runtime test carrier admission (TASK-0458)

Date: 2026-12-01. Worktree: const-data, branch feat/const-data.
Status: initial internal admission tranche implemented and focused tested; TASK-0458 and C1 remain open.

## Implementation

`telos-core/src/typing/membership.rs` now retains the owning typing context
when comparing reified type values and checking TypeForm kinds. Raw overlay
indices from different contexts no longer alias in these checks. Native
Option payload membership forwards the lexical viewer. Shared MembershipAtom
classification drives both the existing kernel and the initial total-target
certification path. RuntimeTestWitness stores actual denotation and checked
bound separately; admits delegates to canonical membership and preserves
Unavailable as an explicit error. Admission requires proper-kind metadata,
complete evidence for each union alternative, a ground proper bound, and
canonical subtype proof. Context-owned descriptors require
VALIDATE_RUNTIME_VALUES; authorized foreign overlays still require relocation.

Initial scope: Any, Never, Unit, proper exact integers, canonical nongeneric
nominal types and unions of those targets. Unsupported testability is a refusal,
not negative membership. Invalid handles and violated checked bound authority
are errors. Traversal is bounded. Witness is an internal transient VM-local
value, not persistent GC-rooted or portable guest evidence. The implementation
intentionally does not accept every ground or structurally describable target.

## Verification

Recovered prior snapshot logs: combined semantic 32/32 (81.52s), source-free
core 2/2 (226.66s), canonical relation 24/24. Initial cargo check -q -p telos-core
passed. Initial membership unit suite: 8/8 (129.01s), including four new tests.
The default VM bootstrap detected a stale producer fingerprint and refreshed the
already modified tracked artifacts/universe.telosc; it remains unstaged. No
artifact was intentionally regenerated for a schema change.

Final focused command: env RUSTFLAGS='' cargo test -q -p telos-core --lib --
runtime_test_admission context_local_descriptor_membership_uses_its_actual_owner
--nocapture. 4/4 passed (0.02s). New tests now use VM::new_kernel to avoid a
full guest artifact rebuild. They verify actual target/bound separation, union
membership parity, invalid handle and unsupported target refusal, canonical
nongeneric class objects, overlay-index collision, validation capability denial,
authorized foreign overlay refusal, and authorized base-descriptor admission.
The previous eight-test result predates the final authority/fixture refinement.
Logs: /tmp/telos-c1-runtime-admission-tests.log and
/tmp/telos-c1-runtime-admission-final.log. Scoped diff check passed.

## Remaining work

Native source registration currently relies on canonical UniverseKey owners;
intrinsic carrier impls require an executable operation bridge with canonical
identity, not selector-based dispatch. No guest asTest/admits/narrow bridge,
persistent witness representation, GC rooting, generic instance-family
admission, structural totality, foreign-overlay relocation, or artifact transport
is certified. Static/runtime carrier descriptor parity remains incomplete.
Checker runtime RHS remains fail-closed. Next: design carrier storage and
native operation bridge with exact Option specialization; then checked runtime
RHS authority, exactly-once operand execution, positive-only flow refinement,
portable execution and end-to-end Universe-backed tests. Audit legacy reflection
validation separately for parity with the shared membership kernel. No V36 schema
change, staged changes or commits in this tranche; existing 14 staged CLI
renames preserved.
