# Runtime intrinsic source map and implementation ownership

Status: **RATIFIED / RE-AUDITED AGAINST LIVE `feat/const-data`**  
Audit baseline: `0229db4add358d7f55e327acbcaeeb96d3d9d559`

This file maps the ratified runtime-intrinsics architecture onto the current repository. It is intentionally concrete: implementers should be able to start from the paths and symbols here without rediscovering ownership.

Where source moves after this audit, preserve the ownership boundary rather than the exact filename.

---

## 1. Current compatibility/runtime baseline

At the audited branch baseline:

```text
Bytecode::VARIANTS             = 156
highest portable opcode tag    = 156
portable bytecode ABI          = V18
latest executable schema       = V36
size_of::<Bytecode>()          = 8 bytes
```

If unchanged when the first RIF bytecodes land, the expected next values are:

```text
portable tags                  = 157 / 158
portable bytecode ABI          = V19
executable schema              = V37
```

These are **conditional landing-time reservations**. Re-read the live constants/manifest immediately before implementation.

---

# 2. Common runtime-intrinsic vocabulary

## `telos-common/src/runtime_intrinsic.rs`

New VM-independent module.

Owns stable/common concepts such as:

```text
RuntimeIntrinsicOperation
RuntimeIntrinsicFastShape
RuntimeRepresentationProof
RuntimeIntrinsicCoverage
RuntimeIntrinsicOperationDescriptor
RuntimeIntrinsicExecutionLaneContract
RuntimeIntrinsicTotality
```

Rules:

- no `ObjRef`;
- no runtime `ClassId`;
- no selector strings as operation identity;
- no host function pointers;
- no world generations;
- no executable cache state.

This layer describes canonical operation meaning and trusted behavioral contracts.

---

# 3. Native declaration metadata

## `telos-native-meta/src/primitive.rs`

Current relevant symbols:

```rust
pub enum NativeIntrinsicId
pub struct PrimitiveKey
pub struct PrimitiveSurfaceSpec
```

Current `PrimitiveSurfaceSpec` has:

```rust
pub intrinsic: Option<NativeIntrinsicId>,
```

Add separately:

```rust
pub runtime_intrinsic: Option<RuntimeIntrinsicOperation>,
```

Do not reuse `NativeIntrinsicId`.

`PrimitiveKey` already carries exact typed-arm identity:

```text
owner
side
selector
arm
```

RIF must preserve the complete key.

### Manual initializers to update

Current manually constructed `PrimitiveSurfaceSpec` test/support rows include at least:

```text
telos-core/src/native/install.rs
telos-core/src/native/verify.rs
```

Search the full workspace before landing because exhaustive/manual initializers may grow.

---

## `telos-native-macros/src/lib.rs`

Current primitive macro already parses native metadata such as `intrinsic = ...`.

Add independent syntax:

```text
runtime_intrinsic = NumberMul
```

Requirements:

- parse known common operation identifiers;
- emit `PrimitiveSurfaceSpec.runtime_intrinsic`;
- reject unknown operation names at macro expansion;
- do not infer operation from selector.

---

## `telos-native-surface-gen/src/main.rs`

The standalone generator owns source scanning for native declarations.

Add the same runtime-intrinsic metadata path as the proc macro.

Important current constraint: the generator scans concrete `syn::Item::Fn` declarations and does not expand arbitrary macro-generated primitive functions. Keep RIF metadata attached to declarations visible to this generator.

Regenerate/check:

```text
telos-native-surface/src/generated.rs
```

through the repository's canonical generator command.

---

## `telos-native-surface/src/lib.rs`

Current relevant symbols:

```text
NativeSurfaceRecord
NativeSurfaceCatalog
NativeSurfaceRecord::intrinsic
catalog_fingerprint_for
validate_intrinsic_expectations
validate_native_surface_catalog
```

Add:

```rust
NativeSurfaceRecord::runtime_intrinsic()
```

and runtime-intrinsic validation separate from `validate_intrinsic_expectations`.

### Catalog fingerprint

`catalog_fingerprint_for` currently hashes the rich native row.

