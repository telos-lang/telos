# Reconciled Ecom Runtime-Unblocking Audit

## 1. Revised executive assessment

The additional delivery information strengthens the previous diagnosis and sharpens the implementation boundary.

`feat/const-data` is clean and delivered at:

```text
1efdeacc3 — docs(ecom): order Patch 2 capture gates
```

with the relevant sequence:

```text
a1b9bf632 — homepage/example refresh
9e3635541 — checked case-call provenance implementation
3ee76c24d — Patch 2 continuation handoff refresh
1efdeacc3 — Patch 2 capture-gate ordering correction
```

The important distinction is that **`9e3635541` is still the effective implementation head**. The later two commits only update the continuation record. Therefore the focused tests recorded against the implementation remain relevant to the current code state, although they were **not rerun as part of final delivery**.

The current unblocking state is best represented as:

```text
Patch 1
    semantic certificate durability
    portable semantic import
            │
            └──────── TECHNICALLY COMPLETE
                         release handoff stale

Patch 2
    native case-call semantics
    exact lowering / executable anchors
    direct case provenance
            │
            ├──────── COMPLETE / FOCUSED-TESTED
            │
            ├─ Eq operation authentication ───────── OPEN
            │
            ├─ portable generic-call carrier proof ─ OPEN
            │
            ├─ production capture ────────────────── CLOSED
            │
            └─ Ecom 15-query gate ───────────────── NOT REACHED

Patch 3
    runtime environment completion
            │
            ├─ type merge prerequisite ───────────── EXISTS
            ├─ conformance merge ─────────────────── MISSING
            ├─ evidence completion API ───────────── MISSING
            ├─ non-empty activation completion ───── MISSING
            └─ full Ecom ─────────────────────────── NOT REACHED
```

The most important correction to the earlier analysis is this:

> The remaining generic-call work is not only a `case_provenance.rs` dataflow enhancement. The native `CheckedCaseCallTransfer` contains proof information which is deliberately **not serialized**, and the canonical call specialization cannot itself identify the query-local rigid `κ`. A sound source-free implementation therefore needs a durable portable representation of the carrier relationship, or another equally strong portable proof product.

That is now the central Patch 2 architectural requirement.

---

# 2. Delivery state versus verification state

The handoff usefully distinguishes two types of evidence that should remain separate in the release record.

| Evidence | Current state | Meaning |
|---|---|---|
| Branch pushed | Passed | Remote contains the work |
| Branch equals origin | Passed | No unpublished source changes |
| Worktree clean | Passed | No uncommitted implementation |
| `git diff --check` | Passed | Patch hygiene |
| Focused semantic tests | Passed previously | Strong evidence for the specific implementation gates |
| Focused core tests | Passed previously | Strong evidence for invocation anchoring / Eq behavior / return boundary |
| Direct provenance suite | 10/10 previously | Direct-profile admission validated |
| Formal source-free hostile matrix | Passed previously | Direct portable proof validated |
| Final-tip post-delivery test rerun | **Not performed** | No fresh reproducibility run at `1efdeacc3` |
| Ecom discovery | **Not reached** | Schema/toolchain mismatch occurred first |
| Ecom runtime | **Not reached** | No runtime acceptance evidence |

Because `3ee76c24d` and `1efdeacc3` are documentation-only, this does **not** invalidate the previously recorded focused implementation evidence. But the release ledger should say:

```text
focused-tested implementation state
+
clean committed delivery state
```

rather than:

```text
final tip freshly retested
```

Those are different assertions.

---

# 3. Patch 1 is technically complete; its handoff is stale

The additional handoff resolves the Patch 1 ambiguity.

Its old durable handoff still says two acceptance gaps remain:

1. portable evidence `(key, slot)` parity was not exhaustively compared against native layout;
2. V47 compatibility covered only the gated row wrapper rather than a complete callable record.

Those two gaps have since been addressed by:

```text
source_free_import_restores_case_trait_dispatch
```

which now compares every native/portable evidence key and slot, and:

```text
complete_v47_callable_records_preserve_alignment_and_absent_case_authority
```

which exercises a complete legacy callable record.

Therefore Patch 1's **technical acceptance gaps described by its own handoff are no longer open**.

The remaining action is administrative:

```text
docs/workflow/logs/planning/packages/ecom/telos-patch-1-luna-handoff.md
```

should be reconciled with the evidence recorded in the Patch 2 handoff.

This should happen before final Ecom completion, because otherwise the durable release chain misleadingly says:

```text
Patch 1 acceptance open
    ↓
Patch 2 depends upon Patch 1
```

when the actual implementation state is:

```text
Patch 1 named acceptance gaps closed
    ↓
Patch 2 legitimately builds on them
```

