> **Historical implementation contract.** The source promotion and focused
> execution evidence are recorded in the [Ecom certification record](ecom-runtime-certification.md)
> and the [December 21 checkpoint](../../../integration/checkpoints/2026-12-21-consolidation-closure.md).
> Use the certification record for remaining executable, hostile, source-denied
> and release gates. The steps below describe the earlier source work.

# Luna Patch-Grade Implementation Plan — Patch 2: Executable Case Authority and Operand Provenance

**Repository:** `telos-lang/telos`  
**Branch:** `feat/const-data`  
**Audited GitHub HEAD:** `7633aed0b02751e8645f6ce86c323e309b3857ce` (`feat(artifact): preserve labeled Pack projections`)  
**Date:** 2026-12-03  
**Status:** Implementation plan; no source changes or test execution performed.  
**Dependency:** Patch 1 must land and pass its semantic authority gates before capture can be enabled.  
**Scope:** Patch 2 only. Patch 3 runtime environment completion is excluded.

## 1. Mission and acceptance contract

Make `InvokeCaseTraitRequirement` portable **only** when a source-free validator can establish exact semantic operation identity, correct trait witness selection, and provenance of both ordered operands from the same live opened case subject. This is not a new opcode project. Existing bytecode and VM dispatch should remain intact. The current blanket capture rejection protects a real missing proof; remove it only after installing the replacement proof.

The required proposition is:

```text
validated semantic owner C and operation E
  → certificate (match M, arm A, variant V, constructor binder P,
                 trait T, requirement Q, evidence slot S, operands L/R)
  → exact prototype and instruction I
  → actual current witness-bearing case object W
  → receiver derived from L and argument derived from R
  → both operands carry the same opened subject (W,P)
  → existing VM may invoke Q via W's evidence slot S
```

The verifier authenticates consistency relative to the validated semantic world and existing artifact producer/loader trust model. A side table is not a cryptographic signature. Do not advertise protection against arbitrary coordinated replacement of the entire trusted semantic program or general malicious callee bytecode if the existing trust model does not establish that protection. In particular, a signature-only transfer requires an existing trusted typed-call execution contract; see §12.

## 2. Evidence status and preflight

GitHub branch lookup confirmed the head above; semantic world still reports V47, and `CaseTraitDispatch` remains in its pre-Patch-1 form. Patch 1 is not landed. Proposed field names below are contracts rather than assertions of existing definitions. No local compiler, emitted disassembly, test logs, or working tree were available for this audit. Source-derived instruction sequences below are not measured disassembly. The implementer must obtain the latter before choosing the final call transfer whitelist.

Run in the intended local worktree:

```sh
git status --short
git branch --show-current
git rev-parse HEAD
git fetch origin feat/const-data
git log -5 --oneline origin/feat/const-data
rg -n 'CaseTraitDispatch|case_trait_dispatches|SEMANTIC_WORLD_SCHEMA_CURRENT' telos-semantic telos-compiler-artifact
rg -n 'EXECUTABLE_SCHEMA_V30|PORTABLE_BYTECODE_ABI_V18|requires_executable_schema_v30' .
rg -n 'InvokeCaseTraitRequirement|validate_case_trait_sites|validate_case_witness_control_flow' telos-core telos-compiler-artifact
```

Do not reset a dirty worktree. Record the actual Patch-1 SHA, schema, certificate fields, imported analysis owner, call specialization availability, ordinal mapping, and tests. Run the Patch-1 roundtrip and corruption tests, then confirm its existing negative capture test still passes. If Patch 1 has not landed, do not implement the guard removal; only independent verifier scaffolding may proceed. Do not manufacture certificates from ranges or from runtime metadata.

### 2.1 Scope and coordination

Use one implementer. If subagents are available, use at most two concurrent read-only explorers: one on canonical semantic identities/portable wire and one on bytecode/call execution. Request precise file/symbol/line anchors, actual disassembly, and uncertainties; do not delegate overlapping edits. The implementer owns the schema, the complete end-to-end admission path, and all gates. Do not assume a particular model selector is available.

## 3. Verified source map at the pinned head

All paths are repository-relative; line numbers are anchors at the audited SHA, not instructions to edit fixed line numbers. Links are immutable GitHub blob links. The implementation must refresh them after Patch 1.