Add `runtime_intrinsic` to the deterministic byte stream.

Required compatibility invariant:

```text
same PrimitiveKey/signature
but changed runtime_intrinsic mapping
=> different catalog fingerprint
```

---

# 4. Canonical semantic registry and authority

## New semantic module

Recommended:

```text
telos-semantic/src/runtime_intrinsic.rs
```

Owns:

```text
RuntimeIntrinsicBinding
canonical exact-callable -> operation registry
legal operation/shape combinations
trusted totality/coverage capabilities
canonical native PrimitiveKey relationship
```

The registry is built from canonical native surface metadata rather than a compiler/VM selector table.

---

## Bilateral proof inputs

### `telos-semantic/src/bilateral.rs`

Current relevant semantic products include:

```text
CandidateBinding::{Exact, Virtual}
EntryEvidence
ResultEvidence
DeclineEvidence
OrientationPlan
BilateralDispatchPlan
```

opt.proof.runtime-intrinsic-identity-and-proof consumes these products.

Do not weaken bilateral semantics to make more sites intrinsic-eligible.

If an additional proof is genuinely required, add a narrow explicit product rather than interpreting absence/conservative evidence optimistically.

---

# 5. Semantic-to-compiler projection

## `telos-core/src/modules/semantic_lowering.rs`

Current important identities:

```rust
pub enum LoweringSiteKind {
    ...
    ConditionalInvoke,
    AlternateConditionalInvoke,
    ...
    ResolvedInvoke,
}

pub struct LoweringSite {
    pub source: SourceId,
    pub range: SourceRange,
    pub kind: LoweringSiteKind,
    pub interpolation_site: Option<InterpolationSiteId>,
}

pub enum CallEnvironmentSite {
    SourceRange(SourceRange),
    Interpolation(InterpolationSiteId),
}

pub enum BilateralOrientation {
    Direct,
    Reflected,
}
```

Current `ModuleLoweringSemantics` already carries:

```text
bilateral_plans: BTreeMap<SourceRange, Arc<BilateralDispatchPlan>>
conditional_invocations: BTreeMap<LoweringSite, ConditionalInvocationSpec>
resolved_invocations: BTreeMap<LoweringSite, ResolvedInvocationSpec>
send_sites: BTreeMap<CallEnvironmentSite, ExecutableSendSite>
bilateral_send_sites:
    BTreeMap<(CallEnvironmentSite, BilateralOrientation), ExecutableSendSite>
```

This confirms the ratified RIF site identity should be rich.

Add conceptually:

```rust
pub struct RuntimeIntrinsicSiteKey {
    pub site: LoweringSite,
    pub orientation: Option<BilateralOrientation>,
}

pub runtime_intrinsics:
    BTreeMap<RuntimeIntrinsicSiteKey, RuntimeIntrinsicLoweringSpec>,
```

### Ordinary exact calls

Use the already-established exact expression identity, normally the same `LoweringSite`/kind used for the relevant `resolved_invocations` row.

Do not key ordinary RIF publication by selector or plain range.

### Bilateral calls

Preserve:

```text
expression site identity
+ Direct/Reflected orientation
```

without changing existing `bilateral_plans` keying.

### Interpolation

`LoweringSite.interpolation_site` exists specifically to disambiguate generated getters sharing public ranges. Preserve it.

---

## Projection owner

The large semantic snapshot -> `ModuleLoweringSemantics` projection in this file currently collects:

```text
bilateral_plans
conditional_invocations
resolved_invocations
send_sites
bilateral_send_sites
...
```

Add RIF eligibility projection here.

The AST compiler consumes the resulting row; it does not reconstruct semantic authority.

---

# 6. Compiler: current bilateral lowering

## `telos-core/src/compiler/lib/expr.rs`

Current relevant symbols:

```text
Compiler::compile_bilateral_binary
Compiler::emit_bilateral_candidate
Compiler::reserve_pack_scratch
Compiler::release_pack_scratch_from
Compiler::emit_release_scratch_range
```

Current `compile_bilateral_binary` begins:

```text
reserve left scratch
compile lhs
SetLocal(left)
Pop

reserve right scratch
compile rhs
SetLocal(right)
Pop
...
```

then the one-candidate path reloads:

```text
GetLocal(receiver)
GetLocal(argument)
emit_bilateral_candidate(...)
```

### opt.bytecode.scratch-free-hot-lowering required restructuring

The intrinsic is **not** inserted after those `GetLocal` instructions.

The hot path becomes:

```text
compile lhs
compile rhs
TryRuntimeIntrinsic miss -> deferred cold fallback
hot continuation
```

All ordinary scratch preservation belongs to the cold block.

---

# 7. Compiler: normal scratch helpers versus deferred cold scratch

## `Compiler::reserve_pack_scratch`

Current implementation:

```text
fresh_scratch_symbol
-> add_local
-> increments num_locals/max_slots
-> emit ReserveScratchLocal
```

## `Compiler::release_pack_scratch_from`

Current implementation:

```text
emit ReleaseScratchLocal
-> truncate compiler locals
-> decrement num_locals
```

### Critical RIF rule

**Deferred cold blocks must not call these ordinary lexical scratch helpers during function finalization.**

Why:

- they mutate the compiler's live lexical `locals`/`num_locals`;
- the cold block is emitted later, after the original lexical site has been left;
- ambient compiler scope at finalization is not the source site's scope.

opt.bytecode.scratch-free-hot-lowering needs a separate low-level deferred scratch emitter.

Conceptually:

```rust
fn emit_deferred_scratch_reserve(
    &mut self,
    base_slot: u16,
    count: u16,
    range: SourceRange,
)
```

It must:

- emit `ReserveScratchLocal` for the historical slot IDs;
- update maximum referenced local-slot metadata;
- **not** push compiler lexical `Local` rows;
- **not** change current `num_locals`;
- **not** append user/debug local names unless the runtime/debugger explicitly requires synthetic names.

Cold release similarly emits raw `ReleaseScratchLocal` instructions without mutating current lexical scope state.

---

# 8. Per-function compiler state

## `telos-core/src/compiler/lib/state.rs`

Current `FunctionState` owns:

```rust
chunk: Chunk
locals: Vec<Local>
scope_depth: usize
num_locals: usize
max_slots: usize
upvalues: Vec<UpvalueDescriptor>
...
active_virtual_products
case_witness_scopes
product_plan
```

opt.bytecode.scratch-free-hot-lowering should place deferred fallback records on the per-function state or an equivalent per-function compiler-owned structure.

Recommended addition:

```text
deferred_runtime_intrinsic_fallbacks
```

Each record captures the original site's runtime local depth and rejoin/semantic information.

### Historical local depth

Capture:

```text
active_local_depth = FunctionState.num_locals
```

at the original intrinsic site, with checked conversion to the instruction slot width.

This is the runtime frame-local count that the cold `ReserveScratchLocal` indices must reproduce.

### `max_slots`

Current `max_slots` is the peak local-slot count recorded on the resulting `Callable`.

Deferred scratch must ensure:

```text
max_slots >= active_local_depth + deferred_scratch_count
```

even though those scratch slots are not ordinary lexical locals on the hot path.

Add a dedicated helper for “record maximum referenced dynamic scratch slot” rather than fabricating live lexical locals.

---

# 9. Compiler scope ownership

## `telos-core/src/compiler/lib/scope.rs`

Current relevant code:

```text
add_local
end_scope / end_scope_inner
max_slots update
ReleaseScratchLocal handling for released lexical scopes
fresh_scratch_symbol
```

RIF deferred scratch must not interfere with:

- lexical local vector invariants;
- scope-depth suffix assumptions;
- captured-local closing;
- synthetic scratch naming used by ordinary compiler features.

Tests must cover nested scopes and captured upvalues.

---

# 10. Function finalization ordering

## `telos-core/src/compiler/lib/mod.rs`

Current function/module finalization has multiple paths that broadly do:

```text
emit terminal Return
...
capture max_slots
pop FunctionState
Chunk::fuse_superinstructions()
construct Callable
```

