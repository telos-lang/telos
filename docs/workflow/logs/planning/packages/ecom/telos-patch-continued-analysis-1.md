# Ecom runtime-unblocking audit — `feat/const-data`

## Executive assessment

**The full `ecom` runtime suite is not yet unblocked.** The branch is substantially further along than the older incident states suggest, but there are still two distinct barriers:

1. **Patch 2 still has two artifact-authentication gaps that make production case-trait capture unsafe to enable.**
2. **Patch 3 runtime environment completion is not implemented, and the live VM still contains the exact type/conformance-environment asymmetry that Patch 3 was designed to correct.**

The current remote branch tip is:

```text
feat/const-data
1efdeacc38fc8c6171f107fbcc0ad1579f77346c
docs(ecom): order Patch 2 capture gates
```

The actual implementation remains at:

```text
9e3635541c09081936438f0ebb9419f87d25262b
feat(compiler): carry checked case-call provenance
```

I compared those revisions. There are only **two commits** after `9e363554…`, and both touch only:

```text
docs/workflow/logs/planning/packages/ecom/telos-patch-2-luna-handoff.md
```

So there is no hidden implementation drift: **`9e363554…` is the exact current code snapshot**, while `1efdeacc…` is the latest documentation/status tip. This agrees with the supplied handoff, which records Patch 2 as `IN_PROGRESS / IMPLEMENTED_IN_PART / FOCUSED_TESTED`, with production capture still closed.

The important conclusion is:

> **Do not start by debugging arbitrary Ecom runtime failures. Complete the remaining Patch 2 trust boundary first. Then implement Patch 3 runtime environment composition. Only after those two stages does a full Ecom run become a meaningful acceptance test.**

---

# 1. Current gate status

| Area | Current status | Audit conclusion |
|---|---|---|
| Patch 1 semantic certificate transport | Essentially implemented and focused-tested | Acceptance record is stale, but implementation evidence now covers the previously named parity gaps |
| Direct case-trait semantic authority | Implemented | Strong |
| Direct source-free case provenance | Implemented and focused-tested | Strong for the **direct payload-read profile only** |
| Package + formal-image shared structural preflight | Implemented | Both routes now reach the same case-provenance proof after structural/CFG/stack checks |
| Eq `==` case-local authority | Implemented | `!=` correctly remains ordinary dynamic `Any.!=` |
| Native generic checked-call transfer | Implemented and focused-tested | Strong producer-side proof |
| Exact checked-call instruction anchoring | Implemented | Exact `InvokeResolvedAssociated` target is checked before anchor publication |
| Portable CheckedCall encoding | Implemented | Wire format can carry the anchor |
| **Portable CheckedCall provenance validation** | **Missing** | **Hard Patch 2 blocker** |
| **Eq expression/operator authentication** | **Incomplete** | **Hard Patch 2 blocker** |
| Generic callee result runtime boundary | Partially implemented | Useful defense, not sufficient portable proof |
| Production capture of case-bearing executable | **Explicitly rejected** | Correctly remains fail-closed |
| Ecom 15 query gates | Not executed successfully | Blocked before legitimate production capture |
| Runtime type-environment checked merge | Implemented | Patch 3 prerequisite already exists |
| **Runtime conformance-environment checked merge** | **Missing** | **Patch 3 blocker** |
| **Completion against final type environment** | **Missing** | **Patch 3 blocker** |
| **Non-empty checked activation conformance completion** | **Missing** | **Patch 3 blocker** |
| Full Ecom runtime suite | Not reached | Not a meaningful gate yet |

The handoff's recorded focused test evidence is real and useful: native checked-call transfer, union bypass, callable-value rejection, exact invocation anchoring, Eq-vs-NotEq behavior, and the generic return boundary all passed focused tests.

---

# 2. What is now solid

## 2.1 Direct case provenance is no longer the central problem

`telos-core/src/artifact/validate.rs` now imports the dedicated provenance validator:

```rust
mod case_provenance;

use case_provenance::validate_case_trait_sites;
```

Both relevant admission routes now execute shared prototype structural validation before case authority:

```text
package:
    validate_prototype_owner_shape
    validate_package_prototype_owner_authority
    validate_prototype_core_structure
    ...
    validate_case_trait_sites

formal image:
    validate_prototype_owner_shape
    validate_formal_prototype_owner_authority
    validate_prototype_core_structure
    validate_prototypes
    ...
    validate_case_trait_sites
```

That resolves an important earlier architectural incident: the case proof is no longer operating against two materially different prerequisite regimes.

The direct profile also now validates real semantic identity rather than source spans. `case_provenance.rs` ties the instruction to:

- exact callable owner;
- callable-local semantic expression ordinal;
- exact match expression and arm;
- exact variant;
- exact constructor generic parameter;
- exact case rigid;
- exact trait declaration and requirement;
- exact witness slot;
- exact match scrutinee expression and binding;
- actual `IsVariant`;
- direct `GetVariantPayload`;
- actual payload binding;
- ordered left/right operand expression identity;
- live case origin through CFG flow.

That is a meaningful security boundary, not merely a compiler hint.

The recorded direct suite reached **10/10**, and the source-denied formal fixture plus its hostile rejection matrix also passed.

### Limitation

The direct validator is still deliberately narrow.

Inside `build_case_authority`, operands are required to be:

```rust
let binding_id = source.binding_read.ok_or_else(|| {
    invalid_instruction(
        ...,
        "direct profile accepts only exact pattern-binding reads",
    )
})?;
```

And final operand matching currently accepts only:

```rust
ValueFact::PayloadRead {
    origin,
    binding,
    field,
    expression
}
```

That is correct for:

```telos
Case(left, right) => left > right
```

but insufficient for Ecom's actual form:

```telos
evaluate(left, on: order) > evaluate(right, on: order)
```

That distinction is now the primary Patch 2 issue.

---

# 3. Native checked-call provenance is much stronger than the portable validator

This is the most important implementation asymmetry in the current branch.

## 3.1 Native semantic producer is already rigorous

`telos-semantic/src/checker/call.rs::checked_case_call_transfer` is not issuing authority casually.

It currently requires, among other conditions:

- `Ready` result;
- clean causal state;
- `CallTargetAuthority::ExactDispatch`;
- no access failure;
- no route/rest/expansion/dynamic-label ambiguity;
- exact generic callable identity;
- return type exactly a callable-owned generic type parameter;
- exactly one specialization binding for that binder;
- specialization to a proper type;
- exactly one formal that transports the binder;
- only direct `T` or supported invariant `F<T>` carrier form;
- exact actual-to-formal binding plan;
- unique actual expression identities;
- ready and clean arguments;
- exactly one carrier actual;
- active case witness;
- same owning callable/match arm;
- exact constructor parameter → rigid relationship;
- exact static specialization type = the case parameter;
- exact result local type = the same case rigid.

Its published transfer retains:

```rust
CheckedCaseCallTransfer {
    target,
    binder,
    match_expression,
    arm_index,
    variant,
    constructor_parameter,
    argument_bindings,
    carrier,
}
```

That is the correct kind of native proof product.

The checker also revalidates it after result normalization through `checked_case_call_result_remains_exact`; if the result target, specialization, type, rigid, or active case relationship has changed, the transfer is discarded.

### Audit result

**The source semantic producer is not the weak link.**

---

# 4. Compiler anchoring is also implemented correctly

The transfer then flows through semantic lowering:

```text
ExpressionAnalysis.checked_case_call_transfer
    ↓
CaseTraitOperandProducer::CheckedCall
    ↓
compiler/lib/scope.rs::attach_case_checked_call_at
    ↓
CaseProvenanceAnchorKind::CheckedCall
    ↓
portable CaseAnchorKindV1::CheckedCall
```

`attach_case_checked_call_at` does something particularly important: it refuses to attach the anchor merely by source range.

It requires an actual emitted:

```rust
Bytecode::InvokeResolvedAssociated { target, .. }
```

and then verifies that the emitted behavioral target is exactly:

```rust
transfer.target
```

before registering the anchor.

Superinstruction fusion also relocates a CheckedCall anchor to the actual fused instruction and checks collisions before mutation.

This is good architecture: **the compiler isn't fabricating executable authority from semantic resemblance.**

---

# 5. Critical Patch 2 blocker: portable CheckedCall anchors have no provenance semantics