| File | Symbol / anchor | Finding and required action |
|---|---|---|
| `telos-semantic/src/checker/analysis.rs:67,105,120` | `CaseTraitDispatch`, `ExpressionAnalysis.case_trait_dispatch`, `binding_read` | Native case authority and binding reads exist. Consume landed Patch-1 certificate. |
| `telos-semantic/src/checker/expression.rs:6807,7485` | `case_ordering_requirement`, binary expression synthesis | Checker is issuer; verify exact supported operators including Eq/NotEq before defining executable profile. |
| `telos-semantic/src/artifact/export.rs:2288,2308,2576,2877` | `CallableAnalysisOrdinalMap`, `new`, binding row ordinal | Canonical expression/binding relocation is private exporter machinery; expose/reuse a narrow shared projection, never cast native IDs. |
| `telos-compiler-artifact/src/semantic/world.rs:4856` | `SEMANTIC_WORLD_SCHEMA_CURRENT` | V47 at baseline; Patch 1 prerequisite nominally V48. |
| `telos-compiler-artifact/src/semantic/world/proof.rs:57,253,487,499,505,624` | `CallableLocalTypeV1`, `CallableCaseInstantiationV1`, `CallableVariantCandidateV1`, `CallableFieldPatternV1`, `CallablePatternBindingV1`, `validate_callable_proofs` | Reuse exact payload types, child binding identity, rigid origins and match proof graph. |
| `telos-core/src/modules/semantic_lowering.rs:674,692,2027,3143,3451` | `ExecutableMatchArm`, `CaseTraitInvocationSpec`, `case_trait_invocations`, `project_case_trait_invocations` | Currently range-keyed, drops exact semantic identities. Extend projection. |
| `telos-core/src/compiler/lib/expr.rs:68,86,790–800` | call environment attachment, case binary emission | Existing instruction-indexed attachments and left-then-right compilation. |
| `telos-core/src/compiler/lib/match_expr.rs:40,97–150` | materialized match path and `case_witness_scopes` | Scrutinee stored once; arm bindings committed before branch compilation. |
| `telos-core/src/compiler/lib/patterns.rs:11,85–166,240–340` | `PatternExecutionFrame`, `setup_pattern_frame`, `commit_pattern_frame`, `emit_executable_pattern_at_depth` | Numeric binding indices map to stage/visible slots; variant field extraction emits GetLocal/GetVariantPayload/SetLocal/Pop. |
| `telos-core/src/compiler/lib/scope.rs` | name/local resolution | Trace `GetLocal` and exact binding-read attachment; existing name resolution is not authority. |
| `telos-core/src/chunk.rs:789,819,858,874` | `Chunk`, `resolved_call_environments`, registration helper | Model for new instruction-indexed metadata. |
| `telos-core/src/artifact/capture.rs:809–889` | prototype capture, guard, placeholder, `project_semantic_pool` | Keep guard until proof complete; propagate metadata into placeholder and final prototype. |
| `telos-core/src/artifact/semantic.rs:35,45,440–503` | `ProjectedSemanticPool`, `ChunkSideTables`, sorted call environment projection | Established side-table transport and relocation pattern. |
| `telos-core/src/artifact/project.rs:19,95,185` | `PrototypeRelocations`, `project_callable_prototype` | Missing bridge in earlier handoff; extend explicit relocation product and destructuring. |
| `telos-core/src/artifact/materialize.rs:712` | resolved environment restoration | Decide verified-only metadata retention vs discard after admission; preserve on recapture or reject recapture. |
| `telos-compiler-artifact/src/executable/mod.rs:85,123` | V30, ABI18 | New V31 schema, unchanged ABI18 if instruction encoding unchanged. |
| `telos-compiler-artifact/src/executable/prototype.rs:144,170,187,357,557,792,845,875,928` | `PortablePrototypeV1`, caps, encode/decode, validation | Schema-gated appended side rows, exact coverage and caps. |
| `telos-compiler-artifact/src/executable/image.rs:209,530,585,860,1316` | `requires_executable_schema_v30`, compatibility checks, side references | Add V31 helper and all producer/decoder/version checks, retain V30 behavior. |
| `telos-core/src/artifact/validate.rs:535,564,661,817,1926,2043,3821,3953,5877` | schema admission, both semantic-validation calls, stack transfer, case CFG | Integrate into both admission paths; replace span lookup; reuse structural CFG. |
| `telos-core/src/vm/dispatch.rs:4658` | `InvokeCaseTraitRequirement` | Existing case dispatch. Preserve defensive checks. |
| `examples/ecom/src/query.telos:76–90,181–204` | `OrderExpr<T>`, `evaluate<T>`, `matchesOrder` | Six case-local comparisons through dependent generic results. |
| `telos-core/tests/core/modules/static_callable_artifact.rs` | `source_case_ordering_cannot_be_exported_as_caller_slot_dispatch` | Existing negative gate, migrate to positive + hostile mutations. |

Pinned repository: https://github.com/telos-lang/telos/tree/7633aed0b02751e8645f6ce86c323e309b3857ce

## 4. Non-negotiable invariants

| ID | Requirement |
|---|---|
| P2-I1 | Every case opcode has one and only one instruction-indexed site in the exact callable prototype. |
| P2-I2 | The operation ordinal resolves to one validated Patch-1 certificate in that callable. No source-span fallback. |
| P2-I3 | Opcode variant pool target, invocation requirement identity, evidence slot and absent call environment agree exactly. Opcode `slot` is an invocation pool index, not the witness slot. |
| P2-I4 | The witness must be the currently live matched object, not merely an object of equal nominal variant. |
| P2-I5 | Payload projection must establish exact semantic field coordinate and binding; arbitrary executable anchors cannot mint provenance. |
| P2-I6 | Receiver and argument facts identify ordered L/R and the same live case opening/binder. |
| P2-I7 | Generic transfers authenticate actual target, argument mapping, checked specialization and dependent result type, not merely a nominal return type. |
| P2-I8 | Joins retain only facts proved on all reachable predecessors. Unknown never authorizes a case invocation. |
| P2-I9 | Reopening, overwriting, alias mutation and unsupported transforms conservatively invalidate relevant authority. |
| P2-I10 | Initial profile disallows nested/module-owner sites and closure-crossing provenance. |
| P2-I11 | Old schemas do not gain authority; source-free load and every execution admission path validate before materialization. |
| P2-I12 | No VM provenance tags, global generic-resolution rewrite or Patch-3 runtime changes. |

## 5. Design decisions: identity and ownership

Use a prototype-local site row with `instruction: u32` and `operation: u32`. Interpret the operation only in `PrototypeOwnerV1::Callable { callable }` (use actual variant syntax). Do not repeat stable callable identity in each row. Reject case sites in `Nested` and `ModuleInitializer` prototypes for this profile, even when nested code opens its own case, unless separately designed later. Source code may continue to execute its existing native profile; the portable profile is intentionally narrower.

Native compiler attachment should retain owner-bearing `CallableId` and `ExpressionId` until relocation; durable representation is owner-local ordinal. The existing `CallableAnalysisOrdinalMap` assigns ordinals by enumerating canonical owner-specific collections and checks that all expression IDs belong to a single body. Do not assume `LocalExpressionId.0 == ordinal`. In `telos-semantic/src/artifact/export.rs`, extract or expose a small read-only identity projection that uses the same canonical ordering and owner validation as `CallableAnalysisOrdinalMap::new`; do not export its private internals wholesale. It should provide expression and binding ordinal lookup and inverse lookup on imported analysis, or use the already validated wire record directly where available. Cache per callable during capture. Add allocation-history permutation tests patterned on existing export tests near 7555–7591. Stable identity conversion must use the existing `StableIdentityContext`, not selector strings or name lookups.