opt.bytecode.scratch-free-hot-lowering needs a centralized or consistently invoked:

```text
flush_deferred_runtime_intrinsic_fallbacks()
```

at this point:

```text
normal terminal Return emitted
        ↓
flush deferred cold blocks
        ↓
freeze/capture final max_slots
        ↓
pop FunctionState
        ↓
post-emission fusion
        ↓
construct Callable
```

Every callable-finalization path must obey this ordering.

Do not flush cold blocks after `FunctionState` has been popped.

Do not run producer/fusion transforms before cold blocks and branch targets are complete.

---

# 11. In-memory executable semantics

## `telos-core/src/chunk.rs`

Current:

```rust
pub struct ExecutableSemanticPool
```

with many typed semantic side tables.

RIF adds the **cold proof** table:

```text
ExecutableRuntimeIntrinsicProof
ExecutableSemanticPool.runtime_intrinsic_proofs
```

with checked add/get helpers.

Do not call this table the hot execution cache.

The ratified architecture separately materializes compact:

```text
ResolvedRuntimeIntrinsic
```

records.

The exact resolved-table owner may be:

- a parallel immutable table associated with the chunk/semantic pool; or
- another executable runtime table reachable by site index.

The invariant is more important than the container:

> the successful VM path reaches a compact executor/input plan without rereading callable/native/proof metadata.

---

# 12. Post-emission fusion and branch-target inventory

## `Chunk::fuse_superinstructions()`

Current behavior:

- recognizes adjacent `GetLocal|Constant -> Invoke`;
- rewrites the first instruction in place;
- leaves the old `Invoke` as dead code;
- does not relayout the chunk;
- uses `Chunk::branch_targets()` to avoid skipping an independently reachable instruction.

This is the correct general precedent for opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion runtime-local/in-place transformations.

## Current correctness gap: `Chunk::branch_targets()`

The audited implementation currently recognizes only:

```text
Jump
JumpIfFalse
JumpIfNone
Loop
GuardBool
GuardBlock
```

but live `Bytecode` also contains control-transfer operands such as:

```text
TryInvokeExact.missing_offset
JumpIfUnsupported
ArmBilateralCandidate.decline_offset
```

and RIF will add:

```text
TryRuntimeIntrinsic.miss_offset
```

The portable opcode manifest already classifies the existing forms as conditional branches.

Therefore opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion must **not** reuse `branch_targets()` unchanged.

opt.bytecode.cfg-transform-safety owns centralizing/completing the in-memory branch inventory and transformation safety barrier before dispatch-eliding quickening/fusion is enabled.

---

# 13. Bytecode

## `telos-core/src/bytecode.rs`

Current relevant instructions include:

```text
TryInvokeExact
JumpIfUnsupported
ArmBilateralCandidate
DisarmBilateralCandidate
BilateralPreferReflected
ReserveScratchLocal
ReleaseScratchLocal
Same
RuntimeTypeOp
InvokeConditional
InvokeSpecialized
InvokeTraitSelected
```

Add:

```rust
TryRuntimeIntrinsic {
    site: u16,
    operands: u8,
    miss_offset: i32,
}

RuntimeIntrinsic {
    site: u16,
    operands: u8,
}
```

Update:

- `BYTECODE_NAMES`;
- dense index mapping;
- `Bytecode::VARIANTS`;
- exhaustive matches;
- disassembly;
- opcode/perf histograms.

Preserve the 8-byte enum size assertion.

---

# 14. Value representation guard owner

## `telos-core/src/value/repr.rs`

Current `Value` is an explicit 16-byte tagged representation with tag/depth metadata.

Existing helpers such as `is_int()`/ `as_int()` are semantic-safe but may compile to repeated checks.

opt.bytecode.bytecode-and-vm-execution may add narrowly scoped representation helpers for common guarded pairs, conceptually:

```text
raw immediate Int pair?
raw Float pair?
raw Bool?
raw Char?
```

Requirements:

- keep tag/depth layout knowledge in the value-representation module;
- do not duplicate masks in every VM executor;
- no `Value::class()` for scalar RIF guards;
- verify generated release assembly rather than assuming source helper shape.

