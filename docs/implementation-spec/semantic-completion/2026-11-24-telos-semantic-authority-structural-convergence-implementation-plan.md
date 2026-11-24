# Telos Semantic Authority & Structural Convergence Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Complete the remaining semantic-authority, structural-normalization, incremental-query, conformance/proof, and convergence corrections on `feat-attributes` so source, incremental, and artifact-backed compilation publish the same canonical semantic products without forged intrinsic authority, lossy map normalization, callable self-dependency repair, stale dependency relabeling, or phase-specific convergence hacks.

**Architecture:** Establish one authority per semantic fact. Canonical intrinsic ownership is authenticated once and reused by normalization and artifact import. Structural maps preserve operational outcomes and symbolic state. Callable declaration contracts become a first-class query product distinct from body-derived effective signatures. Query providers record fingerprints at the point of semantic consumption and publication validates those exact observations. Conformance admission is retained separately from witness replanning; witness lookup and generic proof become exact dependency-bearing products. A deterministic transition-driven convergence loop then settles bodies, signatures, conformance plans, proofs, and module values before snapshot publication.

**Tech Stack:** Rust 2024 workspace; `telos-semantic`; `telos-type-meta`; `telos-compiler-artifact`; `telos-modules`; Telos semantic query DB; canonical `.telosc` compiler-image format; explicit `semantic` integration test binary.

**Spec:** Approved 2026-11-24 conversation design, refined against `telos-lang/telos` branch `feat-attributes` at commit `b777e8de9588af46302c8987988971f79ef26b25`. Historical context only—not authoritative for current code: `docs/implementation/SEMA004-semantic-capability-and-flow/C1-semantic-capability-closure/P9-canonical-declaration-contracts.md`, `docs/implementation/SEMA002-semantic-correctness/C4-semantic-capability-and-declaration-closure/P9-canonical-declaration-contracts.md`, and the LANG007 C3/C4 structural type-member plans.

## Global Constraints

- **Branch guard:** Before implementation, verify `git rev-parse HEAD` is the expected commit or explicitly re-audit every file/symbol named below against the newer head. Line numbers in this plan are anchors for `b777e8de...`; symbol names and invariants are authoritative after edits shift lines.
- **One authority, one algorithm:** Do not add parallel canonical-owner tables, a second witness selector, a second proof evaluator, or a second callable-declaration parser. Refactor existing authoritative code and route all consumers through it.
- **TDD first:** Every behavior change starts with a failing focused test or a characterization test that proves the existing bug. Do not “fix then add coverage.”
- **No semantic repair by relabeling:** Never advance a dependent edge from fingerprint `D1` to `D2` without recomputing or revalidating the semantic computation that actually consumed `D1`.
- **No failure-as-identity:** `TypeApplicationError` or a terminal normalization outcome must never be converted to “leave the element unchanged.”
- **Terminal states are data:** Preserve `Cancelled`, `BudgetExceeded`, `Blocked`, `Dynamic`, `Unknown`, `RecursiveFixpoint`, and internal failures across structural maps, proofs, and convergence scheduling.
- **No source guessing after authority exists:** Constructor body → public factory identity comes from `ConstructorInitializationTable`; intrinsic owner legitimacy comes from canonical intrinsic declarations; route absence comes from exact route products.
- **Artifacts fail closed:** Imported `TypeMemberProjection`, query roots, and declaration-contract products must be authenticated against canonical owners, kinds, and fingerprints before becoming local authority.
- **Stable enum ABI:** Append new `PortableQueryKindV1` values. Never renumber existing values `1..49`. Do not change `StableHasher` or query fingerprint domains without a deliberate ABI/schema decision and corresponding golden-test update.
- **Do not conflate logical and physical artifact products:** The new logical `CallableDeclarationContract` query should reuse the existing physical callable-signature semantic row unless investigation proves a distinct wire table is required. The wire digest for the declaration-contract logical kind must hash only declaration-owned fields.
- **No pointer/allocation identity as semantics:** `Arc::ptr_eq`, arena slot order, allocation order, and local IDs may optimize implementation but cannot determine semantic validity, reuse, or participation.
- **Lexical evidence stays lexical:** Contextual generic assumptions/proof-condition evidence must not become globally cached `GenericConformance` authority.
- **No magic convergence pass counts:** Work is bounded by existing query budgets/cancellation and reaches a deterministic fixed point or an explicit blocked/cycle outcome.
- **Preserve public API semantics:** Existing `CallableSignature` remains the effective caller-facing signature. The new declaration contract is an internal canonical prerequisite, not a replacement for effective call semantics.
- **Small commits:** Each numbered task below should be independently reviewable and committed before proceeding. Do not batch Tasks 6–13 into one “semantic rewrite.”

## Review Focus

1. A forged intrinsic projection whose selector is valid but whose source declaration is not the canonical owner must never normalize or survive artifact import as authority.
2. A transform application failure inside nested pack/record/surface mapping must propagate as a real terminal result, never silently become identity.
3. A previously negative witness/proof lookup must become positive after the exact relevant semantic edit, without rebuilding unrelated source admission.
4. Constructor instance-body identity must continue to consume the canonical class-side declaration contract throughout the callable-contract split.
5. Cancellation or stale dependency observation during convergence must discard/reschedule provisional work without publishing a false compiler failure or stale `Ready` product.

---

## 1. Current Repository Map and Ownership Boundaries

The plan intentionally maps responsibilities before tasks so later patches do not move semantics into convenient but incorrect layers.

| File | Current responsibility | Planned responsibility |
|---|---|---|
| `telos-semantic/src/declarations.rs` | Declaration metadata; intrinsic owner registration/frozen authority | Canonical registration legitimacy + transactional one-shot frozen authority |
| `telos-semantic/src/types/type_member.rs` | Intrinsic owner/operation catalog; argument validation | **Single intrinsic projection authority resolver** used by live normalization and import |
| `telos-semantic/src/types/projection.rs` | Associated/intrinsic normalization; structural maps | Lossless normalization outcomes; no local owner-auth bypasses |
| `telos-semantic/src/types/store.rs` | Type interning, type-form application, pack/tuple lane projections | Concrete closed-lane projection only; open-lane information cannot be silently discarded |
| `telos-semantic/src/artifact/type_import.rs` | Reconstruct type graph | Authenticate imported intrinsic projection source/selector/arity/domain/result kind |
| `telos-semantic/src/signature.rs` | Effective callable signature + tables | Add `CallableDeclarationContract` and contract table; effective signature remains caller-facing |
| `telos-semantic/src/checker/declaration_signature.rs` | Source declaration signature formation | Form declaration contracts without body-derived fields; generated declaration templates use contracts |
| `telos-semantic/src/checker/body.rs` | Callable body checking | Consume declaration contract, never own effective signature as a premise |
| `telos-semantic/src/checker/analysis.rs` | Body products and semantic dependency enum | Add declaration-contract semantic dependency |
| `telos-semantic/src/db/key.rs` | Query identity | Add `CallableDeclarationContract`; later exact witness-route query |
| `telos-semantic/src/db/product.rs` | Typed query products | Add declaration-contract product and exact route product |
| `telos-semantic/src/db/fingerprint.rs` | Stable query/product identity | Direct declaration-contract fingerprints; no clone-and-scrub fingerprinting |
| `telos-semantic/src/db/query.rs` | Query providers | Split declaration/effective signature providers; point-of-consumption observations; proof query correctness |
| `telos-semantic/src/db/mod.rs` | Query state, dependency graph, publication | Checked live publication, observation validation, typed stale-publication outcome; remove self-edge repair |
| `telos-semantic/src/impls.rs` | Impl/conformance semantics and witness selection | Retained admission product + exact witness-route provider computation |
| `telos-semantic/src/generic_evidence.rs` | Recursive generic proof evaluator | Consume caller budget/cancel and expose nested global proposition observations |
| `telos-semantic/src/session.rs` | Workspace orchestration and multi-phase settlement | Exact admission/replan worklists, then unified transition-driven convergence |
| `telos-semantic/src/snapshot.rs` | Immutable semantic snapshot | Retain declaration-contract authority and product-owned diagnostics where appropriate |
| `telos-compiler-artifact/src/query.rs` | Portable logical query kinds and physical product-family mapping | Append logical contract kind; map it to callable-signature physical row with contract-only digest |
| `telos-semantic/src/artifact/query_policy.rs` | Persistence/reuse policy | Classify contract as reusable structural authority |
| `telos-semantic/src/artifact/export.rs` | Portable owner/product mapping | Export contract root using stable callable owner + existing callable row |
| `telos-semantic/src/artifact/query.rs` | Portable query reconstruction | Reconstruct contract query key and validate root |
| `telos-semantic/src/artifact/callable_import.rs` | Reconstruct callable semantic rows | Project declaration contract independently from body-derived fields |
| `telos-semantic/src/artifact/query_product_import.rs` | Typed reusable product reconstruction | Promote contract products where root closure requires them |
| `telos-semantic/src/canonical_image.rs` | Freeze/load exact reusable query products | Accept/type-check declaration-contract roots and aggregate identity |
| `telos-semantic/src/incremental/{format,policy}.rs` | Cross-process evidence/value policy | Stable contract query identity and `ValueAndEvidence` persistence |
| `telos-type-meta/src/stable_hash.rs` | Durable hash ABI | Remains pinned unless an actual golden failure proves an implementation bug |
| `telos-semantic/src/metadata/export.rs` | Public/runtime semantic metadata | Explicit record capability; later declaration/effective-result provenance cleanup |
| `telos-semantic/src/static_value/store.rs` | Static packs/slices/equality | Residual-only owner if baseline still fails after architecture work |
| `telos-modules/src/interface.rs` | Module export-route admission | Residual-only duplicate-route fix owner |
| `telos-semantic/src/types/relation.rs` | Subtyping/relationship engine | Residual-only hierarchy/exact-case fix owner |

### High-level data-flow target

```text
source declaration
    │
    ▼
CallableDeclarationContract  ───────────────┐
    │                                       │
    │ body premise                          │ declaration dependency
    ▼                                       ▼
CallableBody ─────── inferred/validated result ──► CallableSignature
                                                    │
                                                    ├── callers
                                                    ├── witness compatibility
                                                    └── dispatch/API metadata

semantic lookup
    │
    ▼
SemanticObservation { dependency, observed_fingerprint }
    │
    ▼
checked publication
    │
    ├── same observation still current → publish
    └── stale observation              → reschedule, do not relabel
```

---

## 2. Execution Preflight

Before Task 1:

```bash
git switch feat-attributes
git rev-parse HEAD
```

Expected baseline for this plan:

```text
b777e8de9588af46302c8987988971f79ef26b25
```

If the branch moved, compare the changed semantic files first:

```bash
git diff b777e8de9588af46302c8987988971f79ef26b25..HEAD -- \
  telos-semantic/src/declarations.rs \
  telos-semantic/src/types/type_member.rs \
  telos-semantic/src/types/projection.rs \
  telos-semantic/src/types/store.rs \
  telos-semantic/src/signature.rs \
  telos-semantic/src/db \
  telos-semantic/src/impls.rs \
  telos-semantic/src/generic_evidence.rs \
  telos-semantic/src/session.rs \
  telos-semantic/src/artifact \
  telos-compiler-artifact/src/query.rs
```

Run the focused existing regressions before editing:

```bash
cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::intrinsic_type_member_source_products_match_the_evaluator_catalog \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::source_visible_complete_pack_lane_projections_keep_canonical_member_declarations \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::record_fields_projection_preserves_exact_row_identity \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::symbolic_pack_maps_preserve_domain_and_source_member_identity \
  -- --exact --nocapture
```