For validation choose the wire callable record if it is already retained in the formal image authority; otherwise use the imported native analysis and shared inverse map. Both must yield exactly the same coordinates. Reject absent/multiple records. No source-dependent re-analysis. A source range may remain the initial compiler attachment key, but qualify it by exact callable owner and reject ambiguous collisions even if old specs compare equal. Extend the active compiler function ownership context if necessary; do not infer owner solely from source range, name or parent.

## 6. Stage 1 — Semantic input contract and minimal additions

Before editing executable wire, inspect landed Patch 1 and write a focused adapter from validated case certificate to a `CaseOperationAuthority` borrowed view. It should resolve operation/match/left/right ordinals, owner-bearing constructor parameter, variant, exact requirement and evidence slot. Reuse persisted `CallableCaseInstantiationV1.payload_types`, `CallableFieldPatternV1.local_type`, `CallablePatternBindingV1.binding`, `binding_read`, call specialization and trait proof graph.

A key distinction: Patch 1 retains exact operand expression IDs, but ordinary `TypeKnowledgeV1` may erase the opened rigid. Inspect the actual call specialization representation for `evaluate<T>`; establish whether it retains a local rigid substitution, canonical parameter link or sufficient validated argument association. A concrete generic binding to `Any`, an unknown term, or an erased bound is not case proof. If unavailable, add a **narrow semantic producer extension** to record a checked case-local call transfer: exact call expression, exact argument-expression coordinates/formal mapping, callee binder, and local subject identity linked to the existing match/case graph. Version and validate any new semantic wire field under the next available schema, root it and fingerprint it; preserve Patch-1 invariants. This is a conditional Patch-2 semantic prerequisite, not a request to duplicate inference or invent evidence in the artifact validator.

Likewise, verify that operand call argument expression IDs and exact pattern child binding IDs are retained. If not, retain them at checker production, not by recovering from source text. For direct reads require `binding_read` to match the certified pattern binding. For generic operands require exact argument expression mapping; an executable metadata row saying `left` is insufficient. Reject unsupported local type shapes or ambiguous nested patterns. The initial direct profile admits only unique top-level variant candidates with direct payload bindings; expand only with demonstrated fixtures.

## 7. Stage 2 — Semantic lowering and compiler metadata

Edit `telos-core/src/modules/semantic_lowering.rs`:

* Extend `CaseTraitInvocationSpec` (currently at 692) with callable, operation, match, left/right expression identities and exact constructor parameter, or a reference to a compact authority projection. Retain `match_range` only for AST attachment. Preserve `TraitRequirementInvocationSpec` and its no-call-env rule.
* In `project_case_trait_invocations` (3143) iterate the existing `snapshot.executable_analyses()`, verify analysis owner, resolve all referenced rows, use an owner-qualified lowering key. The old `projected.insert(expression.range, spec.clone())` can silently coalesce equal rows; reject multiple distinct semantic IDs even when range/spec match.
* Extend the relevant match projection (`ExecutableMatchArm`, `ExecutableBindingSpec`, variant field projection) so a pattern binding index resolves to exact `BindingId`, field coordinate and candidate. Do not change name-based compiler semantics globally. Keep exact semantic identity beside the name/range used for emission.
* Expose only the required operand/call subgraph to compiler lowering. Build per-callable indexes once; do not repeatedly scan the whole module per instruction.

Edit `compiler/lib/expr.rs` case binary branch (790–800): resolve the active callable-qualified witness scope, compile left and right in the existing order, preserve variant/invocation pool allocation, obtain instruction offset from existing emission/chunk-length convention, emit unchanged opcode, register exact site. Attach operand producer metadata at actual relevant `GetLocal` and actual checked call emission, not merely the end of `compile_expr` (an expression can emit branches, no instructions, multiple instructions or cleanup). Reject if no unique producer in supported profile.

Edit `compiler/lib/match_expr.rs` and `patterns.rs`: pass exact match/arm/candidate identity into relevant pattern emission. Record the successful variant-test anchor at `IsVariant` (or the associated conditional branch with one consistent convention) and the direct payload projection at `GetVariantPayload`. Record binding identity via `binding_index` in `frame.staging_slots`; `PatternExecutionFrame` currently has parallel visible/staging vectors but no durable semantic authority. The existing commit path renames visible locals then emits GetLocal(stage), SetLocal(visible), Pop; the data-flow verifier follows these instructions, not a declared local-name mapping. Track witness scope with exact match ID and arm, and retain materialized scrutinee guard. No runtime opcodes solely for metadata.

Compiler source-derived sequence (verify with actual dump):

```text
compile scrutinee
ReserveScratchLocal(witness)
SetLocal(witness); Pop
ReserveScratchLocal(result)
[reserve visible/staging/temp slots]
GetLocal(witness); IsVariant(v); JumpIfFalse(failure)
GetLocal(witness); GetVariantPayload(0); SetLocal(stageL); Pop
GetLocal(witness); GetVariantPayload(1); SetLocal(stageR); Pop
GetLocal(stageL); SetLocal(visibleL); Pop
GetLocal(stageR); SetLocal(visibleR); Pop
[compile actual L]; [compile actual R]
InvokeCaseTraitRequirement(invocation_pool_index,witness,variant_pool_index)
SetLocal(result); Pop
[scope/scratch cleanup; jump]
```

Do not hardcode field 0/1: the actual field coordinate is selected by semantic pattern projection. Verify jump stack behavior against VM and `instruction_stack_transfer` rather than guessing.

## 8. Stage 3 — Side table design and transport

Suggested compact portable shapes (names illustrative; adapt to wire conventions):

```rust
struct PortableCaseTraitSiteV1 {
    instruction: u32,
    operation: u32,
}
struct PortableCaseProvenanceAnchorV1 {
    instruction: u32,
    kind: PortableCaseAnchorKindV1,
}
enum PortableCaseAnchorKindV1 {
    VariantTest { match_expression: u32, arm: u32 },
    Payload { match_expression: u32, arm: u32, binding: u32, field: u32 },
    BindingRead { expression: u32 },
    CheckedCall { expression: u32 },
}
```

