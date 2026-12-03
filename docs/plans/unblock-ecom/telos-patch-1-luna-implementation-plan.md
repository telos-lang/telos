# Luna Patch-Grade Implementation Plan — Patch 1: Durable Case-Local Trait Authority

**Repository:** `telos-lang/telos`  
**Target branch:** `feat/const-data`  
**Audited branch head:** `7633aed0b02751e8645f6ce86c323e309b3857ce`  
**Patch:** Patch 1 of the `ecom` unblocking sequence  
**Primary objective:** Preserve checker-proven case-local trait-operation authority through semantic artifact export, validation, source-free import, and semantic fingerprinting.  
**Explicit boundary:** Do **not** enable portable executable capture or runtime execution of `InvokeCaseTraitRequirement` in this patch.

---

## 1. Mission

Implement a durable semantic certificate for case-local trait operations such as:

```telos
data Comparison {
    Greater<X>(_ left: X, _ right: X) -> Comparison
        where X |= OrdLike
}

fn greater(_ comparison: Comparison) -> Bool {
    match comparison {
        Comparison::Greater(left, right) => left > right
    }
}
```

The checker already proves that:

1. both operands are the **same opened rigid** introduced by one exact match arm;
2. that rigid originates from one exact variant-constructor generic parameter;
3. that parameter carries the relevant local trait constraint;
4. the operator selects one exact trait requirement;
5. the requirement maps to one deterministic generic evidence slot;
6. the operation does not cross the active case-witness closure boundary.

Today that authority exists only in native semantic analysis and is discarded when semantic artifacts are exported/imported. Patch 1 must make that authority durable and source-free.

The desired end-to-end semantic path is:

```text
checker proof
    ↓
ExpressionAnalysis.case_trait_dispatch
    ↓
semantic-world V48 case-trait side table
    ↓
artifact validation against existing proof graph + trait surfaces
    ↓
source-free semantic import
    ↓
ExpressionAnalysis.case_trait_dispatch restored exactly
    ↓
semantic fingerprint includes certificate
```

The executable path remains blocked:

```text
Bytecode::InvokeCaseTraitRequirement
    ↓
telos-core/src/artifact/capture.rs
    ↓
UnsupportedSemanticProduct:
"portable match-arm witness authority is not yet supported"
```

That rejection is required after Patch 1.

---

# 2. Non-negotiable architectural invariants

Treat these as patch acceptance invariants, not suggestions.

| ID | Invariant |
|---|---|
| **P1-I1** | A case certificate is created only when both operands have the identical checker-local rigid. |
| **P1-I2** | Native constructor-parameter identity must be owner-bearing `TypeParameterId`, not a bare ordinal. |
| **P1-I3** | Durable operation/match/operand identity uses callable-local expression ordinals, never source ranges as authority. |
| **P1-I4** | The certificate's constructor parameter must map to the exact case rigid in the persisted match/case proof graph. |
| **P1-I5** | The exact case rigid must carry the persisted local trait-conformance constraint named by the certificate. |
| **P1-I6** | Trait requirement identity must be canonical and reachable through the selected trait surface, including inherited requirements. |
| **P1-I7** | Generic evidence slot must be derived from the exact portable semantic inputs and match the certificate exactly. |
| **P1-I8** | Operand call-specialization authority remains owned by the operand expression rows; do not duplicate it into the case certificate. |
| **P1-I9** | Semantic-world V47 and older artifacts carry **no** case-operation authority. Never infer missing authority. |
| **P1-I10** | V48 import must not silently drop case authority. Missing/invalid relocation is an import failure. |
| **P1-I11** | Semantic fingerprints must change whenever the case certificate changes. |
| **P1-I12** | Executable capture remains fail-closed until Patch 2 binds semantic authority to exact prototype/instruction/operand provenance. |

---

# 3. Hard scope boundary

## 3.1 In scope

Patch 1 owns changes in these areas:

- checker-native case certificate shape;
- checker production of exact operand and constructor-parameter identities;
- semantic artifact root registration;
- semantic-world schema revision;
- portable case-trait certificate representation;
- export;
- semantic-world structural/referential validation;
- cross-validation against:
  - match resolution,
  - case instantiation,
  - local rigid origin,
  - local conformance constraint,
  - variant constructor generic signature,
  - trait surface,
  - trait requirement identity,
  - generic evidence slot;
- source-free semantic import;
- imported expression deferred-authority accounting;
- semantic fingerprinting;
- unit/integration/round-trip/corruption tests;
- preserving the existing executable-capture rejection.

## 3.2 Explicitly out of scope

Do **not** implement any of the following in Patch 1:

- executable schema V31 or any later executable schema;
- portable bytecode site/certificate tables;
- prototype/instruction binding;
- bytecode operand provenance analysis;
- stack/local data-flow verification;
- VM runtime changes;
- `InvokeCaseTraitRequirement` runtime changes;
- `telos-core/src/artifact/capture.rs` guard removal;
- redesign of `ModuleSemanticLowering::case_trait_invocations`;
- broad portable support for currently unsupported tuple/record/exact-case/runtime-call-key profiles;
- runtime conformance-environment supplementation;
- static-value runtime call-environment bindings;
- changes made merely to get `ecom` past the next blocker.

If code work begins requiring one of those items, stop and treat it as Patch 2/3 work rather than expanding Patch 1.

---

# 4. Current source map

Patch 1 must follow the existing producer-to-artifact flow.

## 4.1 Checker-native authority

### `telos-semantic/src/checker/analysis.rs`

Relevant symbol:

```rust
pub struct CaseTraitDispatch {
    pub match_expression: ExpressionId,
    pub arm_index: u32,
    pub variant: VariantId,
    pub requirement: TraitRequirementId,
    pub slot: u16,
    pub constructor_parameter: u32,
    pub trait_declaration: DeclarationId,
}
```

Current problem:

- `constructor_parameter` is reduced to an index;
- left/right operand expression identities are absent;
- comment describes the structure as “lowering-only”.

Patch 1 must turn this into a durable checked semantic product.

---

## 4.2 Checker producer

### `telos-semantic/src/checker/expression.rs`

Relevant symbols:

- `ActiveCaseWitness`
- `case_ordering_requirement`
- `analyze_binary_operand`
- `synthesize_ordinary_binary_expr`

Current producer proof:

