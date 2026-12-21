> **Historical implementation contract.** The source promotion and focused
> execution evidence are recorded in the [Ecom certification record](ecom-runtime-certification.md)
> and the [December 21 checkpoint](../../../integration/checkpoints/2026-12-21-consolidation-closure.md).
> Use the certification record for remaining executable, hostile, source-denied
> and release gates. The steps below describe the earlier source work.

# Luna Patch-Grade Implementation Plan — Patch 3: Runtime Environment Completion

**Repository:** `telos-lang/telos`  
**Target branch:** `feat/const-data`  
**Audited remote head:** `7633aed0b02751e8645f6ce86c323e309b3857ce`  
**Audited commit:** `feat(artifact): preserve labeled Pack projections`  
**Patch:** Patch 3 of the `ecom` unblocking sequence  
**Primary objective:** Make checked/dynamic method activation use one internally consistent final runtime specialization: compiler-projected call-site bindings plus receiver-derived owner/impl/Self specialization, with conformance evidence completed and conflict-checked against that final type/value environment.  
**Conditional secondary objective:** Add call-site static-value bindings only if a focused runtime discriminator proves that a value-classified parameter exists in checked call specialization but cannot be recovered from receiver specialization or existing evidence.

---

# 1. Mission

Patch 3 is the runtime-correctness patch. It begins **after** Patch 2 has removed the portable case-trait executable-capture blocker and authenticated executable case-trait use. Patch 3 must not reopen Patch-1 semantic certificate work or Patch-2 executable provenance work.

The core runtime invariant is:

```text
checked call-site authority
    type bindings
    conformance evidence
        +
runtime receiver specialization
    declaration-owner bindings
    inherent-impl bindings
    value-classified bindings
    dynamic Self
    receiver-carried evidence
        +
lexical caller evidence
        ↓
ONE FINAL METHOD-ENTRY SPECIALIZATION
    final RuntimeTypeEnvironment
    final RuntimeConformanceEnvironment
```

Today the branch already computes most of the left-hand side. The known asymmetry is in the method-activation path where an environment already exists: receiver-derived type/value/Self bindings are merged into the compiler-projected `RuntimeTypeEnvironment`, but the accompanying `RuntimeConformanceEnvironment` is left unchanged.

That produces a semantically inconsistent activation state:

```text
final type environment
+
stale conformance environment
```

Patch 3 must eliminate that state.

The desired runtime sequence is:

```text
projected type env
projected conformance env
        ↓
receiver specialization
        ↓
checked type/value/Self merge
        ↓
FINAL TYPE ENV
        ↓
conformance completion against FINAL TYPE ENV
using:
    projected callee evidence
    lexical caller evidence
    receiver evidence
        ↓
checked conformance merge
        ↓
FINAL CONFORMANCE ENV
        ↓
checked entry argument validation
        ↓
method activation
```

---

# 2. Patch prerequisites and hard boundaries

## 2.1 Prerequisites

Patch 3 assumes:

1. Patch 1 has made case-local trait semantic authority durable.
2. Patch 2 has made `InvokeCaseTraitRequirement` portable and executable-authorized, including source-free operand provenance.
3. The local implementer refreshes `feat/const-data` before coding and reconciles any changes that landed after audited SHA `7633aed...`.

If Patch 2 has not yet landed, most Patch-3 runtime code can still be implemented and unit-tested, but full `ecom` execution is not a meaningful acceptance gate because package capture will still stop earlier.

## 2.2 Explicitly out of scope

Do **not** implement any of the following as part of Patch 3 unless a focused test proves the runtime contract itself requires it:

- Patch-1 semantic-world case certificate changes;
- Patch-2 executable case-site tables;
- Patch-2 operand provenance analysis;
- new case-trait VM instructions;
- weakening conditional inherent-impl applicability;
- weakening conformance proof rules;
- re-running checker inference at runtime;
- changing type-parameter owner identity rules;
- changing value-classifier semantics;
- using names/selectors as substitute conformance authority;
- broad runtime reconstruction of semantic proof from nominal class shape;
- a new general evidence-precedence rule;
- a new trait-precedence rule;
- redesigning `RuntimeTypeEnvironment` storage;
- redesigning receiver-derived static-value specialization.

The patch must fix environment transport/composition, not loosen semantic truth.

---

# 3. Non-negotiable architectural invariants

Treat these as acceptance invariants.

| ID | Invariant |
|---|---|
| **P3-I1** | One method activation must observe a single coherent final type/value/Self environment and conformance environment. |
| **P3-I2** | Compiler-projected call-site bindings are preserved; receiver specialization supplements them rather than re-inferring or replacing them. |
| **P3-I3** | Receiver-derived owner/impl/value/Self bindings are merged conflict-safely. |
| **P3-I4** | Conformance evidence is completed only after the final type environment is known. |
| **P3-I5** | Projected callee evidence, lexical caller evidence, and receiver-carried evidence are distinct authority sources and must not be passed through one API parameter under false provenance. |
| **P3-I6** | Overlapping evidence slots are accepted only when the complete `RuntimeConformanceSlot` is equal. |
| **P3-I7** | Same method object with different route arms, selection authority, nested type environment, or nested conformance environment is a conflict. |
| **P3-I8** | Missing evidence may be supplemented; conflicting evidence must fail closed. |
| **P3-I9** | The runtime must not rediscover conformance merely from selector/class resemblance. |
| **P3-I10** | Existing runtime fast paths remain fast; ordinary non-generic method calls must not trigger full generic conformance proof. |
| **P3-I11** | A compiler-projected non-empty type environment must not cause runtime generic re-inference from arguments. |
| **P3-I12** | Receiver-derived static-value bindings remain in the value lane, never coerced into `RuntimeTypeRef`. |
| **P3-I13** | Call-site static-value transport is added only if a focused discriminator proves it is required. |
| **P3-I14** | If call-site static-value transport is added, one parameter may not occupy both type and value lanes. |
| **P3-I15** | Patch 3 must not silently overwrite a compiler-projected witness with a runtime-selected witness or vice versa. |
| **P3-I16** | Evidence completion must work source-free using retained semantic/runtime metadata; provider source is not an authority dependency. |
| **P3-I17** | Trait-family-specific slot-layout composition remains specialized where coordinate systems differ; generic `merge_checked` is only for the same semantic slot coordinate system. |
| **P3-I18** | Full `ecom` success is the terminal acceptance target only after focused causal discriminators pass. |

---

# 4. Current source map

This section records the audited source architecture at `7633aed...`. Reconfirm line numbers and signatures after refreshing HEAD.

## 4.1 Runtime type/value environment

### File

`telos-core/src/typing/environment.rs`

### Relevant symbols

