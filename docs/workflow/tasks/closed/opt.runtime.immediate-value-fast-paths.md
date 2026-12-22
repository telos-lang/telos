---
ticket_code: T0004
---

# opt.runtime.immediate-value-fast-paths — Immediate-value intrinsic operations

Priority: **P1**  
State: **CLOSED / VERIFIED**  
Depends on: stable opt.proof.runtime-intrinsic-identity-and-proof/opt.bytecode.bytecode-and-vm-execution substrate; opt.call.selected-call-intrinsic-lowering for ordinary selected-call publication where applicable.

## 1. Objective

Use the shared RIF substrate for exact canonical operations whose semantics reduce to direct inspection/manipulation of Telos immediate `Value` representations.

Initial families:

```text
Bool
Char
Option tag/depth predicates
```

Float predicates are owned by opt.runtime.numeric-int-float-fast-paths because they are part of the numeric campaign.

The objective is not merely “fewer method calls”; it is a hot path that becomes:

```text
minimal raw representation test
-> tiny host-value kernel
-> immediate result
```

with zero allocation and no callable activation.

---

## 2. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)
- [../SEMANTIC-AUTHORITY.md](../../plans/optimization/runtime/intrinsics/SEMANTIC-AUTHORITY.md)
- [../KERNEL-FACTORIZATION.md](../../plans/optimization/runtime/intrinsics/KERNEL-FACTORIZATION.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)

---

## 3. Operation order

Implement in this order:

```text
1. BoolNot
2. CharCodePoint
3. cheap Char predicates
4. OptionIsSome
5. OptionIsNone
6. additional Option operations only after evaluation/representation semantics are explicit
```

Do not fold lazy control operations into this ticket.

---

## 4. Bool contract

### Candidate

```text
BoolNot
```

Representation:

```text
Guarded(Bool)
```

or:

```text
Guaranteed {
  shape: Bool,
  basis: CanonicalDomain
}
```

only where opt.proof.guaranteed-representation-proofs's trusted-domain analysis and artifact admission prove it.

Kernel:

```text
host bool -> !value -> Value::bool
```

Expected:

- zero allocation;
- no class lookup;
- no method/native activation;
- no call environment.

---

## 5. Bool class identity caveat

Telos may distinguish concrete `True`/`False` behavior at the class/object-model layer.

RIF must preserve value semantics without requiring `Value::class()` on the hot path.

Tests must prove that:

- `Value::bool(true/false)` yields the same observable result as canonical Bool primitive execution;
- later class/reflection queries on that result observe the correct concrete behavior;
- no extra runtime class check is required during `BoolNot`.

---

## 6. Lazy Bool operations are excluded

Do not intrinsic-lower lazy:

```text
and
or
conditional/lazy selectors
```

as eager scalar calls.

Their evaluation semantics belong to compiler-owned control-flow lowering.

opt.runtime.immediate-value-fast-paths must not cause RHS expressions to evaluate eagerly.

---

## 7. Char representation contract

Char is an immediate scalar representation.

Initial operation:

```text
CharCodePoint
```

Then measured predicates:

```text
CharUtf8Length
CharIsAscii
CharIsAsciiDigit
CharIsAsciiAlphabetic
CharIsAsciiLowercase
CharIsAsciiUppercase
CharIsAsciiAlphanumeric
CharIsAsciiHexDigit
CharIsWhitespace
CharIsControl
CharHash
```

Use canonical `Value`/Char extraction helpers.

Do not duplicate tag/depth masks in each executor.

---

## 8. Char kernel shape

Executor:

```text
raw Char guard/extract
-> host char/u32 helper
-> immediate Bool/Int/Char result
```

For `CharCodePoint`:

```text
Value::Char -> Unicode scalar -> immediate Int
```

No heap allocation.

---

## 9. Char casing scope

Simple lowercase/uppercase conversion is allowed only if the canonical Char API guarantees one Char result and does not expand to multiple Unicode scalars.

If the existing semantics can produce a sequence/string, leave the operation outside this ticket.

Do not infer behavior from host `char::to_lowercase` API shape alone.

---

## 10. Option representation contract

Telos Option uses immediate metadata/depth representation for `Some` and an immediate `None` representation.

RIF must use canonical Option helpers such as current `Value` Some-depth APIs / `option_case_value` equivalents.

Do not implement:

```text
if value != None => Some
```

as an ad hoc rule.

Nested `Some`, specialization bits, and wrapped object values must remain correct.

