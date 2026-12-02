# C1 continuation — persistent runtime test carriers (TASK-0458)

Date: 2026-12-01. Branch feat/const-data, worktree const-data.
Status: persistent VM-local evidence and internal operations implemented and focused tested. Guest compiler/native registration, static execution and transport remain open.

## Implementation

- `telos-core/src/heap/mod.rs`: generational secondary-map attachment for
  RuntimeTestEvidence; trace certified nominal roots and sweep evidence with its
  owner. Do not set the ordinary retained-runtime-type attachment to the
  denotation: the latter is the represented type, not the descriptor's own
  classifier. Existing object identity, descriptor cache and hashing are not
  changed by capability strengthening.
- `telos-core/src/typing/membership.rs`: separate persistent denotation evidence
  from transient checked use-site bound. Reuse attached evidence for admits and
  narrow, revalidate the bound, and permit implicit Meta authority only for the
  already certified nongeneric class-object fragment. The admitted target remains
  the actual denotation; the bound is never used as its substitute.
- Internal runtime_test_as_test validates a ground canonical TestOf<B> result
  classifier recipe against B before publication, constructs specialized
  Some(original carrier) or None, and attaches evidence only after success.
  runtime_test_admits executes the shared kernel. runtime_test_narrow constructs
  exactly specialized Option<B>, preserving the original payload, including
  nested specialized Options. No name/selector alone grants operation authority.
- `telos-semantic/src/types/classifier.rs`: expose narrow canonical classifier
  projections for the runtime adapter, rather than duplicating intrinsic
  declaration recognition or classifier algebra.
- Refined carrier membership now uses the canonical declaration and proper
  bound: SubtypeOf needs denotation proof without testability; TestOf additionally
  needs retained/implicit testability; Meta requires a class object. A refuted
  bound is negative, missing evidence remains unavailable. Generic class-object
  instance-family bounds remain conservative. TypeForm kind membership now
  treats class objects as proper type values instead of treating their generic
  declaration origin as their denotation.

## Verification

All commands ran in the selected worktree with RUSTFLAGS cleared. Final focused
core unit suite: 7/7 in 0.16s; final semantic canonical relation suite: 24/24 in
0.14s; cross-crate cargo check of telos-semantic, telos-core, telos-compiler-artifact
passed. Three new tests:

- runtime_test_operations_preserve_identity_bounds_and_exact_option_specialization
- persistent_test_evidence_roots_nominals_and_expires_with_descriptor_generation
- runtime_refined_carrier_lattice_distinguishes_denotation_and_capability

The final seven-test filter also includes the prior three admission tests and
context-local descriptor collision/authority regression. Tests use kernel VMs;
no tracked Universe artifact regeneration was requested or observed this tranche.
Cross-crate and relation logs: /tmp/telos-c1-persistent-final-cross-check.log,
/tmp/telos-c1-persistent-final-relation.log. Final core log:
/tmp/telos-c1-carrier-lattice-runtime.log. Scoped diff integrity passed.

## Decisions and outstanding boundaries

Identity-preserving capability attachment is the chosen initial representation,
not a second guest type object. The witness is VM-local; raw handles must never
be serialized. The current admission domain remains atom/union only, and
reflection-context overlay relocation remains deferred. Audit mutable nominal
registry rebinding and specialization metadata root ownership before general
persistent guest exposure. Behavioral targets require viewer/world-aware proof
and invalidation, not this unconditional atom proof. Full canonical AnyForm and
generic instance-family denotation parity remain open. Complete allocation
rollback has not been established.

The operation bodies exist, but the compiler does not yet bind the source
intrinsic calls to them. Implement canonical callable identity based intrinsic
lowering (not dispatch by spelling), frame recipe validation and portable
semantic/executable operation transport, including source-free reconstruction.
Runtime-selected is/type patterns, positive-only refinement, exact evaluation
ordering and const-native static execution remain outstanding. Full guest
Universe and source-free tests have not been rerun against this snapshot.
No schema change, commits or staged changes. The original 14 staged CLI test
renames are preserved. TASK-0458 and C1 remain open.