- `RuntimeCallEnvironmentRecipe`
- `RuntimeTypeEnvironmentId`
- `RuntimeStaticValueRef`
- `RuntimeTypeEnvironment`
- `RuntimeTypeEnvironment::new`
- `RuntimeTypeEnvironment::new_with_values`
- `RuntimeTypeEnvironment::get`
- `RuntimeTypeEnvironment::get_value`
- `RuntimeTypeEnvironment::merge_checked`
- `RuntimeTypeEnvironment::with_binding_checked`
- `RuntimeTypeEnvironment::with_value_binding_checked`
- `RuntimeTypeEnvironmentRegistry`

### Existing shape

```rust
pub struct RuntimeCallEnvironmentRecipe {
    pub callable: StableCallableRef,
    pub bindings: Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>,
    pub conformance_slots: Box<[RuntimeConformanceSlotRecipe]>,
}

pub struct RuntimeTypeEnvironment {
    pub bindings: Box<[(StableTypeParameterRef, RuntimeTypeRef)]>,
    pub value_bindings: Box<[(StableTypeParameterRef, RuntimeStaticValueRef)]>,
    pub self_type: Option<RuntimeTypeRef>,
}
```

The type environment already has the correct dual-lane model and a checked merge. **Do not replace it.**

### Existing tests

- `test_type_environment_interning_and_lookup`
- `checked_late_binding_merge_is_idempotent_and_conflict_safe`
- `static_value_and_type_binding_lanes_reject_conflicts`
- `runtime_environment_merge_preserves_and_checks_all_coordinates`

These tests are a baseline, not Patch-3 completion evidence.

---

## 4.2 Runtime conformance environment

### File

`telos-core/src/typing/conformance_environment.rs`

### Relevant symbols

- `RuntimeConformanceEnvironmentId`
- `RuntimeConformanceSelection`
- `RuntimeConformanceSlot`
- `RuntimeConformanceEnvironment`
- `RuntimeConformanceEnvironmentRegistry`

### Existing shape

```rust
pub struct RuntimeConformanceSlot {
    pub method: ObjRef,
    pub route_arms: Option<Arc<[Option<ObjRef>]>>,
    pub selection: Option<Arc<RuntimeConformanceSelection>>,
    pub type_environment: RuntimeTypeEnvironmentId,
    pub conformance_environment: RuntimeConformanceEnvironmentId,
}

pub struct RuntimeConformanceEnvironment {
    pub slots: Box<[Option<RuntimeConformanceSlot>]>,
}
```

`RuntimeConformanceSlot` already derives structural equality. This is exactly what Patch 3 needs for conflict-safe overlap checks.

### Existing tests

- `conformance_interner_and_arena_share_payload_and_preserve_roots`
- `existential_interner_and_arena_share_payload_and_preserve_roots`

No merge/composition tests exist yet.

---

## 4.3 Receiver/callable specialization

### File

`telos-core/src/typing/runtime_conformance.rs`

### Relevant symbols

- `SpecializedCallableEnvironment`
- `specialize_callable_environment`
- `resolve_runtime_conformance_environment`
- `method_requires_runtime_environment`
- `specialize_trait_owner_bindings`
- inherent-owner specialization helpers used by `specialize_callable_environment`

### Important existing behavior

`specialize_callable_environment` already covers:

- declaration owner generics;
- inherited specialized owners;
- exact variant owners;
- trait owners;
- covering inherent-impl substitutions;
- conditional/specialized inherent impl heads;
- dynamic `Self`;
- ordinary proper-type bindings;
- value-classified bindings.

For value-classified inherent-head matches it already uses the value lane:

```rust
if adapter.store.type_parameter(param_id).value_classifier.is_some()
    && let TypeData::Exact(value) = adapter.store.get(binding)
{
    value_id_bindings.insert(param_id, *value);
} else {
    type_id_bindings.insert(param_id, binding);
}
```

The result is materialized through `RuntimeStaticValueRef` and `RuntimeTypeEnvironment::new_with_values`.

### Consequence

Patch 3 does **not** own a new receiver value-specialization design.

---

## 4.4 Dynamic/checked method activation

### File

`telos-core/src/vm/send.rs`

### Relevant region

The dynamic/checked method-entry path around current lines ~1078–1150.

### Current asymmetry

When incoming type and conformance environments are both empty, the path:

1. derives route generics from receiver + arguments;
2. constructs the runtime type environment;
3. obtains lexical caller evidence;
4. observes receiver-carried evidence;
5. calls `resolve_runtime_conformance_environment`.

When either incoming environment is non-empty, the path instead:

1. derives a receiver supplement through `specialize_callable_environment`;
2. checked-merges only the type/value/Self environment;
3. interns the merged type environment;
4. leaves `conformance_environment` unchanged.

This is the known Patch-3 defect.

---

## 4.5 Runtime call-environment materialization

### File

`telos-core/src/vm/dispatch.rs`

### Relevant symbols

- `validate_specialized_call`
- `materialize_call_environment`
- `materialize_type_bindings`
- `materialize_type_bindings_against`
- `materialize_conformance_environment_in_world`
- `materialize_conformance_environment_against_in_world`
- `materialize_single_conformance_slot_against`
- `compose_trait_requirement_environments_in_world`
- `compose_trait_family_call_environments_in_world`

### Existing call environment behavior

```rust
pub(super) fn materialize_call_environment(
    &mut self,
    recipe: &RuntimeCallEnvironmentRecipe,
) -> Result<RuntimeTypeEnvironmentId, RuntimeError> {
    self.materialize_type_bindings(&recipe.bindings)
}
```

This is type-only at call-site materialization time.

### Existing specialized trait-family composition

`compose_trait_family_call_environments_in_world` already composes witness and call-site method environments, including TraitDefault-specific slot placement.

Do not replace that layout-aware logic with a generic vector merge. It is precedent for evidence composition, but its coordinate semantics differ from the same-layout merge Patch 3 needs.

---

## 4.6 Compiler call-environment recipe generation

### File

`telos-core/src/modules/compile.rs`

### Relevant symbols/areas

- `runtime_type_root_for_static_argument`
- `runtime_call_environment_recipes`
- `conditional_call_environment_recipes`
- `call_bindings`
- `call_conformance_slots`
- final `RuntimeCallEnvironmentRecipe` construction

### Important current behavior

`runtime_type_root_for_static_argument` explicitly omits checked static-value arguments:

```rust
match argument {
    StaticArgument::Term(ty) => Ok(Some(ty)),
    StaticArgument::DynamicType | StaticArgument::Value(_) => Ok(None),
    StaticArgument::RecordRow(_) => unreachable!(...),
}
```