---

# 15. Representation-proof propagation

There is currently no general RIF representation-analysis owner.

`RuntimeRepresentationProof::Guaranteed` therefore requires explicit follow-on work rather than operation-local assumptions.

opt.proof.guaranteed-representation-proofs owns the first formally admissible guarantee basis:

```text
CanonicalDomain
```

The trusted exact callable/operation semantic domain and current runtime representation ABI must prove that every legal value has the requested physical shape.

Initial owners are therefore the runtime-intrinsic semantic/domain descriptor and semantic lowering projection, not a new general dataflow engine.

Static Int is explicitly not canonical-immediate because LargeInt is legal.

Compiler-local constant/range/dataflow guarantees are deferred until a separate stable certificate/evidence format exists that artifact admission can independently verify.

Until opt.proof.guaranteed-representation-proofs proves `CanonicalDomain`, emit `Guarded`.

---

# 16. VM dispatch

## `telos-core/src/vm/dispatch.rs`

Current `run_until_inner` services before every opcode:

```rust
self.check_execution_control()?;
self.service_gc_safepoint();

let frame = *self.frames.last().unwrap();
...
```

RIF opcode arms must stay microscopic.

Recommended new focused owner:

```text
telos-core/src/vm/runtime_intrinsic.rs
```

The main loop calls out to helpers.

### Execution-control consequence

opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion physically skip producer/branch opcodes when quickened/fused.

That also skips their ordinary main-loop:

```text
check_execution_control
service_gc_safepoint
```

boundaries.

Therefore dispatch-eliding transforms require the shared execution-control batching legality established by opt.runtime.safepoint-polling-fast-path, or must remain disabled in modes where exact per-op service/stepping semantics are required.

This is a correctness dependency, not merely a performance note.

---

# 17. Existing generic/native activation baseline

## `telos-core/src/vm/send.rs`

Current generic/exact activation machinery includes:

- receiver-index calculation;
- method/native activation;
- `NativeMethodContext`;
- invocation layouts/views;
- checked result handling;
- runtime type/conformance environments;
- source frame construction;
- result delivery.

RIF does not call these paths on a successful authorized hit.

Keep this file as the fallback/oracle path.

Do not move a shortened copy of native activation into `vm/runtime_intrinsic.rs`.

---

# 18. GC/safepoint owner

## `telos-core/src/vm/gc.rs`

Current:

```rust
VM::service_gc_safepoint()
```

runs only at the dispatch-loop boundary and polls reactor ingress before checking the GC latch.

RIF baseline execution remains one normal opcode and therefore one existing safe boundary.

Allocating intrinsic kernels keep all live operands rooted until result publication.

Micro-runs/dispatch batching are deferred until opt.runtime.safepoint-polling-fast-path provides an explicit legal service cadence.

---

# 19. Canonical Number kernels

## `telos-core/src/primitive/number.rs`

Current relevant functions include:

```text
number_add
number_sub
number_mul
number_div
number_floor_div
number_mod
number_compare
number_negate
cooperative_pair
apply_int_kernel
```

opt.runtime.numeric-int-float-fast-paths factors:

```text
int_mul_i64_kernel
int_add_i64_kernel
int_sub_i64_kernel
comparison helpers
i128 result normalization
```

The ordinary primitive and intrinsic executor call the same semantic helper.

RIF never calls `number_mul` merely as a shortened native invocation because that retains cooperative/native classification work.

---

## `telos-core/src/primitive/int.rs`

Later bit kernels.

## `telos-core/src/primitive/float.rs`

Float arithmetic/predicate helpers where currently owned.

## `telos-core/src/primitive/math.rs`

Later transcendental/module-function candidates only if profiling justifies them.

---

# 20. Structural kernel owners

Expected current primitive modules include:

```text
telos-core/src/primitive/string.rs
telos-core/src/primitive/list.rs
telos-core/src/primitive/array.rs
telos-core/src/primitive/slice.rs
telos-core/src/primitive/vector.rs
telos-core/src/primitive/tuple.rs
telos-core/src/primitive/bytes.rs
```