This is a proposed minimal row family, not an existing definition. Do not serialize case subjects redundantly if derivable from certificate and validated pattern graph. If multiple valid roles attach to one instruction, use strict `(instruction, kind)` ordering and reject duplicates; prefer one unambiguous role per instruction for initial profile. `VariantTest` validates against exact candidate variant and CFG test. `Payload` validates the actual projection field and exact binding/local-type proof; `BindingRead` verifies actual loaded value carries the corresponding binding origin; `CheckedCall` verifies actual target and argument facts. None of these rows is self-authenticating. Reject orphan anchors unrelated to a certified dependency closure; define deterministic coverage of every producer needed to prove a site. An anchor must not simply assert its output fact without a verified transfer.

Native `Chunk` side tables use `usize` instruction offsets and owner-bearing native coordinates; follow `register_resolved_call_environment_at` near 874. Prefer checked insertion returning an error on conflicting registration; do not silently replace. Metadata belongs to `Chunk`, not the shared semantic pool, since instruction offsets are prototype-specific. Keep existing semantic pool for variant/requirement/call recipes.

Transport in order:

1. `chunk.rs`: initialize side tables in constructor/default; update clones/debug/equality as needed. Audit all code transformations that insert/delete/reorder instructions; remap offsets or forbid transformations for protected anchors. Jump patching in place does not shift indexes.
2. `artifact/semantic.rs`: extend `ChunkSideTables<'a>` and `ProjectedSemanticPool`; project native references via shared canonical ordinal map with exact owner. Existing `project_semantic_pool` receives snapshot but not necessarily callable owner, so add an explicit owner/relocator parameter or project this owner-sensitive family separately in capture; do not derive owner from source ID. Sort and convert usize to u32 with checked conversion. Update destructuring and test fixtures.
3. `artifact/capture.rs`: extend placeholder `PortablePrototypeV1`, collect projected rows, carry them into `PrototypeRelocations`. Keep hard stop until final stage.
4. `artifact/project.rs`: extend `PrototypeRelocations` and `project_callable_prototype` final record, all direct constructors/tests.
5. `artifact/materialize.rs`: ensure metadata required for re-export survives verified artifact materialization. Prefer retaining portable coordinates with explicit provenance state or relocating back to native analysis via canonical inverse map. If materialized code is never recaptured, document and test that boundary. Never silently discard and reauthorize from spans. No need to consult rows in runtime dispatch.
6. `artifact/semantic_materialize.rs`: audit existing pool relocation; no new semantic pool operands expected unless actual call profile demands a new validated recipe.

Review all `PortablePrototypeV1 {`, `ChunkSideTables {`, `ProjectedSemanticPool {`, `PrototypeRelocations {`, and `Chunk {` literals with `rg`. Empty side tables for unrelated prototypes; no per-value allocation at runtime.

## 9. Stage 4 — Executable wire V31, ABI18

At baseline V30 and ABI18 already include `InvokeCaseTraitRequirement`; the portable tag is 156 per handoff. Do not add or renumber opcode or alter bytecode stack effects. Confirm next schema still available at implementation.

In `telos-compiler-artifact/src/executable/mod.rs` add V31. In `prototype.rs` append schema-gated side families at the exact versioned encode/decode position; extend caps with explicit case-site and anchor limits and checked aggregate budgets. Older schemas decode empty arrays; encoding V30 or older with nonempty rows must fail, never silently drop. Update validation for sorted unique instruction/role keys, bounds, matching opcode kind, callable owner, exact site/opcode bijection and anchor dependency coverage. Structural validation cannot establish semantic identities; do that in core admission. Validate before indexing. Do not mutate V30 historical format.

In `image.rs` implement `requires_executable_schema_v31` true for any case opcode **or** case metadata. This prevents downgrade by deleting rows and relabeling header. Keep `requires_executable_schema_v30` for all existing opcode and type-recipe rules. Add V31+ABI18 compatibility branch near 530, minimum-schema validation near 585, supported decode list near 1316, and side reference checks near 860 as appropriate. Find all producer/current schema selections, writer branches, package manifests, loaders and `match` arms using `rg`; update highest current schema and any compatibility negotiation. V30 bytes with case opcode may be structurally decoded only if the codec historically supports it, but must never be admitted for execution; if image validation already combines codec/admission, rejection at that boundary is acceptable. Do not claim legacy legitimate emission merely because opcode can decode: current guard prevents the normal producer from emitting it.

Tests: V31 roundtrip; old noncase V30 roundtrip unchanged; V30 case opcode no proof rejection; V31 missing/duplicate/out-of-bounds rows; rows on noncase opcode; wrong owner; wrong anchor opcode; downgrade with and without rows; unknown schema; size/count caps and truncation; ABI mismatch. Include direct encode/decode and normal loader tests.

## 10. Stage 5 — Exact semantic site recertification

Replace `validate_case_trait_sites` at `validate.rs:2043` entirely as authorization logic. Current code uses `prototype_module`, `project_case_trait_invocations` and instruction span start/end; remove this fallback. Preserve exact checks of `pool.variant_targets`, `pool.trait_requirement_invocations`, `trait_family_requirement_matches` and no invocation call environment. The bytecode `slot` is an index into `trait_requirement_invocations`, and `invocation.requirement_slot` is the actual witness slot; test corrupting each separately.

Algorithm:

```text
validate structural image and CFG/stack/local bounds
for each prototype with case opcode or metadata:
  reject non-callable owner or legacy schema
  resolve validated callable analysis by stable owner
  for each site:
    resolve exact operation ordinal to Patch-1 certificate
    require same owner and supported semantic profile
    resolve opcode variant target and exact requirement invocation
    compare variant, canonical requirement identity and semantic slot
    require call_environment absent
    resolve exact match/arm/candidate/binder proof
  validate all producer anchors against owning semantic records
  run case provenance CFG analysis with validated site/anchor views
```

Existing call sites at 661 and 817 indicate two admission routes; audit both and any capture-time admission path. Ensure proof executes after structural control flow validation (currently case witness analysis near 1926) and before creation/activation of executable callables. Formal-image and snapshot entry points must not disagree. Consider a new `artifact/validate/case_provenance.rs` submodule if size warrants; pass a narrow validated context rather than making all validator internals public. Existing errors `InvalidInstruction { prototype, instruction, operand, detail }` and `PackageAuthority` provide diagnostic shape. Report exact rejected invariant and coordinates; no panic, unchecked index or generic fallback.

