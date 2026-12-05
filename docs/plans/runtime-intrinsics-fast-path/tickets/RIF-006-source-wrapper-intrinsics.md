# RIF-006 — Certified source-wrapper intrinsics

Priority: **P1–P2**  
State: **OPEN**  
Depends on: RIF-001/RIF-002/RIF-005.

## Problem

Canonical Universe often exposes a Telos wrapper over a native floor:

```telos
size -> Int = self.rawLength
```

Selected direct invocation still enters the source frame and then the raw native operation.

## Goal

Certify tiny canonical wrappers as exactly equivalent to an existing runtime intrinsic.

## Do not implement AST peepholes

Forbidden pattern:

```text
if method name == "size" and body looks like rawLength:
    intrinsic
```

The proof belongs in semantic/compiler analysis.

## Certificate

Conceptual:

```rust
pub struct RuntimeIntrinsicWrapperCertificate {
    pub callable: CallableId,
    pub operation: RuntimeIntrinsicOperation,
    pub body_fingerprint: [u8; N],
    pub delegated_callable: CallableId,
    pub effects: CertifiedWrapperEffects,
}
```

The certificate is produced only for canonical Universe/source callables whose analyzed body is semantically equivalent.

## First wrapper

Pick one measured wrapper after structural native intrinsics exist.

Reasonable candidate:

```text
List.size -> List.rawLength
```

but measurement decides.

## Compiler behavior

At the call site, publish the same `RuntimeIntrinsicLoweringSpec` as a native L1 intrinsic with authority `CertifiedWrapper`.

The VM does not know or care that the source had a wrapper.

## Invalidation

If body fingerprint/delegated target/effects change, certificate disappears and generic compilation returns automatically.

## Artifact

Portable site must carry enough stable wrapper authority to validate source-free.

Do not rely on source text being available at runtime.

## Exit criteria

One wrapper's full Telos frame + delegated native call is replaced by one existing runtime intrinsic, and a body mutation disables the optimization.