```rust
let Some(LocalType::Rigid(rigid)) = left.local_type.as_ref() else {
    return None;
};

if right.local_type.as_ref() != Some(&LocalType::Rigid(*rigid)) {
    return None;
}
```

Then:

```rust
let (&parameter, _) = active
    .case
    .local_rigids
    .iter()
    .find(|(_, opened)| *opened == rigid)?;
```

The producer already has the exact `TypeParameterId` before it currently reduces it to:

```rust
ctx.store.type_parameter(parameter).index
```

The child expressions also already carry exact `ExpressionId`s by the time `case_ordering_requirement` is called.

---

## 4.3 Durable expression publication

### `telos-semantic/src/checker/typed_expr.rs`

`TypedExpression` already contains:

```rust
pub(crate) case_trait_dispatch:
    Option<Box<super::analysis::CaseTraitDispatch>>,
```

### `telos-semantic/src/checker/context.rs`

`publish_expression_analysis` already propagates the field into `ExpressionAnalysis`.

No second native side table is needed.

---

## 4.4 Artifact export boundary

### `telos-semantic/src/artifact/export.rs`

Relevant symbols:

- `CallableAnalysisOrdinalMap`
- `export_callable_analysis_record`
- expression-row export
- call-specialization export

Current state: `case_trait_dispatch` is not serialized.

---

## 4.5 Portable semantic representation

### `telos-compiler-artifact/src/semantic/world.rs`

Relevant symbols:

- `CallableExpressionRowV1`
- `CallableAnalysisRecordV2`
- `CallableAnalysisValidationView`
- `SEMANTIC_WORLD_SCHEMA_V47`
- `SEMANTIC_WORLD_SCHEMA_CURRENT`
- trait-surface validation helpers
- callable-analysis validation

Current state:

- schema head is V47;
- no case-trait certificate family exists;
- `CallableExpressionRowV1` already carries call specialization and other expression authority.

---

## 4.6 Existing portable case proof graph

### `telos-compiler-artifact/src/semantic/world/proof.rs`

Relevant symbols:

- `CallableLocalTypeV1::Rigid`
- `CallableLocalConstraintV1::Conforms`
- `CallableCaseRigidV1`
- `CallableCaseInstantiationV1`
- `CallableVariantCandidateV1`
- `CallableMatchArmV1`
- `CallableMatchResolutionV1`
- `CallableRigidOriginV1::VariantParameter`
- `validate_callable_proofs`
- `validate_proof_graph_entries`

This is the foundation Patch 1 must reuse.

Do **not** invent a second portable “opened rigid” representation.

---

## 4.7 Import boundary

### `telos-semantic/src/artifact/callable_expression_import.rs`

Relevant symbol:

```rust
pub struct ImportedExpressionDeferredAuthority {
    pub conditional_capability: bool,
    pub trait_dispatch: bool,
    pub trait_dispatch_candidate_count: u32,
    pub contextual_realization: bool,
    pub call_specialization: bool,
}
```

Case-trait authority must join this completeness accounting.

### `telos-semantic/src/artifact/import.rs`

Current state explicitly reconstructs:

```rust
case_trait_dispatch: None,
```

That is the semantic authority loss that Patch 1 must eliminate.

---

## 4.8 Fingerprinting boundary

### `telos-semantic/src/db/fingerprint.rs`

Relevant symbol:

- `hash_expression_analysis`

Current state intentionally ignores:

```rust
case_trait_dispatch: _,
```

Patch 1 must stop excluding it.

---

## 4.9 Executable boundary — preserve as-is

### `telos-core/src/artifact/capture.rs`

Existing hard stop:

```rust
Bytecode::InvokeCaseTraitRequirement { .. }
```

→

```text
portable match-arm witness authority is not yet supported
```

Do not remove or weaken this guard.

---

# 5. Patch implementation sequence

Implement in the order below. Do not reorder these stages unless compilation requires a small mechanical dependency adjustment.

---

# 6. Stage 1 — Strengthen the native semantic certificate

## 6.1 Edit `CaseTraitDispatch`

### File

`telos-semantic/src/checker/analysis.rs`

### Required shape

Change the structure to conceptually:

```rust
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CaseTraitDispatch {
    pub match_expression: ExpressionId,
    pub arm_index: u32,
    pub variant: crate::identity::VariantId,

    pub constructor_parameter: TypeParameterId,

    pub trait_declaration: crate::identity::DeclarationId,
    pub requirement: crate::traits::TraitRequirementId,
    pub slot: u16,

    pub left_expression: ExpressionId,
    pub right_expression: ExpressionId,
}
```

### Exact instructions

1. Replace `constructor_parameter: u32` with `TypeParameterId`.
2. Add `left_expression: ExpressionId`.
3. Add `right_expression: ExpressionId`.
4. Update the doc comment:
   - remove “lowering-only” terminology;
   - describe it as checked semantic authority for a case-local trait operation;
   - state that the durable artifact relocates it to callable-local expression coordinates.
5. Keep derives deterministic and comparable: `Clone`, `Debug`, `Eq`, `Hash`, `PartialEq`.

### Do not

- add source ranges;
- add an inference-local rigid ID;
- add duplicated call-specialization data;
- add runtime data.

---

# 7. Stage 2 — Update the checker producer

## 7.1 Edit `case_ordering_requirement`

### File

`telos-semantic/src/checker/expression.rs`

### Current signature

```rust
fn case_ordering_requirement(
    ctx: &mut CheckingContext<'_>,
    left: &TypedExpression,
    right: &TypedExpression,
    op: &BinaryOp,
) -> Option<(CaseTraitDispatch, TypeId)>
```

### Required implementation changes

After proving both operands share the same rigid, recover exact expression IDs:

```rust
let left_expression = left.expression_id?;
let right_expression = right.expression_id?;
```

Do this before constructing the certificate.

When constructing the certificate:

```rust
CaseTraitDispatch {
    match_expression: active.match_expression,
    arm_index: active.arm_index,
    variant: variant.clone(),
    constructor_parameter: parameter,
    trait_declaration: trait_ref.declaration.clone(),
    requirement: requirement.clone(),
    slot: *slot,
    left_expression,
    right_expression,
}
```

Critically, replace:

```rust
constructor_parameter:
    ctx.store.type_parameter(parameter).index,
```

with:

```rust
constructor_parameter: parameter,
```