opt.data.structural-stdlib-fast-paths factors storage-semantic helpers close to these owners.

Do not put bounds/index/string algorithms into VM dispatch.

---

# 21. Option representation

## `telos-core/src/value/option.rs` and related `Value` helpers

Current Some wrapping uses value metadata rather than a heap Option object.

opt.runtime.immediate-value-fast-paths/opt.data.structural-stdlib-fast-paths must reuse canonical Some-depth operations.

No Option-specific heap allocation for indexed read results.

---

# 22. Portable bytecode ABI

## `telos-compiler-artifact/src/executable/instruction.rs`

Current live manifest:

```text
max tag = 156
tag 74  = TryInvokeExact            (ConditionalBranch)
tag 75  = JumpIfUnsupported         (ConditionalBranch)
tag 135 = ArmBilateralCandidate     (ConditionalBranch)
tag 156 = InvokeCaseTraitRequirement
```

The manifest generates:

- portable instruction enum;
- operand visitation;
- control-flow class.

If still free at landing:

```text
157 => TryRuntimeIntrinsic
158 => RuntimeIntrinsic
```

Add:

```text
OperandDomainV1::RuntimeIntrinsicSite
```

and update:

- manifest variant-count tests;
- conditional-branch expectation tests;
- relocation/validation requirements.

---

# 23. Portable executable compatibility

## `telos-compiler-artifact/src/executable/mod.rs`

Current:

```text
EXECUTABLE_SCHEMA_V36
PORTABLE_BYTECODE_ABI_V18
```

Add next versions from live HEAD.

---

## `telos-compiler-artifact/src/executable/image.rs`

Current code owns:

- `requires_executable_schema_v36()` and earlier feature gates;
- schema ↔ portable ABI compatibility;
- decoded schema allow-list;
- semantic-pool row accounting;
- executable structural limits.

opt.artifact.artifact-validation-and-parity must update all of these.

If V37/V19 remain next:

- allow V37 decode;
- pair V37 with V19;
- require V37 when runtime-intrinsic semantic rows exist;
- require V19 when RIF instructions exist;
- add RIF rows to `PortableSemanticPoolV1::row_count()`.

Do not add only the constants and forget the image compatibility ladder.

---

## `telos-compiler-artifact/src/executable/compatibility.rs`

Update current-version constructors/checks according to the repository's compatibility model.

Inspect exact live ownership before editing; do not duplicate policy already centralized in `image.rs`.

---

# 24. Portable semantic pool

## `telos-compiler-artifact/src/executable/semantic.rs`

Current:

```rust
PortableSemanticPoolV1
```

has a long explicit schema-conversion ladder.

Add:

```text
PortableRuntimeIntrinsicOperationV1
PortableRuntimeIntrinsicFastShapeV1
PortableRuntimeRepresentationProofV1
PortableRuntimeIntrinsicAuthorityV1
PortableRuntimeIntrinsicCoverageV1
PortableRuntimeIntrinsicSiteV1

PortableSemanticPoolV1.runtime_intrinsics
```

Add a pre-next-schema semantic-pool form representing the current V36 layout.

Upgrade fills RIF rows empty.

Downgrade rejects nonempty RIF rows.

Do not call the new compatibility type “pre-V33”; V33 is already historical.

---

# 25. Artifact instruction conversion

## `telos-core/src/artifact/instruction.rs`

Current `portable_from_chunk_instruction` exhaustively matches `Bytecode`, and the reverse materialization match is also exhaustive.

This creates an important buildability seam:

> Adding RIF bytecode variants cannot cleanly land as a compiling independent change while artifact conversion remains unaware of them.

Therefore the bytecode/executable-pool surface portion of opt.bytecode.bytecode-and-vm-execution should land atomically with the corresponding opt.artifact.artifact-validation-and-parity artifact plumbing, or an explicitly fail-closed temporary conversion must be added in the same commit.

Recommended PR grouping is documented in the ticket index.

---

# 26. Artifact semantic capture