Therefore the checked semantic call specialization may know `P -> Value(V)` while the runtime call recipe carries no such binding.

This is the optional Patch-3 value-lane gap. Do not implement it until a focused test proves receiver specialization cannot recover the same coordinate.

---

## 4.7 Portable executable call environment

### Files

- `telos-compiler-artifact/src/executable/semantic.rs`
- `telos-core/src/artifact/semantic.rs`
- `telos-core/src/artifact/semantic_materialize.rs`

### Existing portable shape

```rust
PortableCallEnvironmentV1 {
    callable,
    bindings,
    conformance_slots,
}
```

There is no call-site static-value lane.

The artifact stack already has canonical static-value digest support in `PortableStaticTypeArgumentV1`, and materialization already resolves a digest using `typing_registry.canonical_value_for_digest`.

If the optional value lane is required, reuse this authority model rather than inventing a second static-value identity system.

---

# 5. Patch implementation sequence

Implement the mandatory runtime composition work first. Only then run focused discriminators. The static-value recipe extension is a gated continuation, not part of the mandatory first diff.

Recommended sequence:

```text
Stage 0  refresh HEAD + reconcile Patch 1/2
Stage 1  add RuntimeConformanceEnvironment::merge_checked
Stage 2  add evidence-completion API with explicit projected/caller/receiver roles
Stage 3  wire non-empty send activation through final type env -> evidence completion
Stage 4  consolidate activation invariants / remove semantic branch divergence
Stage 5  focused unit + VM regression tests
Stage 6  run causal ecom discriminators
Gate A   if value-classifier failures are green -> STOP optional value work
Stage 7  only if proven necessary: add call-site static-value recipe lane
Stage 8  artifact/schema/round-trip tests for value lane
Stage 9  full ecom + related regression suites
```

---

# 6. Stage 0 — Refresh the implementation baseline

Before editing:

```bash
git fetch origin
git switch feat/const-data
git pull --ff-only
git rev-parse HEAD
git status --short
```

Record:

```text
current SHA
Patch 1 landed? yes/no
Patch 2 landed? yes/no
current executable schema
current semantic-world schema
whether send.rs still has the two-branch asymmetry
whether RuntimeTypeEnvironment::merge_checked still exists unchanged
```

If Patch 2 changed `send.rs`, `dispatch.rs`, `runtime_conformance.rs`, or runtime call-environment handling, adapt the plan to the landed code while preserving the invariants above.

Do not blindly apply line-number patches against `7633aed...`.

---

# 7. Stage 1 — Add checked conformance-environment merge

## 7.1 File

`telos-core/src/typing/conformance_environment.rs`

## 7.2 Required API

Add conceptually:

```rust
impl RuntimeConformanceEnvironment {
    pub(crate) fn merge_checked(
        &self,
        supplement: &Self,
    ) -> Option<Self> {
        // same-coordinate, conflict-safe union
    }
}
```

Use a naming variant only if repository conventions strongly prefer another name.

## 7.3 Required semantics

Let:

```text
left = compiler/base environment
right = supplemental environment
```

For each slot index from `0..max(left.len(), right.len())`:

```text
None + None
    -> None

Some(A) + None
    -> Some(A)

None + Some(B)
    -> Some(B)

Some(A) + Some(B), A == B
    -> Some(A)

Some(A) + Some(B), A != B
    -> conflict / None
```

Preserve trailing sparse slots. Do not compact slot indices.

The output must preserve the semantic slot coordinate system exactly.

## 7.4 Equality rule

Use full `RuntimeConformanceSlot` equality.

Do **not** compare only:

```text
method ObjRef
```

A conflict includes differences in:

```text
method
route_arms
selection
nested type_environment ID
nested conformance_environment ID
```

The nested environment IDs are interned immutable identities inside one VM registry. Do not recursively walk nested graphs during merge.

## 7.5 Complexity

Expected complexity:

```text
O(max(left_slots, right_slots))
```

No hash table is needed.

## 7.6 Mandatory tests

Add tests in `conformance_environment.rs`:

```text
runtime_conformance_environment_merge_unions_disjoint_slots
runtime_conformance_environment_merge_is_idempotent
runtime_conformance_environment_merge_preserves_sparse_indices
runtime_conformance_environment_merge_rejects_different_methods
runtime_conformance_environment_merge_rejects_different_route_arms
runtime_conformance_environment_merge_rejects_different_selection_authority
runtime_conformance_environment_merge_rejects_different_nested_type_environment
runtime_conformance_environment_merge_rejects_different_nested_conformance_environment
runtime_conformance_environment_merge_accepts_empty_identity
```

At least one test must prove that two slots with the same method object but different `RuntimeConformanceSelection` are rejected.

---

# 8. Stage 2 — Make projected callee evidence an explicit resolver input

## 8.1 File

`telos-core/src/typing/runtime_conformance.rs`

## 8.2 Current API problem

Current:

```rust
resolve_runtime_conformance_environment(
    vm,
    method,
    receiver,
    type_environment_id,
    caller_conformance_env_id,
    context_label,
)
```

The fifth argument is lexical caller evidence.

Do **not** pass the existing callee `conformance_environment` through that parameter merely to reuse the resolver. That would change the provenance meaning of the API.

## 8.3 Required architecture

Introduce an explicit completion API. Recommended shape:

```rust
pub(crate) fn complete_runtime_conformance_environment(
    vm: &mut VM,
    method: ObjRef,
    receiver: Option<Value>,
    final_type_environment_id: RuntimeTypeEnvironmentId,
    projected_conformance_environment_id: RuntimeConformanceEnvironmentId,
    caller_conformance_environment_id: RuntimeConformanceEnvironmentId,
    context_label: &str,
) -> PhResult<RuntimeConformanceEnvironmentId>
```

Exact name may vary, but the three evidence authorities must be explicit.

Keep the current `resolve_runtime_conformance_environment` as a compatibility wrapper if useful:

```rust
resolve_runtime_conformance_environment(...) {
    complete_runtime_conformance_environment(
        ...,
        projected = EMPTY,
        caller = existing caller,
        ...
    )
}
```

This reduces call-site churn and preserves existing semantics.

## 8.4 Authority inputs

The completion function must distinguish:

```text
projected callee environment
    compiler/checker-selected evidence already attached to this callee entry

caller environment
    evidence forwarded from lexical generic context

receiver evidence
    existential / constructor evidence carried by receiver object

newly provable evidence
    exact evidence derivable after final type/Self specialization
```

Do not flatten them into one anonymous slot vector before semantic proof.

## 8.5 No-snapshot fallback

Current resolver behavior when no semantic snapshot is available roughly prefers:

```text
caller evidence
receiver evidence
otherwise error for bounded callable
```