### Required assertions

Do not silently tolerate missing child expression IDs. This function runs after child expression analysis. Returning `None` through `?` is acceptable if the surrounding semantic architecture intentionally treats missing IDs as inability to issue authority, but add a debug assertion if repository conventions allow:

```rust
debug_assert!(left.expression_id.is_some());
debug_assert!(right.expression_id.is_some());
```

Do not invent IDs.

---

# 8. Stage 3 — Add focused checker tests before artifact work

Add a dedicated semantic test for case-local ordering.

The existing test:

```text
exact_case_trait_dispatch_expression_retains_selection
```

is **not** sufficient; it checks ordinary exact-case trait dispatch.

## 8.1 New positive native test

Recommended location:

- `telos-semantic/tests/semantic/integration/...`
- use the closest existing case/GADT semantic test module if a more appropriate file already exists.

Fixture:

```telos
trait OrdLike {
    >(_ other: Self) -> Bool
}

data Price(_ amount: Int)

impl OrdLike for Price {
    >(_ other: Price) -> Bool =
        self.amount > other.amount
}

data Comparison {
    Greater<X>(
        _ left: X,
        _ right: X
    ) -> Comparison
        where X |= OrdLike
}

fn greater(_ comparison: Comparison) -> Bool {
    match comparison {
        Comparison::Greater(left, right) =>
            left > right
    }
}
```

### Assertions

Locate the `ExpressionAnalysis` for `left > right`.

Assert:

```text
case_trait_dispatch.is_some()
```

Then assert exact fields:

- operation expression corresponds to `left > right`;
- `match_expression` is the enclosing `match`;
- `arm_index == 0`;
- `variant == Comparison::Greater`;
- `constructor_parameter` equals the exact constructor-generic `X` `TypeParameterId`;
- `trait_declaration == OrdLike`;
- `requirement.selector == ">(_)"`;
- requirement side is instance side;
- `left_expression` is the `left` child;
- `right_expression` is the `right` child;
- `left_expression != right_expression`;
- `slot` equals the slot obtained from native `GenericEvidenceLayout::build`.

## 8.2 Negative producer tests

Add or confirm tests for:

1. different opened rigids on left/right → no certificate;
2. closure boundary crossed → no certificate;
3. missing local conformance → no certificate;
4. ambiguous applicable requirement → no certificate;
5. wrong requirement contract (`other` not `Self`) → no certificate;
6. generic requirement → no certificate;
7. wrong return type → no certificate.

Do not weaken the existing checker rules to make tests easier.

---

# 9. Stage 4 — Root exact constructor-parameter identity

### File

`telos-semantic/src/artifact/roots.rs`

### Symbol

`register_callable_analysis_roots`

The new native certificate now references a `TypeParameterId`, so the parameter must be present in the portable type graph.

Add case-trait traversal alongside existing expression-side authority rooting.

Conceptually:

```rust
if let Some(dispatch) =
    expression.case_trait_dispatch.as_deref()
{
    register_parameter_root(
        dispatch.constructor_parameter,
        ...
    )?;
}
```

Use the repository's existing root-registration helper for type parameters. Do not create a special case-trait parameter interner.

### Do not re-root

Do not recursively root:

- left/right knowledge;
- left/right call specialization;
- trait surfaces;
- match proof graph.

Those already have canonical owning paths.

This stage exists only to guarantee the exact constructor parameter is relocatable.

---

# 10. Stage 5 — Introduce semantic-world schema V48

### File

`telos-compiler-artifact/src/semantic/world.rs`

Current:

```rust
pub const SEMANTIC_WORLD_SCHEMA_V47: u32 = 47;
pub const SEMANTIC_WORLD_SCHEMA_CURRENT: u32 =
    SEMANTIC_WORLD_SCHEMA_V47;
```

Add:

```rust
/// Durable checked case-local trait-operation authority.
pub const SEMANTIC_WORLD_SCHEMA_V48: u32 = 48;

pub const SEMANTIC_WORLD_SCHEMA_CURRENT: u32 =
    SEMANTIC_WORLD_SCHEMA_V48;
```

If V48 has been consumed by intervening work when Luna starts implementation, use the next free schema number and mechanically substitute it throughout the plan. Do not reuse an occupied schema.

---

# 11. Stage 6 — Define the portable case-trait certificate

### File

`telos-compiler-artifact/src/semantic/world.rs`

Add a portable row conceptually equivalent to:

```rust
record!(CallableCaseTraitDispatchV1 {
    expression: u32,

    match_expression: u32,
    arm_index: u32,
    variant: StableVariantRef,
    constructor_parameter: ArtifactTypeParameterId,

    trait_declaration: StableDeclarationRef,
    requirement: CallableRequirementIdentityV1,
    slot: u16,

    left_expression: u32,
    right_expression: u32,
});
```

## 11.1 Field semantics

- `expression`: owner-local ordinal of the binary operation expression that owns this certificate.
- `match_expression`: owner-local ordinal of the match expression that opened the case.
- `arm_index`: semantic match-arm ordinal.
- `variant`: exact stable variant identity.
- `constructor_parameter`: artifact-local exact parameter ID, not a positional index.
- `trait_declaration`: exact trait whose conformance was selected.
- `requirement`: canonical trait requirement identity.
- `slot`: deterministic `GenericEvidenceLayout` slot.
- `left_expression`: exact owner-local operand expression ordinal.
- `right_expression`: exact owner-local operand expression ordinal.

## 11.2 Do not add

- source ranges;
- rigid IDs;
- call-specialization clones;
- runtime call recipes;
- executable instruction IDs.

---

# 12. Stage 7 — Add the certificate family to callable analysis

### File

`telos-compiler-artifact/src/semantic/world.rs`

### Symbol

`CallableAnalysisRecordV2`

Add:

```rust
case_trait_dispatches:
    Vec<CallableCaseTraitDispatchV1>,
```

Place it logically near:

- `expressions`,
- `local_proof_graph`,
- `match_resolutions`.

Exact physical field placement must preserve the chosen V48 wire strategy.

## 12.1 Compatibility behavior

For semantic-world schemas `< V48`:

```text
case_trait_dispatches = []
```

Do **not** infer or synthesize rows from older artifacts.

Current-world writers always emit the field.

## 12.2 Preferred wire strategy

