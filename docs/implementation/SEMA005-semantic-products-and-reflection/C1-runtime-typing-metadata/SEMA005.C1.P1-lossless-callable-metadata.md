---
id: SEMA005.C1.P1
category: SEMA
program: SEMA005
checkpoint: SEMA005.C1
kind: implementation-plan
status: IN_PROGRESS
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - SEMA005.C1
follows: null
supersedes: null
---

# SEMA005.C1.P1 — Lossless callable metadata transport

## 0. Executor contract

Implement the additive type-metadata change below without redesigning canonical semantic ownership. Adapt private names mechanically. Stop and consult if the live semantic or artifact records do not match the stated facts. Preserve all unrelated edits in the shared `next` worktree.

## 1. Goal

Transport the canonical callable declaration facts required by TDR-0109 through `telos-type-meta` so future source-owned signature reflection can consume them without reconstructing or guessing.

## 2. Checkpoint acceptance objective

This is a bounded predecessor plan for SEMA005.C1, not full reflection closure. It preserves lossless callable metadata in source and source-free runtime metadata. It does not implement `TypeDescriptor` projection, `Method#signature`, route signature adapters, or broad runtime reflection.

## 3. Repository grounding

Prepared against the shared worktree:

```text
repository: /Users/altunhasanli/telos-lang/.worktrees/next
branch: next
starting revision: 24a49d494b00bf22865f02626b2b994a66b7bc50
worktree: already contains unrelated-to-this-plan in-progress edits; preserve them
```

Verified facts:

- `telos-semantic/src/signature.rs` owns `CallableSemanticSignature.static_call_contract`, declared and inferred results separately, ordered parameters, and `ParameterContract::Rest { mode, contract }`.
- The semantic-world callable artifact already transports full parameter contracts and static-call contracts. No semantic-world or executable schema change is needed for this plan.
- `telos-type-meta/src/header.rs` currently declares type-metadata schema V17.
- `telos-semantic/src/metadata/export.rs` currently collapses labeled and complete rest to `RestModeRef::Named`, omits rest contracts and static-call contracts, and prefers inferred result for the existing `return_type` field.
- `RuntimeTypingRegistry` indexes immutable metadata pools and `MethodSemanticIndex` binds runtime methods to exact stable callable records.

Re-read the named live paths before editing. Mechanical drift may be adapted locally; architectural drift must be escalated.

## 4. Required reads

- `AGENTS.md`
- `docs/workflow/implementation-record-lifecycle-convention.md`
- `docs/workflow/luna-patch-grade-plan-schema.md`
- `docs/implementation/SEMA005-semantic-products-and-reflection/C1-runtime-typing-metadata/CHECKPOINT.md`
- `docs/implementation/SEMA005-semantic-products-and-reflection/C1-runtime-typing-metadata/runtime-typing-metadata-hardening-spec.md` (relevant compatibility, export, and validator sections)
- `docs/spec/lang/reflection/runtime-typing.md`
- `docs/decisions/accepted/0109-callable-reflection-preserves-declaration-shape.md`
- `docs/work/history/buildwork/arch/dispatch-reflection/CURRENT-HANDOFF.md`
- `telos-type-meta/src/{declaration,header,validate,encode}.rs`
- `telos-semantic/src/{signature.rs,metadata/export.rs}`
- `telos-core/src/typing/{registry.rs,side_table.rs}`
- relevant existing type-meta and metadata-export test sources for mechanical fixture updates only

## 5. Normative authority

- TDR-0109 and `docs/spec/lang/reflection/runtime-typing.md` define the source-owned signature shape and prohibit reconstructing missing facts from selector text or replacing them with `Any`/`Dynamic`.
- `telos-semantic::CallableSemanticSignature` is the source of static-call, declared-result, parameter-contract, selector-kind, and generic facts.
- Existing semantic-world records are already lossless for the needed const/rest facts and remain unchanged.
- `telos-type-meta` owns the portable callable records consumed by the runtime typing registry.

## 6. Takeover state

| Concept | Current owner | Required invariant |
|---|---|---|
| Callable declaration facts | `telos-semantic/src/signature.rs` | One canonical signature owns ordered parameters, contracts, declared result, and static-call contract. |
| Portable runtime typing record | `telos-type-meta/src/declaration.rs` | Preserve schema V1–V17 meaning; represent exact V18 facts additively. |
| Metadata projection | `telos-semantic/src/metadata/export.rs` | Project canonical facts directly; do not infer rest semantics from compatibility fields. |
| Runtime callable identity | `telos-core/src/typing/side_table.rs` | Reuse exact `MethodSemanticIndex` identity binding; add no parallel registry. |
| Public source signature projection | Later plan | Requires the shared source-owned `TypeDescriptor` projector; explicitly out of scope here. |

## 7. Architecture

The data flow remains:

```text
CallableSemanticSignature
    ↓ exact metadata export
telos-type-meta V18 CallableSemanticRecord
    ↓ existing immutable metadata pool and MethodSemanticIndex
future source-owned signature projection
```