## 11. Stage 6 — Dataflow proof: exact live case identity

The old `validate_case_witness_control_flow` uses `BTreeMap<u16,u16>` and adjacent GetLocal/IsVariant/JumpIfFalse, intersects facts at joins, handles scratch shifts and overwrites. It does not track operands or distinguish two same-variant objects. Generalize it rather than maintaining two independent interpretations of case control flow. Reuse existing `relative_jump_offset`, `branch_target`, `fallthrough_width`, `control_flow_kind`, and structural `instruction_stack_transfer` (3821). The structural validator remains authoritative for stack depth/local shape. Do not apply a stack delta alone to guess which cells are consumed: consult exact operand semantics.

### 11.1 Suggested fact domain

```rust
// Abstract proof identities, never runtime values.
struct CaseOrigin { match_expression: u32, arm: u32, test_ip: u32 }
struct Subject { origin: CaseOrigin, constructor_parameter: CanonicalParameterKey }
enum ValueFact {
    Unknown,
    CaseObject { origin: CaseOrigin, variant: CanonicalVariantKey },
    Correlated { subject: Subject, shape: CaseTypeShape, binding: Option<u32>, expression: Option<u32> },
}
// CaseTypeShape: validated local type term with the exact rigid replaced by Subject.
```

Use interned small fact IDs or compact sparse facts rather than cloning type trees. `CaseTypeShape` must distinguish `T(S)` from `OrderExpr<T(S)>` and other applied types. A value with merely a generic parameter somewhere in its shape cannot serve as a bare `T` operand. Keep exact binding/producer-expression provenance separate from type shape. Track a candidate tested local/stack predicate only for the supported contiguous test sequence, with no branch into the interior; preserve old branch-target protection. Successful fallthrough only establishes witness; failure edge does not.

### 11.2 Repeated openings and stale values

A static `test_ip` is not a runtime generation ID. A loop can execute the same site for different objects. Do not create unbounded dynamic generations in abstract interpretation. Implement conservative **kill on reopening**: before a successful test establishes origin O, remove every old fact tied to O from stack, locals, witness map and any alias facts. Also kill on backedges into the opening region or reject cyclic case-dependent paths in the initial profile if no sound invalidation proof is available. If the same object is retested, losing facts is acceptable. A witness local replacement or release invalidates all dependent facts for its old origin (even if other aliases retain it); conservatism is intentional. Scratch moves remap physical indexes without minting a new origin. Do not equate different origins at a join even if variant/shape matches. If an opening can be bypassed, incoming state lacks the corresponding proof and the case opcode rejects.

For direct immutable ADT payloads, a checked projection from the tracked case object produces a value correlated with that opening. If payload mutation/alias escape can alter the subject or stored binding, conservatively invalidate dependent facts or reject that profile. Inspect actual heap/runtime immutability invariants; do not assume data immutability implies all referenced objects are immutable. Unknown calls must not preserve mutable aliases unless existing runtime guarantees justify it. No broad alias analysis.

### 11.3 State, merge and worklist

State comprises ordered operand stack facts, local facts, active witness map, and optional pending test facts. `None` incoming means unreachable, not Unknown. At join require identical structural stack/local shape; equal facts survive, differing or absent facts become Unknown. Witness map intersection includes exact origin, not just variant. If a witness disappears, drop dependent facts. Use worklist over CFG basic blocks or existing per-IP structure; bounded monotone loss of facts at joins. Check every reachable case use against converged states (or fail early only when monotonicity makes failure final). Reject unreachable case opcodes with unmatched authority for this initial profile, rather than letting dead code carry unchecked anchors. Avoid full vectors for every instruction if sparse/block representation suffices; cap total proof work/edges/state cells with checked arithmetic and clear validation errors. Skip entirely for prototypes without case rows/opcodes.

### 11.4 Transfer rules

| Instruction class | Transfer and proof obligation |
|---|---|
| GetLocal | Push actual fact from physical slot. If BindingRead anchor, resolve expression binding_read, verify actual fact's binding identity and type shape, then attach expression ordinal. No local name lookup. |
| SetLocal | Follow actual VM stack behavior (compiler emits Pop after stores). Overwrite old local fact, kill old witness origin if applicable, copy top fact only if store semantics prove it. |
| Pop / duplicate / move | Match exact stack transfer; duplicate only if actual opcode duplicates same value. Unknown transforms do not preserve tags. |
| ReserveScratchLocal / ReleaseScratchLocal | Shift tracked local slots exactly as VM and existing verifier. Kill released witness and dependent facts. Use checked index arithmetic, not saturating collision. |
| GetLocal; IsVariant; JumpIfFalse | Verify anchor and unique candidate, exact local, no entry into interior, branch success only. Kill old generation facts before establishing fresh opening. |
| GetVariantPayload | Pop actual case-object fact; check field operand against validated pattern candidate and field local type, binder/rigid occurrence, exact child binding. Produce correlated shape and binding. Never derive authority from nominal variant alone. |
| Pattern staging and commit | No magical transfer: GetLocal/SetLocal/Pop preserve tracked binding fact. Verify exact projection and later BindingRead. |
| Checked generic call | See §12. Consume actual receiver/arguments according to opcode layout; only produce proven correlated result. |
| InvokeCaseTraitRequirement | Check live witness and both ordered operand facts against exact certificate, then consume 2/push result Unknown unless another validated rule applies. |
| Branches / exits | Use existing control flow helpers; merge on every successor, terminate on exceptional/nonlocal/function exit. |
| Unknown instructions | Use exact structural consumption/production; clear facts for modified cells and any affected aliases. If effect is not precisely classified, kill all case authority or reject protected path. Never assume net-zero stack delta preserves values. |
| Closure/upvalue operations | No case provenance crosses boundary. Reject use involving captured facts/unsupported mutation. |

Do not add support for arbitrary tuple/record projection, virtual variants, dynamic calls, or general interprocedural flow by default. Extend only on concrete disassembly evidence with focused proof tests.

## 12. Stage 7 — Generic result provenance for actual ecom calls