Prefer a schema-gated explicit `Wire` implementation for `CallableAnalysisRecordV2` if that is the least invasive way to append the field.

The required read behavior is:

```rust
let case_trait_dispatches =
    if semantic_world_schema >= V48 {
        Vec::<CallableCaseTraitDispatchV1>::read(input)?
    } else {
        Vec::new()
    };
```

The required write behavior for current schema always emits the family.

If repository conventions make changing `CallableAnalysisRecordV2` wire implementation excessively risky, introduce the next record version instead. However, do not create a new version merely for style if a schema-gated append is already idiomatic in this file.

---

# 13. Stage 8 — Update record conversions and fixtures

### File

`telos-compiler-artifact/src/semantic/world.rs`

### Symbols

- `CallableAnalysisRecordV2::from_v1_with_observed_import_phases`
- `CallableAnalysisRecordV2::to_v1`

`from_v1_with_observed_import_phases` must set:

```rust
case_trait_dispatches: Vec::new(),
```

because V1 source records predate this authority.

`to_v1()` necessarily drops the V48 family because the V1 representation cannot carry it. This conversion must not be used in a code path that claims preservation of V48 authority.

Add/adjust comments if needed to make the lossy boundary explicit.

Update all direct record literals in:

- `telos-compiler-artifact/tests/round_trip_test.rs`
- `telos-compiler-artifact/tests/semantic_world_callable_analysis_test.rs`
- `telos-semantic/src/artifact/compatibility_tests.rs`
- any other compilation failures

to provide the new field.

Use `vec![]`/`Vec::new()` unless the test is specifically about V48 case authority.

---

# 14. Stage 9 — Extend validation views

### File

`telos-compiler-artifact/src/semantic/world.rs`

### Symbol

`CallableAnalysisValidationView`

Add:

```rust
pub(super) case_trait_dispatches:
    &'a [CallableCaseTraitDispatchV1],
```

Populate it in every `From<&CallableAnalysisRecord...>` implementation.

This gives `world/proof.rs` access to the case certificates without creating a second callable-analysis lookup subsystem.

---

# 15. Stage 10 — Export native authority

### File

`telos-semantic/src/artifact/export.rs`

### Symbols

- `CallableAnalysisOrdinalMap`
- `export_callable_analysis_record`

## 15.1 Reuse owner-local expression ordinals

Do not introduce a new stable expression identity.

Use the existing ordinal map for:

- owning operation expression;
- match expression;
- left operand;
- right operand.

Every lookup must fail closed if the referenced expression does not belong to the callable analysis being exported.

## 15.2 Export algorithm

During callable analysis export:

```text
for expression in analysis.expressions in canonical order:
    if expression.case_trait_dispatch is Some(dispatch):
        operation_ordinal =
            ordinal_map.expression(expression.id)

        match_ordinal =
            ordinal_map.expression(dispatch.match_expression)

        left_ordinal =
            ordinal_map.expression(dispatch.left_expression)

        right_ordinal =
            ordinal_map.expression(dispatch.right_expression)

        parameter =
            portable_type_graph.parameter(
                dispatch.constructor_parameter
            )

        variant =
            stable variant relocation

        trait =
            stable declaration relocation

        requirement =
            portable CallableRequirementIdentityV1

        push CallableCaseTraitDispatchV1
```

## 15.3 Canonical ordering

Sort by:

```text
expression
```

and require strict uniqueness.

Because native expressions are already deterministic, this should usually already be ordered. Still enforce/check the invariant rather than relying on incidental iteration behavior.

## 15.4 Fail-closed conditions

Export must fail if:

- operation expression cannot be mapped;
- match expression cannot be mapped;
- left expression cannot be mapped;
- right expression cannot be mapped;
- constructor parameter is absent from the rooted type graph;
- stable variant relocation fails;
- trait relocation fails;
- requirement identity cannot be serialized.

Never replace failure with omission.

---

# 16. Stage 11 — Add basic wire validation

### Files

- `telos-compiler-artifact/src/semantic/world.rs`
- `telos-compiler-artifact/src/semantic/world/proof.rs`

Before semantic cross-validation, enforce basic shape.

For each callable analysis:

1. `case_trait_dispatches.len() <= limits.max_semantic_entries_per_family`.
2. Rows are strictly sorted by `expression`.
3. No duplicate `expression`.
4. All expression coordinates are in-bounds:
   - `expression`,
   - `match_expression`,
   - `left_expression`,
   - `right_expression`.
5. `arm_index` is within semantic entry limits.
6. `constructor_parameter` exists in the type graph parameter table.
7. stable owner/string budgets are respected through existing identity validation.
8. certificate operation expression is `Ready`.
9. left/right expressions are valid existing rows.
10. requirement selector is canonical and side is valid.

Do not yet accept the row merely because those checks pass. Continue into semantic cross-validation.

---

# 17. Stage 12 — Validate certificate against the existing match/case proof graph

### File

`telos-compiler-artifact/src/semantic/world/proof.rs`

Implement a focused helper instead of embedding a long traversal inside the top-level validator.

A conceptual helper:

```rust
struct ValidatedCaseSubject<'a> {
    rigid: u32,
    case_instantiation:
        &'a CallableCaseInstantiationV1,
}

fn validate_case_trait_subject<'a>(
    ...,
    certificate:
        &CallableCaseTraitDispatchV1,
) -> Result<ValidatedCaseSubject<'a>,
            ArtifactError>
```

Exact naming may follow repository style.

## 17.1 Locate exact match resolution

Find:

```rust
CallableMatchResolutionV1 {
    expression,
    ...
}
```

such that:

```text
expression == certificate.match_expression
```

Reject:

- missing match;
- duplicate match authority for the same expression if that is otherwise representable;
- wrong expression type/family if existing validation distinguishes match expressions.

## 17.2 Locate exact arm

Within the match, find:

```text
arm.arm_index == certificate.arm_index
```

Do not trust vector position without comparing `arm_index`.

Reject missing or duplicate semantic arm identity.

## 17.3 Locate the exact variant candidate

Traverse the arm's certified pattern and locate the variant candidate whose:

```text
candidate.variant == certificate.variant
```

and which carries:

```text
case_instantiation: Some(...)
```

The traversal must fail closed if the same stable variant appears in multiple ambiguous nested candidate positions and the current persisted proof structure does not uniquely identify which candidate corresponds to the active case witness.