Record exact failing assertions in the implementation notes. Do not infer expected failures from this plan when the test output gives a more specific symptom.

---

# Task 1: Authenticate Canonical Intrinsic Owners and Make Frozen Installation Transactional

**Files:**
- Modify: `telos-semantic/src/declarations.rs` — `IntrinsicOwnerRegistrationError`, `DeclarationTypeTable::try_register_intrinsic_type_owner`, `install_frozen_intrinsic_authority_with_allocation_budget`
- Read/reuse: `telos-semantic/src/types/type_member.rs` — `canonical_structural_owner_declaration`, `IntrinsicTypeOwner::is_universe_declared`
- Test: `telos-semantic/src/declarations.rs` unit-test module and/or `telos-semantic/tests/semantic/foundations/type_members.rs`

**Interfaces:**

Consumes:
```rust
canonical_structural_owner_declaration(owner: IntrinsicTypeOwner) -> Option<DeclarationId>
IntrinsicTypeOwner::is_universe_declared() -> bool
```

Produces:
```rust
IntrinsicOwnerRegistrationError::NonCanonicalOwner {
    owner: IntrinsicTypeOwner,
    expected: DeclarationId,
    actual: DeclarationId,
}

IntrinsicOwnerRegistrationError::FrozenAuthorityAlreadyInstalled
```

The exact second name may follow local error naming, but the semantic distinction must exist.

- [ ] **Step 1: Add failing registration tests**

Add a direct test proving that a source declaration cannot claim a valid intrinsic family merely because the reverse mapping is unused.

Example intent:

```rust
#[test]
fn canonical_intrinsic_owner_registration_rejects_wrong_source_declaration() {
    // Register a declaration other than universe.record::Record as Record.
    // Expect NonCanonicalOwner; verify no forward/reverse entry was inserted.
}
```

Also add a transaction test:

```rust
#[test]
fn frozen_intrinsic_authority_install_is_transactional_and_one_shot() {
    // Build a frozen batch whose static-domain portion is valid but whose
    // type-owner portion is invalid.
    // The method must return Err and leave *both* frozen maps unset.
    // A successful install must reject a second install.
}
```

- [ ] **Step 2: Run the new tests and confirm the current failure mode**

```bash
cargo test -p telos-semantic canonical_intrinsic_owner_registration_rejects_wrong_source_declaration -- --exact --nocapture
cargo test -p telos-semantic frozen_intrinsic_authority_install_is_transactional_and_one_shot -- --exact --nocapture
```

Expected before implementation:
- wrong declaration is accepted or fails for the wrong reason;
- invalid frozen owner batch can leave `frozen_intrinsic_static_domains` installed.

- [ ] **Step 3: Implement canonical legitimacy before uniqueness**

In `try_register_intrinsic_type_owner`:

1. Reject non-source-registerable/derived owners first.
2. Resolve the expected canonical declaration through `canonical_structural_owner_declaration(owner)`.
3. Reject `actual != expected`.
4. Only then perform current declaration→owner and owner→declaration uniqueness checks.
5. Commit insertion only after every check succeeds.

Do **not** add a second static table of canonical declaration names in `declarations.rs`.

- [ ] **Step 4: Refactor frozen installation to build → validate → commit**

Restructure `install_frozen_intrinsic_authority_with_allocation_budget`:

```rust
let frozen_domains = build_frozen_domains(...)?;
let frozen_owners = build_frozen_owners(...)?;

validate_frozen_intrinsic_authority(self, &frozen_domains, &frozen_owners)?;

self.frozen_intrinsic_static_domains = Some(frozen_domains);
self.frozen_intrinsic_type_owners = Some(frozen_owners);
```

Use the bounded intrinsic-family set to detect duplicate owners rather than allocating an unbounded `Vec` proportional to imported rows when a fixed/small structure suffices.

Reject a second frozen install explicitly.

- [ ] **Step 5: Run focused and existing type-member tests**

```bash
cargo test -p telos-semantic canonical_intrinsic_owner_registration_rejects_wrong_source_declaration -- --exact --nocapture
cargo test -p telos-semantic frozen_intrinsic_authority_install_is_transactional_and_one_shot -- --exact --nocapture
cargo test -p telos-semantic --test semantic semantic::foundations::type_members::intrinsic_type_member_source_products_match_the_evaluator_catalog -- --exact --nocapture
```

Expected: all pass; no existing canonical universe owner changes.

- [ ] **Step 6: Commit**

```bash
git add telos-semantic/src/declarations.rs telos-semantic/tests/semantic/foundations/type_members.rs
git commit -m "fix(semantic): authenticate canonical intrinsic owners"
```

**Completion invariant:** No source registration or frozen import path can assign `IntrinsicTypeOwner::Record`, tuple/pack owners, or any other source-declared intrinsic family to a noncanonical declaration.

---

# Task 2: Introduce One Intrinsic Projection Authority Resolver and Route Live/Artifact Paths Through It

**Files:**
- Modify: `telos-semantic/src/types/type_member.rs`
- Modify: `telos-semantic/src/types/projection.rs` — `selected_record_fields_row`, `normalize_intrinsic_projection`
- Modify: `telos-semantic/src/artifact/type_import.rs` — ordinary and scoped `TypeMemberProjection` import
- Test: `telos-semantic/tests/semantic/foundations/type_members.rs`
- Test: existing artifact/type reconstruction test module closest to `artifact/type_import.rs`; if no direct harness exists, use `telos-semantic/tests/semantic/integration/metadata.rs`

**Interfaces:**

Produce a single authority object, approximately:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedIntrinsicTypeOperation {
    pub owner: IntrinsicTypeOwner,
    pub operation: IntrinsicTypeOperation,
    pub source_declaration: Option<TypeMemberDeclarationId>,
    pub signature: TypeMemberSignature,
}

pub fn resolve_intrinsic_projection_operation(
    store: &TypeStore,
    declarations: Option<&DeclarationTypeTable>,
    subject: &ProjectionSubject,
    selector: &TypeMemberSelector,
    arguments: &[TypeMemberArgument],
    source_declaration: Option<&TypeMemberDeclarationId>,
    result_kind: KindId,
) -> Result<ResolvedIntrinsicTypeOperation, TypeMemberApplicationError>;
```

Use existing local error types if they already capture the necessary distinctions. Required semantics:
- identify intrinsic owner from subject;
- authenticate any source declaration against the canonical owner;
- require selector/source selector agreement;
- resolve exactly one `IntrinsicTypeOperation`;
- validate arity and argument domains with `validate_type_member_arguments`;
- validate `result_kind` against `IntrinsicTypeOperation::signature_kinds()`.

- [ ] **Step 1: Add a forged-source regression**

Add:

```rust
#[test]
fn forged_record_fields_source_owner_cannot_reduce_intrinsic_projection() {
    // Build a Record::Fields-shaped projection with a valid selector but
    // source_declaration.owner set to a different nominal declaration.
    // Normalization must not return the underlying row as an authenticated result.
}
```

The test must specifically defeat the current `selected_record_fields_row()` shortcut, not only `normalize_intrinsic_projection()`.

- [ ] **Step 2: Run the new test and confirm it fails**

```bash
cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::forged_record_fields_source_owner_cannot_reduce_intrinsic_projection \
  -- --exact --nocapture
```

Expected before implementation: forged source can pass the weaker local owner test or otherwise reach a reduction path inconsistent with the main normalizer.

- [ ] **Step 3: Implement the shared resolver in `type_member.rs`**

Do not teach it how to reduce tuple/record/pack values. It is authority only.

Keep this separation:

```text
resolve_intrinsic_projection_operation
    = identity + authorization + signature checking

normalize_intrinsic_projection
    = reduction/evaluation after successful resolution
```

For intrinsic subjects without a source declaration, allow only the existing domain-neutral cases already intentionally supported. A source-authored public intrinsic projection must preserve and authenticate `source_declaration`.

- [ ] **Step 4: Replace local authentication in `projection.rs`**

`normalize_intrinsic_projection()`:
- call the shared resolver first;
- dispatch only on `resolved.operation`.

`selected_record_fields_row()`:
- stop inferring “Record” from `source.owner == nominal owner`;
- either accept an already resolved `ResolvedIntrinsicTypeOperation`, or receive enough context to invoke the shared resolver;
- only expose a row when the resolved operation is exactly `RecordFields`.

- [ ] **Step 5: Harden artifact import**

Ordinary import branch at current `artifact/type_import.rs:531–580`:
- reconstruct subject/selector/args/source;
- call the shared authority validator before interning;
- reject source-owner mismatch, selector mismatch, invalid argument domain, and result-kind mismatch.

Scoped branch at current `:1350–1397`:
- validate all invariant information available before substitution;
- at minimum: source selector/owner identity, operation identity, argument count/kinds that are statically knowable, and stored `result_kind`;
- leave only genuinely substitution-dependent facts deferred.

Artifact errors must be referential/validation failures, not silently downgraded to source-less projections.

- [ ] **Step 6: Add artifact tamper test**

Add a round-trip/tamper case:

```rust
#[test]
fn artifact_import_rejects_type_member_projection_with_forged_intrinsic_source_owner() {
    // Export a valid source projection.
    // Replace only the source owner in the wire node with a different stable declaration.
    // Import must fail closed.
}
```

- [ ] **Step 7: Run focused coverage**

```bash
cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::forged_record_fields_source_owner_cannot_reduce_intrinsic_projection \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::record_fields_projection_preserves_exact_row_identity \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic \
  semantic::integration::metadata::metadata_projection_retains_selected_source_type_member_identity \
  -- --exact --nocapture
```

Also run the new artifact tamper test by exact name.

- [ ] **Step 8: Commit**

```bash
git add telos-semantic/src/types/type_member.rs \
        telos-semantic/src/types/projection.rs \
        telos-semantic/src/artifact/type_import.rs \
        telos-semantic/tests/semantic/foundations/type_members.rs \
        telos-semantic/tests/semantic/integration/metadata.rs
git commit -m "fix(types): centralize intrinsic projection authority"
```

**Completion invariant:** There is exactly one source of truth for `(subject family, source declaration, selector, arguments, result kind) → intrinsic operation`, and both live normalization and imported type graphs use it.

---

# Task 3: Make Structural Map Application Lossless and Remove Failure-as-Identity

**Files:**
- Modify: `telos-semantic/src/types/projection.rs` — `map_structural_payload`, `map_record_row_data`, tuple/record/surface map branches, `normalize_type_pack_lane`, `normalize_labeled_type_pack_lane`
- Read: `telos-semantic/src/types/application.rs` — `TypeApplicationError`
- Test: `telos-semantic/tests/semantic/foundations/type_members.rs`

**Interfaces:**

Replace `Option<TypeId>`-style structural mapping with an explicit carrier. Prefer keeping the public normalizer enum as the terminal vocabulary:

```rust
struct MappedPayload {
    ty: TypeId,
    symbolic: bool,
}