This documentation discrepancy is **not an Ecom blocker**.

---

# 4. Patch 2 implementation is stronger than the high-level status suggests

A large amount of the hard semantic work is already done.

## 4.1 Native generic checked-call authority is rigorous

The current native producer:

```rust
checked_case_call_transfer(...)
```

in:

```text
telos-semantic/src/checker/call.rs
```

does substantially more than identify a generic call returning `T`.

It proves a specific structure:

```text
exact call target
    +
exact generic binder T
    +
exact actual/formal binding relation
    +
exact carrier actual
    +
active match arm
    +
exact constructor generic parameter
    +
exact opened rigid κ
    +
exact specialization
    +
exact result local type κ
```

The durable native product is:

```rust
pub struct CheckedCaseCallTransfer {
    pub target: CallableId,
    pub binder: TypeParameterId,
    pub match_expression: ExpressionId,
    pub arm_index: u32,
    pub variant: VariantId,
    pub constructor_parameter: TypeParameterId,
    pub argument_bindings: Box<[CheckedCaseCallArgumentBinding]>,
    pub carrier: CheckedCaseCallArgumentBinding,
}
```

with:

```rust
pub struct CheckedCaseCallArgumentBinding {
    pub argument_expression: ExpressionId,
    pub argument_index: usize,
    pub formal_index: usize,
}
```

This is exactly the kind of proof needed for Ecom.

More importantly, its source comment explicitly records the critical fact:

```text
the specialization corroborates which generic call was checked,
but its canonical type argument cannot name the query-local rigid κ
```

and then:

```text
This is not serialized or restored by source-free import.
```

That explains the remaining problem precisely.

---

# 5. Why the current portable information is insufficient by itself

The portable expression record currently carries useful information:

```rust
CallableExpressionRowV1 {
    ...
    callable: Option<StableCallableRef>,
    ...
    call_specialization: Option<CallableCallSpecializationV1>,
}
```

and the call specialization carries:

```rust
CallableCallSpecializationV1 {
    callable,
    bindings,
    conformances,
}
```

This authenticates:

```text
which callable was selected
which generic parameters were specialized
```

but it does **not** preserve the native proof that:

```text
actual argument A
    maps to
formal parameter F
    which carries binder T
    while A carries this match arm's κ
```

That is the missing relationship.

## 5.1 `argument_mapping` does not fill this gap

The previous audit left open the possibility that:

```text
CallableAssociatedResolutionV1::StaticInvoke.argument_mapping
```

might already provide the exact actual-to-formal mapping.

Inspection of the lowering code shows that this is not the right authority.

In:

```text
telos-core/src/modules/semantic_lowering.rs
```

`argument_mapping` is consumed when lowering a **data constructor**:

```rust
InvocationTargetId::DataConstructor(...)
```

but the behavioral path:

```rust
InvocationTargetId::Behavioral(c)
```

constructs:

```rust
AssociatedLoweringSpec::InvokeResolvedAssociated {
    target: ExecutableInvocationTarget::Behavioral { ... },
    arity,
}
```

without using that mapping.

Ecom's:

```telos
evaluate(left, on: order)
```

takes the behavioral path.

Therefore:

> **The existing portable associated-resolution `argument_mapping` cannot be treated as the generic call carrier proof for `evaluate`.**

That closes one uncertainty from the earlier audit.

---

# 6. The executable CheckedCall anchor is intentionally too small to be the entire proof

The executable currently has:

```rust
PortableCaseAnchorKindV1::CheckedCall {
    expression: u32,
}
```

This is a useful design.

It says:

> "this exact executable instruction implements semantic call expression E."

It should **not** need to contain all of the type-theoretic proof itself.

The better architecture is to keep this anchor small and add a durable semantic product keyed by `expression`.

Conceptually:

```rust
CallableCheckedCaseCallTransferV1 {
    expression: u32,

    target: StableCallableRef,
    binder: ArtifactTypeParameterId,

    match_expression: u32,
    arm_index: u32,
    variant: StableVariantRef,
    constructor_parameter: ArtifactTypeParameterId,

    argument_bindings: Vec<CallableCheckedCaseCallArgumentBindingV1>,
    carrier: u32,
}

CallableCheckedCaseCallArgumentBindingV1 {
    argument_expression: u32,
    argument_index: u32,
    formal_index: u32,
}
```

The exact Rust naming can follow repository conventions.

The key architectural split would then be:

```text
SEMANTIC_WORLD
    "this checked call transports the active case rigid through this carrier"

EXECUTABLE
    "this instruction is the implementation of that checked call"
```

And validation joins them by:

```text
owner callable
+
expression ordinal
```

This is much cleaner than embedding the entire proof into the executable anchor.

---

# 7. Do not serialize the rigid itself