Do not “choose first”.

If necessary, factor a helper that returns zero/one/many matches and reject `many`.

## 17.4 Validate case-instantiation variant

Require:

```text
case_instantiation.variant ==
    certificate.variant
```

---

# 18. Stage 13 — Validate constructor parameter → rigid origin

From:

```rust
case_instantiation.local_rigids
```

find exactly one:

```rust
CallableCaseRigidV1 {
    parameter:
        certificate.constructor_parameter,
    rigid,
}
```

Reject:

- missing binding;
- duplicate parameter binding;
- parameter bound to a malformed rigid.

Existing `validate_proof_graph_entries` already validates that the rigid's origin is a real:

```text
VariantParameter {
    variant,
    parameter
}
```

and that the parameter belongs to the variant constructor.

Do not duplicate the entire rigid-origin validator. Reuse the established proof closure and add only the certificate-specific cross-check.

---

# 19. Stage 14 — Validate the constructor parameter structurally

### Existing source

`VariantInfoV1` → `constructor` → `generic_signature.parameters`

Require:

```text
certificate.constructor_parameter
    is present in
certificate.variant.constructor.generic_signature.parameters
```

This check overlaps intentionally with proof-graph validation but gives the certificate a direct structural contract and clearer corruption diagnostics.

Reject:

- non-generic variant constructor;
- parameter from enum/declaration owner instead of constructor;
- parameter from another variant;
- out-of-bounds parameter ID.

---

# 20. Stage 15 — Validate rigid local conformance

Use:

```rust
case_instantiation.constraints
```

Require a compatible:

```rust
CallableLocalConstraintV1::Conforms {
    subject:
        CallableLocalTypeV1::Rigid {
            rigid: certificate_rigid
        },
    declaration:
        certificate.trait_declaration,
    arguments: []
}
```

For Patch 1's currently supported ordering profile, trait arguments must be empty because the checker producer currently requires that.

Reject:

- no matching local `Conforms`;
- matching trait attached to a different rigid;
- non-empty trait arguments;
- different trait declaration.

Do not widen the checker contract while implementing transport.

---

# 21. Stage 16 — Validate trait surface and requirement identity

### File

`telos-compiler-artifact/src/semantic/world.rs`

Reuse existing helpers:

- `trait_reaches_requirement_owner`
- `find_trait_surface_member`
- `validate_trait_surface`

## 21.1 Resolve trait surface

Locate:

```text
TraitSurfaceRecordV1.declaration ==
    certificate.trait_declaration
```

For local project traits, absence is invalid.

For legitimate upstream trait references, follow the same upstream-authority policy already used by the surrounding semantic-world validator. Do not invent a special relaxed path.

## 21.2 Validate requirement reachability

Do **not** assume:

```text
requirement.owner ==
trait_declaration
```

because inherited requirements can retain the declaring supertrait owner.

Require:

```text
trait_reaches_requirement_owner(
    trait_surface,
    requirement.owner
)
```

and exact canonical member identity via:

```text
find_trait_surface_member(...)
```

## 21.3 Validate current supported requirement profile

The checker producer currently accepts only:

- instance-side requirement;
- one argument;
- argument semantically `Self`;
- no requirement generics;
- result exactly the expected operator result:
  - `Bool` for `<`, `<=`, `>`, `>=`;
  - `Ordering` for `<=>`.

The portable certificate itself does not currently encode the binary operator. Therefore derive/validate what can be proven from the owning expression's existing semantic fields and requirement signature.

Do not broaden the authority beyond what the checker producer can issue.

If operator-specific result validation cannot be reconstructed without adding an operator field, evaluate adding a **narrow operation-kind field** to the portable certificate rather than weakening validation. Prefer canonical semantic identity over source text.

If such a field is added, keep it an explicit enum for the supported case operators only.

---

# 22. Stage 17 — Validate the generic evidence slot exactly

This is the highest-risk part of Patch 1.

### Native source of truth

`telos-semantic/src/generic_evidence.rs`

`GenericEvidenceLayout::build`

Native layout logic:

1. walk the complete relevant generic constraint sequence;
2. for each `Conforms` constraint:
   - create exact `GenericConformanceKey`;
   - obtain the selected trait surface;
   - walk its canonical ordered requirements;
3. deduplicate complete `(conformance, requirement)` keys;
4. assign slots in deterministic encounter order.

## 22.1 Implement a portable equivalent

Do not call native semantic interning from artifact validation.

Implement a wire-space helper operating on:

- portable generic constraints;
- portable trait surfaces;
- portable type/parameter IDs;
- `CallableRequirementIdentityV1`.

The helper must derive the exact expected slot for:

```text
subject =
    certificate.constructor_parameter

trait =
    certificate.trait_declaration

requirement =
    certificate.requirement
```

Use the same constraint concatenation order as the checker:

```text
owner/declaration constraints
then
variant-constructor generic constraints
```

This ordering is semantically significant for slot numbering.

## 22.2 Exact acceptance rule

Require:

```text
portable_computed_slot ==
certificate.slot
```

Reject:

- key absent;
- multiple incompatible derivations;
- slot overflow;
- trait surface unavailable where local authority requires it;
- mismatched requirement order.

## 22.3 Mandatory parity test

Build a fixture with:

- more than one generic constraint;
- more than one requirement per trait;
- duplicated key opportunity;
- inherited requirement if readily supported by the fixture.

Compute:

```text
native GenericEvidenceLayout::build
```

and compare to:

```text
portable artifact slot derivation
```

Every key/slot pair must match.

Do not ship Patch 1 without this parity test.

---

# 23. Stage 18 — Operand expression validation

For each certificate:

```text
left_expression
right_expression
```

must point to valid expression rows in the same callable analysis.

Require at minimum:

- both ordinals in bounds;
- both expression rows exist;
- both are `Ready`;
- neither is causally invalid;
- both remain owner-local to the same callable record.

Do **not** claim that `TypeKnowledgeV1` proves the checker-local rigid. It does not.

The durable operand references are the checker-issued semantic assertion that Patch 2 will connect to executable data-flow provenance.

---

# 24. Important trust-model rule

Patch 1 validation proves:

> this certificate is internally coherent with the persisted case proof graph, binder origin, local conformance constraint, trait surface, requirement identity, evidence slot, and owner-local expression identities.

Patch 1 does **not** prove:

> arbitrary bytecode values reaching an executable instruction are the values denoted by the certified operand expression IDs.

That is Patch 2.

Do not add a second local type checker to semantic-world validation merely to erase this distinction.

---

# 25. Stage 19 — Update imported-expression deferred authority

### File

`telos-semantic/src/artifact/callable_expression_import.rs`

### Symbol

`ImportedExpressionDeferredAuthority`

Add:

```rust
pub case_trait_dispatch: bool,
```

Update:

```rust
is_empty()
```

to include it.

## 25.1 Populate presence efficiently

Because case-trait authority is a callable-level side table, not a field on `CallableExpressionRowV1`, derive per-expression presence from:

```text
record.case_trait_dispatches
```

Prefer a linear merge over sorted expression ordinals rather than allocating a hash set.

For example:

```text
expressions: 0,1,2,3,4,...
case rows:       2,    4,...
```

Advance a case-row cursor while reconstructing bases.

Reject if case side-table rows reference nonexistent expression ordinals; this should already be caught by artifact validation, but import must remain fail-closed.

---

# 26. Stage 20 — Reconstruct native case authority on import

### File

`telos-semantic/src/artifact/import.rs`

Find the expression-analysis reconstruction path currently setting:

```rust
case_trait_dispatch: None,
```

Replace it with exact relocation.

## 26.1 Build callable-local lookup

Before reconstructing final `ExpressionAnalysis` rows, prepare a deterministic lookup from:

```text
operation expression ordinal
→
CallableCaseTraitDispatchV1
```

Because rows are sorted and unique, use binary search or synchronized iteration.

## 26.2 Reconstruct exact native identities

For a row:

```rust
CaseTraitDispatch {
    match_expression:
        ExpressionId::new(
            body,
            LocalExpressionId(row.match_expression)
        ),

    arm_index: row.arm_index,

    variant:
        owners.variant(&row.variant)?,

    constructor_parameter:
        types.parameter(row.constructor_parameter)?,

    trait_declaration:
        owners.declaration(
            &row.trait_declaration
        )?,

    requirement:
        reconstruct_requirement_identity(
            &row.requirement,
            owners
        )?,

    slot: row.slot,

    left_expression:
        ExpressionId::new(
            body,
            LocalExpressionId(row.left_expression)
        ),

    right_expression:
        ExpressionId::new(
            body,
            LocalExpressionId(row.right_expression)
        ),
}
```

Use existing relocation helpers; names above are conceptual.

## 26.3 Fail closed

If any relocation fails:

```text
import fails
```

Do not set `None`.

If deferred manifest says case authority is present but the reconstructed side table has no matching row:

```text
import fails
```

If a side-table row exists but final expression reconstruction fails to attach it:

```text
import fails
```

---

# 27. Stage 21 — Fingerprint the certificate

### File

`telos-semantic/src/db/fingerprint.rs`

### Symbol

`hash_expression_analysis`

Current code ignores:

```rust
case_trait_dispatch: _,
```

Remove that exclusion.

Add a deterministic case certificate hash.

## 27.1 Hash all semantic coordinates

Hash:

```text
presence tag
match expression
arm index
variant identity
constructor parameter identity
trait declaration identity
requirement identity
slot
left expression
right expression
```

The owning operation expression ID is already part of the expression-analysis fingerprint context; do not redundantly hash source range as identity.

## 27.2 Stable identity rules

Use the fingerprint module's existing canonical/stable hashing helpers.

Never hash arena addresses or process-local numeric IDs directly if the module normally relocates them to portable identity first.

Particularly:

- `TypeParameterId` must hash through its owner-bearing portable semantic identity;
- `VariantId` through stable variant identity;
- `DeclarationId` through stable declaration identity;
- `TraitRequirementId` through canonical owner/selector/side identity;
- expression references through callable-local stable expression coordinates used elsewhere in the body fingerprint.

## 27.3 Regression tests

Two analyses differing only in one case-certificate coordinate must fingerprint differently.

Test at least:

1. `slot`;
2. `right_expression`;
3. `constructor_parameter`.

Also assert source → export/import → source-free fingerprint stability.

---

# 28. Stage 22 — Semantic-world schema-gate tests

Add wire tests near existing schema tests in:

`telos-compiler-artifact/src/semantic/world.rs`

Required cases:

1. V48 row decodes under V48.
2. V48-specific row cannot be interpreted as V47.
3. V47 callable analysis decodes with:
   ```text
   case_trait_dispatches = []
   ```
4. current writer emits V48.
5. malformed row budgets fail.
6. duplicate rows fail.
7. unsorted rows fail.

Do not add compatibility behavior that reconstructs case authority for older schemas.

---

# 29. Stage 23 — Artifact corruption test matrix

Start from one valid exported V48 certificate and mutate one field at a time.

Every mutation below must be rejected before native semantic publication.

| Corruption | Expected rejection |
|---|---|
| operation ordinal out of range | absent operation expression |
| match ordinal out of range | absent match expression |
| left operand ordinal out of range | absent left expression |
| right operand ordinal out of range | absent right expression |
| duplicate operation certificate | duplicate/unsorted case authority |
| wrong arm | no matching arm |
| wrong variant | certificate disagrees with arm/case proof |
| constructor parameter from another variant | invalid constructor binder |
| enum-owner parameter instead of constructor parameter | invalid constructor binder |
| missing case instantiation | no portable case witness authority |
| wrong rigid binding | parameter/rigid mismatch |
| missing local `Conforms` | no case-local trait authority |
| wrong trait declaration | local conformance mismatch |
| wrong requirement selector | trait member mismatch |
| wrong requirement side | trait member mismatch |
| requirement from unrelated trait | reachability failure |
| wrong evidence slot | deterministic slot mismatch |
| operand expression status invalid/suppressed | invalid operand authority |
| V47 schema carrying V48-only representation | schema incompatibility |

Add tests close to the validator that owns each invariant. Avoid one monolithic test that makes failures hard to diagnose.

---

# 30. Stage 24 — Source-free semantic round-trip test

Create a test that performs:

```text
source analysis
    ↓
SemanticWorldV48 export
    ↓
encode
    ↓
decode/validate
    ↓
semantic import
    ↓
discard/deny source
    ↓
inspect imported ExpressionAnalysis
```

Assert exact equality of the case certificate's semantic coordinates.

