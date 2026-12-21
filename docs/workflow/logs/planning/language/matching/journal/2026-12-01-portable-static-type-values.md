# Portable static-callable type values

Status: implemented and focused-tested for direct checked descriptor
acquisition, local binding, native membership and carrier operations.
C1 and TASK-0458 remain open.

## Implementation

- OperationalNode::TypeValue(TypeId) is distinct from TypeForm(TypeId).
  TypeForm writes the kinded result register; TypeValue produces an ordinary
  operand-stack value. Lowering accepts exact checked denotations, preserves
  lexical binding reads and proof predicates, and rejects ambiguous authority.
- Evaluate TypeValue through active kinded and callable-frame specialization,
  normalization, a bounded closedness check, and canonical value interning.
  It creates no TestOf capability by itself.
- Semantic-world schema V38 adds operational tag 30 with version gating.
  Canonical root registration, export/import relocation, imported operational
  DTOs, structural validation and semantic fingerprints distinguish the new
  operation from the kinded lane.
- Source-denied package integration proves direct class values as receivers
  and returns, and applied Box<Dynamic> / Box<Int> values through local
  bindings and asTest. The consumer statically executes imported checked
  callable bodies, publishes reduced values, and loads without either source.

## Verification

- V38 codec roundtrip and V37 rejection: PASS
  (/tmp/telos-c1-portable-type-value-codec.log).
- Operational reference validation including out-of-range TypeValue: PASS
  (/tmp/telos-c1-portable-type-value-validation.log).
- Source-denied type-value package chain: PASS
  (/tmp/telos-c1-portable-type-value-integration-4.log).
- Earlier test iteration with `const Self.choice() -> Type { Int | String }`
  failed in executable compilation with ImplCallableMismatch, range 0..0
  (/tmp/telos-c1-portable-type-value-integration-3.log). This is not a static
  evaluator failure: TypeForm<Kind::Type>.| is declared const native but
  runtime conditional invocation has no corresponding executable method
  handle. The passing fixture intentionally isolates descriptor acquisition
  using Int instead. Keep the operator gap open; do not claim runtime union
  construction was verified by this fixture.

## Remaining

Portable static-definition value-position lowering still uses the old
kinded operation; generic frame-specialized TypeValue execution and broader
higher-kinded/lambda descriptors need dedicated tests. Static matching
coverage and runtime structural type values remain partial. No concrete or
mixed generic TestOf admission has been broadened. The new schema writes
V38 while the V37 Universe artifact from the earlier continuation remains
readable; full fresh V38 Universe generation not exercised here.
