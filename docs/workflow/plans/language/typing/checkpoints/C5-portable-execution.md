# C5 — Portable execution

## Objective

Certify executable schema evolution and source-independent TypeForm behavior.

## Existing compatibility progression

| Schema | ABI | Capability |
|---|---:|---|
| V24 | 14 | RuntimeTypeUnion |
| V25 | 15 | RuntimeTypeOp subtype/equivalence |
| V26 | 16 | RuntimeTypeOp equality/hash |
| V27 | 17 | RuntimeTypeIntersection |

## Required focused proofs

### V26 TypeForm identity

Re-run:

`portable_runtime_type_form_identity_executes_without_source`

Assert:

- V26 / ABI16;
- Equal and Hash portable instructions are present;
- source directory is removed;
- loaded artifact executes expected semantic equality/hash behavior.

### V27 runtime intersection

Re-run:

`portable_runtime_type_intersection_executes_without_source`

Assert:

- V27 / ABI17;
- `RuntimeTypeIntersection` appears in executable image;
- source is removed;
- subtype absorption and commutative identity/hash behavior execute correctly.

## Compatibility/validation matrix

Test:

- V24 union accepted under correct tuple;
- V25 RuntimeTypeOp subtype/equivalence;
- V26 Equal/Hash rejected when mislabeled V25;
- V27 intersection rejected when mislabeled V26;
- instruction arity/stack underflow rejected;
- invalid operand types fail safely;
- decode/encode round trips preserve operation;
- current loader historical policy is explicit.

## Compiler authority

Portable instructions may be emitted only from exact compiler-owned callable authority. Add executable regressions where user-defined operators remain ordinary sends.

## Exit criteria

All compatibility and source-denied proofs are green on the current source/generated Universe state.