fn map_structural_payload(
    store: &mut TypeStore,
    transform: TypeId,
    payload: TypeId,
    context: &mut ProjectionNormalizationContext<'_>,
) -> Result<MappedPayload, ProjectionNormalizationResult>;
```

Rules:
- successful child `Normalized(t)` → `MappedPayload { ty: t, symbolic: false }`;
- successful child `Symbolic(t)` → `MappedPayload { ty: t, symbolic: true }`;
- `Cancelled`, `BudgetExceeded`, `Blocked`, `Dynamic`, `Unknown`, `Recursive`, `Ambiguous`, `InternalFailure`, `Incomplete` → propagate unchanged;
- `TypeApplicationError` after the map transform has already been validated as `Type -> Type` is an invariant failure, not identity. Convert it to `ProjectionNormalizationResult::InternalFailure(error.to_string().into())` or a more specific existing internal-failure constructor.

- [ ] **Step 1: Add a nested transform-failure regression**

Add a test covering at least:
- positional pack map;
- labeled pack map;
- record row map;
- one surface/protocol route payload map.

Use a transform whose kind/application fails for the mapped payload and assert the original payload is **not** returned as a successful mapped result.

Recommended test name:

```rust
#[test]
fn structural_maps_never_treat_transform_application_failure_as_identity()
```

- [ ] **Step 2: Run it**

```bash
cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::structural_maps_never_treat_transform_application_failure_as_identity \
  -- --exact --nocapture
```

Expected before implementation: pack lanes contain unchanged elements because of `.unwrap_or(element)`; other paths may collapse to `None`/symbolic fallback.

- [ ] **Step 3: Replace `map_structural_payload()`**

Delete `.ok()?` + `.type_id()` collapse.

Make operational outcomes explicit.

- [ ] **Step 4: Delete both pack fallback sites**

Current code near `projection.rs:1898` and `:1921` contains:

```rust
store.apply_type_form(transform_fn, &[element]).unwrap_or(element)
```

and the labeled equivalent.

Replace them with the same shared mapping helper used by tuple/record/surface maps.

- [ ] **Step 5: Propagate symbolic status through every reconstructed container**

A container with any symbolic child is `ProjectionNormalizationResult::Symbolic(container)`, not `Normalized(container)`.

Do not infer “symbolic” by comparing IDs; use the child result status.

- [ ] **Step 6: Run current regression anchors**

```bash
cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::symbolic_pack_maps_preserve_domain_and_source_member_identity \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::source_visible_complete_pack_lane_projections_keep_canonical_member_declarations \
  -- --exact --nocapture
```

- [ ] **Step 7: Commit**

```bash
git add telos-semantic/src/types/projection.rs \
        telos-semantic/tests/semantic/foundations/type_members.rs
git commit -m "fix(types): preserve structural map outcomes"
```

**Completion invariant:** Map semantics are homomorphic over normalization state and never invent identity behavior.

---

# Task 4: Make `RecordRowMap` Idempotent and Preserve Open Tuple Lanes

**Files:**
- Modify: `telos-semantic/src/types/projection.rs`
- Modify: `telos-semantic/src/types/store.rs` — `project_positionals`, `project_labeled`, `project_complete`
- Test: `telos-semantic/tests/semantic/foundations/type_members.rs`

**Interfaces:**

Introduce explicit concrete-lane APIs if necessary:

```rust
pub fn try_project_closed_positionals(&mut self, ty: TypeId) -> Result<TypeId, PackFormationError>;
pub fn try_project_closed_labeled(&mut self, ty: TypeId) -> Result<TypeId, PackFormationError>;
```

Keep or adapt current public helpers only if callers cannot mistake “open lane truncated to known prefix” for a complete projection.

- [ ] **Step 1: Add idempotence test**

```rust
#[test]
fn record_row_map_normalization_is_status_and_identity_idempotent() {
    // normalize(x) -> y
    // normalize(y) -> exactly y, with Normalized status both times
}
```

The key second normalization is the synthesized authenticated `Record::Fields` projection.

- [ ] **Step 2: Add open tuple lane test**

```rust
#[test]
fn open_tuple_lane_projections_preserve_remainders_symbolically() {
    // Build tuple with positional and/or labeled remainder.
    // Positionals/Labeled/Complete must not return a closed pack containing
    // only known prefix elements.
}
```

Assert that the result remains a canonical symbolic lane projection carrying source identity where required.

- [ ] **Step 3: Run both and observe current failures**

```bash
cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::record_row_map_normalization_is_status_and_identity_idempotent \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic \
  semantic::foundations::type_members::open_tuple_lane_projections_preserve_remainders_symbolically \
  -- --exact --nocapture
```

- [ ] **Step 4: Fix authenticated `RecordFields` reduction**

Once Task 2 has trustworthy authority, a concrete authenticated `Record::Fields` must return the exact row carrier as `Normalized`, not `Symbolic`.

Do not add a second row-normal-form type.

- [ ] **Step 5: Stop concrete lane projection on open tuples**

In the normalizer:
- inspect `TupleType::{positional_remainder,labeled_remainder}`;
- closed requested lane → use concrete store helper;
- open requested lane → retain canonical symbolic projection;
- complete lane is concrete only when both sub-lanes are closed or already complete canonical packs.

In the store:
- make it impossible for `project_positionals` / `project_labeled` to silently omit remainders;
- either return an error for open lanes or rename concrete helpers to advertise “closed only.”

- [ ] **Step 6: Run the full type-member foundation module**

```bash
cargo test -p telos-semantic --test semantic semantic::foundations::type_members -- --nocapture
```

- [ ] **Step 7: Commit**

```bash
git add telos-semantic/src/types/projection.rs \
        telos-semantic/src/types/store.rs \
        telos-semantic/tests/semantic/foundations/type_members.rs
git commit -m "fix(types): preserve open lanes and map idempotence"
```

**Completion invariant:** `normalize(normalize(x))` is stable in both representation and status for structural intrinsic maps, and no open tuple remainder can disappear through lane projection.

---

# Task 5: Stabilize Durable Hashing and Make Record Metadata Capability Explicit

**Files:**
- Verify/conditionally modify: `telos-type-meta/src/stable_hash.rs`
- Modify: `telos-semantic/src/metadata/export.rs`
- Test: `telos-type-meta/src/stable_hash.rs`
- Test: `telos-semantic/tests/semantic/integration/metadata.rs`

This task is deliberately before adding a new persisted query family.

- [ ] **Step 1: Run stable-hash goldens without changing constants**

```bash
cargo test -p telos-type-meta stable_hash::tests::golden_digests_are_pinned -- --exact --nocapture
cargo test -p telos-type-meta stable_hash::tests::chunking_does_not_change_the_digest -- --exact --nocapture
```

If they pass, **do not edit `StableHasher`**. Record the pass and proceed.

If a golden fails:
1. identify which primitive (`empty`, raw bytes, multiword, composite `Hash`) differs;
2. fix implementation, not golden constants, unless a deliberate `QUERY_FINGERPRINT_ABI` bump is approved;
3. run all stable-hash tests.

- [ ] **Step 2: Add metadata capability characterization**

Current `TypeData::Record` export chooses generalized form with `self.query_fingerprints`. Add a test proving representation capability is determined by metadata/schema profile rather than whether query fingerprints are being computed.

Recommended name:

```rust
#[test]
fn generalized_record_metadata_capability_is_independent_of_query_fingerprint_mode()
```

The same semantic record under the same schema/profile must not become lossy merely because fingerprint collection is disabled.

- [ ] **Step 3: Introduce an explicit capability predicate**

Prefer a private semantic predicate such as:

```rust
fn supports_general_record_rows(&self) -> bool
```

derived from the selected metadata/schema profile.

Use `query_fingerprints` only for fingerprinting behavior, not representability.

Legacy profiles:
- may encode only the subset they can represent losslessly;
- must fail closed for non-symbol keys/domains or typed anonymous remainders they cannot encode.

Reuse existing `legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains` coverage.

- [ ] **Step 4: Run metadata tests**

```bash
cargo test -p telos-semantic --test semantic \
  semantic::integration::metadata::legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic \
  semantic::integration::metadata::schema_v10_exports_open_tuple_and_anonymous_record_with_presence_and_remainders \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic \
  semantic::integration::metadata::generalized_record_metadata_capability_is_independent_of_query_fingerprint_mode \
  -- --exact --nocapture
```

- [ ] **Step 5: Commit**

```bash
git add telos-type-meta/src/stable_hash.rs \
        telos-semantic/src/metadata/export.rs \
        telos-semantic/tests/semantic/integration/metadata.rs
git commit -m "fix(metadata): make structural record capability explicit"
```

If `StableHasher` was unchanged, do not stage it.

**Completion invariant:** Durable hashing is known-good before new persisted query identity is introduced, and metadata profile—not an incidental hashing mode—controls structural representability.

---

# Task 6: Introduce `CallableDeclarationContract` as a Real Semantic Type

**Files:**
- Modify: `telos-semantic/src/signature.rs`
- Modify: `telos-semantic/src/checker/declaration_signature.rs`
- Modify: `telos-semantic/src/impls.rs` declaration-template carriers
- Modify: `telos-semantic/src/snapshot.rs`
- Modify: `telos-semantic/src/db/fingerprint.rs`
- Test: `telos-semantic/tests/semantic/incremental/checker_dependencies.rs`
- Test: relevant `signature.rs` / declaration-signature unit tests

**Interfaces:**

Add:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableDeclarationContract {
    pub callable: CallableId,
    pub owner: DeclarationId,
    pub side: DispatchSide,
    pub selector: Selector,
    pub generics: Option<GenericSignature>,
    pub parameters: Box<[CallableParameterSemantic]>,
    pub declared_return: DeclaredTypeFact,
    pub source: Option<SemanticSourceSpan>,
    pub implementation: ImplementationKind,
    pub native_id: Option<NativeSurfaceId>,
    pub effects: EffectSpec,
    pub raises: RaisesSpec,
    pub flow: ReturnFlowSpec,
    pub lifecycle: NativeLifecycleSpec,
    pub static_call_contract: StaticCallContract,
    pub is_final: bool,
    pub is_intrinsic: bool,
}
```

It intentionally excludes:

```rust
return_validation: ReturnContractValidation
inferred_return: Option<TypeKnowledge>
```

Add a table mirroring the lookup/frozen semantics needed by `CallableSignatureTable`:

```rust
pub struct CallableDeclarationContractTable { ... }
```

Add explicit composition/projection methods. Prefer:

```rust
impl CallableDeclarationContract {
    pub fn initial_return_validation(&self) -> ReturnContractValidation;
    pub fn to_effective_signature(
        &self,
        return_validation: ReturnContractValidation,
        inferred_return: Option<TypeKnowledge>,
    ) -> CallableSemanticSignature;
}
```

Do not make callers clone a `CallableSemanticSignature` and clear body fields.

- [ ] **Step 1: Add type-level separation tests**

Test:
- a contract has no body fields;
- two effective signatures differing only in validation/inferred result project to equal declaration contracts;
- contract fingerprint is equal for those effective signatures.

- [ ] **Step 2: Run tests and confirm the current helper is the only available separation**

The existing `callable_declaration_contract_fingerprint` clone-and-scrub helper demonstrates the missing type boundary.

- [ ] **Step 3: Refactor declaration formation to build contracts**

In `checker/declaration_signature.rs`, the current source constructors at:
- stored/delegated accessor formation near lines `50–220`;
- initializer formation near `780–845`;
- callable syntax formation near `1410–1455`;
- module/member entry points near `1473+` and `1658+`;

should produce a `CallableDeclarationContract` or a common declaration builder that returns one.

Avoid a broad mechanical rename that leaves `return_validation`/`inferred_return` embedded in declaration formation.

Generated stored-property/delegation products should carry declaration contracts as their canonical templates.

- [ ] **Step 4: Migrate declaration-only template carriers**

