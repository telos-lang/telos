# RIF-008 — Artifact V33/V19 validation and source-free parity

Priority: **P0 cross-cutting**  
State: **OPEN**  
Depends on: RIF-001/RIF-002 data model.

## Compatibility baseline

Current plan HEAD:

```text
schema V32
portable bytecode ABI V18
max opcode tag 156
```

Reserve V33/V19/tags 157-158 if still free when implementing.

## Portable semantic additions

Add:

- `PortableRuntimeIntrinsicOperationV1`;
- `PortableRuntimeIntrinsicFastShapeV1`;
- `PortableRuntimeIntrinsicAuthorityV1`;
- `PortableRuntimeIntrinsicSiteV1`;
- `PortableSemanticPoolV1.runtime_intrinsics`.

Add pre-V33 compatibility struct/conversion.

## Portable instruction additions

Add:

```text
TryRuntimeIntrinsic
RuntimeIntrinsic
OperandDomainV1::RuntimeIntrinsicSite
```

Update test variants/manifest/control flow.

## Capture

`telos-core/src/artifact/semantic.rs`:

- convert operation/shape/authority;
- stable-callable conversion;
- resolve native anchor ID for native sites;
- preserve exact row order.

`artifact/instruction.rs`:

- convert both opcodes.

## Validation

Add `validate_runtime_intrinsic_sites`.

Reject at least:

- out-of-range site;
- operand count mismatch;
- illegal operation+shape;
- unknown stable callable;
- callable not exact for declared authority;
- native site missing native anchor;
- anchor not matching callable's exact PrimitiveKey;
- current native catalog mapping differs;
- forged operation;
- malformed branch stack.

## Stack transfer

`TryRuntimeIntrinsic`:

```text
taken miss:      0 -> 0
fallthrough hit: operands -> 1
```

`RuntimeIntrinsic`:

```text
operands -> 1
```

## Materialization

`telos-core/src/artifact/semantic_materialize.rs` reconstructs `ExecutableRuntimeIntrinsicSite`.

No ObjRef/generation/function pointer is deserialized.

## Native compatibility

Ensure `runtime_intrinsic` participates in native surface fingerprint. Artifact native ABI digest therefore changes when mapping changes.

## Tests

Codec:

- V33 round trip;
- older schema with empty intrinsic vector still reads;
- downgrade with nonempty vector fails.

Hostile:

- mutate each site field;
- mutate instruction site/operand count;
- mutate native anchor.

Source-free:

- compile/capture/load/run exact first numeric intrinsic without source.

## Exit criteria

Artifact-loaded execution receives the same fast path as source execution and forged intrinsic authority is rejected before VM execution.