Patch 3 must include projected callee evidence in this fallback.

Strong policy:

```text
if semantic reconstruction unavailable:
    if projected environment is non-empty:
        retain it as existing callee authority
        validate/supplement only where possible
    else if caller evidence is usable:
        use caller evidence
    else if receiver evidence is usable:
        use receiver evidence
    else if callable requires evidence:
        error
    else:
        EMPTY
```

Do not discard already-materialized checked evidence merely because the runtime cannot independently reconstruct its proof.

## 8.6 Existing semantic proof path

The resolver already builds:

```text
TypeSubstitution
specialized Self constraints
GenericEvidence layout
exact conformance proofs
fallback polymorphic slots
TraitDefault requirement slots
nested evidence materialization
```

Reuse this machinery.

Do not add a second proof engine.

## 8.7 Slot completion algorithm

Recommended conceptual structure:

```text
1. Read projected slots.
2. Read caller slots.
3. Read receiver slots.
4. Build semantic slot nodes using FINAL type environment.
5. For each required slot:
      a. if exact proof materializes a slot:
             compare with projected slot if present
             conflict -> error
             agree -> keep projected or equivalent materialized slot
         else if proof requires forwarded/fallback authority:
             choose the semantically correct caller/receiver slot
             compare with projected slot if present
             conflict -> error
         else if projected slot already supplies the exact required coordinate:
             retain projected slot
         else:
             explicit missing-evidence error
6. Materialize new slot nodes.
7. Checked-merge projected environment with supplemental environment.
8. Intern result.
```

The exact internal order can follow existing proof code, but the acceptance rule is mandatory: **projected evidence is not overwritten and independently derived evidence cannot disagree with it.**

---

# 9. Stage 3 — Fix non-empty method activation

## 9.1 File

`telos-core/src/vm/send.rs`

## 9.2 Current defect

Current non-empty path does:

```text
specialize receiver
merge type environment
intern type environment
STOP
```

Required:

```text
specialize receiver
merge type/value/Self environment
intern FINAL type environment
capture caller conformance environment
complete conformance environment against FINAL type environment
activate with both FINAL environments
```

## 9.3 Exact implementation direction

After:

```rust
let merged = projected
    .merge_checked(&supplement.type_env)
    .ok_or_else(...)?;

type_environment = self.runtime_type_environments.intern(merged);
```

obtain lexical caller evidence independently:

```rust
let caller_conformance_environment = self
    .frames
    .last()
    .map(|frame| frame.conformance_environment)
    .unwrap_or(RuntimeConformanceEnvironmentId::EMPTY);
```

Then call the new completion API using:

```text
method / leaf
receiver
FINAL type environment
existing projected callee conformance environment
lexical caller conformance environment
```

and assign:

```rust
conformance_environment = completed;
```

## 9.4 Do not redo call-site generic inference

In this branch, the compiler already supplied call-site type authority.

Do not call `fix_route_generics_with_receiver` simply to make the two branches look identical.

Receiver supplementation should derive:

```text
owner declaration bindings
inherent-impl bindings
value-classified impl/owner bindings
Self
```

while preserving compiler-projected callable generics.

## 9.5 Checked entry validation ordering

`check_checked_entry_arguments(...)` must run against the **final** type environment.

The final conformance environment must also be established before any method body or attribute-chain activation that may consume evidence.

Do not activate a frame with a transient merged-type/stale-evidence pair.

---

# 10. Stage 4 — Normalize the method-entry invariant

The current empty and non-empty branches have different logic because the empty branch must infer dynamic generic arguments while the non-empty branch already owns checked call-site specialization.

Do not force them into one giant function if that obscures the distinction.

However, both branches must converge on one postcondition:

```text
(type_environment, conformance_environment)
    are final and mutually consistent
```

Recommended refactoring after the correctness fix is proven:

```rust
struct CompletedMethodEnvironment {
    type_environment: RuntimeTypeEnvironmentId,
    conformance_environment: RuntimeConformanceEnvironmentId,
}
```

and a helper for the non-empty/checked-supplement lane, for example:

```rust
complete_projected_method_environment(...)
```

Optionally, the empty path can also return the same struct without sharing its argument-inference internals.

Avoid an over-broad refactor in the first diff. A small, reviewable correctness patch is preferable.

---

# 11. Stage 5 — Runtime composition tests

Patch 3 needs tests above the raw merge APIs.

## 11.1 Type + evidence activation regression

Construct a method where:

```text
call site contributes parameter A
receiver specialization contributes owner/impl parameter B
callee constraint requires evidence involving B
```

Before the fix:

```text
A + B are present in RuntimeTypeEnvironment
but conformance evidence is stale/missing
```

After the fix:

```text
final RuntimeTypeEnvironment contains A + B
final RuntimeConformanceEnvironment contains the required witness
method executes
```

## 11.2 Existing evidence + supplemental evidence

Test:

```text
projected conformance slot 0 = A
runtime completion supplies slot 1 = B
```

Expected:

```text
[ A, B ]
```

with exact slot preservation.

## 11.3 Idempotent overlap

Projected and runtime-derived slot at the same coordinate are structurally identical.

Expected: success.

## 11.4 Conflicting overlap

Projected and runtime-derived slot differ in one authority coordinate.

Expected: explicit runtime invariant error.

Prefer separate cases for:

- method mismatch;
- selection provenance mismatch;
- nested type environment mismatch;
- nested conformance environment mismatch.

## 11.5 Forwarded caller evidence

Create a generic caller whose conformance evidence must be forwarded into a callee that also receives a non-empty compiler-projected type environment.

Expected: forwarded evidence remains available after receiver supplementation.

This specifically protects against using projected callee evidence as a fake `caller_conformance_env_id`.

## 11.6 Receiver-carried evidence

Use a receiver with constructor/existential evidence and a checked projected environment.

Expected: receiver evidence participates in completion without replacing incompatible projected evidence.

## 11.7 Value-classified receiver coordinate

Use a conditional inherent implementation whose head binds a value-classified parameter from the receiver.

Expected:

```text
RuntimeTypeEnvironment.value_bindings contains exact RuntimeStaticValueRef
```

and any dependent conformance resolution sees that final environment.

This test should pass without adding call-site value recipes if receiver specialization is sufficient.

---

# 12. Stage 6 — Focused runtime discriminator progression

Do not run the full `ecom` suite first.

Use the first deterministic failures from the local handoff/logs.

Recommended progression:

```text
A. direct runtime environment composition unit tests
B. focused conditional inherent-impl runtime test
C. focused value-classifier runtime test
D. focused generic caller-evidence forwarding test
E. Patch-2 query/case-trait fixture
F. ecom constrainedFieldMethodDispatch or closest current discriminator
G. first previously failing ecom runtime test
H. full ecom
```

