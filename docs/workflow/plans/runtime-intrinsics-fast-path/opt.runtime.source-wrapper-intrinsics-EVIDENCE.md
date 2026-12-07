# opt.runtime.source-wrapper-intrinsics — Forwarding-wrapper evidence substrate

> [!NOTE]
> Sections above `End-to-end Bytes.size admission and execution (opt.runtime.source-wrapper-intrinsics.A–G)` are historical checkpoints recorded before V38, `CertifiedWrapper`, and frame elision landed.

## First target and reason

The first implementation target is the non-generic `Bytes.size -> Bytes.rawSize` wrapper, delegating to the existing `BytesSize` storage kernel. The current canonical executable proves the actual installed wrapper identity through method-installation provenance. Its prototype is nested beneath the module initializer, not directly owned by a Callable prototype row. Its normalized instruction body is:

```text
GetSelf
Invoke(arity=0, selector=rawSize)
Return
```

Imported P7 analysis independently names the exact canonical delegated CallableId. The other measured length/size wrappers (List, Array, Vector, Slice and Tuple) have InvokeSpecialized bodies and nonempty declaration-owned type bindings, including Vector's two bindings. They are not authorized by this first slice. In particular, the fact that a body is three instructions long is not evidence of environment equivalence.

## Implemented evidence products

- `telos-semantic/src/runtime_intrinsic.rs::runtime_intrinsic_wrapper_target` derives a semantic candidate from the exact selected callable, complete body analysis, canonical Int result equality, native signature/effects and existing exact intrinsic registry. It rejects generic specialization, additional selected calls, writes, interception and checked/conditional/trait/bilateral behavior. The first domain is explicitly canonical Bytes and the existing BytesSize operation; no wrapper-name recognition.
- `telos-core/src/artifact/validate/wrapper.rs` independently derives body evidence using the already validated Universe method-installation provenance. It checks the actual installed closure body, exact delegated selector cross-check against semantic selection, fixed receiver forwarding grammar, no captures/extra instructions/side tables, public wrapper method contract, lexical origin, attribute chains, exact authenticated native anchor and current catalog identity.
- `telos-compiler-artifact/src/executable/wrapper.rs` owns the stable binary digest encoding (using the existing private wire codec), domain-separated BLAKE3 and explicit semantic/compiler normalization versions. Stable callable references, canonical operation and native key, wrapper method ABI/visibility/origin and native ABI contract identity are bound. Source spans, prototype names and constant pool coordinates are not part of the digest.
- Universe validation now collects the narrow candidate inventory using the installation provenance already computed by the validator, without running another whole-image provenance pass. ValidatedExecutableImage retains the evidence by stable wrapper identity; package validation starts with an empty inventory. Validated attribute attachment removes intercepted candidates. No hot-path execution work is added.
- A typed `PortableRuntimeIntrinsicWrapperCertificateV1` DTO carries the wrapper/delegate stable identities, operation, 256-bit body digest and both normalization versions. A comparison against the reconstructed Universe inventory verifies every field; this is a body-evidence check, **not** a complete intrinsic admission check. The standalone wire codec uses bounded decode. The DTO is not yet embedded in the executable schema; there is no new accepted authority variant or opcode.

## Evidence and verification

The regression `wrapper_body_evidence_binds_installed_bytes_getter_and_rejects_mutations` loads the canonical Universe executable and imported semantic snapshot, derives the real Bytes body evidence and rejects the five generic owners. The normalization is stable after diagnostic-span and prototype-name changes and constant-pool relocation. It rejects altered receiver, arity, target symbol, extra call, result transformation, control flow, specialized invocation, checked boundary, contract, attribute, missing installation identity, changed native selector and stale native catalog identity. Both normalization-version changes and different delegated identity/operation produce distinct digests. Mutation tests exercise the evidence derivation with pre-existing installation provenance; these are not full hostile artifact admission tests.

The normalizer initially confused the native anchor's mandatory ABI contract identity with a language-level runtime contract, and assumed a native method must have a captured Method constant. Canonical primordial native installation happens through the host; the corrected normalizer recomputes the anchor from the current native descriptor/catalog and checks captured Method constants when present. The wire encoder also now remains inside the artifact crate rather than exposing its private Wire trait.

## Remaining authority and acceptance

The canonical image's imported P7 analysis retains the exact delegated CallableId but omits lowering-only caller_surface and call_boundary facts; the observed wrapper has no portable send-site row. Absence of such a row is not a proof that the boundary can be elided. This first evidence grammar therefore refuses every send-site row and specialization. Its result is a body-evidence product, not a complete semantic-equivalence certificate. It is intentionally not admitted as CertifiedWrapper.

Next: establish the exact call-edge and boundary equivalence (including frame/traceback observability and execution-control cadence); extend the normalized body evidence to the resulting verified boundary product; integrate the typed certificate DTO into the portable schema and add its authority atomically with loader validation; route the existing selected-call lowering hook through the validated certificate and preserve ordinary wrapper fallback on guard misses. Source-free certificate admission must independently recompute the evidence rather than trust its digest. Only then measure wrapper and delegated-native frame elimination. Generic collection wrappers need a separate exact generic-environment erasure proof.

opt.runtime.source-wrapper-intrinsics remains open. No claim of frame removal or performance improvement.

### Cached evidence and typed certificate verification

The real-Universe regression passed again (6.32 s). Exact certificate comparison rejects modified semantic normalization version, compiler normalization version, body digest, delegated stable identity and operation. These are tests of the candidate evidence verifier, not proof of whole-artifact frame-elision admission.

Standalone certificate wire round-trip and truncation rejection passed (1/1).