The test should verify that source ranges are not needed to reconstruct:

- match expression ID;
- operands;
- constructor parameter;
- trait;
- requirement;
- slot.

This is the strongest positive Patch-1 acceptance test.

---

# 31. Stage 25 — Preserve the executable rejection

### File

`telos-core/tests/core/modules/static_callable_artifact.rs`

### Existing test

`source_case_ordering_cannot_be_exported_as_caller_slot_dispatch`

After Patch 1, it must continue to pass as a **negative executable test**.

Expected build failure must still contain:

```text
portable match-arm witness authority is not yet supported
```

Do not convert this test to positive execution in Patch 1.

If this test starts executing successfully, Patch 1 has violated its boundary.

---

# 32. Required compilation/test sequence for Luna

Run tests incrementally. Do not jump directly to `ecom`.

Exact command names may need minor adjustment to repository test target names, but preserve this order.

## 32.1 Checker-native tests

```bash
cargo test -p telos-semantic \
  exact_case_local_trait_dispatch
```

Use the actual new test name.

Then related semantic integration tests around:

- GADT/case instantiation;
- local proof graph;
- generic evidence layout.

## 32.2 Artifact crate tests

```bash
cargo test -p telos-compiler-artifact \
  case_trait
```

Run:

- V48 wire tests;
- validation corruption tests;
- generic evidence slot parity tests;
- callable-analysis round-trip tests.

## 32.3 Semantic artifact tests

```bash
cargo test -p telos-semantic \
  artifact
```

At minimum run focused tests for:

- roots;
- export;
- source-free import;
- compatibility;
- fingerprint.

## 32.4 Core negative boundary

Run the exact case ordering artifact test:

```bash
cargo test -p telos-core \
  --test core \
  source_case_ordering_cannot_be_exported_as_caller_slot_dispatch
```

Expected outcome:

```text
test passes because package capture is still rejected
with:
"portable match-arm witness authority is not yet supported"
```

## 32.5 Compile checks

```bash
cargo check -p telos-compiler-artifact
cargo check -p telos-semantic
cargo check -p telos-core
```

Then:

```bash
cargo fmt --check
git diff --check
```

If repository policy requires workspace-level checks and they are tractable, run them after focused validation.

---

# 33. Do not use `ecom` success as the Patch-1 oracle

Patch 1 should **not** make `ecom` execute.

The expected progression is:

```text
before Patch 1:
    semantic case authority lost
    +
    executable capture rejects case witness

after Patch 1:
    semantic case authority survives source-free artifacts
    +
    executable capture STILL rejects case witness
```

`ecom` remains blocked at the same capture guard until Patch 2.

Therefore, if Luna reaches the existing capture guard after verifying source-free semantic authority, Patch 1 is successful.

Do not expand the patch to chase the next failure.

---

# 34. Failure policy

When implementing, use these failure rules.

## 34.1 Fail closed rather than infer

Reject when:

- a referenced expression is missing;
- a binder cannot be relocated;
- a case candidate is ambiguous;
- a trait surface is locally expected but absent;
- requirement identity disagrees with the surface;
- evidence slot cannot be reproduced exactly;
- source-free import cannot reconstruct a field.

## 34.2 Never repair malformed authority during import

Import is not a semantic re-solver.

Do not:

- search for “closest” requirement;
- reconstruct missing case authority from source range;
- rerun type inference;
- rerun match checking;
- substitute another trait;
- recompute a different slot and silently overwrite the artifact.

Invalid authority is an artifact validation/import error.

---

# 35. Performance requirements

Patch 1 should remain cheap.

## 35.1 Export

Use existing owner-local ordinal maps.

Expected complexity:

```text
O(expressions + case certificates)
```

No full-module source scan.

## 35.2 Validation

Per certificate, avoid repeated full-world linear scans where sorted tables already support binary search.

Use:

- binary search for trait surfaces;
- binary search for sorted requirement members;
- direct expression ordinal indexing;
- deterministic local scans only inside the owning match/case proof.

If finding the relevant match row currently requires a linear scan of `match_resolutions`, consider a local binary search only if those rows are already guaranteed sorted by expression. Do not add global indexing machinery solely for a tiny certificate count.

## 35.3 Import

Use sorted linear merge/binary search rather than per-expression hash allocations.

## 35.4 Memory

Do not duplicate:

- operand specialization;
- case proof graph;
- trait surface;
- requirement signatures;
- source ranges.

The certificate should remain a compact set of references.

---

# 36. Review checklist by file

## `telos-semantic/src/checker/analysis.rs`

- [ ] `CaseTraitDispatch.constructor_parameter` is `TypeParameterId`.
- [ ] left operand ID added.
- [ ] right operand ID added.
- [ ] “lowering-only” comment removed.

## `telos-semantic/src/checker/expression.rs`

- [ ] producer preserves exact parameter.
- [ ] producer captures exact child expression IDs.
- [ ] same-rigid proof unchanged.
- [ ] closure-depth guard unchanged.
- [ ] trait/requirement uniqueness checks unchanged.

## `telos-semantic/src/artifact/roots.rs`

- [ ] constructor parameter rooted.
- [ ] no duplicated recursive root traversal.

## `telos-compiler-artifact/src/semantic/world.rs`

- [ ] V48 schema added.
- [ ] portable certificate added.
- [ ] callable-analysis side table added.
- [ ] legacy schemas decode empty family.
- [ ] validation view exposes family.
- [ ] budget/order/basic identity checks added.

## `telos-compiler-artifact/src/semantic/world/proof.rs`

- [ ] exact match resolution validated.
- [ ] exact arm validated.
- [ ] variant candidate uniquely identified.
- [ ] case instantiation required.
- [ ] constructor parameter → rigid validated.
- [ ] rigid → local trait constraint validated.
- [ ] existing rigid-origin validation reused.
- [ ] no second rigid representation created.

## `telos-semantic/src/artifact/export.rs`

- [ ] operation expression ordinal exported.
- [ ] match ordinal exported.
- [ ] left/right ordinals exported.
- [ ] constructor parameter relocated exactly.
- [ ] rows sorted/unique.
- [ ] missing references fail export.

## `telos-semantic/src/artifact/callable_expression_import.rs`

- [ ] deferred manifest includes case authority.
- [ ] side-table presence tied to operation expression.
- [ ] no hash allocation required unless justified.

