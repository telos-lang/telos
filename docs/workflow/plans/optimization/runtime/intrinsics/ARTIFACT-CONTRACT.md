# Portable artifact and admission contract

Status: **RATIFIED IMPLEMENTATION SPECIFICATION**

This document defines how runtime-intrinsic semantic proof and bytecode survive source-free executable capture, encoding, decoding, formal admission, and materialization.

The artifact is a carrier of **stable proof metadata**. It is not trusted runtime state.

---

## 1. Current branch compatibility baseline

At the `feat/const-data` branch state used to ratify this spec:

```text
latest executable schema      = V36
portable bytecode ABI         = V18
highest portable opcode tag   = 156
Bytecode::VARIANTS            = 156
```

If these values remain current at implementation landing, RIF uses:

```text
EXECUTABLE_SCHEMA_V37
PORTABLE_BYTECODE_ABI_V19
portable opcode tag 157 = TryRuntimeIntrinsic
portable opcode tag 158 = RuntimeIntrinsic
```

These are conditional reservations.

Before the implementation commit, inspect live constants and the portable manifest. If concurrent work has advanced any value, append the next free schema/ABI/tags. Never renumber historical wire tags.

---

## 2. Compatibility changes owned by RIF

The baseline RIF landing changes two compatibility dimensions:

### Executable schema

The semantic pool gains runtime-intrinsic proof rows.

That requires a new executable schema even if no instruction changes were required.

### Portable bytecode ABI

The instruction manifest gains:

```text
TryRuntimeIntrinsic
RuntimeIntrinsic
```

That requires a new portable bytecode ABI.

The executable compatibility record must advertise both current values according to the repository's existing compatibility machinery.

---

## 3. Portable semantic operation

Portable operation identity is explicit and append-only.

Do not serialize Rust enum discriminants.

Conceptually:

```rust
tagged!(PortableRuntimeIntrinsicOperationV1 {
    0 => NumberAdd,
    1 => NumberSub,
    2 => NumberMul,

    3 => NumberLess,
    4 => NumberLessEqual,
    5 => NumberGreater,
    6 => NumberGreaterEqual,
    7 => NumberCompare,

    // append only
});
```

Exact tags are finalized at implementation and become permanent once published.

---

## 4. Portable shape and representation proof

Physical shape is explicit:

```rust
tagged!(PortableRuntimeIntrinsicFastShapeV1 {
    0 => ImmediateInt,
    1 => ImmediateIntImmediateInt,
    2 => Float,
    3 => FloatFloat,
    4 => FloatImmediateInt,
    5 => ImmediateIntFloat,
    6 => Bool,
    7 => Char,
    // append only
});
```

Representation proof is separately tagged:

```rust
enum PortableRuntimeRepresentationProofV1 {
    Guarded(PortableRuntimeIntrinsicFastShapeV1),
    Guaranteed {
        shape: PortableRuntimeIntrinsicFastShapeV1,
        basis: PortableRuntimeRepresentationGuaranteeBasisV1,
    },
}

tagged!(PortableRuntimeRepresentationGuaranteeBasisV1 {
    0 => CanonicalDomain,
});
```

The codec must use explicit wire tags for the outer enum.

A decoded `Guaranteed` value is not trusted until admission proves both the shape and the guarantee basis.

For the first implementation, `CanonicalDomain` is the only guarantee basis: the trusted operation descriptor plus exact callable semantic domain must prove that every legal operand value has that physical shape under the runtime representation ABI.

Therefore a hostile artifact that changes `Guarded(ImmediateIntImmediateInt)` into `Guaranteed { ..., CanonicalDomain }` for canonical Int arithmetic is rejected: Int admits LargeInt.

Future producer/range/dataflow guarantees require a new stable evidence form and admission rule; compiler-only belief is insufficient.

---

## 5. Portable authority

The baseline schema admits only the authority classes that the runtime can formally validate.

For the first landing:

```rust
tagged!(PortableRuntimeIntrinsicAuthorityV1 {
    0 => ExactCallable,
});
```

Do not include `CertifiedWrapper` in the accepted wire enum until opt.runtime.source-wrapper-intrinsics's certificate row and validator exist, unless both land atomically in the same schema.

Adding a new authority class later is an executable-schema change.

---

## 6. Portable coverage

Coverage is persisted because it changes miss semantics:

```rust
tagged!(PortableRuntimeIntrinsicCoverageV1 {
    0 => FastShapeOnly,
    1 => CompleteSemanticDomain,
});
```

Admission validates that the operation descriptor actually supports the advertised coverage.