### Semantic normalization v2 — positive closed forwarding boundary

The actual imported Bytes.size body has two expression rows: an established canonical Bytes receiver (nominal TypeId in the receiving generation) and an exact rawSize getter call with canonical Int result. It has one normal return, no throw exit and no binding environment. The native signature's Int result is assumed by semantic analysis, but the trusted BytesSize kernel contract independently establishes its non-raising Int result on the admitted storage shape.

Version 2 requires a non-base, nongeneric canonical owner, exact public wrapper and internal delegate surface entries, runtime-ordinary value-returning signatures, satisfied wrapper return validation, one receiver and one selected call with matching semantic types, and one normal exit of the declared type. Explicit source caller-surface and boundary facts, when retained, must agree with the reconstructed boundary and cannot introduce an additional caller contract. Retained callable-definition provenance must be primary source-body provenance. The imported snapshot lacks that definition row as well as lowering-only caller metadata; neither absence is authority. The existing executable proof independently checks actual installed ownership, lexical origin, forwarding grammar and absence of boundary side tables. Do not generalize this closed Bytes grammar to generic or open receivers.

The first stricter run rejected the real Universe because it required an imported callable-definition row that is not present. That gate was corrected to reject contradictory retained rows while leaving the positive installed-body proof mandatory. The real-Universe regression subsequently passed (5.85 s). Added semantic mutation tests exercise explicit proven metadata, checked boundaries, nonempty result contract, mismatched caller surface, incorrect receiver/result knowledge, multiple returns and throw exits. Normalization v1 certificates are no longer accepted by v2 evidence.

This is still **candidate boundary evidence**. Frame elision needs the runtime execution-control/observability policy, a portable schema and authenticated certificate admission plus call-site lowering. Active step-budget or cancellation control must not silently lose the wrapper's logical execution boundaries. No runtime path is enabled by this commit.

### End-to-end Bytes.size admission and execution (opt.runtime.source-wrapper-intrinsics.A–G)

- **Execution-control legality policy (`opt.runtime.source-wrapper-intrinsics.A`)**: `RuntimeIntrinsicExecutionFlags::CERTIFIED_WRAPPER` (`1 << 9`) marks resolved certified-wrapper sites. `VM::wrapper_elision_is_legal` (`self.execution_control.is_none()`) denies wrapper elision whenever cooperative execution control (`max_steps`, `max_allocated_bytes`, `deadline`, or `cancellation`) is active, jumping to the public wrapper fallback with operands intact and recording `wrapper_policy_denials` without inflating `representation_misses`. Unconditional `RuntimeIntrinsic` rejects `CERTIFIED_WRAPPER`.
- **Schema V38 integration (`opt.runtime.source-wrapper-intrinsics.B`)**: Added `EXECUTABLE_SCHEMA_V38` (retaining `PORTABLE_BYTECODE_ABI_V19`), `RuntimeIntrinsicWrapperCertificateId`, `PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { certificate }`, `PortableSemanticPoolV1::runtime_intrinsic_wrapper_certificates`, and `PortableSemanticPoolPreWrapperCertificatesV1` compatibility projection. Structural validation bounds-checks certificate indices and rejects duplicate certificate rows.
- **Authenticated Universe admission (`opt.runtime.source-wrapper-intrinsics.C`)**: `ValidatedExecutableImage::wrapper_authority()` exposes a crate-private `AuthenticatedWrapperAuthority<'a>` capability threaded into `validate_package_executable_image_with_proof_snapshot` and `validate_package_runtime_intrinsics`. Package `CertifiedWrapper` sites require `Guarded` representation, `TryRuntimeIntrinsic` (never unconditional `RuntimeIntrinsic`), matching shape/operation/wrapper/delegate identities, non-intercepted Universe evidence, and valid Universe native anchors for the delegated kernel without granting direct `ExactCallable` access to `Bytes.rawSize`.
- **Lowering, capture, materialization, and resolution (`opt.runtime.source-wrapper-intrinsics.D–F`)**: `ProgramCompilationOptions`, `LoadedUniverseArtifact::compile_user_entry_with_options`, `PackageCompilerImage`, and `project_runtime_intrinsics` lower `Bytes.size` to `CertifiedWrapper` (`BytesSize`, `Guarded(BytesObject)`, `FastShapeOnly`) when authenticated Universe wrapper authority is available (disabled during canonical Universe bootstrap). Capture interns certificates into `runtime_intrinsic_wrapper_certificates`; materialization and `resolve_runtime_intrinsic` resolve the delegated `BytesSize` executor and set `CERTIFIED_WRAPPER`.
- **Verification**:
  - `wrapper_elision_policy_denies_active_execution_control_without_representation_miss`: passed (`--features runtime-counters`).
  - `runtime_intrinsic_wrapper_certificates_require_v38_and_round_trip`: passed (V38 round-trip, V37 downgrade rejection, truncation, out-of-bounds index, duplicate row).
  - `certified_wrapper_formal_admission_rejects_all_hostile_mutations`: passed (17 hostile mutations including digest, normalization versions, wrapper/delegate/operation/shape/coverage/index/anchor/unconditional/internal-access/revoked-authority).
  - `source_wrapper_bytes_size_certified_wrapper_eliminates_frames_and_preserves_fallback`: passed (`--features runtime-counters`; 0 `send.invoke_total`, 0 `native_activations`, 0 `allocations`, 1 `wrapper_elisions`, and preserved `ExecutionBudget` fallback).
  - `source_wrapper_bytes_size_certified_wrapper_survives_source_free_package_loading`: passed (`--features runtime-counters`; source removed, 3/3 `wrapper_elisions`, 0 `allocations`, tampered digest rejected).