At minimum:
- `EffectiveCallableDefinition.signature: CallableSemanticSignature` → declaration-owned contract field/type;
- `ConditionalInherentMember.signature_template` → contract template;
- fallback conversion to an effective signature happens explicitly at the point where effective call/witness semantics are required.

`EffectiveInherentWitness.signature` may remain `CallableSemanticSignature`, because witness compatibility can depend on body-derived effective result knowledge.

- [ ] **Step 5: Add direct fingerprints**

Replace:

```rust
callable_declaration_contract_fingerprint(&CallableSemanticSignature, ...)
```

with:

```rust
pub fn callable_declaration_contract_input_fingerprint(
    contract: &CallableDeclarationContract,
    store: &TypeStore,
) -> InputFingerprint;

pub fn callable_declaration_contract_product_fingerprint(
    contract: &CallableDeclarationContract,
    store: &TypeStore,
) -> ProductFingerprint;
```

Keep a temporary projection compatibility helper only while Tasks 7–8 migrate call sites; delete it by the end of Task 8.

- [ ] **Step 6: Add snapshot retention**

Add `callable_declaration_contracts: Arc<CallableDeclarationContractTable>` to `SemanticSnapshot`.

Do not derive the table lazily from `callable_signatures` in consumers; that would retain the representation conflation.

- [ ] **Step 7: Run targeted signature/checker tests**

```bash
cargo test -p telos-semantic callable_declaration_contract -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::checker_dependencies -- --nocapture
```

- [ ] **Step 8: Commit**

```bash
git add telos-semantic/src/signature.rs \
        telos-semantic/src/checker/declaration_signature.rs \
        telos-semantic/src/impls.rs \
        telos-semantic/src/snapshot.rs \
        telos-semantic/src/db/fingerprint.rs \
        telos-semantic/tests/semantic/incremental/checker_dependencies.rs
git commit -m "refactor(semantic): split callable declaration contracts"
```

**Completion invariant:** Declaration semantics can be represented and fingerprinted without constructing or mutating body-derived effective signature state.

---

# Task 7: Add the Declaration-Contract Query and Split Body vs Effective-Signature Dependencies

**Files:**
- Modify: `telos-semantic/src/db/key.rs`
- Modify: `telos-semantic/src/db/product.rs`
- Modify: `telos-semantic/src/db/query.rs`
- Modify: `telos-semantic/src/checker/analysis.rs`
- Modify: `telos-semantic/src/checker/body.rs`
- Modify: `telos-semantic/src/checker/context.rs` if dependency recording helpers require it
- Modify: `telos-semantic/src/session.rs`
- Test: `telos-semantic/tests/semantic/incremental/callable_dependencies.rs`
- Test: `telos-semantic/tests/semantic/incremental/checker_dependencies.rs`
- Test: `telos-semantic/tests/semantic/integration/workspace.rs`

**Interfaces:**

Add:

```rust
QueryKey::CallableDeclarationContract(CallableId)
QueryKind::CallableDeclarationContract

SemanticProduct::CallableDeclarationContract(
    Arc<CallableDeclarationContractProduct>
)

pub struct CallableDeclarationContractProduct {
    pub contract: Arc<CallableDeclarationContract>,
    pub diagnostics: Arc<[SemanticDiagnostic]>,
}

SemanticDependency::CallableDeclarationContract(CallableId)
```

Provider:

```rust
pub fn query_callable_declaration_contract_with_inputs(
    db: &mut SemanticDb,
    callable: CallableId,
    unit: Arc<ParsedModuleUnit>,
    inputs: SignatureQueryInputs<'_>,
) -> QueryOutcome<Arc<CallableDeclarationContract>>;
```

Effective provider remains:

```rust
pub fn query_callable_signature_with_inputs(...) -> QueryOutcome<Arc<CallableSemanticSignature>>;
```

but its source declaration authority is the new contract product.

- [ ] **Step 1: Add dependency-graph regression**

Add a test with:
- ordinary body;
- direct recursive call;
- constructor initializer body.

Assert:
- every declared body has an edge to `CallableDeclarationContract(declaration_id)`;
- a nonrecursive body does **not** acquire an own `CallableSignature` edge merely to bind parameters/return requirement;
- a recursive call **does** create `CallableSignature(callable)`;
- constructor instance body consumes class-side factory contract via `ConstructorInitializationTable`.

Recommended name:

```rust
#[test]
fn callable_body_separates_declaration_contract_from_recursive_effective_signature()
```

- [ ] **Step 2: Run it and observe current conflation**

```bash
cargo test -p telos-semantic --test semantic \
  semantic::incremental::callable_dependencies::callable_body_separates_declaration_contract_from_recursive_effective_signature \
  -- --exact --nocapture
```

Current code at `db/query.rs:5455–5463` manufactures an own `SemanticDependency::CallableSignature`; the test should expose that.

- [ ] **Step 3: Add key/product enum variants exhaustively**

Update:
- `QueryKind::ALL` from 49 → 50;
- `QueryKind::as_str`;
- `QueryKey::kind`;
- product enum + accessors;
- any query metrics arrays/inventories indexed by `QueryKind::ALL`.

Do not touch portable artifact enums yet; Task 8 owns the vertical persistence update.

- [ ] **Step 4: Factor the existing signature provider**

Refactor the declaration-forming half of current `query_callable_signature_with_inputs()` into `query_callable_declaration_contract_with_inputs()`.

It must retain current declaration dependencies:
- `DeclarationShell` for nominal members;
- `LinkedInterface`;
- `ResolvedImports` / type-resolution products as currently recorded;
- `CallableDefinition` for conflict-admitted/effective source definition where applicable;
- generated declaration surface dependency for generated accessors.

Then make effective `CallableSignature` publication consume:
- `CallableDeclarationContract`;
- body-result authority when one exists;
- no own declaration syntax reconstruction.

Keep this task minimally invasive to inferred-result convergence: session may still compute inferred result temporarily, but publication must use the contract as declaration authority.

- [ ] **Step 5: Change `CallableBodyRequest`**

Replace:

```rust
declared_signature: Option<(&CallableId, &CallableSemanticSignature)>
```

with a declaration-contract reference.

Update body setup to read only:
- generic parameters;
- callable parameters;
- declared return;
- implementation/constructor declaration facts needed for checking.

This makes own-body consumption of `inferred_return` impossible by type.

- [ ] **Step 6: Migrate the semantic dependency enum**

Add `SemanticDependency::CallableDeclarationContract`.

Update:
- `semantic_dependency_query_key`;
- reverse conversion helper(s);
- static dependency artifact export/import if semantic dependencies are serialized;
- checker dependency snapshots/tests.

Do **not** replace ordinary call-site `CallableSignature` dependencies.

- [ ] **Step 7: Remove constructor class-side selector guessing**

In `declaration_signature_id_for_body`:
- module function → same ID;
- canonical constructor body → `ConstructorInitializationTable` factory;
- ordinary callable accepted definition/source member → same ID;
- remove the fallback that constructs a class-side same-selector ID merely because a source member exists.

Missing constructor authority becomes `Blocked`/failure according to existing query contract, never a guessed pairing.

- [ ] **Step 8: Run focused tests**

```bash
cargo test -p telos-semantic --test semantic semantic::incremental::callable_dependencies -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::checker_dependencies -- --nocapture
cargo test -p telos-semantic --test semantic semantic::integration::workspace -- --nocapture
```

- [ ] **Step 9: Commit**

```bash
git add telos-semantic/src/db/key.rs \
        telos-semantic/src/db/product.rs \
        telos-semantic/src/db/query.rs \
        telos-semantic/src/checker/analysis.rs \
        telos-semantic/src/checker/body.rs \
        telos-semantic/src/checker/context.rs \
        telos-semantic/src/session.rs \
        telos-semantic/tests/semantic/incremental/callable_dependencies.rs \
        telos-semantic/tests/semantic/incremental/checker_dependencies.rs \
        telos-semantic/tests/semantic/integration/workspace.rs
git commit -m "feat(semantic): add callable declaration contract query"
```

**Completion invariant:** Own-body declaration premises and recursive/invocation effective-signature reads have distinct query keys and edges.

---

# Task 8: Make Declaration Contracts Portable and Delete Callable Self-Edge Repair

**Files:**
- Modify: `telos-compiler-artifact/src/query.rs`
- Modify: `telos-semantic/src/artifact/query_policy.rs`
- Modify: `telos-semantic/src/artifact/export.rs`
- Modify: `telos-semantic/src/artifact/query.rs`
- Modify: `telos-semantic/src/artifact/callable_import.rs`
- Modify: `telos-semantic/src/artifact/query_product_import.rs`
- Modify: `telos-semantic/src/canonical_image.rs`
- Modify: `telos-semantic/src/incremental/format.rs` as needed by exhaustive matches
- Modify: `telos-semantic/src/db/query.rs`
- Modify: `telos-semantic/src/db/mod.rs`
- Test: `telos-semantic/tests/semantic/integration/canonical_image.rs`
- Test: `telos-compiler-artifact` query round-trip tests
- Test: incremental query policy tests

**Artifact design decision:** Add a **new logical query kind**, but reuse the existing physical callable-signature row.

Add:

```rust
PortableQueryKindV1::CallableDeclarationContract = 50
```

Do **not** renumber `1..49`.

Do **not** add a new `SemanticWorldV4` table merely to duplicate declaration fields. Instead:
- `product_family_is_valid_for_query_kind(CallableDeclarationContract, CallableSignature) == true`;
- the owner is `PortableQueryOwnerKeyV1::Callable`;
- row index points to `world.callable_signatures`;
- portable contract fingerprint serialization writes only declaration-owned fields, excluding `return_validation` and `inferred_return`.

This is a refinement from the earlier draft: it gives logical independence without an unnecessary wire-row family/schema expansion.

- [ ] **Step 1: Add artifact policy tests first**

Extend `all_49_query_kinds_have_an_explicit_persistence_contract` to 50 and add a direct assertion:

```rust
assert_eq!(
    canonical_query_persistence(QueryKind::CallableDeclarationContract),
    CanonicalQueryPersistence::EligibleStructural,
);
```

Required roots should become:

```text
DeclarationShell
CallableDeclarationContract
CallableSignature
DeclarationSurface
```

Retain `CallableSignature` as required for this migration; do not combine “introduce contract root” with “change downstream artifact compiler root profile.”

- [ ] **Step 2: Add portable product-family compatibility test**

In `telos-compiler-artifact`:

```rust
#[test]
fn callable_declaration_contract_uses_callable_signature_physical_row()
```

Assert:
- kind raw value is 50;
- product family is `CallableSignature`;
- owner validation checks the same stable callable;
- contract portable digest is unchanged when only wire `return_validation` / `inferred_return` changes.

That last assertion is critical.

- [ ] **Step 3: Implement portable kind and mappings**

Update:
- `PortableQueryKindV1::from_raw`;
- `profile_support`;
- any kind encoder/decoder;
- `artifact/query_policy::{portable_query_kind,query_kind_from_portable}`;
- `portable_query_owner_key` / typed owner conversion;
- `QueryKey::from_portable_owner` or equivalent root reconstruction;
- product-row count/validation functions.

- [ ] **Step 4: Implement contract-only portable digest**

Do not serialize the whole `CallableSignatureRecordV1` for this logical kind.

Factor a helper that writes only declaration-owned fields in a stable order. The effective signature kind continues to hash its existing complete semantics.

The wire test must prove:

```text
same declaration + different inferred return => same contract digest
same declaration + changed declared return   => different contract digest
```

- [ ] **Step 5: Reconstruct typed contract products**

In `artifact/callable_import.rs`, add:

```rust
pub(crate) fn reconstruct_callable_declaration_contract(
    record: &CallableSignatureRecordV1,
    ...
) -> Result<CallableDeclarationContract, ArtifactError>;
```

It may share parameter/generic/native-metadata reconstruction helpers with `reconstruct_callable_signature`, but it must not reconstruct body fields only to scrub them.

In canonical/query product import, promote a `SemanticProduct::CallableDeclarationContract` from the exact callable row and compute **local current-main** contract input/product fingerprints before publication.

- [ ] **Step 6: Update canonical image type checks**

Add `(QueryKey::CallableDeclarationContract(_), SemanticProduct::CallableDeclarationContract(_))` to typed product matching.

Add the contract to aggregate/current-row fingerprint checks appropriate to callable rows.

- [ ] **Step 7: Confirm incremental persistence**

Because the query is `EligibleStructural`, `incremental_query_persistence` should classify it as `ValueAndEvidence` without a special case.

Add/adjust stable key tests to prove portable owner identity is callable-based and relocation-independent.

- [ ] **Step 8: Remove relabel/repair mechanisms**

Now simplify `refresh_callable_signature_in_db`:
- it must recompute effective signature from current contract/body-result inputs;
- it must not walk old dependencies and call `record_dependency()` merely to replace fingerprints.

Delete `SemanticDb::sync_body_self_signature_edge`.

Delete any code that conditionally advances body/declaration-surface `CallableSignature` observations because “declaration_unchanged.”

A body that truly recursively consumes its own effective signature keeps that edge naturally and will re-run through convergence when the signature changes.

- [ ] **Step 9: Delete compatibility fingerprint scrubber**

Remove the old:

```rust
callable_declaration_contract_fingerprint(&CallableSemanticSignature, ...)
```

once no call site needs it.

- [ ] **Step 10: Run artifact/canonical/incremental tests**

```bash
cargo test -p telos-compiler-artifact query -- --nocapture
cargo test -p telos-semantic --test semantic semantic::integration::canonical_image -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::callable_dependencies -- --nocapture
cargo test -p telos-semantic artifact::query_policy -- --nocapture
```

- [ ] **Step 11: Commit**

```bash
git add telos-compiler-artifact/src/query.rs \
        telos-semantic/src/artifact/query_policy.rs \
        telos-semantic/src/artifact/export.rs \
        telos-semantic/src/artifact/query.rs \
        telos-semantic/src/artifact/callable_import.rs \
        telos-semantic/src/artifact/query_product_import.rs \
        telos-semantic/src/canonical_image.rs \
        telos-semantic/src/incremental \
        telos-semantic/src/db/query.rs \
        telos-semantic/src/db/mod.rs \
        telos-semantic/tests/semantic/integration/canonical_image.rs
git commit -m "feat(artifact): persist callable declaration contracts"
```

**Completion invariant:** Contract identity survives artifact/incremental round trips independently of body-derived signature state, and no DB API mutates an observed body edge solely to match a newer signature fingerprint.

---

# Task 9: Record Semantic Observations at Consumption Time and Make Live Publication Checked by Construction

**Files:**
- Modify: `telos-semantic/src/db/mod.rs`
- Modify: `telos-semantic/src/db/query.rs`
- Modify: query-backed resolver wrappers in `telos-semantic/src/checker/context.rs` as required
- Test: `telos-semantic/tests/semantic/incremental/checker_dependencies.rs`
- Test: DB unit tests in `telos-semantic/src/db/mod.rs`

**Interfaces:**

Add a first-class observation:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticObservation {
    pub dependency: QueryKey,
    pub observed_fingerprint: ProductFingerprint,
}
```

Prefer a DB observation API that binds product and fingerprint at the same read:

```rust
pub fn observe_product(
    &self,
    key: &QueryKey,
) -> Result<(Arc<SemanticProduct>, SemanticObservation), ObservationError>;
```

or typed helpers layered on it.

Add a live publication boundary:

```rust
pub enum LivePublicationError {
    StaleRevision { ... },
    StaleObservation {
        dependency: QueryKey,
        observed: ProductFingerprint,
        current: Option<ProductFingerprint>,
    },
    InvalidObservation(...),
    ImmutableCanonical(...),
}

pub fn publish_observed_product_ready(
    &mut self,
    ...,
    observations: impl IntoIterator<Item = SemanticObservation>,
) -> Result<(), LivePublicationError>;
```

Keep a clearly named trusted/import/bootstrap path for already-authenticated immutable products.

- [ ] **Step 1: Add stale-observation test**

Construct:
1. provider observes dependency fingerprint `D1`;
2. dependency republishes `D2`;
3. provider tries to publish with observation `D1`.

Assert publication:
- does not mutate product/dependency graph;
- returns `StaleObservation`, not a generic compiler/source failure.

- [ ] **Step 2: Run and confirm current gap**

Current `publish_current_product` validates dependencies only for `CallableBody` and `AttributeArgument`; other providers can bypass the check.

- [ ] **Step 3: Implement observation API**

`record_dependency()` may remain for transitional callers, but new provider code should receive the observation at lookup time rather than asking “what is current now?” at publication time.

Do not manufacture observations from stale saved dependency keys.

- [ ] **Step 4: Move validation into the live DB publication seam**

Replace the current key-specific check:

```rust
if matches!(key, CallableBody | AttributeArgument) {
    validate_publication_dependencies(...)
}
```

with checked live publication for all mutable semantic providers.

Bootstrap/artifact publication must be explicit and separately named/documented.

- [ ] **Step 5: Migrate callable body first**

Body publication is the highest-value first consumer:
- own contract;
- `CallableDefinition`;
- recursive/effective signatures;
- conformance dispatch;
- trait dispatch bucket;
- imported/module facts.

Capture each fingerprint at the semantic read.

The helper `callable_body_dependency_edges()` must stop “rebuilding exact validated edges” by querying current fingerprints after the fact; it should consume stored observations from the analysis/provider execution.

- [ ] **Step 6: Add reschedule translation**

At query/session boundary:

```text
LivePublicationError::StaleObservation
    -> discard provisional computation
    -> enqueue/retry provider
```

Do not call `query_failure()`.

- [ ] **Step 7: Run DB and checker dependency tests**

```bash
cargo test -p telos-semantic stale_observation -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::checker_dependencies -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::callable_dependencies -- --nocapture
```

- [ ] **Step 8: Commit**

```bash
git add telos-semantic/src/db/mod.rs \
        telos-semantic/src/db/query.rs \
        telos-semantic/src/checker/context.rs \
        telos-semantic/tests/semantic/incremental/checker_dependencies.rs \
        telos-semantic/tests/semantic/incremental/callable_dependencies.rs
git commit -m "refactor(db): publish exact semantic observations"
```

**Completion invariant:** A `Ready` live product is certified only against fingerprints actually consumed by that computation.

---

# Task 10: Separate Conformance Source Admission from Witness-Plan Reconsideration

**Files:**
- Modify: `telos-semantic/src/impls.rs`
- Modify: `telos-semantic/src/session.rs`
- Modify: `telos-semantic/src/snapshot.rs` if admission representation changes
- Test: `telos-semantic/tests/semantic/incremental/combined_conformance.rs`
- Test: `telos-semantic/tests/semantic/incremental/derived_conformance.rs`

**Interfaces:**

Evolve retained admission to an owner-oriented product. One acceptable shape:

```rust
pub struct ConformanceAdmissionProduct {
    pub source_impl: ImplId,
    pub heads: Box<[ConformanceHeadId]>,
    pub invalid_requirements: BTreeMap<ConformanceHeadId, BTreeSet<TraitRequirementId>>,
    pub invalid_members: BTreeSet<ConformanceHeadId>,
    pub associated_type_plans: BTreeMap<ConformanceHeadId, ConformanceAssociatedTypePlan>,
    pub fingerprint: ProductFingerprint,
}
```

Scheduling:

```rust
struct ConformanceWork {
    admission_rebuilds: BTreeSet<ImplId>,
    plan_reconsiderations: BTreeSet<ConformanceHeadId>,
}
```

- [ ] **Step 1: Add retained-admission test**

Scenario:
1. source impl text unchanged;
2. a dependency used by witness compatibility changes;
3. plan must reconsider;
4. source admission product must not be rebuilt.

Recommended test:

```rust
#[test]
fn retained_conformance_replans_without_rebuilding_source_admission()
```

- [ ] **Step 2: Run and confirm current conflation**

Current `publish_conformance_witness_plans(..., rebuild_impls: &BTreeSet<ImplId>, ...)` skips all heads whose `source_impl` is not in the rebuild set.

- [ ] **Step 3: Refactor worklist construction**

Source/module structural delta:
- rebuild admission for affected `ImplId`;
- enqueue all resulting heads for plan reconsideration.

Semantic dependency transition:
- enqueue exact `ConformanceHeadId`;
- do not reconstruct source admission.

- [ ] **Step 4: Change `publish_conformance_witness_plans` input**

Replace `rebuild_impls` with exact `replan_heads`.

First gate becomes:

```rust
if !replan_heads.contains(impl_id) {
    continue;
}
```

This is mandatory for combined conformances where one source impl contributes multiple heads.

- [ ] **Step 5: Preserve admission across snapshot revisions**

Only remove/rebuild admission when:
- source impl changed/removed;
- trait/header structural identity invalidated it;
- associated-type source plan changed.

Do not delete admission just because a witness candidate signature changed.

- [ ] **Step 6: Run conformance incremental suites**

```bash
cargo test -p telos-semantic --test semantic semantic::incremental::combined_conformance -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::derived_conformance -- --nocapture
```

- [ ] **Step 7: Commit**

```bash
git add telos-semantic/src/impls.rs \
        telos-semantic/src/session.rs \
        telos-semantic/src/snapshot.rs \
        telos-semantic/tests/semantic/incremental/combined_conformance.rs \
        telos-semantic/tests/semantic/incremental/derived_conformance.rs