The portable transfer should **not** attempt to serialize the transient `κ` identity directly.

The existing portable case proof already provides the correct reconstruction chain:

```text
match expression
    ↓
exact arm
    ↓
exact variant candidate
    ↓
constructor parameter P
    ↓
case instantiation
    ↓
local proof graph
    ↓
rigid κ
```

Therefore the portable checked-call transfer should retain:

```text
constructor_parameter = P
```

and the validator should independently recover:

```text
P → κ
```

from the existing proof graph.

That preserves the current design principle:

> query-local rigid identity remains local to the proof graph; durable products identify its stable origin.

---

# 8. Another missing detail: the carrier argument itself needs executable provenance

There is a second generic-call gap that follows from the previous one.

Current compiler binding-read attachment is driven by:

```rust
active_case_trait_operand_for_range(range)
```

which only recognizes the two **outer case operation operands**.

For:

```telos
evaluate(left, on: order) > evaluate(right, on: order)
```

the outer operands are:

```text
evaluate(left, on: order)
evaluate(right, on: order)
```

not the inner reads:

```text
left
right
```

But the generic proof depends upon those inner carrier arguments.

Currently:

```rust
attach_case_binding_read_if_present(...)
```

knows about:

```text
direct outer case operand reads
match scrutinee reads
```

It does not explicitly know:

```text
the carrier argument read inside a CheckedCall operand
```

This matters because source-free proof must establish that the actual value occupying the carrier argument position came from the exact live opened case.

## Required compiler/lowering extension

The lowering product should expose enough information for:

```text
CheckedCall operand
    ↓
carrier.argument_expression
    ↓
exact source range/binding
```

Then compilation can attach an existing:

```rust
CaseProvenanceAnchorKind::BindingRead {
    expression: carrier.argument_expression
}
```

to the carrier's actual `GetLocal`.

No new executable anchor kind is required.

That is valuable because V31 already supports:

```text
BindingRead
CheckedCall
```

So generic call provenance can potentially be added without another executable schema bump.

---

# 9. `case_provenance.rs` needs a generalized operand model

The current direct validator assumes every case operation operand is essentially:

```text
exact payload binding read
```

Its internal model is:

```rust
struct CaseOperand {
    expression: u32,
    binding: u32,
    field: u32,
}
```

and final matching requires:

```rust
ValueFact::PayloadRead { ... }
```

That is too narrow for Ecom.

A more accurate model is conceptually:

```rust
enum CaseOperandAuthority {
    DirectPayload {
        expression: u32,
        binding: u32,
        field: u32,
    },

    CheckedCall {
        expression: u32,
        transfer: ...,
    },
}
```

Then:

```rust
struct CaseOperation {
    ...
    left: CaseOperandAuthority,
    right: CaseOperandAuthority,
}
```

The exact data structures can differ, but the semantic distinction must exist.

---

# 10. Add an explicit carrier read role

Current read authority distinguishes:

```rust
enum ReadRole {
    Scrutinee { ... },
    Operand { ... },
}
```

Generic transfer introduces a third semantic use:

```text
carrier argument of a checked generic call
```

I recommend making it explicit rather than pretending it is an ordinary direct operand:

```rust
Carrier {
    key: MatchArmKey,
    call_expression: u32,
    argument_index: u32,
    formal_index: u32,
    field: u32,
}
```

or equivalent.

Then the carrier `GetLocal` can be validated exactly as a live payload read from the correct origin.

This provides a chain like:

```text
GetVariantPayload
    ↓
SetLocal left
    ↓
GetLocal left                  ← anchored carrier expression
    ↓
PayloadRead(origin=κ-arm)
    ↓
InvokeResolvedAssociated       ← CheckedCall anchor
    ↓
CorrelatedCallResult(origin=κ-arm)
```

That is the dataflow proof Ecom actually needs.

---

# 11. Add a distinct correlated-call-result fact

Do not represent the generic result as another `PayloadRead`.

`evaluate<T>` is not required to return the exact carrier value. It is only required to return a value of the same hidden type.

Therefore the correct fact domain is something like:

```rust
ValueFact::CorrelatedCallResult {
    origin: CaseOrigin,
    expression: u32,
    constructor_parameter: TypeParameterId,
}
```

Possibly also retain target/binder identity if that simplifies validation.

The distinction is:

```text
PayloadRead
    proves exact value provenance from a field

CorrelatedCallResult
    proves type correlation with the opened case rigid
```

Those are semantically different claims.

---

# 12. Required CheckedCall transfer rule

When the dataflow reaches an anchored:

```text
InvokeResolvedAssociated
```

the validator should special-case it before generic transfer.

It should prove all of the following.

## 12.1 Semantic expression identity

The anchor's `expression` must resolve to exactly one expression in the owning callable.