## `telos-core/src/artifact/semantic.rs`

Current code intentionally destructures/handles `ExecutableSemanticPool` exhaustively.

Add the RIF cold proof table explicitly.

Capture:

- operation;
- stable callable;
- representation proof;
- authority;
- coverage;
- orientation;
- exact native anchor.

Do not weaken exhaustive destructuring with `..`.

### Exact native anchor

Existing executable image capture builds an exact native anchor map keyed by `PrimitiveKey`.

For native RIF:

```text
semantic exact PrimitiveKey
-> native_anchor_by_key
-> PortableRuntimeIntrinsicSiteV1.native_anchor
```

Admission later resolves the anchor and checks the full key including typed `arm`.

---

# 27. Artifact semantic materialization

## `telos-core/src/artifact/semantic_materialize.rs`

Add:

```text
portable RIF site
-> ExecutableRuntimeIntrinsicProof
-> ResolvedRuntimeIntrinsic
```

after formal validation.

No host pointer, object handle, or generation is deserialized.

If the resolved table is not stored directly in `ExecutableSemanticPool`, initialize its owning runtime structure here or in the immediate executable materialization stage.

---

# 28. Artifact validation

## `telos-core/src/artifact/validate.rs`

Current relevant infrastructure:

```text
StackTransfer::Conditional
relative jump validation
semantic operand table lengths
formal stable callable/declaration sets
native ABI validation
bilateral probe validation
```

Add:

```text
validate_runtime_intrinsic_sites(...)
OperandDomainV1::RuntimeIntrinsicSite table length
TryRuntimeIntrinsic asymmetric stack transfer
RuntimeIntrinsic linear stack transfer
operation/shape/proof/coverage validation
stable callable + native anchor consistency
```

`semantic_operand_table_len` is exhaustive over `OperandDomainV1`; update it when adding `RuntimeIntrinsicSite`.

Hostile artifact tests belong here or in the existing artifact validation test modules.

---

# 29. Disassembly and observability

## `telos-core/src/disasm.rs`

Render:

```text
site
operation
representation proof
coverage
operand count
miss offset
```

using cold proof metadata.

Disassembly may be descriptive; hot execution must remain compact.

---

# 30. Runtime counters

Reuse the runtime optimization/observability feature-gating pattern.

Required logical families include:

```text
attempts
fast hits
semantic slow-lane hits
representation misses
generic fallbacks
overflow promotions
allocations
wrapper elisions
quickened sites
branch fusions
```

No unconditional atomics/logging in the release hot path.

---

# 31. Post-emission transform safety owner — opt.bytecode.cfg-transform-safety

Primary live owner:

```text
telos-core/src/chunk.rs
Chunk::branch_targets
Chunk::fuse_superinstructions
```

opt.bytecode.cfg-transform-safety must establish a complete branch-target/control-flow inventory before opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion can physically skip logical bytecodes.

It should include all in-memory relative control transfers, including RIF's new conditional instruction.

This is a correctness substrate, not a performance enhancement.

---

# 32. Guaranteed representation owner — opt.proof.guaranteed-representation-proofs

Expected owners for the first slice:

```text
telos-common / runtime-intrinsic trusted domain descriptor
telos-semantic runtime-intrinsic registry/domain metadata
telos-core/src/modules/semantic_lowering.rs
artifact admission/materialization
```

opt.proof.guaranteed-representation-proofs is responsible for proving physical representation from a source-free-verifiable canonical domain, not from semantic type spelling alone.

A future range/dataflow guarantee needs its own source map and formal evidence model rather than being silently added to the first `CanonicalDomain` basis.

First implementation should be conservative and reuse existing facts rather than create a general SSA compiler.

---

# 33. Quickening and fusion ownership

## opt.bytecode.runtime-input-quickening

Likely extends:

```text
Chunk post-emission/materialization machinery
ResolvedRuntimeIntrinsic.input_plan
```

but must depend on:

- complete CFG/branch-target safety from opt.bytecode.cfg-transform-safety;
- execution-control batching legality from opt.runtime.safepoint-polling-fast-path before physically skipping dispatch boundaries.