git commit -m "refactor(conformance): separate admission from replanning"
```

**Completion invariant:** “Need to recompute witness choice” no longer implies “source impl admission is stale.”

---

# Task 11: Productize Exact Witness-Route Lookup, Including Negative Results

**Files:**
- Modify: `telos-semantic/src/impls.rs` — factor around `resolve_effective_inherent_witness`
- Modify: `telos-semantic/src/db/key.rs`
- Modify: `telos-semantic/src/db/product.rs`
- Modify: `telos-semantic/src/db/fingerprint.rs`
- Modify: `telos-semantic/src/db/query.rs`
- Modify: `telos-semantic/src/session.rs`
- Test: `telos-semantic/tests/semantic/incremental/combined_conformance.rs`
- Test: `telos-semantic/tests/semantic/incremental/derived_conformance.rs`

**Interfaces:**

Define an exact lookup key. It must contain enough identity to make absence meaningful without depending on hidden session context. For example:

```rust
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectiveWitnessRouteKey {
    pub target: TypeIdOrStableTargetKey, // choose relocation-stable semantic identity used by this DB
    pub lookup_owner: DeclarationId,
    pub selector: Selector,
    pub side: DispatchSide,
    pub ambient_constraints_fingerprint: ProductFingerprint,
}
```

Do not literally put `TypeId` into a portable key if that makes cross-session identity unstable. Reuse existing conformance-head/target stable identity machinery.

Product:

```rust
pub enum EffectiveWitnessRouteFact {
    Candidate(EffectiveInherentWitness),
    Deferred { ... },
    NotFound,
    Terminal(ConformanceCompleteness),
}
```

Query kind may remain **session-only/open-world** initially. The key requirement is exact dependency identity, especially `NotFound`.

- [ ] **Step 1: Add negative-to-positive test**

Scenario:
1. conformance requirement has no inherent witness route → exact route product is `NotFound`;
2. edit adds a matching inherent member while impl admission is unchanged;
3. route fingerprint changes;
4. only affected conformance head replans and selects the candidate.

Recommended name:

```rust
#[test]
fn negative_witness_route_becoming_present_replans_exact_conformance_head()
```

- [ ] **Step 2: Factor existing resolver, do not duplicate it**

`resolve_effective_inherent_witness()` remains the selection algorithm.

The query provider owns:
- key/input identity;
- observations of dispatch surface, conditional impl applicability/proofs, and callable contract/signature;
- conversion of `NotFound` into a stable product.

- [ ] **Step 3: Add key/product/fingerprint**

Classify persistence conservatively:
- session-only/open-world until portable key and closed candidate set are proven;
- do not force it into `.telosc` in this task.

- [ ] **Step 4: Change witness-plan computation to consume route products**

Remove ad hoc `observed_definitions` as the primary dependency model.

A witness plan should observe:
- `TraitSurface`;
- exact required declaration contract;
- exact `EffectiveWitnessRoute` result, including absence;
- selected candidate effective signature if compatibility consumes body-derived result;
- associated-type plan/data-component facts as exact products.

- [ ] **Step 5: Publish witness plans through checked observations**

Use Task 9’s live publication boundary.

A candidate becoming present changes the route product and therefore invalidates the plan naturally; no broad `signatures_changed` scan should be necessary for this reason.

- [ ] **Step 6: Run focused suites**

```bash
cargo test -p telos-semantic --test semantic \
  semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head \
  -- --exact --nocapture

cargo test -p telos-semantic --test semantic semantic::incremental::combined_conformance -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::derived_conformance -- --nocapture
```

- [ ] **Step 7: Commit**

```bash
git add telos-semantic/src/impls.rs \
        telos-semantic/src/db/key.rs \
        telos-semantic/src/db/product.rs \
        telos-semantic/src/db/fingerprint.rs \
        telos-semantic/src/db/query.rs \
        telos-semantic/src/session.rs \
        telos-semantic/tests/semantic/incremental/combined_conformance.rs \
        telos-semantic/tests/semantic/incremental/derived_conformance.rs
git commit -m "feat(conformance): track exact witness routes"
```

**Completion invariant:** Witness absence is a fingerprinted fact, so negative→positive edits invalidate the exact consumers without reconstructing unrelated source state.

---

# Task 12: Correct Generic-Conformance Query Reuse, Controls, Nested Observations, and Recursive Suspension

**Files:**
- Modify: `telos-semantic/src/db/query.rs` — `refresh_generic_conformance_root`
- Modify: `telos-semantic/src/generic_evidence.rs` — `ConformanceProofContext`, recursive evaluator observation hook
- Modify: `telos-semantic/src/session.rs` — `refresh_observed_generic_conformance_roots`
- Test: `telos-semantic/tests/semantic/incremental/generic_contracts.rs`
- Test: `telos-semantic/tests/semantic/incremental/derived_conformance.rs`

**Interfaces:**

Extend proof context with global-observation collection that does not include lexical assumptions:

```rust
pub struct ConformanceProofObservationSink {
    pub propositions: BTreeSet<GenericConformanceKey>,
    // optionally exact conformance/route observations already consumed
}
```

`refresh_generic_conformance_root` must accept caller controls:

```rust
pub(crate) fn refresh_generic_conformance_root(
    ...,
    budget: QueryBudget,
    cancel: &CancellationToken,
) -> QueryOutcome<()>;
```

Use existing:

```rust
ConformanceProofContext::with_budget_and_cancellation(...)
```

- [ ] **Step 1: Add “reuse before execution” test**

Measure provider-execution metrics:
1. compute exact proposition;
2. no input changes;
3. request refresh;
4. assert proof evaluator did not execute again.

Recommended name:

```rust
#[test]
fn unchanged_generic_conformance_root_reuses_before_proof_execution()
```

Current code executes proof before `validate_reuse_timed`.

- [ ] **Step 2: Add nested invalidation test**

A root proof consumes nested global proposition `P2`.
Change only `P2`’s relevant route/conformance input.
Assert root `P1` is invalidated through an explicit dependency edge.

- [ ] **Step 3: Add cancellation/budget propagation test**

Use a cancelled token or minimal budget. Assert result is `Cancelled` / `BudgetExceeded` from the caller’s controls, not an independent default session.

- [ ] **Step 4: Move reuse decision before evaluation**

Compute only direct input identity needed for validation.

If cached product + recorded dependencies are current:
- return reused product;
- do not construct/run proof context.

Only on a miss:
- create proof context;
- attach derived rules;
- attach session budget/cancel;
- evaluate.

- [ ] **Step 5: Record nested global proposition observations**

When recursive proof evaluates another **global context-independent** `GenericConformanceKey`, record that proposition as a dependency.

Do not record:
- lexical assumed evidence;
- branch-local proof-condition evidence;
- purely memoized local equivalence/subtype reasoning as global proof roots.

- [ ] **Step 6: Handle `RecursiveFixpoint` as suspension**

`ProofMemoState::Visiting` may continue to return `Blocked(BlockReason::RecursiveFixpoint)` internally.

At the scheduler boundary:
- retain the proposition as suspended;
- do not publish a final missing/failed product;
- retry after relevant SCC/product transitions;
- if the SCC remains ungrounded at fixed point, report the existing explicit recursive/blocked semantic state.

- [ ] **Step 7: Run proof suites**

```bash
cargo test -p telos-semantic --test semantic semantic::incremental::generic_contracts -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::derived_conformance -- --nocapture
```

- [ ] **Step 8: Commit**

```bash
git add telos-semantic/src/db/query.rs \
        telos-semantic/src/generic_evidence.rs \
        telos-semantic/src/session.rs \
        telos-semantic/tests/semantic/incremental/generic_contracts.rs \
        telos-semantic/tests/semantic/incremental/derived_conformance.rs
git commit -m "fix(conformance): make generic proof queries incremental"
```

**Completion invariant:** An unchanged proof root is reusable without executing the proof engine; nested global propositions participate in the DB dependency graph; lexical assumptions remain local.

---

# Task 13: Replace Phase-Specific Settlement with a Transition-Driven Semantic Convergence Driver

**Files:**
- Modify: `telos-semantic/src/session.rs`
- Modify: `telos-semantic/src/db/mod.rs` only for small scheduling helpers if necessary
- Modify: `telos-semantic/src/signature.rs` / dispatch tables only where effective result publication becomes provider-owned
- Test: `telos-semantic/tests/semantic/incremental/callable_dependencies.rs`
- Test: `telos-semantic/tests/semantic/incremental/combined_conformance.rs`
- Test: `telos-semantic/tests/semantic/incremental/generic_contracts.rs`
- Test: `telos-semantic/tests/semantic/integration/workspace.rs`

**Interfaces:**

Introduce an internal work state:

```rust
#[derive(Default)]
struct SemanticConvergenceWork {
    callable_bodies: BTreeSet<CallableId>,
    callable_signatures: BTreeSet<CallableId>,
    conformance_heads: BTreeSet<ConformanceHeadId>,
    generic_proofs: BTreeSet<GenericConformanceKey>,
    module_bindings: BTreeSet<ModuleId>,
    validation_only: BTreeSet<QueryKey>,
    suspended_recursive: BTreeSet<QueryKey>,
}
```

The exact fields may differ, but work domains must be explicit.

- [ ] **Step 1: Add cross-domain convergence test**

Create one edit sequence where:
1. body effective return changes;
2. witness compatibility changes;
3. conformance plan changes;
4. generic proof changes;
5. a caller/module binding depending on that proof/signature updates;
6. final snapshot matches a cold rebuild.

Recommended name:

```rust
#[test]
fn semantic_convergence_reaches_same_fixed_point_as_cold_rebuild()
```

- [ ] **Step 2: Build one central transition router**

Use existing:
- `revision_product_changes()`;
- `changed_direct_consumers_since(...)`;
- `current_revalidation_candidates()`.

Map changed `QueryKey` to the provider queue that owns recomputation. Do not hard-code “all changed signatures → rebuild all impls.”

- [ ] **Step 3: Fold the existing body downstream loop into the driver**

The current loop around `session.rs:9203+` already consumes product transitions but filters largely to `CallableBody`.

Generalize it instead of writing another loop beside it.

- [ ] **Step 4: Fold conformance replanning into the driver**

Remove repeated phase calls whose only purpose is “run plans again after signatures changed.”

A `CallableSignature`, witness-route, trait-surface, associated-plan, or data-component product transition should enqueue exact dependent `ConformanceDispatch` roots through DB edges.

- [ ] **Step 5: Fold generic-root refresh into the driver**

Replace broad repeated `refresh_observed_generic_conformance_roots()` scans where the dependency graph now gives exact consumers.

Keep a one-time seed for previously observed negative proofs if necessary until every negative candidate set has an exact product edge; remove the broad scan when exact route/bucket inputs cover it.

- [ ] **Step 6: Fold module-value body refinement into the driver**

Remove semantic participation decisions based on `Arc::ptr_eq`.

A body’s exact module-value environment must be represented in:
- direct input fingerprint and/or
- exact `ModuleStaticBindings` / module-value dependency observations.

- [ ] **Step 7: Move inferred-result publication behind effective signature provider**

The current helpers:
- `refresh_body_inferred_result`;
- `retract_stale_unseeded_callable_result_cycles`;

mutate `CallableSignatureTable` then republish.

Refactor so the convergence driver computes/withholds inferred-result facts, and `CallableSignature` provider composes:
- declaration contract;
- body validation;
- publishable inferred result.

Do not mutate a previously published signature object and then repair its edges.

- [ ] **Step 8: Recompute SCCs from current result-dependency edges**

`withheld_cycle_callables` cannot be treated as immutable if later dispatch/overload/signature changes alter `direct_result_dependency`.

Recompute affected SCCs when relevant body/signature product transitions change the graph.

No fixed pass count. Existing query budget/cancellation bounds the process.

- [ ] **Step 9: Add fixed-point assertions**

Before snapshot publication assert:
- no queued provider work;
- no stale current dependency edges for products entering the snapshot;
- no provisional signature/body pair with mismatched contract;
- all nonterminal suspended SCCs have an explicit blocked/cycle classification.

- [ ] **Step 10: Run convergence-heavy suites**

```bash
cargo test -p telos-semantic --test semantic semantic::incremental::callable_dependencies -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::combined_conformance -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental::generic_contracts -- --nocapture
cargo test -p telos-semantic --test semantic semantic::integration::workspace -- --nocapture
```

- [ ] **Step 11: Commit**

```bash
git add telos-semantic/src/session.rs \
        telos-semantic/src/db/mod.rs \
        telos-semantic/src/signature.rs \
        telos-semantic/tests/semantic/incremental/callable_dependencies.rs \
        telos-semantic/tests/semantic/incremental/combined_conformance.rs \
        telos-semantic/tests/semantic/incremental/generic_contracts.rs \
        telos-semantic/tests/semantic/integration/workspace.rs