## `telos-semantic/src/artifact/import.rs`

- [ ] `case_trait_dispatch: None` removed from current-world path.
- [ ] all stable/native identities relocated.
- [ ] missing/malformed authority fails.
- [ ] source-free reconstruction test passes.

## `telos-semantic/src/db/fingerprint.rs`

- [ ] no `case_trait_dispatch: _`.
- [ ] all certificate fields hashed.
- [ ] parameter identity hashed stably.
- [ ] operand IDs hashed as owner-local semantic coordinates.

## `telos-core/src/artifact/capture.rs`

- [ ] **NO FUNCTIONAL CHANGE**.

## `telos-core/src/modules/semantic_lowering.rs`

- [ ] no redesign in Patch 1.
- [ ] only mechanical type fixes if compilation requires them.

---

# 37. Mandatory “do not do this” list

Luna must not use any of these shortcuts:

1. **Do not serialize native rigid IDs.**
2. **Do not identify constructor binders only by numeric index.**
3. **Do not use source ranges as certificate identity.**
4. **Do not infer V48 authority for V47 artifacts.**
5. **Do not rerun trait resolution during import.**
6. **Do not rerun generic inference during import.**
7. **Do not duplicate `CallableCallSpecializationV1` into the certificate.**
8. **Do not weaken evidence-slot validation to `slot < len`.**
9. **Do not assume requirement owner must equal trait declaration when inherited requirements exist.**
10. **Do not remove the executable capture guard.**
11. **Do not add executable schema support.**
12. **Do not modify VM dispatch.**
13. **Do not claim `TypeKnowledgeV1` proves the original local rigid.**
14. **Do not broaden the case-operation checker profile while transporting it.**
15. **Do not “fix” malformed artifact rows during import.**
16. **Do not turn Patch 1 into a general expression local-type provenance system.**

---

# 38. Suggested test names

Use repository naming conventions, but names should make the authority layer explicit.

Suggested semantic tests:

```text
case_local_trait_ordering_records_exact_operands_and_constructor_parameter
case_local_trait_ordering_does_not_cross_closure_boundary
case_local_trait_ordering_requires_same_opened_rigid
```

Suggested artifact tests:

```text
case_trait_dispatch_v48_round_trips
case_trait_dispatch_v48_rejects_wrong_arm
case_trait_dispatch_v48_rejects_wrong_variant
case_trait_dispatch_v48_rejects_wrong_constructor_parameter
case_trait_dispatch_v48_rejects_missing_local_conformance
case_trait_dispatch_v48_rejects_wrong_requirement
case_trait_dispatch_v48_rejects_wrong_evidence_slot
case_trait_dispatch_v48_rejects_duplicate_expression_site
case_trait_dispatch_v48_rejects_absent_operand_expression
case_trait_dispatch_v48_requires_v48_schema
```

Suggested import/fingerprint tests:

```text
source_free_import_restores_case_trait_dispatch
case_trait_dispatch_changes_callable_semantic_fingerprint
case_trait_dispatch_round_trip_preserves_callable_semantic_fingerprint
```

Keep the existing executable negative test unchanged.

---

# 39. Suggested commit structure

Prefer one coherent Patch-1 commit if the implementation is reviewable and tests pass.

If intermediate commits are required, use a sequence like:

```text
1. feat(semantic): retain exact case-trait operation identity
2. feat(artifact): transport case-trait semantic authority
3. test(artifact): validate case-trait authority corruption cases
```

Before final handoff, squash only if repository workflow expects it.

The final commit message should describe semantic authority preservation, not claim executable support.

Example:

```text
feat(artifact): preserve case-local trait operation authority
```

Avoid:

```text
fix(ecom): enable case trait runtime
```

because Patch 1 intentionally does not enable runtime capture.

---

# 40. Patch completion acceptance matrix

Patch 1 is complete only if every row below is satisfied.

| Area | Acceptance condition |
|---|---|
| Checker | Exact case certificate contains match, arm, variant, exact constructor `TypeParameterId`, trait, requirement, slot, left expression, right expression. |
| Same-rigid rule | Existing native `LocalType::Rigid` equality gate remains unchanged. |
| Closure safety | Existing active-case closure-depth rule remains unchanged. |
| Rooting | Constructor parameter is guaranteed portable. |
| Schema | New current semantic-world schema carries case authority; older schemas do not. |
| Export | No certificate coordinate is inferred from source range. |
| Proof validation | Certificate resolves to exact match/arm/case instantiation and parameter→rigid binding. |
| Local conformance | Exact rigid has the selected trait constraint. |
| Trait validation | Exact requirement is canonical/reachable in the selected trait surface. |
| Evidence slot | Portable derivation exactly reproduces native slot. |
| Operands | Both referenced expression ordinals exist and are valid owner-local rows. |
| Import | Current-world source-free import restores the certificate exactly. |
| Deferred manifest | Import cannot accidentally publish a “complete” expression while dropping case authority. |
| Fingerprint | Certificate differences change semantic fingerprint. |
| Backward compatibility | V47 and older decode with no case authority. |
| Executable boundary | Existing capture guard still rejects `InvokeCaseTraitRequirement`. |
| Core negative test | `source_case_ordering_cannot_be_exported_as_caller_slot_dispatch` still passes as a negative test. |
| Formatting | `cargo fmt --check` passes. |
| Diff hygiene | `git diff --check` passes. |

---

# 41. Final Luna handoff instruction

Implement **only Patch 1**.

The intended final state is:

```text
Source checker:
    proves case-local same-rigid trait operation
        ↓
Native semantic analysis:
    retains exact operation authority
        ↓
Semantic-world current schema:
    persists authority with exact owner-local identities
        ↓
Artifact validator:
    authenticates case binder + conformance + requirement + slot
        ↓
Source-free semantic import:
    restores authority exactly
        ↓
Fingerprint:
    tracks authority changes
```

while:

```text
Executable capture:
    STILL FAILS CLOSED
    at the existing case-trait invocation guard
```

Do not continue into prototype/instruction binding or bytecode provenance once this state is achieved. That work belongs to Patch 2.

The strongest indication that Patch 1 is correctly finished is **not** that `ecom` runs. It is that the semantic certificate survives a source-free round trip, hostile certificate mutations are rejected, fingerprints preserve the authority boundary, and the existing executable guard remains the next deterministic blocker.