For every command record:

```text
selected count
passed count
failed count
first failure
whether failure moved to a new subsystem
```

Do not declare success from “cargo test exited 0” if the filter selected zero tests.

---

# 13. Gate A — Decide whether the static-value call-site lane is required

After mandatory composition is green, inspect the remaining value-classifier failures.

Implement call-site static-value recipes **only if all of the following are true**:

```text
1. The missing parameter is value-classified.
2. Receiver-derived specialization does not bind it.
3. Caller/receiver conformance evidence does not already carry sufficient authority.
4. Checked semantic call specialization contains an exact StaticArgument::Value(V).
5. Runtime method activation requires that exact value coordinate.
```

If these conditions are not all demonstrated, do not expand Patch 3.

If value-classifier tests pass after mandatory composition, explicitly record:

```text
Static-value recipe extension NOT REQUIRED by current ecom/runtime evidence.
```

and stop this subpatch.

---

# 14. Stage 7 — Optional static-value call-site recipe lane

**Implement only after Gate A is positively triggered.**

## 14.1 Runtime recipe model

### File

`telos-core/src/typing/environment.rs`

Extend `RuntimeCallEnvironmentRecipe` with a value lane.

Conceptual shape:

```rust
pub enum RuntimeStaticValueRecipe {
    Closed {
        digest: [u8; 32],
    },
    Parameter {
        parameter: StableTypeParameterRef,
    },
}

pub struct RuntimeCallEnvironmentRecipe {
    pub callable: StableCallableRef,
    pub bindings: Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>,
    pub value_bindings: Box<[(StableTypeParameterRef, RuntimeStaticValueRecipe)]>,
    pub conformance_slots: Box<[RuntimeConformanceSlotRecipe]>,
}
```

If the proven discriminator requires only closed exact values, begin with a closed-only representation and avoid speculative parameter forwarding.

## 14.2 Binding-category invariant

At recipe construction and materialization:

```text
same parameter in type lane and value lane
    -> reject
```

Duplicates in either lane with conflicting values also reject.

## 14.3 Stable value identity

Reuse the existing canonical static-value digest registry.

Do not serialize:

- source text;
- debug rendering;
- process-local `StaticValueNodeId` alone;
- a fake `RuntimeTypeRef`.

Closed value recipes should relocate through canonical digest -> installed `(pool,node)`.

## 14.4 Compiler projection

### File

`telos-core/src/modules/compile.rs`

Current `runtime_type_root_for_static_argument` intentionally discards `StaticArgument::Value(_)`.

Do not overload this function to return two unrelated categories.

Prefer a separate projection helper, conceptually:

```rust
runtime_value_recipe_for_static_argument(...)
```

or a unified enum result:

```rust
enum RuntimeCallArgumentRecipe {
    Type(RuntimeTypeRecipe),
    Value(RuntimeStaticValueRecipe),
    None,
}
```

Use the checked `CallSpecialization.bindings` as the source of authority.

## 14.5 Runtime materialization

### File

`telos-core/src/vm/dispatch.rs`

Upgrade `materialize_call_environment` to build both lanes against the caller environment.

Conceptually:

```text
materialize type recipes against caller type env
materialize value recipes against caller value env / canonical digest registry
validate lane disjointness
RuntimeTypeEnvironment::new_with_values(...)
intern
```

A parameter-valued recipe must read from the caller environment's `value_bindings`, not the callee environment being constructed.

## 14.6 Closed recipe cache

Current closed-binding cache keys only proper-type recipes.

Do not reuse that cache when `value_bindings` is non-empty unless the cache key is extended to include value recipes.

Safest first implementation:

```text
value_bindings.is_empty()
    -> existing closed recipe cache allowed

value_bindings.non_empty()
    -> bypass existing closed recipe cache
```

Optimize later only after profiling proves value-lane calls are hot.

---

# 15. Stage 8 — Optional portable artifact support

Only required if Stage 7 is triggered.

## 15.1 Files

- `telos-compiler-artifact/src/executable/semantic.rs`
- `telos-compiler-artifact/src/executable/mod.rs`
- `telos-compiler-artifact/src/executable/image.rs`
- `telos-core/src/artifact/semantic.rs`
- `telos-core/src/artifact/semantic_materialize.rs`
- executable semantic validation tests

## 15.2 Schema rule

Do not append `value_bindings` to historical `PortableCallEnvironmentV1` under an already-used schema.

If Patch 2 consumes executable schema V31, the next likely schema is V32. Recheck HEAD and use the next free schema.

Preferred representation:

```rust
PortableCallEnvironmentV2 {
    callable,
    bindings,
    value_bindings,
    conformance_slots,
}
```

or an equivalent schema-gated record version following repository conventions.

## 15.3 Portable static value representation

Reuse canonical static-value identity.

A conceptual portable row:

```rust
PortableStaticValueBindingV1 {
    parameter: PortableTypeParameterRefV1,
    value: PortableStaticValueRecipeV1,
}
```

with:

```rust
PortableStaticValueRecipeV1::Closed { digest }
PortableStaticValueRecipeV1::Parameter { parameter }
```

only as needed by the runtime recipe model actually implemented.

## 15.4 Validation

Require:

- type bindings sorted/unique;
- value bindings sorted/unique;
- no parameter appears in both lanes;
- every parameter identity valid;
- digest resolves to installed canonical static-value authority at materialization;
- parameter-valued recipe references a legal stable parameter;
- old schemas do not silently infer missing value bindings.

## 15.5 Materialization

`semantic_materialize.rs` already resolves `PortableStaticTypeArgumentV1::Value { digest }` through `canonical_value_for_digest`.

Reuse that mechanism.

Do not create a second digest registry.

---

# 16. Mandatory corruption/failure tests

Patch 3 changes a runtime trust boundary. Add hostile tests.

## 16.1 Conformance merge corruption matrix

| Corruption | Required result |
|---|---|
| same slot, different method | reject |
| same method, different route arms | reject |
| same method, different selection callable | reject |
| same method, different selection selector | reject |
| same method, different nested type env | reject |
| same method, different nested conformance env | reject |
| disjoint sparse supplemental slot | accept |
| duplicate identical slot | accept idempotently |

## 16.2 Activation corruption matrix

| Corruption | Required result |
|---|---|
| projected type binding conflicts with receiver binding | reject |
| projected value binding conflicts with receiver value | reject |
| projected type lane conflicts with receiver value lane | reject |
| projected value lane conflicts with receiver type lane | reject |
| projected Self conflicts with receiver Self | reject |
| projected evidence conflicts with newly proven evidence | reject |
| projected evidence absent, runtime exact evidence available | supplement |
| caller evidence absent for required polymorphic fallback | reject |
| receiver evidence absent for required receiver-bound fallback | reject |
| final type env missing parameter required by conditional impl | reject |

