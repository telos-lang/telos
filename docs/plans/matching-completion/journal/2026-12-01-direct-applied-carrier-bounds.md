# Direct applied carrier bounds and executable type-form reification

Status: implemented, focused end-to-end tested. C1 / TASK-0458 remain open.

## Changes

- Explicit SubtypeOf binding contracts check a ready, proper applied type
  denotation against their bound, rather than substituting the erased nominal
  class-object classifier. Contract evidence remains distinct from TestOf.
- Carrier bounds and result recipes use closed reified instantiation, preserving
  explicit Dynamic argument slots. Ordinary ground instantiation remains strict.
- Lowering collects wildcard-only proper nominal applications as runtime type
  roots and projects their canonical reification recipes. Value position emits
  ReifyTypeForm; class-side receiver position keeps the nominal origin class.
- ReifyTypeForm (wire tag 152) uses the existing exact type recipe pool and
  pushes a descriptor without granting runtime testability. Executable schema
  23 / portable ABI 13 is selected only when the opcode is present. Earlier
  schemas refuse the opcode; existing pool layout and older decoding remain.
- Fixed missing metadata-pool remapping in module materialization. A provisional
  pool-zero recipe had resolved an unrelated Universe nominal type at runtime.
  Reification recipes now relocate with the owning package's pool.
- Expanded the source-denied fixture with direct const and live
  SubtypeOf<Box<Dynamic>> / TestOf<Box<Dynamic>> bounds and positive/negative
  admits, is, and narrow assertions. It checks schema 23 / ABI 13 and opcode
  presence before deleting source.

## Verification

- Extended source-denied integration: PASS (1/1).
- Existing source-denied runtime carrier integration: PASS (1/1).
- New executable schema codec: PASS (1/1).
- New core opcode conversion and operand validation: PASS (2/2).
- Semantic/core/compiler-artifact compilation through focused test builds:
  PASS. Cached Universe artifact used; no fresh full-Universe build.
- git diff --check: PASS. Temporary diagnostic tracing removed.

## Remaining limitations

Executable value-position reification is scoped to all-Dynamic nominal
applications; general concrete/mixed generic application reification and
missing-root fail-closed lowering require further work. The checker-side
denotation relation is not a general TestOf admission proof. Full-Universe
SuppressedDependency, static callable type-form and matching portability,
expanded generic/behavioral admission, and TASK-0457 remain outstanding.