Verified source at `examples/ecom/src/query.telos:76–90`:

```telos
export data OrderExpr<T: Type> {
  Field(_ field: OrderField<T>) -> OrderExpr<T>
  Value(_ value: T) -> OrderExpr<T>
}
export fn evaluate<T: Type>(_ expression: OrderExpr<T>, on order: Order) -> T {
  match expression {
    Field(field) => read(field, from: order)
    Value(value) => value
  }
}
```

`matchesOrder` at 181–204 uses `evaluate(left, on: order)` and `evaluate(right, on: order)` in Equal, NotEqual, LessThan, LessThanOrEqual, GreaterThan, GreaterThanOrEqual arms. The original pre-amendment assumption was that Patch 1 would issue Eq and NotEq as case dispatch and that Patch 2 should not broaden checker coverage. The dated amendment below supersedes that assumption and direction. `OrderExpr<T>` is the correlated *carrier*, not the final operand `T`.

### User amendment — 2026-12-04

This amendment supersedes the preceding Patch-1 Eq/NotEq assumption and the direction not to broaden checker coverage in Patch 2.

Patch 2 is authorized to add exact case-local authority for the canonical `universe.traits.Eq` requirement `==(_) other: Any -> Bool`, tied to the exact opened case, operation, and ordered operand expressions. `!=` remains the canonical `Any.!=(_) -> Bool` dynamic-boundary send with no Eq or case-trait certificate. Do not use Eq to synthesize `!=` authority.

The previously approved narrow parent `DynamicBoundary` rule for an enclosing match result applies only when the case operation and both ordered operands are Ready, causal flags are clean, the operands are distinct, and persisted proof validates the exact operation, arm, and candidate. It does not admit `Invalid`, `Blocked`, or `Cancelled` states, including `Blocked(UnknownType(DynamicMessageSend))`.

Keep production capture at `Reject` until all plan gates pass. This amendment grants architectural authority only and does not waive verification gates; see the current handoff for implementation evidence and open work.

### 12.1 Mandatory local disassembly gate

Before implementing the call rule, compile the direct comparison fixture, generic passthrough fixture and actual `matchesOrder` with the local compiler and inspect native chunks **before** capture rejects. Use the existing disassembler/debug tooling discovered by `rg -n 'disassembl|dump_bytecode|resolved_call_environment_at' telos-core archon`; if none exposes the required view, add a temporary test-only dump at compiler output (remove before commit). Record instruction indexes, stack layout, locals, semantic pool entries, exact call opcode, argument packing/label handling, target identity and call environment attachment. The GitHub audit verifies source emission path, but not the concrete emitted call opcode. Do not guess a `Send`, `Invoke`, `Call` or pack form from source syntax. Record actual `CallableCallSpecializationV1`/native specialization for the two operand calls and how the local rigid is represented. If the call is erased/dynamic, stop and resolve the missing semantic/lowering authority; do not treat it as a checked direct call merely because the source name is evaluate.

### 12.2 Sound transfer

For a call anchor referencing expression E:

1. Resolve E within the exact owning callable; verify Ready and unique checked call target. Require the call's actual executable target and invocation route to be the same semantic callable, not simply selector equality. Use existing resolved call environment/checked send validation; inspect opcode's actual target encoding and callable association. If target is indirect or may be replaced, reject unless established trusted call contract proves the exact target.
2. Derive actual argument/formal coordinates from the verified call shape, including label `on`, any receiver/callee stack entry, pack layout or implicit parameters. Require semantic argument association for each fact relied on; no stack top heuristic.
3. Find the formal parameter `OrderExpr<T>` and exact callee generic binder T. Verify the corresponding actual argument is a correlated `OrderExpr<T(S)>` from the certified binding/expression, not another argument or case. Unify only supported structural shape against formal contract using exact canonical nominal origin and binder identities. All occurrences of T relevant to the transfer must agree. Reject unknown, Dynamic, wrong nominal origin, conflicting binders, unresolved or erased specialization.
4. Cross-check checked specialization binds T to the same S, via the existing persisted proof or narrow semantic extension in §6. Validate the actual executable call environment/activation realizes that binder; if runtime inference derives T from the argument rather than portable recipe, verify that exact contract and discriminator locally. Do not add Patch-3 static-value lane.
5. Resolve declared/checked return contract. For initial profile require exact T (not union, bound, unrelated generic, or associated type). Then, **only if executable callee result type integrity is guaranteed under existing trusted typed-call contract**, produce `Correlated { subject:S, shape:T(S), expression:E, binding:None }`. No callee-body general provenance is required for this case, since result may be any value of the same hidden type, not necessarily the same value as argument.
6. If arbitrary tampered callee code can return a wrong type while passing all existing validation, signature-only transfer does not prove hostile-executable safety. Determine actual trust model and existing return validation. Either restrict to independently trusted executable callees, add a narrow return-type validation/contract proof consistent with current architecture, or fail closed and report an explicit blocker. Do not claim full soundness from a declaration alone. This is a mandatory decision gate before guard removal.

Add direct fixture `passthrough<T>(value:T)->T` as a simpler instance if actual language/compiler supports it, then applied carrier fixture. Test a call with same selector but different owner, wrong target, wrong argument position, wrong binding, wrong specialization, wrong returned binder, unrelated same-nominal carrier, unknown call, and malicious callee return (according to trust model). Recompute checksums and keep all unrelated artifact fields valid in mutation tests.

## 13. Stage 8 — Capture enablement (last)

Only after all preceding validator gates and mutation tests exist, replace `capture.rs:809` unconditional rejection with validated exact coverage. Missing site, wrong owner, impossible relocation, duplicate metadata, unsupported profile or failed provenance must produce `UnsupportedSemanticProduct` (or established precise validation error), not successful capture. Ensure normal artifact production validates the completed image using the same proof as source-free loading; if capture does not currently invoke semantic admission, add the narrow call before publishing bytes. Avoid validating partially constructed placeholder prototypes. Existing runtime source path must continue to work unchanged. Old artifact compatibility remains fail closed. Do not remove VM defensive variant/object/evidence checks.