This is the strongest concrete finding of the audit.

The portable executable representation already defines:

```rust
PortableCaseAnchorKindV1::CheckedCall {
    expression: u32,
}
```

and structural executable validation accepts such an anchor on the supported invocation opcodes, including:

```rust
PortableInstructionV1::InvokeResolvedAssociated { .. }
```

The compiler emits it.

The artifact projection transports it.

**But `telos-core/src/artifact/validate/case_provenance.rs` never interprets `CheckedCall`.**

There is no branch corresponding to:

```rust
PortableCaseAnchorKindV1::CheckedCall { ... }
```

in the actual provenance dataflow.

The validator explicitly handles:

```text
BindingRead
VariantTest
Payload
```

but not `CheckedCall`.

Worse, an ordinary call falls through `generic_transfer()`, whose fallthrough rule performs:

```rust
state.clear_case_authority();
apply_provenance_delta(...);
```

So the generic transfer machinery intentionally destroys case-specific provenance around arbitrary instructions.

At the end, every case provenance anchor must have been consumed:

```rust
if !consumed_anchors.contains(&instruction) {
    return Err(... "anchor is outside the certified dependency closure")
}
```

A CheckedCall anchor currently has **no path by which it can become consumed**.

### Consequence

The implementation is currently in this state:

```text
semantic checker     ✅ knows generic call preserves the case rigid
compiler             ✅ emits the exact CheckedCall anchor
portable codec       ✅ can encode the CheckedCall anchor
structural validator ✅ knows it is legal on a call opcode
case proof           ❌ cannot authenticate its meaning
```

This is why the focused native/compiler tests can all pass while the source-free generic case-trait gate remains incomplete.

It is the immediate coding blocker after the Eq decision.

---

# 6. What the CheckedCall validator must prove

The current Patch 2 plan is architecturally correct here. The implementation should **not** teach `generic_transfer()` that calls generically preserve provenance. It should add a special proof rule only for an authenticated CheckedCall anchor.

For an anchored call expression `E`, the validator should establish this chain:

```text
portable call anchor E
        │
        ├── exact owner-local expression E
        │      Ready + causal-clean
        │
        ├── exact semantic callable C
        │
        ├── exact call specialization
        │      binder T := opened case type S
        │
        ├── exact executable invocation IP
        │
        ├── exact resolved executable target C
        │
        ├── exact call-environment recipe
        │      same T := S
        │
        ├── exact actual → formal association
        │      carrier actual ↔ formal containing T
        │
        ├── carrier shape
        │      T
        │      or approved invariant F<T>
        │
        ├── active case origin
        │      same match / arm / variant / constructor parameter
        │
        └── exact declared result T
               + executable callee-result integrity
```

Only after all of that should the abstract stack receive a new fact corresponding conceptually to:

```text
CorrelatedCallResult {
    origin: exact live CaseOrigin,
    expression: E,
    constructor_parameter: S,
}
```

That fact can then satisfy the case invocation's left/right operands.

### Do not reuse `PayloadRead`

A generic call result is semantically different from a direct payload read.

The payload value need not be returned unchanged. `evaluate<T>` is allowed to return *some value of T*.

The provenance being preserved is therefore:

> **type correlation with the opened case rigid**, not value identity.

A dedicated fact variant is cleaner and safer.

---

# 7. Portable semantic information is close, but not yet obviously sufficient

The portable semantic world already preserves useful pieces:

### `CallableExpressionRowV1`

It retains:

```rust
callable: Option<StableCallableRef>,
call_specialization: Option<CallableCallSpecializationV1>,
```

and `CallableCallSpecializationV1` stores:

```rust
callable
bindings
conformances
```

So exact callee and generic specialization survive.

### Associated resolution products

`CallableAssociatedResolutionV1` can retain a:

```rust
StaticInvoke {
    target,
    result_type,
    argument_mapping,
}
```

The Ecom probe established that the real `evaluate(left, on: order)` and `evaluate(right, on: order)` sites lower to exact `InvokeResolvedAssociated` targets with attached call-environment recipes.

### Remaining question

The implementer must prove that the combination of:

```text
expression.callable
expression.call_specialization
associated resolution target
argument_mapping
resolved call environment
executable invocation target
```

