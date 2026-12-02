# Executable proper-type union

Status: implemented / focused-tested. The specific conditional native union
ImplCallableMismatch blocker from the portable type-value continuation is closed.

## Implementation

- Exact compiler-owned TypeForm<Kind::Type>.|(_) invocation is lowered in
  the direct bilateral candidate lane only when the checked plan admits its
  canonical identity with proven entry and the conditional selection agrees.
  Ordinary numeric/user-defined operator dispatch, reflected candidates and
  other conditional members remain unchanged.
- RuntimeTypeUnion (wire opcode 153; histogram index 152) consumes two
  reified proper-type values and publishes a normalized descriptor. The
  operation checks ownership, rejects unrelocated foreign overlays and
  ungrounded/non-type operands, and delegates union normalization to TypeStore.
- RuntimeTypes::normalized_union_members maps surviving canonical members
  back to the existing runtime handles. This avoids cloning the complete
  overlay; only a new union node is interned when there are multiple members.
  No testability evidence is conferred by the operation.
- Executable schema V24 and portable bytecode ABI V14 gate this opcode;
  prior schema/ABI combinations remain supported for older instructions.
  Capture, portable conversion, decoding, and stack validation are wired.
- Extended source-denied provider/consumer type-value fixture to restore
  const Self.choice() -> Type { Int | String }, inspect the serialized static
  union members, construct runtime unions of two values and nested duplicate
  members, explicitly acquire TestOf evidence and check membership. Also
  assert executable V24/ABI14 and ordinary integer bitwise-or result.

## Evidence

- cargo check -p telos-core -p telos-compiler-artifact: PASS
  (/tmp/telos-c1-runtime-union-check.log).
- Restored and expanded source-denied integration: PASS
  (/tmp/telos-c1-runtime-union-integration.log).
- Three focused unit tests: PASS both before and after overlay-copy removal.
  Normalize/deduplicate, Any absorption, Never elimination, reject non-type
  operands, no implicit evidence, successful explicit certification,
  instruction roundtrip, schema gating, stack underflow.
  (/tmp/telos-c1-runtime-union-unit-final.log).
- Final portable-static integration filter: 2 PASS (membership and type
  values, with actual V24/ABI14 and ordinary integer | assertion).
  (/tmp/telos-c1-runtime-union-final-3.log).
- git diff --check PASS; 17 pre-existing staged entries preserved.

## Boundaries

The operation covers checked direct binary union sites, not arbitrary
dynamic selector dispatch, first-class method/family activation of the
type operator, or other intrinsic TypeForm native operations. Intersection,
semantic equality/subtype operations, and broader reflection descriptors
need separate executable capability implementation. Foreign context-local
overlays still require explicit relocation; generic total testability is
unchanged. No full fresh V38 Universe build was performed this turn.
C1 and TASK-0458 remain open. Next: static-definition value-position
lowering, generic frame-specialized descriptor tests, structural reification
and TASK-0457.