An artifact cannot claim complete-domain coverage merely to suppress fallback.

---

## 7. Portable intrinsic site

Baseline native-L1 row:

```rust
record!(PortableRuntimeIntrinsicSiteV1 {
    operation: PortableRuntimeIntrinsicOperationV1,
    callable: StableCallableRef,

    representation: PortableRuntimeRepresentationProofV1,
    authority: PortableRuntimeIntrinsicAuthorityV1,
    coverage: PortableRuntimeIntrinsicCoverageV1,

    orientation: Option<PortableBilateralOrientationV1>,

    native_anchor: Option<NativeAnchorId>,
});
```

For the first native exact-callable sites:

```text
authority     = ExactCallable
native_anchor = Some(exact typed native anchor)
```

A source-wrapper certificate is a later explicit schema product rather than an unvalidated nullable payload.

---

## 8. Why callable and native anchor are both persisted

For canonical native sites:

- `callable` proves the selected Telos declaration;
- `native_anchor` proves the exact runtime native binding;
- the anchor resolves to the complete `PrimitiveKey`, including typed arm;
- the native catalog fingerprint protects the overall declaration → runtime mapping.

Admission requires all of these identities to agree.

Selector-only matching is insufficient.

Two typed arms with the same owner/selector are not interchangeable.

---

## 9. Portable semantic pool

Add to the current semantic pool:

```rust
runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>,
```

Update all infrastructure that treats semantic-pool contents structurally:

- row-count accounting;
- per-image row limits;
- allocation-budget accounting;
- empty-pool constructors;
- canonical hashing/fingerprinting if semantic rows participate;
- encoding/decoding;
- schema compatibility conversion;
- test fixtures/builders.

The vector's order is artifact-local site identity and must be preserved through encode/decode.

---

## 10. Backward schema compatibility

Follow the repository's explicit pre-schema conversion pattern.

If V37 is the landing schema, define a pre-runtime-intrinsics semantic-pool representation equivalent to V36.

Upgrade:

```text
V36 -> current
runtime_intrinsics = []
```

Downgrade:

```text
current -> V36
allowed only when runtime_intrinsics.is_empty()
```

If non-empty, return a clear compatibility error.

Do not silently drop intrinsic proof rows.

---

## 11. Portable instruction manifest

If tags 157 and 158 remain free:

```text
157 TryRuntimeIntrinsic
158 RuntimeIntrinsic
```

The manifest classifies:

```text
TryRuntimeIntrinsic -> ConditionalBranch
RuntimeIntrinsic    -> Fallthrough
```

Add operand domain:

```text
RuntimeIntrinsicSite
```

for the `site` field.

The portable instruction contains no duplicated operation enum.

---

## 12. Structural decode is not semantic admission

A correctly decoded row may still be forged or incompatible.

Decoding establishes only:

- wire syntax;
- bounded integer representation;
- tag validity;
- row framing.

Execution safety is established only by formal admission.

No decoded intrinsic site may directly become a hot executor.

---

## 13. Capture

Primary ownership remains in the existing artifact semantic capture layer.

Capture an executable intrinsic proof into a portable site by:

1. mapping `RuntimeIntrinsicOperation` to explicit portable operation;
2. converting `CallableId` to `StableCallableRef`;
3. converting representation proof and shape;
4. converting authority;
5. converting coverage;
6. preserving bilateral orientation where present;
7. locating/capturing the exact native anchor for native sites;
8. verifying capture-time operation/native metadata consistency;
9. inserting/deduplicating according to exact proof-row equality.

No VM-local resolved executor is captured.

---

## 14. Instruction capture

Add exhaustive conversion in both directions for:

```text
Bytecode::TryRuntimeIntrinsic
  <-> PortableInstructionV1::TryRuntimeIntrinsic

Bytecode::RuntimeIntrinsic
  <-> PortableInstructionV1::RuntimeIntrinsic
```

The conversion preserves:

- site index;
- structural operand count;
- miss offset for the conditional form.

It does not embed or reconstruct operation identity.

---

## 15. Formal admission owner

Add a dedicated validation stage conceptually:

```text
validate_runtime_intrinsic_sites(...)
```

The validator runs before executable materialization.

Instruction validation may reference the already-validated semantic row or perform a two-phase strategy consistent with existing artifact validation architecture.

---

## 16. Site admission requirements

For every portable intrinsic site, admission proves all applicable conditions:

1. operation tag is known;
2. representation shape is legal for the operation;
3. `Guarded`/`Guaranteed` proof mode is legal for the site category;
4. every `Guaranteed` site carries a known guarantee basis and the trusted operation/callable descriptor independently validates that basis;
5. coverage is legal for the operation/shape;
6. stable callable exists;
7. callable is the canonical callable permitted by the runtime-intrinsic registry;
8. authority category is supported;
9. `ExactCallable` authority is valid for that callable;
10. native site has a native anchor;
11. native anchor resolves;
12. anchor resolves to the exact typed `PrimitiveKey`;
13. anchor's operation mapping agrees with the site operation;
14. callable and anchor agree on declaration/owner/side/selector/typed arm according to existing stable identity rules;
15. native catalog compatibility/fingerprint is current;
16. bilateral orientation is present only where semantically meaningful;
17. operation structural descriptor is available;
18. the exact operation/shape/coverage combination resolves to a trusted execution-lane contract permitted by the exact callable binding;
19. no persisted field asks the runtime to trust behavior not derivable from trusted descriptors.

A failure rejects the executable before execution.

---

## 17. Instruction admission requirements

For each intrinsic instruction:

### Common

- site index is in range;
- referenced site is admitted;
- `operands` equals the trusted operation structural descriptor operand count;
- stack has sufficient values on every incoming edge;
- source/provenance row is valid.

### `TryRuntimeIntrinsic`

- branch target is structurally valid;
- control-flow class is conditional;
- miss edge stack delta is zero;
- hit/fallthrough delta is `-operands + 1`;
- referenced site has a legitimate normal miss reason.

### `RuntimeIntrinsic`

- control-flow class is fallthrough;
- stack delta is `-operands + 1`;
- site does not require a normal representation miss;
- baseline architecture rejects guarded sites that would need fallback.

---

## 18. Trusted structural and execution-lane contracts are runtime-derived

The artifact does **not** persist arbitrary values for:

- `may_allocate`;
- `may_raise`;
- `may_decline`;
- `may_reenter`;
- `supports_branch_fusion`;
- `supports_input_quickening`;
- `supports_micro_run`;
- `requires_native_context`;
- operand count beyond the instruction's structural redundancy.

Operand/result counts come from the trusted operation structural descriptor.

Behavioral flags come from the trusted **exact execution-lane contract** selected by:

```text
exact callable binding
+ operation
+ representation shape
+ coverage
```

This distinction is mandatory. For example, `NumberMul + ImmediateIntImmediateInt` may allocate on overflow, while `NumberMul + FloatFloat` is nonallocating. A forged artifact cannot choose the cheaper lane flags.

---

## 19. Native catalog fingerprint

Add runtime-intrinsic native metadata to the deterministic native catalog fingerprint stream.

If the mapping changes from:

```text
PrimitiveKey K -> RuntimeIntrinsicOperation A
```

to:

```text
PrimitiveKey K -> RuntimeIntrinsicOperation B/None
```

an executable captured under the old mapping must fail compatibility/admission.

This is an additional defense, not a substitute for per-site admission.

---

## 20. Executable native ABI digest

Preserve the repository's existing native executable ABI digest checks.

RIF must not create a bypass around native compatibility merely because execution skips native activation.

The intrinsic depends on the canonical native binding's semantic identity even when it does not invoke the native ABI on a hit.

---

## 21. Materialization

After admission, materialize each site into two conceptual products:

```text
cold executable proof
hot resolved runtime site
```

Cold proof retains:

- operation;
- materialized callable identity;
- representation proof;
- authority;
- coverage;
- native key/anchor identity;
- orientation;
- diagnostic/source linkage.

Hot site retains only:

```rust
ResolvedRuntimeIntrinsic {
    executor,
    input_plan,
    flags,
}
```

The initial input plan is `Stack`.

Flags are derived from the trusted exact execution-lane contract.

---

## 22. Executor resolution

Materialization resolves:

```text
operation
+ representation shape
+ proof mode
+ coverage
```

into a compact executor.

Examples:

```text
NumberAdd
+ Guarded(ImmediateIntImmediateInt)
+ FastShapeOnly
    -> IntAddI64 guarded executor

FloatIsFinite
+ Guaranteed {
      shape: Float,
      basis: CanonicalDomain,
  }
    -> FloatIsFinite unconditional executor
```

Do not preserve a nested operation/shape decision tree for every hit if it can be resolved once.

---

## 23. No serialized runtime pointers or generations

The artifact must never contain:

- host function pointers;
- Rust vtable/function addresses;
- `ObjRef`;
- `ClassId` as process-local authority;
- VM heap handles;
- inline-cache contents;
- world generation;
- resolved method object;
- run-history counters;
- quickened operand plans.