is sufficient to reconstruct the same actual/formal/carrier proof that the native `CheckedCaseCallTransfer` contained.

If the current `argument_mapping` does **not** mean actual-expression → callable-formal association for these Ecom calls, then one narrow portable semantic product is still required.

Do **not** guess here.

The correct decision test is:

> Can a source-free validator distinguish the legitimate carrier argument from a different same-typed argument, with no source AST and without stack-position heuristics?

If not, persist the missing actual/formal identity.

---

# 8. Critical Patch 2 blocker: Eq operation identity remains forgeably retargetable

The committed semantic schema is currently:

```rust
pub const SEMANTIC_WORLD_SCHEMA_V49: u32 = 49;
// V50 transports checked case-local equality authority.
pub const SEMANTIC_WORLD_SCHEMA_V50: u32 = 50;
pub const SEMANTIC_WORLD_SCHEMA_CURRENT: u32 = SEMANTIC_WORLD_SCHEMA_V50;
```

There is **no committed V51**.

`CallableCaseTraitDispatchV1` contains:

```rust
expression
operator
match_expression
arm_index
variant
constructor_parameter
trait_declaration
requirement
slot
left_expression
right_expression
```

And the validator does correctly check that:

```text
Equal -> canonical universe Eq
Equal -> ==(_)
Equal -> Bool
```

The problem is more subtle:

**the operator identity is supplied by the same certificate whose `expression` is being authorized.**

`CallableExpressionRowV1` itself does not retain binary operator identity.

The current hostile test demonstrates the issue. It finds another unrelated Ready Bool expression (`false`) and changes only:

```rust
certificate.expression = false_ordinal;
```

The test currently logs the validator result rather than asserting rejection, and the recorded run found that `SemanticWorldV4::validate` accepted that retargeting. The handoff explicitly records this as the open hostile gap.

## Recommendation: take the V51 path

I recommend resolving the pending ruling **in favor of expression-keyed operator evidence**.

Without it, production capture should remain closed.

At minimum V51 should allow validation of:

```text
operation-expression ordinal
    ↔ exact checked operator kind
```

independently of the case-trait certificate's own `operator` field.

Then require:

```text
certificate.expression == operator_evidence.expression
certificate.operator   == operator_evidence.operator
```

and preserve the existing exact:

```text
trait
requirement
selector
result type
ordered operands
match arm
case rigid
evidence slot
```

checks.

For Eq specifically, executable case admission should fail closed when the semantic artifact predates the independent evidence needed to authenticate Eq.

This should not broaden `!=`; the current rule remains:

```text
==  → case-local Eq authority
!=  → ordinary dynamic Any.!=
```

---

# 9. Production capture is intentionally still impossible

This is not ambiguous in the current source.

`telos-core/src/artifact/capture.rs` states:

```rust
/// Production capture always uses [`CaseCapturePolicy::Reject`].
```

The enum is:

```rust
pub(crate) enum CaseCapturePolicy {
    Reject,
    #[cfg(test)]
    PreserveForValidation,
}
```

and normal construction does:

```rust
Self::new_with_case_capture_policy(
    canonical,
    CaseCapturePolicy::Reject,
)
```

A case-bearing callable is detected by any of:

```text
InvokeCaseTraitRequirement
native case sites
native provenance anchors
portable case sites
portable provenance anchors
portable metadata owner
```

and production then rejects it with:

```text
"portable case-trait site and operand provenance validation is not yet enabled"
```

There is even a focused regression named:

```text
production_capture_rejects_case_bearing_callables
```

which ensures the guard cannot accidentally disappear.

### Assessment

**This guard is currently correct.**

Do not "fix Ecom" by deleting it.

The guard should only be replaced after the Eq and CheckedCall proof gaps above close.

---

# 10. Correct design for enabling capture

After the semantic proof passes, production should gain a real validated path—not a raw `Allow`.

Conceptually:

```rust
enum CaseCapturePolicy {
    Reject,
    Validate,
}
```

or equivalent architecture.

The production flow should become:

```text
compile
  ↓
project semantic/case rows
  ↓
finish entire executable image
  ↓
run the same package/formal case-provenance validator
  ↓
if exact proof succeeds:
    publish/stage artifact
else:
    UnsupportedSemanticProduct / precise validation failure
```