Require:

```text
Ready
causal-invalidity = Clean
```

and require the new durable checked-case-call transfer row for that expression.

## 12.2 Exact target

Require agreement among:

```text
semantic transfer.target
expression.callable
expression.call_specialization.callable
executable associated target
portable call-environment callable
```

All must name the exact same stable callable.

Selector equality is insufficient.

## 12.3 Exact binder

The transfer binder must:

```text
belong to the exact callee
be a proper Type parameter
occur exactly once in the specialization
be the declared return type for the initial admitted profile
```

No:

```text
Dynamic
union
associated projection
different binder
erased result
```

in the initial profile.

## 12.4 Exact actual/formal association

The portable transfer's argument rows must be:

```text
complete for all fixed actuals
unique by argument index
within formal bounds
without rest/expansion ambiguity
```

For the current admitted profile, the mapping should be deterministic and exact.

The carrier row must occur exactly once.

## 12.5 Exact case relationship

The transfer must name the same:

```text
match expression
arm
variant
constructor parameter
```

as the outer case operation.

Then resolve:

```text
constructor parameter → local rigid κ
```

through the existing case proof graph.

## 12.6 Exact live carrier value

At the invocation stack, locate the actual corresponding to:

```text
carrier.argument_index
```

and require the tracked value to be the exact live payload/correlated fact from that `CaseOrigin`.

This must not be a generic "top of stack" heuristic.

## 12.7 Formal carrier shape

Inspect the actual callee signature and require the supported profile:

```text
T
```

or:

```text
InvariantNominal<T>
```

with exactly one relevant occurrence of `T`.

Reject covariant, contravariant, multiple-occurrence, unknown, rest, erased, or unsupported carrier forms.

## 12.8 Specialization and recipe agreement

This is an especially important hostile boundary.

Require:

```text
semantic call specialization
    binder T → canonical case parameter representation

portable runtime recipe
    stable T → runtime template for same parameter

case proof graph
    constructor parameter → κ
```

to form one consistent chain.

A call recipe retargeted to another generic parameter must fail even if the target callable remains correct.

## 12.9 Result

After the call consumes its operands, push:

```text
CorrelatedCallResult {
    origin,
    expression,
    constructor_parameter,
}
```

instead of `Unknown`.

The generic transfer path should **not** run afterward for this instruction, because its current behavior intentionally destroys case authority.

---

# 13. Generic transfer should remain fail-closed everywhere else

This is important.

Current:

```rust
generic_transfer(...)
```

clears case authority around ordinary fallthrough operations.

That should remain the default.

Do **not** change the rule to:

```text
calls preserve case provenance
```

or:

```text
generic results preserve local rigid if result type looks similar
```

The only exception should be:

```text
an instruction carrying an authenticated CheckedCall anchor
+
a matching durable transfer certificate
+
successful exact validation
```

Everything else should degrade to `Unknown`.

---

# 14. Return-type integrity has a viable two-layer architecture

The current VM already provides:

```rust
CalleeReturnIntegrityBoundary
```

for the narrow resolved-generic-call profile.

For a resolved generic call whose declared result is exactly a generic parameter, the VM:

1. obtains the expected return template;
2. validates the specialized call recipe;
3. enters the exact closure target;
4. attaches the boundary to the callee frame;
5. validates the actual returned runtime value against the instantiated expected type during frame finalization.

That is useful.

It means the full proof can reasonably be divided into:

```text
artifact admission
    proves:
        exact target
        exact binder
        exact carrier
        exact specialization
        exact recipe
        declared result = T

runtime result boundary
    proves:
        actual returned value ∈ instantiated T
```

This is cleaner than trying to statically prove arbitrary callee bytecode returns the declared generic type.

But a hostile regression is mandatory.

For example:

```text
passthrough<T>(value: T) -> T
```

or the actual supported closure target should be mutated so that it returns a value outside instantiated `T`.

The required result is:

```text
artifact may remain structurally loadable
execution fails at callee return integrity boundary
case operation never receives forged authority
```

If the architecture instead chooses admission-time rejection, that is also sound, but the existing runtime boundary strongly suggests the two-layer model is the smaller change.

---

# 15. V51 is more important than just Eq

The current handoff correctly treats V51 operator evidence as an explicit user decision.

That decision remains open.

The current state is:

```text
V50
    case certificate says:
        expression E
        operator Equal

but

expression E itself
    has no independent portable operator identity
```

Therefore a certificate can be moved from the actual `==` operation to another Ready Bool expression while retaining a superficially valid:

```text
Eq
==(_)
Bool
```

profile.

## Recommendation

If production case capture is to be enabled, I recommend approving V51.

Otherwise there must be some **different independent mechanism** which proves:

```text
expression E is actually the checked == operation
```

Without either mechanism, the only sound production behavior remains:

```text
CaseCapturePolicy::Reject
```

There is no safe shortcut here.

---

# 16. Preferred V51 design

Avoid simply adding another copy of:

```text
operator = Equal
```

inside the case certificate.

The evidence should be expression-keyed and produced independently from the case certificate.

Conceptually:

```rust
CallableCheckedOperatorV1 {
    expression: u32,
    operator: CheckedOperatorV1,
}
```

or a more specific case-operation family.

The important relationship is:

```text
canonical checked operator analysis
            │
            ├── expression E → Equal
            │
            └── case certificate references expression E
```

Then validation requires:

```text
operator row.expression == certificate.expression
operator row.operator   == certificate.operator
```

The new row should come from the checker/operator product, not be synthesized from `case_trait_dispatch` during export; otherwise it merely duplicates the same authority.

---

# 17. V51 can efficiently carry both missing semantic proof families

There is an opportunity to avoid an immediate V52.

If V51 is approved, the same semantic-world bump can carry two independent additions:

```text
V51
├─ expression-keyed checked operator evidence
└─ durable checked-case-call transfer rows
```

These solve different problems but both are required before production generic case capture.

That gives a coherent compatibility policy:

```text
V48–V50:
    existing direct ordering case evidence may remain readable
    legacy products lacking new authority remain fail-closed
    for profiles that require V51 proof

V51:
    Eq operation identity authenticated
    checked generic-call carrier relation durable
```

The executable schema may **not need to change**, because V31 already has:

```text
BindingRead
CheckedCall
```

anchors.

That is architecturally preferable to introducing executable V32 solely for data that belongs in semantic authority.

---

# 18. Legacy behavior should be profile-specific, not globally rejected

Do not accidentally make all V48–V50 artifacts unreadable merely because V51 exists.

Recommended fail-closed behavior:

| Artifact profile | Legacy behavior |
|---|---|
| No case-trait operations | Existing compatibility rules |
| Direct ordering case operation fully provable under old schema | Can remain admitted if current security model permits it |
| Eq case operation requiring independent operator evidence | Reject without V51 evidence |
| CheckedCall case operand requiring durable transfer | Reject without corresponding durable transfer row |
| Unsupported producer/rest/capture form | Reject |

This keeps compatibility narrow rather than imposing a blanket schema discontinuity.

---

# 19. The schema-50/toolchain-51 failure needs more careful classification

The additional handoff says:

```text
Universe artifact:
    SEMANTIC_WORLD schema 50

selected toolchain:
    requires schema 51
```

while the committed branch source currently declares V50 as current and contains no committed `SEMANTIC_WORLD_SCHEMA_V51`.

This does **not** mean the handoff is wrong.

It means there is a producer-selection provenance mismatch which Git state alone cannot identify.

Possible sources include:

```text
target/debug/archon built from an intermediate source state
a selected toolchain component built from another revision
cached/local toolchain metadata independent of current branch source
an artifact/toolchain pair generated at different moments
```

A clean Git worktree does not prove that an existing binary under `target/` was compiled from the current commit.

Therefore the correct classification is:

> **toolchain/artifact provenance mismatch before Ecom discovery**

not:

> semantic failure

and also not yet conclusively:

> stale Archon binary

without local binary provenance evidence.

This nuance corrects my prior report, where I leaned too strongly toward the stale-binary explanation.

---

# 20. The correct response to the schema mismatch

The handoff's sequencing is right:

**Do not spend time rebuilding the current V50 toolchain before the V51 decision is made.**

If V51 is approved, that work would immediately become obsolete.

After the semantic schema decision and implementation:

```text
1. build Archon from exact branch HEAD in an isolated target directory
2. build Universe from the same exact HEAD/toolchain
3. record semantic schema
4. record executable schema
5. record binary/artifact hashes or equivalent producer identity
6. invoke Ecom with those exact products
7. require nonzero discovery
```

The critical invariant is:

```text
compiler producer
artifact producer
runtime reader
selected toolchain
```

must all correspond to one exact schema state.

---

# 21. Capture remains the final Patch 2 implementation gate

The corrected handoff ordering is important.

Production capture should **not** be enabled merely because the new proof code compiles.

Correct order:

```text
V51 / semantic authority
        ↓
generic CheckedCall source-free proof
        ↓
hostile mutation matrix
        ↓
package admission
        +
formal-image admission
        ↓
same malformed products rejected by both
        ↓
ONLY THEN
production capture enablement
        ↓
captured artifact admission
        ↓
source physically denied
        ↓
execution
```

This is the correct trust-boundary order.

---

# 22. Capture publication should validate the completed image

When production capture is opened, avoid a policy equivalent to:

```rust
CaseCapturePolicy::Allow
```

The correct behavior is closer to:

```text
Preserve
    +
ValidateBeforePublish
```

or a single production `Validate` policy.

There is an important implementation detail here.

`capture_callable()` temporarily installs placeholder prototype structures during recursive capture. Therefore the case provenance validator must run on the **completed executable image**, not on those intermediate prototypes.

A sound publication pipeline is:

```text
capture all prototypes
capture all semantic pools
resolve relocations
finish executable image
        ↓
structural preflight
CFG / stack preflight
case provenance admission
other semantic admission
        ↓
stage/publish bytes
```

The already-working package/formal validation should remain the authoritative proof kernel rather than implementing a separate capture-only prover.

---

# 23. Patch 2 acceptance should be split into artifact success and query success

The handoff makes this distinction correctly and it should remain explicit.

### Patch 2-A — artifact acceptance

Requires:

```text
V51/operator gate resolved
CheckedCall proof complete
hostile matrix green
package admission green
formal admission green
production capture enabled through validation
source-free captured fixture executes
```

### Patch 2-B — Ecom query acceptance

Then require:

```text
commercialSuffixCallsRetainValueClassifiers
    nonzero selection

equalityPredicateCarriesCaseLocalEqEvidence
orderedPredicateCarriesCaseLocalPartialOrdEvidence

full query inventory
    15 selected
    15 passed
```

If artifact admission succeeds and query execution then hits:

```text
receiver specialization ...
conformance environment ...
conditional inherent impl ...
```

that is not evidence that Patch 2 failed.

It is the expected transition into Patch 3.

---

# 24. Patch 3 remains genuinely unimplemented

The additional handoff confirms the runtime plan rather than changing it.

The current asymmetry remains:

```text
existing compiler-projected environments
        ↓
receiver specialization
        ↓
type/value/Self merge
        ↓
FINAL TYPE ENV

conformance environment
        ↓
left unchanged
```

Therefore method activation can observe:

```text
new type specialization
+
stale evidence specialization
```

That is the Patch 3 defect.

---

# 25. Patch 3 Stage 1 — conformance environment merge

Implement in:

```text
telos-core/src/typing/conformance_environment.rs
```

Conceptually:

```rust
impl RuntimeConformanceEnvironment {
    pub(crate) fn merge_checked(
        &self,
        supplement: &Self,
    ) -> Option<Self>;
}
```

For each same-coordinate slot:

```text
None + None         → None
Some(A) + None      → A
None + Some(B)      → B
Some(A) + Some(A)   → A
Some(A) + Some(B)   → conflict
```

Complete slot equality is already available through `Eq`.

That correctly includes:

```text
method
route_arms
selection target
selection selector
type_environment ID
conformance_environment ID
```

Do not recursively compare nested environments.

Their interned IDs are the correct immutable identity within one VM.

---

# 26. Patch 3 Stage 2 — explicit authority-bearing completion API

The current resolver API conflates one authority role:

```rust
resolve_runtime_conformance_environment(
    vm,
    method,
    receiver,
    type_environment,
    caller_conformance_environment,
    ...
)
```

For the projected path, that is insufficient.

A better API should make provenance explicit.

For example:

```rust
struct RuntimeConformanceAuthorities {
    projected: RuntimeConformanceEnvironmentId,
    caller: RuntimeConformanceEnvironmentId,
    receiver: RuntimeConformanceEnvironmentId,
}
```

with:

```rust
complete_runtime_conformance_environment(
    vm,
    method,
    receiver,
    final_type_environment,
    authorities,
    context,
)
```

The exact API naming is flexible.

The semantic roles are not:

```text
three interchangeable environment IDs
```

They are:

```text
projected
    checker/compiler-selected authority for this callee

caller
    forwarded polymorphic lexical authority

receiver
    constructor/existential authority carried by the receiver

new proof
    runtime materialization possible after final specialization
```

Keeping those roles explicit will prevent future precedence bugs.

---

# 27. Important no-snapshot nuance

The no-snapshot fallback deserves slightly more care than the simplified handoff description implies.

It should certainly **not discard projected evidence**.

But it should also not blindly union arbitrary caller/receiver evidence when the runtime cannot establish that those IDs use the same semantic slot coordinate system.

The safe principle is:

```text
projected exact authority:
    preserve

supplemental authority:
    merge only when layout/coordinate compatibility is established

required bounded evidence absent:
    fail
```

The existing callable semantic snapshot normally gives the coordinate system needed for complete proof.

Without it, preserve already-authenticated projected evidence rather than attempting speculative reconstruction.

---

# 28. Patch 3 Stage 3 — correct the non-empty send path

The current branch already performs:

```rust
let supplement =
    specialize_callable_environment(...receiver...)?;

let projected =
    runtime_type_environments.get(type_environment)?;

let merged =
    projected.merge_checked(&supplement.type_env)?;

type_environment =
    runtime_type_environments.intern(merged);
```

That is only half the required transition.

Immediately afterward the path should conceptually do:

```rust
let final_type_environment = type_environment;

let caller_evidence = current_frame_conformance_environment();

let receiver_evidence =
    exact_receiver_carried_environment(receiver);

conformance_environment =
    complete_runtime_conformance_environment(
        self,
        method,
        Some(receiver),
        final_type_environment,
        RuntimeConformanceAuthorities {
            projected: conformance_environment,
            caller: caller_evidence,
            receiver: receiver_evidence,
        },
        "method activation",
    )?;
```

Then:

```text
check_checked_entry_arguments
```

runs using the final type environment.

Only after that should the method activate.

---

# 29. The activation postcondition should be explicit

After Patch 3, both activation lanes should converge on one postcondition:

```text
FINAL RuntimeTypeEnvironment
        and
FINAL RuntimeConformanceEnvironment

describe the same method-entry specialization
```

The two ways of arriving there should remain distinct:

```text
empty/dynamic lane:
    runtime inference is allowed

compiler-projected lane:
    runtime inference is NOT repeated
    receiver specialization supplements existing authority
```

Do not unify the implementations by re-running:

```rust
fix_route_generics_with_receiver(...)
```

on compiler-projected calls.

That would erase the distinction between checked authority and runtime discovery.

---

# 30. Why Patch 3 should precede any static-value recipe extension

`specialize_callable_environment()` already understands value-classified parameters and places them in:

```text
RuntimeTypeEnvironment.value_bindings
```

Therefore the first hypothesis to test is:

```text
the receiver already contains enough exact information;
the problem is that projected + receiver environments are not being completed coherently
```

Only after fixing composition should the static-value discriminator be rerun.

If it passes:

```text
STOP
```

Do not change:

```text
RuntimeCallEnvironmentRecipe
PortableCallEnvironmentV1
executable semantic schema
```

unnecessarily.

That keeps Patch 3 smaller and reduces artifact compatibility cost.

---

# 31. Expanded hostile matrix for the generic CheckedCall work

The existing handoff identifies the broad classes. I would make the implementation gate more explicit.

| Mutation | Expected failure |
|---|---|
| Change anchor expression to another call | semantic transfer mismatch |
| Change executable associated target | exact target mismatch |
| Same selector, different owner | stable callable mismatch |
| Same owner/selector, different side | callable identity mismatch |
| Change call specialization callable | specialization mismatch |
| Remove binder specialization | missing exact binder |
| Duplicate binder binding | ambiguous binder |
| Bind binder to unrelated parameter | case-rigid relationship failure |
| Change call recipe binder | recipe/specialization mismatch |
| Change recipe template | recipe/case parameter mismatch |
| Swap two actual argument indexes | actual/formal mismatch |
| Change carrier formal index | carrier contract mismatch |
| Change carrier actual index | live carrier mismatch |
| Use unrelated same-typed local | origin mismatch |
| Use payload from another same-variant match | `CaseOrigin` mismatch |
| Use stale value from a previous opening | killed origin |
| Change formal `OrderExpr<T>` to another nominal | carrier-shape mismatch |
| Make carrier covariant instead of invariant | unsupported transfer |
| Return `U` instead of `T` | result-binder rejection |
| Return Dynamic | no authority |
| Add rest parameter | unsupported profile |
| Use expansion argument | unsupported profile |
| Remove carrier BindingRead anchor | missing executable proof |
| Move carrier anchor to unrelated `GetLocal` | binding/origin rejection |
| Forge CheckedCall on ordinary unresolved invocation | exact resolved-target failure |
| Callee returns runtime value outside instantiated `T` | callee return integrity failure |

This matrix directly targets the actual proof contract rather than only structural corruption.

---

# 32. Suggested implementation ownership by file