Introduce the next type-metadata schema (V18 if still free). Add these exact optional compatibility fields so V1–V17 payloads continue decoding:

```rust
enum StaticCallContractRef {
    RuntimeOrdinary,
    DeclaredConst,
}

enum CallableParameterRoleRef {
    Ordinary,
    Assigned,
}

enum RestModeRef {
    None,
    Anonymous, // legacy V1–V17 spelling; not an exact V18 mode
    Named,     // legacy V1–V17 spelling; not an exact V18 mode
    Positional,
    Labeled,
    Complete,
}

enum RestContractRef {
    Unconstrained,
    Element, // the existing parameter `ty` carries the element type
    Lane { form: TypeNodeId },
    Invalid { reason: UnknownReasonRef },
}
```

Add `role: Option<CallableParameterRoleRef>` and `rest_contract: Option<RestContractRef>` to `CallableParameterRecord`, and `static_call_contract: Option<StaticCallContractRef>` and `declared_return_type: Option<PublishedTypeSlot>` to `CallableSemanticRecord`. Derive serde defaults for these additive fields. V18 producers must set the fields according to the validator contract below.

Keep the existing `return_type` field's current effective-result meaning. `declared_return_type` separately preserves the declaration contract for TDR-0109. Keep the existing generic-signature transport unchanged.

`Assigned` is projected from the typed `SelectorKind` and canonical parameter order, never from selector text: a named setter assigns parameter 0; a subscript setter assigns its value after the index parameters. Validate the resulting role/position shape.

For V1–V17, leave new fields absent and keep legacy `Anonymous`/`Named` meanings coarse. Missing old data means unavailable; it never implies ordinary constness, unconstrained rest, ordinary role, or the old effective result as a declared result.

## 8. Ownership boundaries

### Owns

- Additive callable metadata wire types and V18 feature/version validation.
- `MetadataExporter` projection from canonical signatures and contracts.
- Mechanical updates to existing struct literals/fixtures required by the new optional fields.

### Does not own

- Changes to `CallableSemanticSignature`, generic signature semantics, semantic-world records, executable recipes, selector identity, or runtime method layouts.
- Source-owned `TypeDescriptor` reification or `CallableSignature` data construction.
- `Method#signature`, `DynamicMethod#signature`, or route descriptor adapters.

| Fact | Canonical owner | Consumers | Forbidden duplicate |
|---|---|---|---|
| Rest mode and rest contract | `CallableParameterSemantic.contract` | Metadata exporter, future reifier | Reconstructing from `RestModeRef::Named` or selector spelling |
| Static-call contract | `CallableSemanticSignature.static_call_contract` | Metadata exporter, future reifier | Defaulting absent legacy metadata to runtime ordinary |
| Declared result | `CallableSemanticSignature.declared_return` | V18 metadata, future reifier | Reusing inferred `return_type` as declaration result |
| Assigned parameter role | Typed selector kind plus canonical parameter order | Metadata exporter, future reifier | Parsing selector strings or adding a second semantic signature |
| Generic binders and constraints | Existing `GenericSignatureRecord` | Future reifier | New generic transport or spelling-based identity |

## 9. Global invariants

- **INV-01 — Legacy conservatism:** V1–V17 fields retain their exact old meaning; missing facts stay unavailable.
- **INV-02 — V18 completeness:** a V18 callable record has every fact needed for exact signature reflection.
- **INV-03 — Rest fidelity:** V18 distinguishes positional, labeled, and complete rest, and preserves unconstrained, element, lane, and invalid contracts.
- **INV-04 — Declared result:** declaration reflection reads the declared result, never the body-inferred effective result.
- **INV-05 — Typed assignment role:** setter roles come from typed semantic identity and validated parameter order.
- **INV-06 — One identity authority:** runtime lookups continue through immutable metadata pools and `MethodSemanticIndex`.
- **INV-07 — No fabricated descriptors:** unknown, dynamic, unavailable, and invalid facts are not made into successful `Any`/`Dynamic` signature products.

## 10. Non-goals

- Do not bump semantic-model, semantic-world, executable, container, metadata-section, or stable-identity schemas.
- Do not implement `TypeDescriptor` construction or callable reflection APIs in this plan.
- Do not migrate the old native descriptor types yet; adapters remain paused until the transport and source-owned descriptor prerequisites are separately accepted.
- Do not add a second runtime signature registry or copy full signatures into `MethodObject`.
- Do not add or run tests in this pass. Existing tests may be inspected; existing test literals may be mechanically updated only if required by compilation. Verification remains `UNVERIFIED`.

## 11. Expected impact map

### Expected source areas

- `telos-type-meta/src/declaration.rs` — V18 callable fields and exact role/rest enums.
- `telos-type-meta/src/header.rs` and `validate.rs` — schema version floor/current checks and V18-specific completeness/consistency.
- `telos-type-meta/src/encode.rs` and relevant bundle/fixture literals — preserve additive decoding and mechanical compilation.
- `telos-semantic/src/metadata/export.rs` — lossless projection from `CallableSemanticSignature`.
- `telos-core/src/typing/registry.rs` — only if existing loader/index exposure needs a mechanical field pass-through; no new cache or registry.
- Existing metadata/type-meta test source files — mechanical literal updates only; no new cases in this pass.
- `CHECKPOINT.md`, walkthrough, and handoff at completion.