Critical rule:

**Do not validate half-constructed placeholder prototypes.**

`capture_callable()` initially creates placeholder prototype rows and fills them afterward. The source-free case proof must operate on the final coherent image, not during partial recursive construction.

That requirement is already reflected in the Patch 2 plan's capture stage.

---

# 11. The recorded V50/V51 Archon failure should be reclassified

The prior local Ecom attempt reportedly failed before discovery with:

```text
unsupported section schema for SEMANTIC_WORLD: 50
```

and the handoff describes the selected toolchain as requiring schema 51.

The **current committed source contradicts that interpretation**:

```rust
SEMANTIC_WORLD_SCHEMA_CURRENT = SEMANTIC_WORLD_SCHEMA_V50;

semantic_world_schema_supported(schema) {
    (V8..=V50).contains(&schema)
}
```

So a current-head executable built from this source is expected to accept V50.

### Most likely explanation

The attempted:

```text
target/debug/archon
```

was built from an intermediate source state in which the reader/schema expectation differed from the final committed implementation.

Therefore:

> **The recorded failure is a stale-producer/toolchain-provenance failure, not an Ecom semantic/runtime failure.**

That does **not** mean Ecom is unblocked.

It means the next meaningful run must use an exact-head rebuild and must record producer identity.

After the V51 decision is implemented, rebuild both Archon and Universe from exactly the same revision and schema state. Do not reuse the recorded executable or existing artifact as evidence.

---

# 12. Live Ecom query inventory is exactly 15

I re-enumerated `examples/ecom/src/query.telos` on `feat/const-data`.

There are **15 current `@test` declarations**, exactly matching the plan:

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

So **15/15 remains the correct Patch 2 query target**.

The full Ecom suite remains a later Patch 3 acceptance gate.

---

# 13. Patch 3 is not implemented in the current code

Once Patch 2 permits the package to load and execute, the next class of failures is already visible statically.

This is not speculation: the exact required composition APIs are absent.

## 13.1 `RuntimeTypeEnvironment` is ready

`telos-core/src/typing/environment.rs` already has:

```rust
RuntimeTypeEnvironment::merge_checked
```

and tests cover:

- type binding conflicts;
- value binding conflicts;
- type/value lane conflicts;
- `Self` conflicts;
- disjoint composition;
- idempotent composition.

That part should not be rewritten.

---

# 14. `RuntimeConformanceEnvironment::merge_checked` is absent

Current `telos-core/src/typing/conformance_environment.rs` defines:

```rust
pub struct RuntimeConformanceEnvironment {
    pub slots: Box<[Option<RuntimeConformanceSlot>]>,
}
```

with only:

```rust
new()
slot()
target()
```

There is no checked composition API.

`RuntimeConformanceSlot` equality already includes exactly the dimensions the merge needs:

```rust
pub struct RuntimeConformanceSlot {
    pub method: ObjRef,
    pub route_arms: Option<Arc<[Option<ObjRef>]>>,
    pub selection: Option<Arc<RuntimeConformanceSelection>>,
    pub type_environment: RuntimeTypeEnvironmentId,
    pub conformance_environment: RuntimeConformanceEnvironmentId,
}
```

Therefore the correct implementation is straightforward:

```text
None    + None     -> None
Some A  + None     -> A
None    + Some B   -> B
Some A  + Some B
    A == B         -> A
    A != B         -> conflict
```

Preserve sparse slot indices.

Do not compare method objects only.

The mandatory tests from the Patch 3 plan are still completely applicable:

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

---

# 15. Runtime conformance completion API still has the wrong authority shape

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

It can derive receiver-carried evidence and receives lexical caller evidence.

What it **cannot receive distinctly** is:

```text
compiler-projected callee conformance evidence
```

That distinction matters.

The following are semantically different authorities:

| Authority | Meaning |
|---|---|
| projected callee evidence | checker/compiler already selected this witness for this call |
| caller evidence | witness inherited from enclosing generic context |
| receiver evidence | witness stored on an existential/constructor receiver |
| newly proven runtime evidence | exact proof made possible by final receiver specialization |