git commit -m "refactor(session): converge semantic products by transitions"
```

**Completion invariant:** Final snapshot publication is a fixed-point operation over exact query-product transitions, not the accidental result of several hand-ordered partial loops.

---

# Task 14: Make Diagnostics Product-Owned Instead of Phase-Owned

**Files:**
- Modify: `telos-semantic/src/session.rs`
- Modify: `telos-semantic/src/db/product.rs` where products lack owner-local diagnostics
- Modify: `telos-semantic/src/snapshot.rs`
- Test: `telos-semantic/tests/semantic/incremental/diagnostic_retirement.rs`
- Test: `telos-semantic/tests/semantic/integration/workspace.rs`

**Target representation:**

Prefer:

```rust
type QueryDiagnosticIndex = BTreeMap<QueryKey, Arc<[SemanticDiagnostic]>>;
```

or an equivalent product-owned aggregation.

- [ ] **Step 1: Add diagnostic replacement/retirement test**

Scenario:
1. query product emits diagnostic;
2. edit recomputes owner product and diagnostic disappears/changes;
3. only old owner contribution is removed;
4. diagnostics from unrelated modules/products remain.

- [ ] **Step 2: Attach diagnostics to canonical owners**

Natural owners:
- `CallableDeclarationContract`;
- `CallableBody`;
- `CallableSignature` only for diagnostics genuinely produced by effective composition;
- `ConformanceDispatch`;
- `GenericConformance` if it publishes diagnostics;
- module/static-binding products.

- [ ] **Step 3: Reduce manual diagnostic lifecycle sets**

`semantic_work_modules`, `diagnostic_work_modules`, and `retained_diagnostic_modules` may remain scheduling accelerators, but they must not determine which diagnostic is semantically alive.

- [ ] **Step 4: Aggregate module diagnostics at snapshot/publication boundary**

A module diagnostic view should be a projection over current product-owned contributions plus module/linker diagnostics.

- [ ] **Step 5: Run diagnostic retirement and workspace suites**

```bash
cargo test -p telos-semantic --test semantic semantic::incremental::diagnostic_retirement -- --nocapture
cargo test -p telos-semantic --test semantic semantic::integration::workspace -- --nocapture
```

- [ ] **Step 6: Commit**

```bash
git add telos-semantic/src/session.rs \
        telos-semantic/src/db/product.rs \
        telos-semantic/src/snapshot.rs \
        telos-semantic/tests/semantic/incremental/diagnostic_retirement.rs \
        telos-semantic/tests/semantic/integration/workspace.rs
git commit -m "refactor(diagnostics): own diagnostics by semantic product"
```

**Completion invariant:** A diagnostic’s lifetime follows the exact semantic product that produced it, not an orchestration phase/module worklist.

---

# Task 15: Align Metadata with the New Semantic Authority Boundaries

**Files:**
- Modify: `telos-semantic/src/metadata/export.rs`
- Modify: `telos-semantic/src/metadata/reachability.rs` if callable contract reachability changes
- Modify: `telos-semantic/src/artifact/callable_import.rs` only if public metadata and compiler-image callable records share helpers
- Test: `telos-semantic/tests/semantic/integration/metadata.rs`

This task closes the residual metadata regressions only after declaration/effective semantics are separated.

- [ ] **Step 1: Add algebraic-phase authority regression**

Current:
- `algebraic_shape()` consumes `DataSemanticTable` / `EnumSemanticTable`;
- `algebraic_phase(kind)` independently derives phase by walking `KindData`.

Add a test where semantic declaration authority and a superficial kind-derived interpretation could diverge. Assert metadata follows the canonical declaration semantic product.

- [ ] **Step 2: Refactor `algebraic_phase` to consume declaration semantics**

Do not keep shape product-owned while phase is independently re-derived.

Either:
- add phase to data/enum semantic product and export it; or
- introduce a shared declaration-algebraic classifier consumed by both formation and metadata.

- [ ] **Step 3: Test compiler-inferred return provenance**

Current exporter at `metadata/export.rs:3108+` emits known `sig.inferred_return` with `PublishedTypeAuthority::CompilerInferred`.

Add tests for:
- declared return known → published effective return remains declaration authority;
- declared return unknown + settled inferred result → effective slot is `CompilerInferred`;
- declaration-contract export remains unchanged when only inferred return changes;
- artifact restore preserves both declared and effective provenance.

- [ ] **Step 4: Verify generic binder modes**

Use current `GenericParameterMode` export sites. Add/retain coverage for:
- proper type parameter;
- positional pack;
- labeled pack;
- complete pack;
- round-trip through metadata/artifact.

Do not “fix” a binder-mode test by changing only presenter metadata if the wrong mode originated in semantic formation.

- [ ] **Step 5: Run metadata suite**

```bash
cargo test -p telos-semantic --test semantic semantic::integration::metadata -- --nocapture
```

- [ ] **Step 6: Commit**

```bash
git add telos-semantic/src/metadata/export.rs \
        telos-semantic/src/metadata/reachability.rs \
        telos-semantic/src/artifact/callable_import.rs \
        telos-semantic/tests/semantic/integration/metadata.rs
git commit -m "fix(metadata): consume canonical semantic authority"
```

**Completion invariant:** Metadata is a projection of canonical semantic products, not a second inference engine.

---

# Task 16: Close Residual Static-Pack, Associated-Static, Hierarchy, and Export Regressions at Their Actual Owners

This task is intentionally conditional: run the tests first. If a group passes after Tasks 1–15, do not make speculative edits.

## Task 16A: Static pack storage/equality

**Files:**
- Verify/modify: `telos-semantic/src/static_value/store.rs`
- Test: `telos-semantic/tests/semantic/foundations/static_values_pack.rs`

- [ ] Run:

```bash
cargo test -p telos-semantic --test semantic \
  semantic::foundations::static_values_pack::static_pack_storage_slicing_and_equality \
  -- --exact --nocapture
```

This test already covers:
- O(1) shared backing;
- slice-of-slice;
- 512 alternating lane slices;
- range errors;
- duplicate labels;
- foreign store rejection;
- representation-distinct `semantic_eq`, `semantic_hash`, `content_fingerprint`.

If it fails, fix `StaticValueStore::{intern_pack_slice,pack_* accessors,semantic_eq,semantic_hash,content_fingerprint}` at the representation layer. Do not special-case the test.

## Task 16B: Associated static-domain/case query chain

**Files:**
- `telos-semantic/src/db/query.rs`
- `telos-semantic/src/checker/algebraic_declaration.rs`
- `telos-semantic/src/types/annotation.rs`
- `telos-semantic/src/artifact/static_case_import.rs`
- relevant incremental/integration tests

Verify the chain:

```text
AssociatedStaticDomainDeclaration
    -> StaticDomainCaseCatalog
    -> StaticCaseSignature
    -> StaticDefinition / dependent annotation
```

Each exact query must record its provider edge; a missing case must not be cached as an unowned absence.

## Task 16C: Hierarchy/exact-case relation

**Files:**
- `telos-semantic/src/types/relation.rs` — `check_subtype_impl`
- hierarchy product/query code

Current relation order already has:
- exact-case vs exact-case around `829–844`;
- exact-case → enum fallback;
- later nominal/applied/exact-case → behavioral surface around `1100`.

If the prior unreachable-pattern warning remains, remove `ExactCase` from the later branch only after proving the earlier exact-case fallback fully covers intended surface behavior. Prefer factoring exact-case behavioral-surface routing before general enum fallback if semantics require it; do not silence the warning with `#[allow(unreachable_patterns)]`.

Add a focused regression proving the intended exact-case→surface behavior.

## Task 16D: Duplicate exports

**Files:**
- `telos-modules/src/interface.rs`
- `telos-modules/tests/interface_extraction.rs`

Run:

```bash
cargo test -p telos-modules --test interface_extraction iface_07_duplicate_export_rejected -- --exact --nocapture
cargo test -p telos-modules --test interface_extraction iface_10_data_and_class_duplicate_name_rejected -- --exact --nocapture
```

The current selector-aware exception allowing multiple inline `export fn` arms with the same exact selector is intentional only if they represent one typed local-function route. Any other collision must remain `DuplicateExportRoute`/`DuplicateBehaviorSelector`.

- [ ] **Commit only actual residual changes**

```bash
git add <only files changed for failing residual groups>
git commit -m "fix(semantic): close residual authority regressions"
```

**Completion invariant:** No residual failure is patched in a higher orchestration layer when its owner is static storage, relation semantics, static-case query identity, or module-interface admission.

---

# Task 17: Full Certification — Source, Incremental, Artifact, Revert, and Cancellation Equivalence

**Files:**
- Test additions only where a missing certification scenario is not represented:
  - `telos-semantic/tests/semantic/integration/workspace.rs`
  - `telos-semantic/tests/semantic/integration/canonical_image.rs`
  - `telos-semantic/tests/semantic/incremental/*`

- [ ] **Step 1: Add a cross-mode equivalence fixture**

One representative workspace must exercise:
- source intrinsic type-member projection;
- open structural pack/record mapping;
- a callable with omitted/inferred result;
- recursion or result dependency;
- a conformance witness whose route can change;
- a generic proof;
- metadata export.

Capture semantic fingerprints, not pointer identity.

- [ ] **Step 2: Cold build baseline**

Build from source in a fresh session. Record:
- query product fingerprints;
- callable declaration contracts;
- effective signatures;
- body fingerprints;
- conformance plan fingerprints;
- generic proof products;
- diagnostics;
- relevant metadata rows.

- [ ] **Step 3: Warm no-op incremental build**

No semantic products should change. Reuse metrics should show no unnecessary proof/witness/body provider execution for current products.

- [ ] **Step 4: Edit then revert**

Perform a semantic edit that changes:
- one declaration/effective result or witness route;
- its exact dependents.

Revert source to baseline and assert final fingerprints/diagnostics equal the original cold build.

- [ ] **Step 5: Artifact-restored build**

Freeze/load canonical image and run the same semantic queries.

Assert equality of local current-main products to cold source build, especially:
- `CallableDeclarationContract`;
- `CallableSignature`;
- intrinsic projection source identity.

- [ ] **Step 6: Cancellation/retry**

Cancel during a convergence-sensitive provider after it has observed at least one dependency.

Assert:
- no stale `Ready` product is published;
- retry with a live token converges to the same final state as cold build.

- [ ] **Step 7: Run focused semantic suite**

```bash
cargo test -p telos-semantic --test semantic semantic::foundations::type_members -- --nocapture
cargo test -p telos-semantic --test semantic semantic::foundations::static_values_pack -- --nocapture
cargo test -p telos-semantic --test semantic semantic::incremental -- --nocapture
cargo test -p telos-semantic --test semantic semantic::integration::canonical_image -- --nocapture
cargo test -p telos-semantic --test semantic semantic::integration::metadata -- --nocapture
cargo test -p telos-semantic --test semantic semantic::integration::workspace -- --nocapture
```

- [ ] **Step 8: Run package/workspace verification**

```bash
cargo check --workspace
cargo test -p telos-semantic --test semantic
cargo test -p telos-modules
cargo test -p telos-compiler-artifact
cargo test --workspace
```

If the project’s verification policy also requires Clippy/formatting:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
```

- [ ] **Step 9: Inspect warnings and query inventories**

Specifically confirm:
- no unreachable `ExactCase` pattern in `types/relation.rs`;
- `QueryKind::ALL` count matches exhaustive policy;
- portable query raw values are stable;
- no dead compatibility helper such as old declaration-contract fingerprint scrubber/self-edge sync remains.

- [ ] **Step 10: Commit certification tests/final cleanup**

```bash
git add telos-semantic/tests telos-modules/tests telos-compiler-artifact/tests \
        <minimal final cleanup files>