## 16.3 Optional value-lane artifact corruption matrix

If Stage 7/8 is implemented:

| Corruption | Required result |
|---|---|
| same parameter in type + value recipe lanes | reject |
| duplicate value binding with different digest | reject |
| unknown canonical digest | reject materialization |
| value parameter references malformed owner | reject |
| old executable schema carries new value lane | reject |
| new schema drops required value lane | fail runtime validation/materialization |

---

# 17. Error-message requirements

Use errors that distinguish the failed invariant.

Good categories:

```text
compiler-projected and receiver-derived runtime type bindings conflict

compiler-projected and receiver-derived runtime static-value bindings conflict

compiler-projected and runtime-completed conformance evidence conflict at slot N

required runtime conformance evidence is unavailable after final specialization

conditional inherent method receiver specialization failed under final runtime environment
```

Avoid collapsing all failures into:

```text
dynamic send failed
```

or:

```text
missing witness
```

Diagnostics should include semantic coordinates where safe/useful:

```text
slot index
stable parameter identity
callee stable callable
context label
```

Do not use names as authority; they are diagnostic only.

---

# 18. Performance requirements

Patch 3 must preserve the existing runtime fast-path philosophy.

## 18.1 Ordinary sends

If:

```rust
method_requires_runtime_environment(...) == false
```

then do not construct a semantic runtime adapter or run generic conformance proof.

## 18.2 Type merge

`RuntimeTypeEnvironment::merge_checked` is already compact and sorted. Reuse it.

Do not convert bindings to hash maps per call.

## 18.3 Conformance merge

Use a linear slot-vector merge:

```text
O(max(base slots, supplemental slots))
```

No hash map needed.

## 18.4 Evidence resolution

Do not invoke `resolve_runtime_conformance_environment` / completion for every method call.

Keep `method_requires_runtime_environment` as the outer predicate.

## 18.5 Interning

Intern final immutable environments once after composition.

Do not repeatedly intern intermediate environments inside slot loops unless existing nested evidence materialization already requires it.

## 18.6 Optional value recipes

If implemented, initially bypass closed-recipe cache when value bindings exist rather than designing a complex cache key prematurely.

Add cache support later only with profiling evidence.

---

# 19. Source-free requirements

Patch 3 must not depend on provider source at runtime.

The final path must work with:

```text
installed semantic metadata / source-free snapshot
portable executable artifact
runtime type recipes
runtime static-value canonical registry
runtime conformance evidence
```

The runtime may use retained semantic products such as:

```text
callable definitions
inherent body context
conformance index
conformance witness plans
trait surfaces
stable type parameter identities
```

but must not reparse source or identify authority by source range.

---

# 20. Interaction with Patch 2

Patch 2 owns:

```text
case-trait executable instruction authorization
case witness dominance
operand provenance
```

Patch 3 owns the environment of the method/witness that is ultimately activated.

The handoff boundary is:

```text
Patch 2 proves:
    this invocation is authorized and uses the correct operands/witness

Patch 3 proves:
    the activated callable receives the correct complete runtime specialization and conformance evidence
```

Do not duplicate Patch-2 provenance in Patch 3.

A query test that moves from a case-trait capture/provenance failure to a runtime specialization/evidence failure is evidence that Patch 2 succeeded and Patch 3 is active.

---

# 21. Interaction with trait-family composition

`compose_trait_family_call_environments_in_world` already combines witness and method-call environments under a layout-sensitive protocol.

Do not automatically replace:

```text
combined_slots.extend(method_slots)
```

or TraitDefault open-slot insertion with `RuntimeConformanceEnvironment::merge_checked`.

Those are not necessarily the same coordinate system.

Use the generic merge only when both environments claim the same semantic evidence layout.

If a focused bug demonstrates trait-family composition itself creates stale evidence after type supplementation, analyze that separately and preserve its slot-layout rules.

---

# 22. Static-value decision examples

## 22.1 Receiver-derived value — no new recipe needed

Conceptual:

```telos
impl<P> Holder<P> where P is Permission::Write {
    fn save(...) ...
}
```

Runtime receiver type already proves exact `P` through inherent-head matching.

Path:

```text
receiver runtime type
    ↓
match inherent impl head
    ↓
TypeData::Exact(value)
    ↓
RuntimeStaticValueRef
    ↓
RuntimeTypeEnvironment.value_bindings
```

No call-site value recipe required.

## 22.2 Call-site-only value — recipe required

Conceptual:

```telos
fn use<P: Permission>(...) ...

use<Permission::Write>(receiver)
```

where:

```text
P is not encoded in receiver type
P is not derivable from arguments
checked CallSpecialization binds P -> Value(Write)
method body/constraint requires P
```

This is the case that should trigger Stage 7.

Do not implement Stage 7 merely because `RuntimeCallEnvironmentRecipe` looks asymmetrical.

---

# 23. Recommended focused test names

Use repository naming conventions, but names should make the invariant explicit.

## Conformance environment

```text
runtime_conformance_environment_merge_unions_disjoint_slots
runtime_conformance_environment_merge_accepts_identical_overlap
runtime_conformance_environment_merge_rejects_conflicting_selection
runtime_conformance_environment_merge_rejects_conflicting_nested_environment
```

## Runtime activation

```text
projected_method_environment_is_completed_from_receiver_specialization
projected_method_environment_recomputes_conformance_after_type_merge
projected_and_runtime_conformance_evidence_must_agree
projected_method_environment_preserves_forwarded_caller_evidence
receiver_value_classifier_participates_in_final_method_environment
```

## Optional static-value recipes

```text
checked_call_environment_preserves_closed_static_value_argument
static_value_call_recipe_round_trips_source_free
static_value_call_recipe_rejects_type_value_lane_collision
static_value_call_recipe_rejects_unknown_digest
```

---

# 24. Required implementation checks by file

## `telos-core/src/typing/environment.rs`

Mandatory:

- [ ] Keep existing `RuntimeTypeEnvironment::merge_checked`.
- [ ] Do not regress proper-type/value-lane exclusivity.
- [ ] Keep `self_type` conflict checking.

Optional value lane only:

- [ ] Add runtime static-value recipe representation.
- [ ] Extend `RuntimeCallEnvironmentRecipe` with `value_bindings`.
- [ ] Define deterministic ordering and equality/hash behavior.

## `telos-core/src/typing/conformance_environment.rs`

- [ ] Add same-layout `merge_checked`.
- [ ] Full `RuntimeConformanceSlot` equality controls overlap acceptance.
- [ ] Preserve sparse slot indices.
- [ ] Add exhaustive conflict tests.