## 14. Mandatory test suite

Use existing artifact test helpers, especially source removal and verified semantic package loading in `telos-core/tests/core/modules/static_callable_artifact.rs`. Locate exact cargo test target names via `cargo metadata --no-deps --format-version 1` and `cargo test ... -- --list`; proposed names below are new tests, not claims of existing symbols. Every focused filter must select at least one test. Preserve old security intent when migrating `source_case_ordering_cannot_be_exported_as_caller_slot_dispatch`: new positive source-free fixture plus explicit missing/forged site rejection. Compare source-backed behavior to source-free behavior.

### 14.1 Positive sequence

| Gate | Fixture | Required evidence |
|---|---|---|
| A | Direct case payload comparison | Actual chunk dump; site/anchor exact coverage; source removed; load and execute true and false cases. |
| B | Generic passthrough | Result tied to same actual argument and binder. |
| C | Applied carrier `OrderExpr<T>` equivalent | Generic result T derived from validated carrier T(S), not nominal erasure. |
| D | Multiple case arms/operators | Correct variant and slot for each; exact Eq evidence for `==`, ordering evidence where certified, and ordinary dynamic `Any.!=` behavior. |
| E | Scratch local / CFG | Correct copies, shifts, identical join, and valid repeated opening if supported. |
| F | `ecom` query | Full package capture and source-free query tests, actual selected counts. |

Include a source-free test with provider source physically removed or made inaccessible before decode/import/load; ensure loader does not silently rebuild from source, use isolated artifact/cache root, inspect actual V31 side rows and execution result. Ensure both validation routes reject the same hostile artifacts. Add canonical allocation-permutation and recapture test (or explicit unsupported recapture rejection).

### 14.2 Adversarial matrix

Mutate exactly one aspect when possible; include combined mutations that remain structurally valid. Mutations must reach intended semantic/provenance rejection rather than fail only due to stale digest or invalid stack depth. Assert correct error family, site and reason; panic is failure. Maintain a known-good positive control.

| Mutation | Expected rejection |
|---|---|
| Delete, duplicate, reorder or out-of-bounds case row | exact coverage/order/bounds |
| Row points to noncase opcode | opcode mismatch |
| Change operation ordinal to another valid operation | owner/certificate/operand mismatch |
| Change owner, nested or module initializer reuse | ownership rejection |
| Alter instruction span only | no new authority; valid source-free proof must not depend on range (other span validation may reject malformed span) |
| Change variant pool target | exact variant mismatch |
| Change invocation pool index, requirement identity, evidence slot, add call env | exact witness requirement mismatch |
| Use valid witness from another match/arm of same variant | origin mismatch |
| Replace case local after test or release it | witness killed |
| Reopen same test IP with different object while old operand survives | stale fact killed |
| Branch around test or directly into test sequence | dominance failure |
| Replace projection field with other valid field | exact field/binding mismatch |
| Forged payload anchor on unrelated local/constant | producer proof failure |
| Alter binding ordinal, label or name to another binding | exact binding mismatch; names are not authority |
| Replace left or right with constant/unrelated local | Unknown or wrong expression |
| Swap left/right while preserving stack depth | ordered operand identity mismatch |
| Two different same-variant instances with different hidden types | origin mismatch |
| Store overwrites correlated local | old fact replaced |
| Scratch insertion/removal changes actual operand local | remap or rejection |
| Divergent predecessors, one Unknown | meet loses authority |
| Loop/backedge retaining stale operand | kill/reject |
| Unknown net-zero transform replaces stack value | fact lost |
| Wrong generic target/owner/route or call opcode | exact target failure |
| Wrong actual argument index or pack/label map | argument association failure |
| Wrong generic binding or carrier shape | structural substitution failure |
| Different return parameter / Dynamic / erased specialization | no result authority |
| Forge checked call anchor on ordinary call | call contract failure |
| Wrong callee result despite declared T | reject or document trusted-callee boundary, as established in §12 |
| Closure capture/upvalue/nested prototype crossing | unsupported authority |
| Legacy schema with case opcode, with/without rows | no executable authorization |
| Excessive anchor/state size or worklist budget | bounded validation failure |

### 14.3 Suggested commands and evidence

```sh
cargo check -p telos-compiler-artifact
cargo check -p telos-semantic
cargo check -p telos-core
cargo test -p telos-compiler-artifact case_trait -- --nocapture
cargo test -p telos-core --test core case_trait -- --nocapture
cargo test -p telos-core --test core source_case_ordering -- --nocapture
cargo fmt --check
git diff --check
```

Confirm exact targets/filters locally; broaden to full relevant artifact crate and core module tests after focused tests. Run semantic roundtrip regressions and schema legacy tests. Record stdout, stderr, exit code, selected/passed/failed counts, compiler commit, executable/semantic schema and ABI. Use repo-standard commands for Archon/Universe build and test package invocation; do not invent CLI syntax. Discover it from current checked-in scripts/docs and prior local evidence. Rebuild isolated exact-head Archon and Universe, record producer identities and dependency lock hashes. Do not test with stale producer artifacts.

## 15. Ecom gates and Patch 3 handoff

First verify package construction passes the former `portable match-arm witness authority is not yet supported` guard without weakening unrelated checks. Run `commercialSuffixCallsRetainValueClassifiers` as package-build discriminator, then case-specific `equalityPredicateCarriesCaseLocalEqEvidence` and `orderedPredicateCarriesCaseLocalPartialOrdEvidence`. Run all query tests using actual current inventory (prior handoff lists 15; re-enumerate):

```text
orderFieldGadtCarriesExactValueType
equalityPredicatePreservesFieldValueCorrelation
equalityPredicateCarriesCaseLocalEqEvidence
orderedPredicateCarriesCaseLocalPartialOrdEvidence
nullableFieldPredicatesPreserveOptionalElementType
booleanPredicateCompositionIsStructural
typedSortUsesFieldSpecificOrderingEvidence
multiKeySortUsesLaterKeyWhenEarlierKeyIsEqual
selectionGadtComputesProjectedResultType
pairSelectionComputesPairResultType
wholeSelectionReturnsTheOriginalOrder
fullQueryFiltersSortsProjectsAndLimits
zeroLimitProducesNoRows
absentLimitReturnsEveryMatchedRow
constrainedFieldMethodDispatch
```