| File | Required role |
|---|---|
| `telos-semantic/src/checker/analysis.rs` | Native transfer remains source-of-truth; define/export portable counterpart if V51 approved |
| `telos-semantic/src/checker/call.rs` | Preserve existing producer; avoid weakening it |
| `telos-semantic/src/artifact/export.rs` | Export durable operator evidence and checked-call transfer |
| `telos-semantic/src/artifact/import.rs` | Restore portable authority where appropriate; imported native-only field may remain absent if validator consumes portable rows directly |
| `telos-compiler-artifact/src/semantic/world.rs` | V51 schema families |
| `telos-compiler-artifact/src/semantic/world/proof.rs` | Semantic validation of operator/transfer structure |
| `telos-core/src/modules/semantic_lowering.rs` | Expose carrier argument producer information to lowering |
| `telos-core/src/compiler/lib/scope.rs` | Attach carrier argument `BindingRead` anchors |
| `telos-core/src/compiler/lib/associated.rs` | Keep exact invocation IP return; no generic reinference |
| `telos-core/src/chunk.rs` | Existing `BindingRead` / `CheckedCall` anchor formats likely sufficient |
| `telos-core/src/artifact/semantic.rs` | Project V51 semantic authority; executable anchor representation may remain unchanged |
| `telos-core/src/artifact/validate/case_provenance.rs` | Main generic dataflow proof implementation |
| `telos-core/src/artifact/validate.rs` | Package/formal parity gates |
| `telos-core/src/artifact/capture.rs` | Final validated publication gate |
| `telos-core/src/vm/send.rs` | Preserve return integrity now; Patch 3 later fixes final environment composition |
| `telos-core/src/typing/conformance_environment.rs` | Patch 3 checked merge |
| `telos-core/src/typing/runtime_conformance.rs` | Patch 3 explicit evidence completion |
| `examples/ecom/src/query.telos` | Patch 2 15-test acceptance set |

---

# 33. Revised critical path

The shortest sound path from the current branch to full Ecom is now:

```text
A. Reconcile Patch 1 handoff
   documentation only
        │
        ▼
B. Decide V51
        │
        ├─ reject V51
        │      └─ production case capture remains blocked
        │
        └─ approve V51
               │
               ▼
C. Add V51 operator evidence
   + durable checked-case-call transfer
               │
               ▼
D. Add carrier BindingRead anchoring
               │
               ▼
E. Implement CheckedCall dataflow
   exact target
   exact carrier
   exact recipe
   exact κ relation
   exact T result
               │
               ▼
F. Hostile matrix
               │
               ▼
G. Package + formal admission parity
               │
               ▼
H. Enable validated production capture
               │
               ▼
I. Exact-head Archon + Universe rebuild
               │
               ▼
J. commercialSuffixCallsRetainValueClassifiers
               │
               ▼
K. Eq + ordering discriminators
               │
               ▼
L. Query inventory 15/15
               │
               ▼
M. Patch 3 conformance merge
               │
               ▼
N. Patch 3 final evidence completion
               │
               ▼
O. Focused Ecom runtime discriminators
               │
               ▼
P. Recount full Ecom catalog
               │
               ▼
Q. Full selected suite / zero failures
```

---

# 34. Revised status language

I would now summarize the branch this way:

### Patch 1

**Implementation-complete for its recorded semantic portability gates.** Durable handoff is stale and should be reconciled. No implication of Ecom runtime success.

### Patch 2

**Native semantic and lowering implementation is advanced and focused-tested. Direct portable provenance is substantially complete. Generic portable provenance is not yet complete because the native carrier proof is not durable. Eq certificate retarget resistance is also unresolved. Production capture correctly remains closed.**

### Patch 3

**Not started in implementation terms. The prerequisite type/value/Self merge already exists, but the matching conformance merge and final evidence-completion path do not.**

### Ecom

**No current Ecom test failure should yet be interpreted as the main runtime discriminator. The latest attempted command selected zero Ecom tests because toolchain/artifact schema selection failed before discovery.**

---

# 35. Highest-priority implementation recommendation

The next implementation should be organized around **one portable authority story**, not separate ad-hoc fixes.

If V51 is authorized, use it to establish:

```text
expression operation identity
+
checked generic-call transfer identity
```

while keeping the executable layer responsible only for:

```text
exact instruction attachment
exact stack/dataflow provenance
```

That gives a clean architectural decomposition:

```text
checker:
    proves semantic relation

SEMANTIC_WORLD:
    preserves semantic relation

compiler:
    attaches semantic relation to exact instructions

executable:
    preserves those instruction anchors

artifact validator:
    independently checks semantic ↔ executable consistency

VM:
    enforces runtime value boundaries

Patch 3:
    ensures runtime type + conformance environments remain coherent
```

That is the architecture most likely to unblock Ecom without introducing another round of narrowly patched runtime behavior.

## Bottom line

The additional delivery information does not change the overall ordering, but it materially sharpens the remaining Patch 2 implementation requirement:

> **The missing generic proof is a portable semantic-carrier problem plus an executable dataflow problem.**

The existing native `CheckedCaseCallTransfer` already contains the right information. The next patch should preserve the stable subset of that proof into the semantic artifact, anchor its carrier argument reads, and teach `case_provenance.rs` to transform a verified live carrier into a verified correlated call result.

Once that and independent Eq operation identity are complete, the capture gate can legitimately open. Only then should the runtime environment work in Patch 3 become the active Ecom blocker.