git commit -m "test(semantic): certify authority convergence"
```

**Final acceptance condition:** For semantically equivalent source states, cold source build, warm incremental build, edit→revert build, artifact-restored build, and cancellation→retry build converge to the same canonical semantic products and diagnostics.

---

## 3. Dependency Graph / Required Task Order

The tasks are serial for a reason:

```text
Task 1  canonical intrinsic owner legitimacy
   │
   ▼
Task 2  shared intrinsic projection authority
   │
   ▼
Task 3  lossless structural maps
   │
   ▼
Task 4  structural idempotence + open lanes
   │
   ▼
Task 5  durable representation checkpoint
   │
   ▼
Task 6  declaration-contract semantic type
   │
   ▼
Task 7  declaration-contract live query split
   │
   ▼
Task 8  artifact/incremental contract + remove edge repair
   │
   ▼
Task 9  consumption-time observations / checked publication
   │
   ├──────────────┐
   ▼              │
Task 10 admission │
   │              │
   ▼              │
Task 11 route     │
   │              │
   └──────┬───────┘
          ▼
Task 12 generic proof ownership
          │
          ▼
Task 13 unified convergence
          │
          ▼
Task 14 product-owned diagnostics
          │
          ▼
Task 15 metadata authority cleanup
          │
          ▼
Task 16 residual owner-local regressions
          │
          ▼
Task 17 certification
```

Do not start Task 13 before Tasks 9–12 establish reliable product transitions. Otherwise the convergence driver merely centralizes stale/ambiguous inputs.

---

## 4. Detailed “Do / Don’t” Ledger

### Intrinsic authority

**Do**
- use `canonical_structural_owner_declaration`;
- authenticate source owner before operation dispatch;
- validate imported projections with the same authority.

**Don’t**
- compare only selector strings;
- infer Record authority from `source.owner == nominal subject`;
- create another hard-coded map of universe paths.

### Structural normalization

**Do**
- carry `Normalized` vs `Symbolic` through container reconstruction;
- propagate terminal outcomes exactly;
- keep open tuple lane projections symbolic.

**Don’t**
- use `.ok()?` when the error changes semantics;
- use `.unwrap_or(element)` for type-form application;
- mark an outer container `Normalized` if a child stayed symbolic.

### Callable contracts

**Do**
- represent declaration facts with a type that physically cannot hold inferred body result;
- keep `CallableSignature` as caller-facing effective semantics;
- use `ConstructorInitializationTable` for initializer/factory pairing.

**Don’t**
- “clean” a full signature by setting `inferred_return = None`;
- feed a body’s effective signature back as its own declaration premise;
- reconstruct constructor factory by flipping `DispatchSide`.

### Query observations

**Do**
- capture fingerprint at read time;
- validate observations atomically before publication;
- reschedule stale computations.

**Don’t**
- replay dependency keys after computation and stamp whatever fingerprint is current;
- turn stale observation into a permanent semantic/compiler failure;
- mutate old edges to “catch up” without recomputation.

### Conformance/proof

**Do**
- retain source admission separately;
- represent negative route lookup;
- cache only context-independent proof propositions globally;
- pass caller budget/cancellation.

**Don’t**
- rebuild source impl admission because a candidate signature changed;
- scan source syntax inside witness lookup;
- persist lexical assumptions as global proof products;
- execute proof before checking cache reuse.

### Convergence

**Do**
- route DB product transitions to exact provider worklists;
- recompute affected SCCs from current dependency topology;
- require no pending/stale products before snapshot publication.

**Don’t**
- rely on hard-coded “first plan pass / second plan pass” for correctness;
- use `Arc::ptr_eq` to decide semantic participation;
- stop after a fixed number of passes and publish a half-settled snapshot.

---

## 5. Expected Query Graph After Completion

### Nonrecursive callable

```text
CallableDeclarationContract(f)
    ├── DeclarationShell(owner)
    ├── LinkedInterface(module)
    ├── resolution prerequisites
    └── CallableDefinition(f) [when applicable]

CallableBody(f)
    ├── CallableDeclarationContract(f)
    ├── CallableDefinition(f)
    └── semantic reads from body

CallableSignature(f)
    ├── CallableDeclarationContract(f)
    └── CallableBody(f) / settled inferred-result authority
```

No `CallableBody(f) -> CallableSignature(f)` edge exists unless the body actually invokes/reads `f` recursively.

### Recursive callable

```text
CallableBody(f)
    ├── CallableDeclarationContract(f)
    └── CallableSignature(f)   # actual recursive call semantic read
```

That cycle is genuine and belongs to SCC convergence; it is not repaired away.

### Conformance head

```text
ConformanceDispatch(head)
    ├── TraitSurface(trait)
    ├── declaration contracts for requirements
    ├── EffectiveWitnessRoute(exact lookup)
    ├── selected CallableSignature(candidate) when effective result matters
    ├── associated-type admission product
    └── exact data/static facts consumed by compatibility
```

A negative exact route is still a dependency.

### Generic proof

```text
GenericConformance(P1)
    ├── exact trait/conformance candidate products
    ├── EffectiveWitnessRoute / ConformanceDispatch as consumed
    └── GenericConformance(P2)   # nested global proposition only
```

Lexical assumptions are not nodes.

---

## 6. Artifact Compatibility Contract for `CallableDeclarationContract`

The portable design must deliberately separate **logical query identity** from **physical semantic row**.

### Logical query

```text
PortableQueryKindV1::CallableDeclarationContract = 50
owner = PortableQueryOwnerKeyV1::Callable(...)
```

### Physical row

```text
PortableQueryProductFamilyV1::CallableSignature
row = SemanticWorldV4.callable_signatures[exact callable]
```

### Product-family compatibility

Add:

```rust
(K::CallableDeclarationContract, F::CallableSignature)
```

to `product_family_is_valid_for_query_kind`.

### Contract digest

For logical kind `CallableDeclarationContract`, serialize:
- stable callable/owner/selector/side;
- generic signature;
- parameters and their declaration contracts;
- declared return;
- source/declaration metadata included by current portable declaration identity policy;
- implementation/native metadata/effects/raises/flow/lifecycle/static-call contract/final/intrinsic flags.

Exclude:
- `return_validation`;
- `inferred_return`.

This gives:
- no new `SemanticWorldV4` table;
- no renumbering of existing physical families;
- no accidental body-state invalidation of declaration authority;
- a stable path to a future dedicated wire row if the format evolves later.

---

## 7. Self-Review Against the Approved Architecture

| Approved requirement | Covered by |
|---|---|
| Canonical intrinsic owner legitimacy | Tasks 1–2 |
| Transactional frozen authority | Task 1 |
| One intrinsic operation resolver | Task 2 |
| Artifact projection validation | Task 2 |
| No map failure→identity | Task 3 |
| Preserve terminal/symbolic outcomes | Task 3 |
| RecordRowMap idempotence | Task 4 |
| Open tuple lane preservation | Task 4 |
| Stable hash before new persistence | Task 5 |
| Record metadata capability not incidental flag | Task 5 |
| First-class declaration contract | Task 6 |
| Body consumes declaration contract | Task 7 |
| Recursive call consumes effective signature | Task 7 |
| Constructor mapping through canonical product | Task 7 |
| Complete artifact/incremental query migration | Task 8 |
| Remove `sync_body_self_signature_edge` | Task 8 |
| Stop current-fingerprint relabeling | Tasks 8–9 |
| Consumption-time observations | Task 9 |
| Checked live publication | Task 9 |
| Stale publication → retry | Task 9 |
| Admission ≠ replanning | Task 10 |
| Exact head replanning | Task 10 |
| Negative witness lookup as product | Task 11 |
| Existing witness algorithm reused | Task 11 |
| Generic reuse before execution | Task 12 |
| Caller budget/cancellation | Task 12 |
| Nested global proof edges | Task 12 |
| Recursive fixpoint suspension | Task 12 |
| Unified transition-driven convergence | Task 13 |
| No `Arc::ptr_eq` semantic authority | Task 13 |
| Current-edge SCC topology | Task 13 |
| Product-owned diagnostics | Task 14 |
| Algebraic phase/effective-result metadata authority | Task 15 |
| Static pack / associated static / hierarchy / exports | Task 16 |
| Cold/warm/revert/artifact/cancel equivalence | Task 17 |

### Historical-plan note

The repository’s older `P9-canonical-declaration-contracts.md` plans are useful design evidence but are **not executable authority for this branch**. The current branch has already evolved through:
- `DeclaredTypeFact`;
- canonical `CallableParameterId`;
- effective definition products;
- partial signature publication;
- generic proof query products;
- current artifact V4/V5 query image machinery.

Implement from this plan and current source, not by replaying the old P9 patch sequence.

---

## 8. Final Definition of Done

The implementation is complete only when all of the following are true:

- [ ] A forged source declaration cannot claim a canonical intrinsic family.
- [ ] Frozen intrinsic authority installation is atomic and one-shot.
- [ ] Live normalization and artifact import use the same intrinsic operation authority.
- [ ] Structural map application failure is never identity.
- [ ] Terminal normalization outcomes survive nested container maps.
- [ ] `RecordRowMap` and its resulting `Record::Fields` normal form are idempotent.
- [ ] Open tuple lanes cannot be truncated to closed packs.
- [ ] `CallableDeclarationContract` is a first-class semantic/query/snapshot product.
- [ ] Own bodies depend on declaration contracts, not their effective signature result.
- [ ] Actual recursive calls still depend on effective signatures.
- [ ] Constructor bodies consume class-side factory contracts only through canonical constructor mapping.
- [ ] The contract query is portable as kind 50 without renumbering old artifact enum values.
- [ ] Contract portable fingerprints ignore body-derived result state.
- [ ] `sync_body_self_signature_edge` is gone.
- [ ] Query publication cannot certify an observation not consumed by the provider.
- [ ] Stale observation reschedules rather than publishes a false failure.
- [ ] Retained conformance admission can replan exact heads without source rebuild.
- [ ] Negative witness lookup is dependency-visible.
- [ ] Generic proof reuse is checked before evaluation.
- [ ] Generic proof uses caller cancellation/budget and records nested global proposition edges.
- [ ] Recursive generic proof cycles suspend/retry through convergence.
- [ ] One convergence driver settles body/signature/conformance/proof/module-value transitions.
- [ ] No semantic decision uses `Arc::ptr_eq`.
- [ ] Diagnostics retire with product ownership.
- [ ] Metadata reads canonical semantic products rather than re-inferring declaration facts.
- [ ] Residual static-pack/hierarchy/export failures are fixed at their owner layers only.
- [ ] `cargo check --workspace` passes.
- [ ] `cargo test -p telos-semantic --test semantic` passes.
- [ ] Relevant `telos-modules` and `telos-compiler-artifact` tests pass.
- [ ] `cargo test --workspace` passes.
- [ ] Cold, warm, edit→revert, artifact-restored, and cancellation→retry semantic states are equivalent by canonical fingerprints and diagnostics.

---

## 9. Recommended Execution Mode

This plan is intentionally split into reviewable vertical tasks. For implementation:

1. **Recommended:** `superpowers:subagent-driven-development` — one fresh subagent per task, with a spec-compliance review and code-quality review before moving to the next task.
2. **Alternative:** `superpowers:executing-plans` — execute the same task sequence serially in the current context with explicit checkpoints.

Do not parallelize Tasks 6–13 across agents against the same branch. They modify overlapping query/product/session authority and are order-dependent. Parallelism is safe only for independent verification/research or Task 16 residual groups after the main authority migration has landed.