## `telos-core/src/typing/runtime_conformance.rs`

- [ ] Add explicit projected-callee evidence input to completion path.
- [ ] Preserve caller and receiver evidence as separate sources.
- [ ] Build proof against final merged type environment.
- [ ] Compare runtime-derived slot with projected slot when both exist.
- [ ] Retain projected slot when valid and no independent replacement is required.
- [ ] Missing evidence fails explicitly.
- [ ] Existing fast path remains.

## `telos-core/src/vm/send.rs`

- [ ] Existing non-empty environment path no longer updates only type environment.
- [ ] Caller conformance environment captured separately.
- [ ] Evidence completion runs after final type merge.
- [ ] `check_checked_entry_arguments` uses final type environment.
- [ ] Method/attribute activation receives final conformance environment.
- [ ] Empty-path argument inference is not copied into the projected path.

## `telos-core/src/vm/dispatch.rs`

Mandatory:

- [ ] Existing trait-family layout-aware composition remains correct.

Optional value lane:

- [ ] `materialize_call_environment` builds type + value lanes.
- [ ] value parameter recipes read from caller value lane.
- [ ] closed value digest resolves through canonical registry.
- [ ] old type-only closed cache is bypassed or extended safely.

## `telos-core/src/modules/compile.rs`

Mandatory:

- [ ] No change unless focused tests require it.

Optional value lane:

- [ ] Checked `StaticArgument::Value` becomes runtime value recipe.
- [ ] Value-classifier kind validated exactly.
- [ ] Do not treat value as runtime type root.
- [ ] Recipe parameter owner identity remains stable/canonical.

## Artifact files

Optional value lane only:

- [ ] New executable schema/record version, not silent V1 extension.
- [ ] Portable value bindings sorted/unique/disjoint from type bindings.
- [ ] Canonical digest relocation reused.
- [ ] Source-free round-trip tests added.

---

# 25. Test execution order for Luna

Use incremental gates. Exact target syntax may need adaptation to repository test harness, but preserve the causal order.

## 25.1 Unit merge tests

```bash
cargo test -p telos-core \
  runtime_conformance_environment_merge

cargo test -p telos-core \
  runtime_environment_merge_preserves_and_checks_all_coordinates
```

Confirm non-zero selected tests.

## 25.2 Focused runtime environment tests

Run the new method-entry tests individually.

Examples:

```bash
cargo test -p telos-core \
  projected_method_environment_is_completed_from_receiver_specialization

cargo test -p telos-core \
  projected_method_environment_recomputes_conformance_after_type_merge

cargo test -p telos-core \
  projected_method_environment_preserves_forwarded_caller_evidence
```

## 25.3 Conditional inherent/runtime specialization tests

Run existing tests nearest:

```text
conditional inherent impl
covering impl
inherited specialization
value-classified generic owner
trait-default evidence
```

Use repository test discovery if names changed.

## 25.4 Patch-2 execution discriminator

Once Patch 2 is landed, run its direct source-free case-trait fixture first.

Patch 3 must not break it.

## 25.5 Focused ecom discriminator

Run the first query/runtime test that previously reached:

```text
receiver specialization does not satisfy conditional inherent impl head
```

or the current equivalent after Patch 2.

Do not run the full suite until this focused failure is gone or has moved to a clearly different cause.

## 25.6 Value-classifier gate

Run all known value-classifier-sensitive ecom tests.

If green:

```text
DO NOT IMPLEMENT OPTIONAL STATIC-VALUE RECIPE LANE
```

If one fails because checked call specialization owns a value absent from receiver specialization, proceed to Stage 7.

## 25.7 Artifact tests if optional lane implemented

```bash
cargo test -p telos-compiler-artifact \
  call_environment

cargo test -p telos-core \
  static_value_call_recipe
```

Also run source-free executable artifact round trips.

## 25.8 Full ecom

Use the repository/local-agent canonical package-test command and capture the ledger.

Expected terminal target:

```text
plan: 81 of 84 catalog entries selected
81 passed
0 failed
```

If the catalog count changed legitimately after intervening commits, record the new expected ledger and explain why.

## 25.9 Regression checks

At minimum:

```bash
cargo check -p telos-core
cargo check -p telos-compiler-artifact
cargo test -p telos-core
cargo fmt --check
git diff --check
```

Run broader workspace tests if tractable and repository policy requires them.

---

# 26. Failure policy

## 26.1 Fail closed on environment disagreement

Reject:

- conflicting type binding;
- conflicting static-value binding;
- type/value category collision;
- conflicting `Self`;
- conflicting conformance slot;
- missing required evidence after completion;
- invalid projected environment ID;
- invalid caller environment ID;
- invalid receiver evidence ID;
- conditional impl head mismatch under final runtime specialization.

## 26.2 Never repair by overwriting

Do not:

```text
replace projected type with receiver type
replace projected witness with runtime-selected witness
replace runtime witness with projected witness without equality check
move a value-classified binding into type lane
re-run checker inference and choose another specialization
scan the receiver class for any matching selector and call that conformance
```

## 26.3 Preserve exact authority

If compiler and runtime independently derive the same authority, accept idempotently.

If they disagree, treat it as an invariant violation.

---

# 27. Performance instrumentation and review

Patch 3 should not materially regress ordinary send performance.

Review existing perf counters around:

```text
RuntimeTypeEnvironmentInternRequests
RuntimeTypeEnvironmentEntriesCreated
RuntimeBindingRecipeRequests
RuntimeBindingRecipeCacheHits
RuntimeBindingRecipeCacheMisses
```

If a suitable conformance-resolution counter exists, inspect it before/after focused tests.

If no counter exists, do not add instrumentation solely for Patch 3 unless profiling shows uncertainty.

The review question is:

```text
Did the patch cause method_requires_runtime_environment == false calls
or already-complete monomorphic calls to enter expensive proof construction?
```

The answer must be no.

---

# 28. Review hazards

Pay specific attention to these failure modes during review.

## Hazard A — projected evidence passed as caller evidence

This is semantically wrong even if tests pass.

The API must expose the distinction.

## Hazard B — evidence recomputed before final type merge

This reproduces the original bug in a different helper.

The order must be:

```text
merge type/value/Self
then resolve evidence
```

## Hazard C — same method treated as same witness

Full slot equality is required.

## Hazard D — generalized merge applied to TraitDefault layout concatenation

Do not conflate different slot coordinate systems.

## Hazard E — runtime re-inference overwrites checked generics

Existing projected type environment is authority, not a hint.

## Hazard F — optional static-value lane implemented without evidence

Avoid an unnecessary executable schema revision.

