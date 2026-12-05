# RIF-006 — Certified source-wrapper intrinsics

Priority: **P1–P2**  
State: **OPEN**

## Problem

Canonical Universe source often intentionally wraps a native floor:

```telos
size -> Int = self.rawLength
```

Devirtualizing only the outer callable still creates a Telos frame and then another native call.

## Goal

Allow semantic lowering to certify that a canonical source callable is exactly equivalent to a runtime intrinsic.

Examples:

- List/Array/Slice/Vector size;
- Tuple size;
- Bytes size;
- String isEmpty;
- Option isSome/isNone.

## Required authority

Do not pattern-match source AST in `telos-core`.

The checker/compiler must publish a certificate bound to:

- exact canonical CallableId;
- body/semantic fingerprint or equally durable body identity;
- exact delegated operation;
- no additional observable effect/control behavior.

If the body changes, intrinsic eligibility disappears automatically.

## Implementation order

1. define certificate format;
2. certify one wrapper (`List.size` is a reasonable microbenchmark);
3. emit the existing RIF intrinsic, not a new wrapper-specific opcode;
4. prove source-free parity;
5. expand only from measurements.

## Non-goal

This is not a general inliner. Larger source methods should use future inlining/optimization infrastructure rather than a hand-maintained intrinsic catalog.