Target 15/15 (or reconciled inventory), zero failed, and nonzero selection. If a distinct runtime environment defect prevents execution after the portable authority proof is demonstrated, record Patch-2 artifact gate passed and query execution gate blocked; do not label full Patch 2 unconditionally complete. Provide exact first failing test, error, executable construction/validation evidence and call trace for Patch 3. If new unrelated portable-profile rejection occurs earlier, classify and report separately; do not bypass it. Full 81/81 `ecom` is Patch 3's final gate, not Patch 2's acceptance oracle.

## 16. Performance and implementation discipline

No new runtime instruction, VM tag, per-object proof allocation or trait resolution during execution. Side rows scale with certified sites and necessary producers, not all expressions. Index once per callable/prototype; use sorted rows and binary/linear merge lookups. Prefer compact fact IDs and sparse non-Unknown stack/local cells; bound state per block, instruction count, edges and worklist operations. Reject excessive proof workload with explicit error. Avoid O(prototypes × full semantic world) scans and O(code × max_slots × full type tree) clones. Benchmark/measure artifact size, validation time and peak memory on direct fixture and query package; report method and actual results, no invented thresholds. Existing noncase prototypes must skip proof analysis and emit empty new families. Keep formatting idiomatic, no broad architectural rewrites.

## 17. Final review and commit sequence

Recommended sequential commits (or one coherent commit after all gates):

1. `feat(artifact): add canonical executable case-site authority` — schema, identities, transport; guard intact.
2. `feat(artifact): verify live case operand provenance` — CFG, direct/generic transfer, corruption tests; guard intact until complete.
3. `feat(artifact): admit authenticated case-trait execution` — replace blanket guard, source-free fixtures, query evidence.

Before commit, inspect `git diff --stat`, `git diff --check`, every new schema reference, all constructor literals and both admission paths. Do not commit instrumentation dumps, generated caches or unrelated edits. Push only if separately authorized under repository workflow. Provide commit(s), exact evidence paths, passing test counts, remaining blockers, and the Patch-3 discriminator.

### Completion checklist

- [ ] Actual landed Patch-1 contract reconciled and verified.
- [ ] Canonical ordinal relocation reused; allocation-history test passes.
- [ ] V31/ABI18 confirmed and old schema behavior tested.
- [ ] Exact callable/prototype/instruction site coverage and source-free certificate lookup.
- [ ] Payload binding and actual local provenance derived, not asserted.
- [ ] Same live opening proof; stale generation and CFG join tests pass.
- [ ] Actual ecom call opcode and specialization documented from disassembly.
- [ ] Generic call target/arguments/binder/return contract verified; trust-model gate resolved.
- [ ] Both admission paths reject corruption before materialization.
- [ ] Direct and generic source-free execution positive tests pass.
- [ ] Capture rejection replaced only for authenticated profile.
- [ ] No VM dispatch or Patch-3 runtime environment changes.
- [ ] Exact-head Archon/Universe and query execution evidence recorded, or blocker classified.
- [ ] Format/diff checks and compatibility tests pass.

## 18. Unresolved questions and limitations of this planning audit

The branch is pinned and major source paths were inspected through GitHub. Patch 1 has not landed, so actual certificate field names and schema cannot yet be validated. The current audit did not compile or run code; exact emitted generic call opcode, pack layout, actual specialization evidence for the local rigid, and the callee executable return-integrity contract remain mandatory local discriminators. The full query test inventory is inherited from the supplied handoff rather than newly enumerated. Some ancillary file paths (including specific scope resolution and test helpers) require local symbol-level reconciliation. The planned side-anchor representation and conservative generation invalidation are design decisions, not existing repository structures. Do not bypass these gaps by assuming proposed APIs exist or fabricating a proof. The patch is deliberately staged so that every uncertainty has a concrete check before capture is enabled.

## 19. Source and planning references

- Audited commit: https://github.com/telos-lang/telos/commit/7633aed0b02751e8645f6ce86c323e309b3857ce
- Existing semantic projection: https://github.com/telos-lang/telos/blob/7633aed0b02751e8645f6ce86c323e309b3857ce/telos-core/src/modules/semantic_lowering.rs#L3143
- Canonical ordinal map: https://github.com/telos-lang/telos/blob/7633aed0b02751e8645f6ce86c323e309b3857ce/telos-semantic/src/artifact/export.rs#L2288
- Pattern commit: https://github.com/telos-lang/telos/blob/7633aed0b02751e8645f6ce86c323e309b3857ce/telos-core/src/compiler/lib/patterns.rs#L148
- Case opcode emission: https://github.com/telos-lang/telos/blob/7633aed0b02751e8645f6ce86c323e309b3857ce/telos-core/src/compiler/lib/expr.rs#L790
- Capture rejection: https://github.com/telos-lang/telos/blob/7633aed0b02751e8645f6ce86c323e309b3857ce/telos-core/src/artifact/capture.rs#L809
- Current semantic site validation: https://github.com/telos-lang/telos/blob/7633aed0b02751e8645f6ce86c323e309b3857ce/telos-core/src/artifact/validate.rs#L2043
- Existing CFG witness verifier: https://github.com/telos-lang/telos/blob/7633aed0b02751e8645f6ce86c323e309b3857ce/telos-core/src/artifact/validate.rs#L5877
- Actual query evaluator: https://github.com/telos-lang/telos/blob/7633aed0b02751e8645f6ce86c323e309b3857ce/examples/ecom/src/query.telos#L82
- Supplied `Pasted text.txt` (three-patch decomposition), `telos-patch-1-luna-implementation-plan.md` (Patch-1 contract), and `Pasted text (2).txt` (Patch-2 handoff). These establish planning scope and expected test inventory, not proof of landed code.

**Final instruction:** implement only authenticated executable case provenance. Never relax the portable boundary merely to get `ecom` past capture. If the proof cannot be established from actual source-free semantic and executable authority, preserve the rejection and report the missing contract.