### Unexpected-touch rule

Stop and consult before changing semantic identity, signature meaning, semantic-world/executable payloads, runtime method representation, or the public reflection API.

## 12. Implementer decision authority

### FIXED

- Use schema V18 if it remains the next free type-metadata schema.
- Keep semantic-world and executable schemas unchanged.
- Add optional/defaulted fields for legacy decoding; require them for V18.
- Preserve V1–V17 coarse rest tags without interpreting `Named` as labeled or complete.
- Preserve existing inferred-result meaning and add a distinct declaration-result field.
- Use canonical `ParameterContract` for all exact rest projection.
- Keep the existing `MethodSemanticIndex` and immutable metadata-pool ownership.

### MECHANICALLY FLEXIBLE

- Private enum names and helper decomposition, provided the exact wire values and validation behavior remain.
- Reuse of existing type-meta bounded codec helpers and error variants.
- Local initializer and fixture updates needed to compile.

### VERIFY-FIRST

| Assumption | Verify at | If false |
|---|---|---|
| V18 is the next unused type-metadata version | `telos-type-meta/src/header.rs` and fixtures | Stop and consult before reusing a version. |
| `CallableSemanticSignature` has both declared and inferred result slots | `telos-semantic/src/signature.rs` | Stop; do not infer the declared result from another slot. |
| Setter assignment order is canonical and typed | `telos-semantic/src/checker/declaration_signature.rs` | Stop; do not infer from selector text. |
| All newly required V18 facts are available to the exporter | `telos-semantic/src/metadata/export.rs` inputs | Stop and report the exact missing fact. |

## 13. Global STOP / CONSULT triggers

Stop if V18 requires a new semantic identity/model version, if a required fact is unavailable from `CallableSemanticSignature`, if any legacy value must be reinterpreted to make decoding pass, or if TypeDescriptor/API work becomes necessary for the metadata transport itself.

## 14. Debugging and verification budget

No Cargo compilation or test runs are authorized in this pass. Do not add test cases. Keep the plan `UNVERIFIED`; report changed files and remaining verification precisely. A later verification request should start with the existing metadata export and type-meta compatibility targets, serialized one at a time.

## 15. Coverage analysis

The existing compatibility/export test sources should be inspected for mechanical record-literal updates and for where the later V18 proof belongs. The future focused proof must distinguish:

- V1–V17 missing contracts from valid V18 `RuntimeOrdinary`/`Unconstrained` values;
- legacy `Named` rest from exact V18 labeled and complete rest;
- all three exact rest modes and the four rest-contract outcomes;
- ordinary and assigned parameters for setter and subscript-setter positions;
- declared result from a different inferred result;
- malformed V18 records missing required facts or using legacy rest tags.

No new cases are added and no test command is run under this plan.

## 16. Baseline / deferred issue

- `TDR-0109` method/route signature reification remains paused until a separate source-owned `TypeDescriptor` projector is available. This plan does not claim reflection completion.
- No new runtime feature can be claimed proven while verification remains `UNVERIFIED`.

## 17. Tasks

### SEMA005.C1.P1.T1 — Add V18 callable transport and validation

**Files:** `telos-type-meta/src/declaration.rs`, `header.rs`, `validate.rs`, `encode.rs`, and directly required codec/bundle initializers.

Add the exact role, rest-mode, rest-contract, static-call-contract, and declared-result fields above. Retain optional defaults for V1–V17 decoding. Make schema-specific validation require all V18 facts and reject V18 legacy rest spellings, illegal fixed/rest combinations, and invalid assigned-position shapes. Do not change legacy decode outcomes.

### SEMA005.C1.P1.T2 — Export canonical facts losslessly

**Files:** `telos-semantic/src/metadata/export.rs` and only directly required export helpers.

Populate exact rest mode/contract from `CallableParameterSemantic.contract`; populate static-call and declared-result fields from the signature-owned slots; derive assigned role using typed selector kind plus canonical parameter order; preserve the old effective `return_type` value. Do not serialize raw semantic-local IDs.

### SEMA005.C1.P1.T3 — Complete the bounded handoff

**Files:** `docs/implementation/SEMA005-semantic-products-and-reflection/C1-runtime-typing-metadata/CHECKPOINT.md`, this plan’s walkthrough/handoff, and `docs/work/history/buildwork/arch/dispatch-reflection/CURRENT-HANDOFF.md`.

Record implementation and verification separately. State that source-owned `TypeDescriptor` projection and method/route signature adapters are still pending.

## 18. Execution handoff

The user supplied parallel subagent execution for this overall task. The designated implementer may execute this bounded plan without another execution-method choice. Do not begin public signature reification from these transport fields until the source-owned `TypeDescriptor` prerequisite has its own accepted plan and is completed.
