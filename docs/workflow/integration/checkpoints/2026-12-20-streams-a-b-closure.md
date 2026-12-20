# Streams A (A-residual / A2-08) and B closure checkpoint — 2026-12-20

Branch: `candidate/foundational-consolidation-20261216`
Base commit: `cb686eb01` (`fix(compiler): preserve name binding spans across canonical loop iterations`)

## Scope completed

1. **Stream B validation & `packages/telos-semantic` package compilation:**
   - `telos-core/src/artifact/validate/tuple_flow.rs`: Added `parameters: Vec<ProvenanceFact<Origin>>` to `TupleActivation`, merged parameter provenance across control-flow joins, seeded direct `ContextualBlockParameter` bindings at `Op::Closure`, and populated nested closure entry slots (`entry[n + 1]`). Resolved the `Tuple projection authority` validation failure across all 68 modules of `packages/telos-semantic`.
   - `telos-core/src/artifact/validate.rs`: Passed `proof_snapshot` into `validate_header_dispatch_sites` so witness layout reconstruction resolves against the proof snapshot (`callable_generic_evidence`, `store`, `trait_surfaces`), matching `validate_proxy_handler_sites`.
   - `packages/telos-semantic`: Re-exported `extendConstraintEnvironment`, `subtypeAssumption`, `equivalentAssumption`, and `RelationProofPremiseRole` through `src/constraint/.telos`, `src/types/.telos`, and `src/.telos`; aligned imports in `tests/query_key_test.telos` and `tests/type_model_test.telos`.
   - `scripts/validate_release_gate.py`: Updated `SEMANTIC_WORLD_SCHEMA` inventory expectation from V75 to V76 to match `bcbd4bbbb`.

2. **Stream A-residual (A2-08 Recursive Shared Antecedent Projection):**
   - `telos-semantic/src/generic_evidence.rs`: Replaced flat-only `UnsupportedPrerequisiteEvidence` guards with bounded recursive prerequisite-chain validation (`validate_prerequisite_header_chain` / `validate_exact_header_contract_chain`) sharing `QueryBudget`, `CancellationToken`, active-ancestor cycle rejection, and exact census/proof-key identity checks.
   - `telos-core/src/modules/semantic_lowering.rs`: Extended `ProjectedAntecedentSlot::Selection` with `nested: Box<[ProjectedAntecedentSlot]>` and `requires_call_environment_recipe()`; implemented depth-capped (`32`) cycle-guarded recursive projection (`project_antecedent_slots_inner` and `project_derived_antecedent_slots_inner`) and recursive `RuntimeConformanceSlotRecipe::Selection` lowering while keeping flat-only `require_concrete_antecedent_slots` fail-closed.
   - `telos-core/src/modules/compile.rs` & `telos-core/src/typing/runtime_conformance.rs`: Wired recursive antecedent materialization (`materialize_projected_antecedent_recipe`, `materialize_projected_slot_node`) into trait-default materialization and `CallProofProjection::selected_slot` without any new schema allocation.
   - `telos-core/src/artifact/validate.rs`: Added recursive `projected_antecedent_slot_matches_portable` validating exact nested length, duplicate-slot rejection, callable/selector identity, and recursive descendants.

## Artifact & environment provenance

- Fresh isolated V76 Universe artifact: `/tmp/streams-ab-requal/universe.telosc` (state `/tmp/streams-ab-requal/state`), built via `telos universe ensure --fresh`.
  - SHA-256: `7aa447a78beeb8b8670858d0195d3acfd98726e0d42cf05e1dc0aa657d729cf2` (verified identical before and after the 11-witness matrix).
- Protected `artifacts/universe.telosc`: untouched and unstaged.
  - SHA-256: `11fa2f2182b01951eb2b93c5711370eaa0559585ae2499fe84aa37cce6c09bcb`.

## Verification gates

| Gate | Result | Details |
| --- | --- | --- |
| `cargo test -p telos-semantic --lib generic_evidence::` | **32/32 PASS** | Includes positive finite 3-tier chain (`A -> B -> C`) and negative cycle, budget, cancellation, and forged-descendant tests |
| `cargo test -p telos-core --lib semantic_lowering::tests::` | **34/34 PASS** | Includes recursive exact antecedent projection + flat-only rejection test |
| `cargo test -p telos-core --lib recursive_projected_antecedent_portable_validation` | **1/1 PASS** | Positive nested match + negative forged descendant, missing descendant, and wrong-slot checks |
| `scripts/validate_release_gate.py --check-tdrs --check-schemas` | **PASS** | V76 schema inventory & TDR checks clean |
| `scripts/test_validate_release_gate.py` (`jsonschema>=4,<5`) | **12/12 PASS** | Release-gate validator unit suite |
| `archon check --manifest-path packages/telos/Archon.toml` | **PASS** | Compiled `telos-parser 0.1.0`, `telos-semantic 0.1.0` (68 modules), checked `telos 0.1.0` against fresh V76 Universe |
| Strict source-denied 11-witness matrix (`TELOS_UNIVERSE_ARTIFACT_STRICT=1`, `TELOS_DENY_SOURCE_BOOTSTRAP=1`) | **11/11 PASS** | All 10 Stable Tuple/Range witnesses + `invocation_membership_survives_source_free_package_loading` |

### Noted out-of-scope baseline items

- `modules::semantic_lowering::attribute_physical_type_tests` (4 tests): pre-existing fixtures declare `data Packed` instead of `const data Packed` (`AttributeNonStaticConfiguration`); unrelated to A2-08 (and confirmed the previous `IncompletePrerequisiteCensus` panic is resolved).
- Older test files under `packages/telos-semantic/tests/` (`alias_test.telos`, `authority_test.telos`, `conformance_proof_test.telos`, `index_test.telos`, `relation_test.telos`, `witness_test.telos`, `workspace_test.telos`, `analysis_test.telos:166`) carry pre-existing qualified-import / underconstrained-generic debt outside library compilation.

## Next actions

- **A-final:** Consolidated integrated acceptance across Streams A, B, C, and D on a fresh canonical Universe, followed by an explicit `main` promotion decision.