Passing the projected callee environment through the `caller_conformance_env_id` parameter would make the code run but would corrupt provenance semantics.

The Patch 3 recommendation remains correct:

```rust
complete_runtime_conformance_environment(
    vm,
    method,
    receiver,
    final_type_environment,
    projected_conformance_environment,
    caller_conformance_environment,
    context_label,
)
```

Receiver evidence can continue to be obtained explicitly from the receiver.

---

# 16. The current no-snapshot fallback is lossy

Current resolver behavior effectively says:

```rust
if no semantic snapshot:
    if caller evidence:
        return caller
    if receiver evidence:
        return receiver
    if bounded callable:
        error
    return EMPTY
```

That is insufficient once the compiler has already projected callee evidence.

The completion path must instead preserve projected authority and conflict-check any supplement.

Something closer to:

```text
projected evidence exists
    → retain it

caller / receiver / runtime proof supplies same coordinates
    → checked merge

conflict
    → fail

missing supplemental proof but projected exact authority is already sufficient
    → preserve projected authority

required coordinate absent everywhere
    → fail
```

This is both more correct and more fail-closed.

---

# 17. `send.rs` contains the exact Patch 3 asymmetry

This is likely to become the first substantive runtime blocker once Patch 2 opens capture.

Current method activation has two lanes.

## Empty environment lane

When both environments are empty, it can:

```text
derive receiver runtime type
infer/fix generics
create type environment
obtain caller evidence
detect receiver evidence
resolve conformance environment
```

This remains appropriate for dynamic/unprojected calls.

## Existing projected environment lane

When a type/conformance environment already exists, the code currently does:

```rust
let supplement =
    specialize_callable_environment(... receiver ...)?;

let projected =
    runtime_type_environments.get(type_environment)?;

let merged =
    projected.merge_checked(&supplement.type_env)?;

type_environment =
    runtime_type_environments.intern(merged);
```

And then it stops.

**It does not recompute or complete the conformance environment after obtaining the final merged type environment.**

That means activation can reach:

```text
final type environment = compiler projection + receiver specialization

conformance environment = older projected environment
```

Those two products may no longer describe the same specialization.

That violates the intended VM invariant.

---

# 18. Required `send.rs` correction

For a checked/projected call, the order must be:

```text
1. Start with compiler-projected type environment.
2. Specialize declaration/receiver.
3. merge_checked projected type/value/Self coordinates.
4. Intern FINAL type environment.
5. Obtain lexical caller conformance evidence separately.
6. Preserve existing projected callee conformance evidence separately.
7. Obtain receiver-carried evidence.
8. Complete/prove supplemental conformance slots against FINAL type environment.
9. merge_checked projected and supplemental conformance environments.
10. Intern FINAL conformance environment.
11. Validate checked entry arguments against FINAL type environment.
12. Activate method with the FINAL pair.
```

The resulting invariant should be:

```text
(frame.type_environment,
 frame.conformance_environment)
```

are a consistent pair representing **one final specialization**.

Do not make the compiler-projected lane call:

```rust
fix_route_generics_with_receiver(...)
```

again.

The call site already supplied generic authority; runtime receiver specialization should **supplement**, not redo inference.

---

# 19. Why this matters to the historical Ecom failures

The earlier Ecom failures included errors equivalent to:

```text
receiver specialization does not satisfy conditional inherent impl head
```

and value-classifier failures.

The current non-empty activation path is exactly capable of producing that symptom:

```text
compiler-projected callable generic bindings
        +
receiver-derived owner/impl bindings
        ↓
type environment merged

but

conformance environment not recompleted
        ↓
proof/evidence still reflects earlier environment
```

The correct response is therefore **not** to weaken conditional-impl matching.

Nor should the VM infer a new method specialization from scratch.

The missing operation is environment **completion and conflict-safe composition**.

---

# 20. Static-value recipe extension should remain deferred

Patch 3's optional static-value lane should still be treated as a conditional gate, not planned work.

The mandatory receiver specialization logic already knows how to populate:

```text
type bindings
value bindings
Self
```

If the value-classifier Ecom regression passes after final environment composition is fixed, stop there.

Do **not** add a new call-environment/static-value artifact schema merely because it looks symmetrical.