---

## 11. Option predicates

Initial operations:

```text
OptionIsSome
OptionIsNone
```

These should be zero-allocation.

They inspect canonical Option representation and return immediate Bool.

They must correctly handle:

- `None`;
- `Some(immediate)`;
- `Some(object)`;
- nested `Some(Some(...))`;
- specialization metadata;
- values that are not semantically Option at a call site that should never have been authorized.

---

## 12. Option `unwrapOr` is deferred

Do not add `unwrapOr` merely because its data manipulation is simple.

First specify exactly:

- eager vs lazy fallback evaluation;
- generic/result type behavior;
- Some-depth decrement semantics;
- specialization metadata propagation;
- error/authority behavior.

If the API is lazy/callback-shaped, it belongs to control/protocol specialization rather than scalar RIF.

---

## 13. Semantic authority

Every site must select the exact canonical callable or a later certified wrapper.

No recognition by:

- method name;
- selector;
- receiver tag alone.

A raw Bool/Char/Option-looking value does not itself authorize the operation.

---

## 14. Representation proof

For immediate families:

```rust
Guarded(Bool)
Guarded(Char)
```

are valid baseline lanes.

Where opt.proof.guaranteed-representation-proofs proves the exact physical representation and the proof survives lowering/artifact admission, `Guaranteed` may be emitted. This ticket must not mint operation-local guaranteed proofs from semantic type alone.

Option predicates require an Option-specific representation contract rather than treating any non-None value as `Some`.

If the existing `RuntimeIntrinsicFastShape` vocabulary does not express canonical Option metadata safely, extend it with a narrowly named Option carrier shape rather than overloading Bool/other shapes.

---

## 15. Kernel sharing

Ordinary canonical primitive/source implementation and RIF must call the same semantic helper for:

- Option case/depth interpretation;
- Char classification where nontrivial;
- any specialization-bit handling.

Tiny host operations such as Bool negation may share a trivial helper or a descriptor-approved direct expression.

The rule is semantic centralization, not helper proliferation.

---

## 16. Artifact contract

Use the same portable runtime-intrinsic site and bytecodes from opt.artifact.artifact-validation-and-parity.

Do not add:

- Bool-specific artifact rows;
- Char-specific bytecodes;
- Option-specific portable opcodes.

Operation + representation proof + resolved executor are sufficient.

---

## 17. Zero-allocation acceptance

Successful ordinary lanes must allocate zero Telos heap objects:

```text
BoolNot
CharCodePoint
Char predicates
OptionIsSome
OptionIsNone
```

Add allocation-counter assertions.

---

## 18. Structural acceptance

Successful hit executes zero:

- selector work;
- class lookup for eligibility;
- method lookup;
- source/native activation;
- argument ABI containers;
- heap allocation.

If a canonical wrapper is still present, opt.runtime.source-wrapper-intrinsics is required to remove that source frame; opt.runtime.immediate-value-fast-paths alone only handles the canonical operation it is authorized for.

---

## 19. Tests — Bool

- true -> false;
- false -> true;
- subsequent reflection/class behavior of result;
- raw non-Bool guard miss;
- Some(Bool) is not raw Bool;
- zero allocation.

---

## 20. Tests — Char

Cover:

- U+0000;
- ASCII boundaries;
- digit/alpha boundaries;
- whitespace/control examples;
- BMP/non-BMP scalar;
- max valid Unicode scalar;
- invalid carrier rejection/miss;
- zero allocation.

For hash, compare canonical hash exactly.

---

## 21. Tests — Option

Cover:

- `None`;
- `Some(0)`;
- `Some(false)`;
- `Some(Char)`;
- `Some(object)`;
- nested Some depths;
- maximum/near-maximum supported depth where applicable;
- specialization bits;
- Some-depth semantics after unrelated operations;
- zero wrapper allocation.

---

## 22. Non-goals

opt.runtime.immediate-value-fast-paths does not implement:

- lazy Bool operators;
- callbacks;
- arbitrary Option combinators;
- wrapper certification;
- collection/string storage reads;
- mutation;
- generic protocol witness specialization.

---

## 23. Exit criteria

opt.runtime.immediate-value-fast-paths is complete when Bool, Char, and Option predicate operations execute through the common RIF substrate with:

```text
exact callable authority
minimal immediate representation guard
shared canonical representation semantics
zero activation
zero allocation
source-free artifact parity
```

and no immediate-value family requires its own bytecode or artifact subsystem.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