## opt.bytecode.predicate-branch-fusion

Uses the same safety prerequisites for predicate + branch fusion.

Do not implement either as portable opcode proliferation.

---

# 34. Compiler finalization tests

Add focused tests around:

```text
telos-core/tests/core/language/compiler/lowering.rs
```

or a dedicated RIF lowering module.

Required structural fixtures include:

- one-candidate direct bilateral;
- one-candidate reflected bilateral;
- multiple RIF sites in one function;
- nested lexical scopes;
- captured upvalues;
- cold miss followed by hot hit;
- world mutation during operand evaluation;
- later locals after the intrinsic site;
- source-free loaded equivalent.

---

# 35. Artifact tests

Expected areas include:

```text
telos-compiler-artifact/tests/executable_image_codec_test.rs
telos-core/src/artifact/validate.rs unit tests
source-free executable integration tests
```

Add:

- next-schema codec round trip;
- old schema empty-RIF upgrade;
- downgrade rejection;
- each hostile site field mutation;
- instruction site/count/branch mutation;
- native anchor mutation.

---

# 36. Kernel tests and benchmarks

Numeric:

```text
telos-core primitive numeric tests
runtime intrinsic VM tests
Ecom fiscal/pricing workloads
```

Structural:

- collection/string primitive tests;
- allocation counters;
- source/artifact parity.

Performance must separate:

```text
instrumented structural build
counter-free release timing build
```

and control for interpreter-layout movement when adding opcode arms.

---

# 37. Ticket-to-source ownership summary

| Ticket | Primary current source owners |
|---|---|
| opt.proof.runtime-intrinsic-identity-and-proof | `telos-common`, native meta/macros/surface/gen, `telos-semantic`, `modules/semantic_lowering.rs` |
| opt.bytecode.bytecode-and-vm-execution | `chunk.rs`, `bytecode.rs`, `value/repr.rs`, `vm/runtime_intrinsic.rs`, `vm/dispatch.rs` |
| opt.runtime.numeric-int-float-fast-paths | `primitive/number.rs`, `primitive/float.rs`, resolved executor registry |
| opt.runtime.immediate-value-fast-paths | value/Option/Char/Bool canonical helpers + selected-call RIF |
| opt.data.structural-stdlib-fast-paths | String/collection primitive/storage modules |
| opt.runtime.source-wrapper-intrinsics | semantic wrapper certification + artifact semantic rows |
| opt.runtime.protocol-kernel-specialization | conformance/witness materialization + Map/Set/iterator owners |
| opt.artifact.artifact-validation-and-parity | compiler-artifact executable modules + core artifact capture/validate/materialize |
| opt.bytecode.scratch-free-hot-lowering | `compiler/lib/expr.rs`, `state.rs`, `scope.rs`, `mod.rs` finalization |
| opt.call.selected-call-intrinsic-lowering | resolved/conditional invocation lowering + common compiler call emission |
| opt.bytecode.runtime-input-quickening | post-emission/materialized input plan; requires opt.bytecode.cfg-transform-safety/opt.runtime.safepoint-polling-fast-path |
| opt.bytecode.predicate-branch-fusion | post-emission predicate/branch plan; requires opt.bytecode.cfg-transform-safety/opt.runtime.safepoint-polling-fast-path |
| opt.runtime.complete-domain-largeint-lanes | Number/LargeInt representation + canonical BigInt helpers |
| opt.runtime.intrinsic-micro-runs | VM execution-control-aware runtime run planner; post opt.runtime.safepoint-polling-fast-path |
| opt.bytecode.cfg-transform-safety | `chunk.rs` branch inventory / transformation safety |
| opt.proof.guaranteed-representation-proofs | representation-fact publication/propagation and unconditional lowering |

---

# 38. Governing implementation rule

> Keep semantic authority in semantic products, physical representation facts in explicit representation proofs, portable artifacts stable and hostile by default, compiler cold fallback state separate from lexical locals, and the VM hot path reduced to the smallest resolved representation/kernel execution that Telos semantics allow.