Only add that lane if a focused failure proves all three:

```text
1. checked call specialization contains StaticArgument::Value(V)
2. V is unavailable through receiver specialization and forwarded evidence
3. activation actually requires V to establish the checked call contract
```

This is a useful scope-control rule from the current Patch 3 plan.

---

# 21. Recommended implementation sequence

The current branch should proceed in this order.

### Phase A — finish Patch 2 trust boundary

1. **Resolve V51 now.** Add independently expression-keyed operator identity for case-local Eq and reject hostile certificate retargeting. Preserve `!=` as ordinary dynamic `Any.!=`.

2. **Implement `CheckedCall` in `case_provenance.rs`.** Do not alter generic CFG transfer. Add a dedicated authenticated call-result fact and prove exact expression, target, specialization, actual/formal carrier, call recipe, case rigid, and exact `T` result contract.

3. **Determine whether existing portable metadata is sufficient for actual/formal association.** Prefer the existing `CallableAssociatedResolutionV1::StaticInvoke.argument_mapping`, call specialization, and resolved-call recipe if they fully establish the relation. If they do not, persist the minimum missing association—do not export the entire native transfer object merely for convenience.

4. **Expand hostile tests.** At minimum: wrong target/owner, alternate same-selector target, wrong carrier argument, swapped argument, wrong formal, recipe retargeting, wrong binder, wrong carrier nominal origin, wrong result binder, Dynamic/unresolved specialization, forged CheckedCall anchor, malicious callee result.

5. **Run direct + generic admission through both package and formal routes.** Their malformed products should fail equivalently. Keep the production capture guard closed through this gate.

6. **Enable validated production capture only after those passes.** Production should publish only a completely constructed image that passes the same provenance admission used on source-free loading.

### Phase B — prove Patch 2 against Ecom

7. Rebuild **Archon and Universe from the exact same current revision**, eliminating the stale V50/V51 producer mismatch.

8. Run the package-build discriminator:

```text
commercialSuffixCallsRetainValueClassifiers
```

Require nonzero test selection.

9. Run:

```text
equalityPredicateCarriesCaseLocalEqEvidence
orderedPredicateCarriesCaseLocalPartialOrdEvidence
```

10. Run the verified live **15/15** query inventory.

At this point, if package capture and the case-trait query gates pass but execution fails in runtime environment specialization, **record Patch 2's artifact gate as passed and hand the first runtime failure to Patch 3** rather than changing case provenance again.

### Phase C — Patch 3 runtime completion

11. Implement `RuntimeConformanceEnvironment::merge_checked` and its full conflict matrix.

12. Introduce explicit final-environment completion in `runtime_conformance.rs`.

13. Correct the non-empty checked activation lane in `send.rs`.

14. Add composition tests for projected + receiver + caller authority, especially conflicting selection/nested environments and value-classified coordinates.

15. Run focused discriminators in this order:

```text
conformance merge units
→ projected activation tests
→ conditional inherent-impl discriminator
→ value-classifier discriminator
→ generic caller-evidence forwarding
→ Patch 2 source-free fixture
→ constrainedFieldMethodDispatch
→ first historical Ecom runtime failure
→ full Ecom
```

16. Only if the value-classifier discriminator proves a missing call-site-only static value should the optional recipe lane be implemented.

17. Finally run the full Ecom suite and **recount the live catalog**. The historical target is `81 selected / 81 passed / 0 failed`, but that number should not be hard-coded as current truth without a fresh catalog enumeration. The handoff also explicitly treats full Ecom as Patch 3 acceptance rather than Patch 2's oracle. Pasted text

---

# 22. File-to-requirement map