All are runtime/materialization products where applicable.

---

## 24. Quickening is not portable state

Producer/intrinsic quickening and predicate/branch fusion occur after admission/materialization.

The artifact always remains valid without quickening.

A runtime may choose not to quicken because of:

- debugger mode;
- exact stepping;
- branch-target layout;
- profiling configuration;
- architecture-specific performance;
- unsupported execution-control conditions.

No quickening state is serialized back into the executable artifact.

---

## 25. Source-wrapper artifact extension

opt.runtime.source-wrapper-intrinsics adds a stable wrapper-certificate row in a later schema unless it lands atomically with the baseline.

The certificate must include at least:

- wrapper stable callable;
- body/semantic digest;
- delegated stable callable;
- delegated intrinsic operation;
- semantic normalization version;
- compiler normalization version.

Admission verifies the certificate before creating `CertifiedWrapper` authority.

A wrapper's AST source text is not needed at runtime once the certificate has been formally admitted.

---

## 26. Source-free acceptance

RIF is incomplete until this pipeline succeeds:

```text
source compile
  -> semantic proof
  -> executable intrinsic site
  -> artifact capture
  -> encode
  -> source unavailable
  -> decode
  -> formal admission
  -> materialization
  -> intrinsic execution
```

The source-free result must preserve:

- program result;
- errors;
- source/call-site provenance;
- intrinsic operation identity;
- guard/coverage semantics;
- fallback behavior;
- disassembly/proof metadata sufficient for diagnostics.

Source availability must not be required to reconstruct intrinsic authority.

---

## 27. Forgery tests

Artifact tests must deliberately forge/reject at least:

- unknown operation tag;
- illegal shape for operation;
- illegal `Guaranteed` proof;
- `CompleteSemanticDomain` on an operation that supports only fast-shape coverage;
- nonexistent stable callable;
- callable mapped to another intrinsic;
- missing native anchor;
- native anchor for another typed arm;
- native anchor mapped to another operation;
- invalid orientation;
- instruction operand-count mismatch;
- out-of-range intrinsic site;
- `RuntimeIntrinsic` referencing a guarded/fallback-requiring site;
- invalid miss target;
- old schema downgrade with non-empty intrinsic rows.

Each must fail before VM execution.

---

## 28. Row limits and denial-of-service bounds

Intrinsic rows participate in the artifact's normal bounded-resource model.

Admission/capture must enforce:

- total semantic row limits;
- vector length limits;
- index representability;
- bounded decoding allocation;
- no attacker-controlled recursive structure in a site row.

Runtime-intrinsic metadata is small/fixed-shape by design.

---

## 29. Equality and deduplication

Portable proof rows may be deduplicated only when every persisted field is equal.

Do not deduplicate by operation alone.

Two sites with the same executor may still require different proof rows because they differ in callable, authority, orientation, coverage, or native anchor.

Hot resolved runtime sites may be internally shared only if doing so does not lose site-specific provenance required by errors/debugging.

---

## 30. Compatibility feature detection

The image encoder must select the new executable schema when any semantic pool contains runtime-intrinsic rows.

It must select the new bytecode ABI when any prototype contains either intrinsic instruction.

Conceptually:

```text
requires_runtime_intrinsic_schema()
requires_runtime_intrinsic_bytecode_abi()
```

Names should follow existing repository conventions.

The encoder must not emit a V36/V18 header for an image that contains RIF rows/opcodes.

---

## 31. V37/V19 landing checklist

If the baseline remains V36/V18:

1. add `EXECUTABLE_SCHEMA_V37`;
2. add `PORTABLE_BYTECODE_ABI_V19`;
3. add portable operation/shape/proof/authority/coverage types;
4. add runtime-intrinsic semantic-pool vector;
5. add pre-V37 conversion;
6. add row accounting;
7. add opcode tags 157/158;
8. add `RuntimeIntrinsicSite` operand domain;
9. add capture conversion;
10. add instruction conversion;
11. add formal site admission;
12. add instruction admission/stack transfer;
13. add materialization to cold proof + hot executor;
14. include native runtime-intrinsic metadata in catalog fingerprint;
15. add codec/round-trip/forgery/source-free tests.

If the branch advances first, perform the same sequence using the next actual versions/tags.

---

## 32. Governing artifact rule

> Portable artifacts persist enough stable evidence to re-establish intrinsic authority without source, but they never persist process-local execution state and are never trusted merely because they decode.