## Hazard G — static-value digest converted to a type

Value-classified bindings remain separate.

## Hazard H — source-dependent runtime fallback

All required authority must survive source-free loading.

---

# 29. Suggested commit structure

Prefer a small mandatory Patch-3 commit series.

Recommended:

```text
1. feat(runtime): compose conformance environments safely
2. fix(runtime): complete evidence after receiver specialization
3. test(runtime): cover projected and receiver environment composition
```

If the optional value lane is required, keep it separate:

```text
4. feat(runtime): retain static-value call environment bindings
5. feat(artifact): persist static-value call recipes
6. test(artifact): validate static-value call environment authority
```

Do not bury the optional schema change inside the mandatory runtime fix.

Suggested final mandatory commit message:

```text
fix(runtime): complete method evidence after environment specialization
```

Avoid claiming `ecom` or generic runtime completion until the full suite is demonstrated.

---

# 30. Patch completion acceptance matrix

Mandatory Patch 3 is complete only if every applicable row is satisfied.

| Area | Acceptance condition |
|---|---|
| Type merge | Existing compiler-projected and receiver-derived type/value/Self coordinates compose conflict-safely. |
| Conformance merge | Same-layout evidence environments union disjoint slots, accept identical overlap, reject conflicting overlap. |
| Provenance | Projected callee evidence is not mislabeled as caller evidence. |
| Finalization order | Conformance completion runs against the final merged type environment. |
| Caller evidence | Forwarded caller evidence remains available during completion. |
| Receiver evidence | Receiver existential/constructor evidence remains available during completion. |
| Conditional impl | Receiver-derived inherent-impl coordinates can satisfy/runtime-complete evidence without weakening impl-head checks. |
| Value classifier | Receiver-derived exact static values remain in `value_bindings`. |
| Checked call generics | Existing projected call-site generics are preserved, not re-inferred. |
| Fast path | Ordinary methods that do not require runtime environment remain on the fast path. |
| Source-free | Completion works without provider source. |
| Patch-2 regression | Authenticated case-trait execution remains green after Patch 3. |
| ecom focused gate | First deterministic runtime discriminator moves past environment/evidence failure. |
| ecom final | Normal lane reaches full selected-suite success, target historically 81/81. |
| Formatting | `cargo fmt --check` passes. |
| Diff hygiene | `git diff --check` passes. |

Optional value-lane acceptance, only if triggered:

| Area | Acceptance condition |
|---|---|
| Compiler | Checked static-value argument is retained as runtime value recipe. |
| Runtime | Recipe materializes to exact `RuntimeStaticValueRef`. |
| Lane safety | Type/value recipe collision rejects. |
| Artifact | New schema/record carries value lane source-free. |
| Digest | Canonical value digest resolves through existing registry. |
| Compatibility | Older schemas do not infer or silently drop new authority. |
| Cache | Existing type-only closed cache is not unsafely reused. |

---

# 31. Mandatory “do not do this” list

1. **Do not reimplement `RuntimeTypeEnvironment::merge_checked`.**
2. **Do not merge conformance slots by method object alone.**
3. **Do not recursively deep-compare nested evidence graphs on every call.**
4. **Do not pass projected callee evidence as `caller_conformance_env_id`.**
5. **Do not resolve conformance before the final type environment exists.**
6. **Do not overwrite checked call-site generics with runtime argument inference.**
7. **Do not weaken conditional inherent-impl head matching.**
8. **Do not scan nominal classes/selectors to fabricate conformance authority.**
9. **Do not move value-classified parameters into the proper-type lane.**
10. **Do not change TraitDefault slot concatenation to generic same-layout merge without proof.**
11. **Do not add static-value call recipes before a focused failure proves they are required.**
12. **Do not silently extend `PortableCallEnvironmentV1` under an existing executable schema.**
13. **Do not identify static values by source spelling or debug rendering.**
14. **Do not reuse the current type-only closed-recipe cache with value bindings unless the cache key includes them.**
15. **Do not use full `ecom` as the first debugging oracle.**
16. **Do not claim Patch 3 complete if a filtered test selected zero cases.**

---

# 32. Luna execution protocol

The implementer should work in this exact rhythm:

```text
1. Refresh branch and record SHA.
2. Confirm Patch 1/2 landing state.
3. Implement conformance merge + unit tests only.
4. Run focused merge tests.
5. Introduce explicit evidence-completion API.
6. Wire non-empty send activation.
7. Run focused runtime composition tests.
8. Run conditional-impl discriminator.
9. Run value-classifier discriminator set.
10. Decide Gate A.
11. If Gate A is false, do not touch artifact schema.
12. If Gate A is true, implement static-value call recipe lane as a separate subpatch.
13. Run Patch-2 source-free case execution regression.
14. Run focused ecom runtime test.
15. Run full ecom.
16. Run compile/fmt/diff checks.
17. Commit only demonstrated work.
```

At each failed gate, stop broad expansion and classify the failure first.

A new failure in a separate subsystem is progress evidence, not permission to absorb that subsystem into Patch 3.

---

# 33. Final Luna handoff instruction

Implement **Patch 3 runtime environment completion** with the narrow mandatory scope first.

The intended final mandatory state is:

```text
compiler/checker:
    publishes exact call-site type/evidence authority
        ↓
runtime dispatch:
    selects method
        ↓
receiver specialization:
    derives owner / inherent-impl / value-classifier / Self coordinates
        ↓
RuntimeTypeEnvironment::merge_checked:
    preserves compiler authority + adds receiver authority
        ↓
FINAL TYPE ENVIRONMENT
        ↓
runtime conformance completion:
    consumes FINAL type environment
    + projected callee evidence
    + lexical caller evidence
    + receiver-carried evidence
        ↓
RuntimeConformanceEnvironment::merge_checked:
    supplements missing slots
    verifies overlap
    rejects conflict
        ↓
FINAL CONFORMANCE ENVIRONMENT
        ↓
method activation
```

The strongest indication that mandatory Patch 3 is correctly finished is:

```text
an existing compiler-projected environment can coexist with receiver-derived
owner/impl/value/Self specialization, and every conformance consumed by the
callee is either already projected or is completed consistently against the
final merged specialization; no stale evidence environment survives activation.
```

Only after proving that state should Luna inspect whether a checked **call-site-only** static-value parameter is still lost. If no focused failure demonstrates that case, do not add the optional recipe/artifact lane.

The terminal project goal remains full unblocked `ecom` execution, historically:

```text
plan: 81 of 84 catalog entries selected
81 passed
0 failed
```

but Patch 3 should reach that result causally: merge correctness first, runtime evidence completion second, value-lane extension only if proven necessary, then the full suite.