| File | Current state | Required next work |
|---|---|---|
| `telos-compiler-artifact/src/semantic/world.rs` | V50 current; Eq certificate transported | V51 independent expression/operator evidence |
| `telos-compiler-artifact/src/semantic/world/proof.rs` | Exact trait/requirement/arm/rigid validation | Cross-check V51 operation evidence and fail closed |
| `telos-semantic/src/artifact/export.rs` / import | Eq certificate round-trip implemented | Export/import new operation identity; hostile roundtrip |
| `telos-semantic/src/checker/call.rs` | Strong native CheckedCaseCallTransfer | Mostly preserve; only change if a missing portable identity must be explicitly exported |
| `telos-core/src/chunk.rs` | CheckedCall anchor exists and fuses correctly | Preserve |
| `telos-core/src/compiler/lib/scope.rs` | Exact resolved invocation anchoring | Preserve |
| `telos-core/src/modules/semantic_lowering.rs` | Native CheckedCall producer projected | Verify portable association sufficiency |
| `telos-core/src/artifact/semantic.rs` | CheckedCall anchor transported | Extend only if minimum missing portable proof field is required |
| **`telos-core/src/artifact/validate/case_provenance.rs`** | Direct payload proof only | **Main Patch 2 implementation site: authenticated CheckedCall transfer** |
| `telos-core/src/artifact/validate.rs` | Both routes integrated after shared preflight | Add generic-positive/hostile parity tests |
| **`telos-core/src/artifact/capture.rs`** | Production always Reject | **Open only after validator gates; validate completed image before publication** |
| `telos-core/src/vm/send.rs` | Generic result boundary exists; non-empty activation only completes type env | **Patch 3 final type + conformance completion** |
| `telos-core/src/typing/environment.rs` | `merge_checked` complete | Preserve |
| **`telos-core/src/typing/conformance_environment.rs`** | No merge | **Add same-coordinate conflict-safe merge** |
| **`telos-core/src/typing/runtime_conformance.rs`** | Caller/receiver-oriented resolver | **Add explicit projected/caller/receiver completion against final type env** |
| `examples/ecom/src/query.telos` | 15 live query tests | Patch 2 acceptance inventory |

---

# 23. What should *not* be changed

Several tempting "fixes" would move the project backward.

Do **not**:

- delete the capture guard before portable CheckedCall proof passes;
- authorize a case site from a source span;
- authorize CheckedCall from selector equality;
- make generic CFG transfer preserve case authority across arbitrary calls;
- infer a case rigid from a return type alone;
- treat a declared generic `T` result as hostile-executable proof without the runtime integrity boundary;
- synthesize `!=` from Eq;
- weaken conditional inherent-impl head checking;
- overwrite compiler-projected bindings with receiver bindings;
- pass projected callee conformance evidence as if it were caller evidence;
- compare conformance slots by `method` only;
- run generic inference again in the compiler-projected activation lane;
- implement static-value call recipes before a focused failure proves they are required;
- interpret the stale V50 reader failure as an Ecom test result.

---

# 24. Overall readiness assessment

### Patch 2

I would characterize Patch 2 as approximately:

> **semantic producer: mature; compiler transport: mature; direct portable admission: mature; generic portable admission: incomplete; production publication: intentionally closed.**

The gap is now much smaller and much better localized than it was during the earlier incidents.

The two remaining hard gates are not broad compiler problems. They are precise:

```text
V51 operation identity
+
portable CheckedCall provenance
```

Once those pass, production capture can be opened narrowly and the 15 query tests become meaningful.

### Patch 3

Patch 3 is much less complete:

> **its prerequisite type merge exists, but its conformance merge, completion API, and corrected non-empty activation lane are still absent.**

That is likely where genuine Ecom runtime failures will move after Patch 2 finally admits the package.

---

# Final diagnosis

The project is **not currently blocked by a mysterious Ecom defect**. The remaining path is structurally clear:

```text
Patch 2
│
├─ authenticate Eq operation identity          ← missing
├─ authenticate generic CheckedCall results    ← missing
├─ prove both admission routes
├─ open validated capture
└─ pass 15/15 query gates
        │
        ▼
Patch 3
│
├─ conformance merge                           ← missing
├─ final-environment completion                ← missing
├─ non-empty activation correction             ← missing
├─ focused runtime discriminators
└─ full Ecom
```

The highest-value next implementation is therefore **not another Ecom-specific workaround**. It is to finish `case_provenance.rs`'s `CheckedCall` proof together with the V51 Eq authentication change, then open capture through validation. After that, move immediately to `RuntimeConformanceEnvironment::merge_checked` and final-environment completion rather than chasing individual conditional-impl failures.

That sequence gives the shortest sound path to a genuinely unblocked full Ecom runtime suite.