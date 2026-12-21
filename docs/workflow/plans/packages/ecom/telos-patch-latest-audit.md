# **Ecom runtime remediation — continuation audit and implementation specification**

> **Current certification record:** [Ecom runtime certification status](ecom-runtime-certification.md), updated 2026-12-05.
>
> This file preserves the original implementation audit. Its status below reflects the repository state at the time of that audit.

**Status at the time of this audit: INCOMPLETE / UNVERIFIED**

The latest evidence substantially strengthens the previous diagnosis. The successful inlining discriminator confirms that the existing checked case-call dispatch machinery can execute the typed sorting operation. The remaining sorting defect is specifically the unsupported transfer of case-correlated call results through immutable local bindings.

There is also a separate formal-image export incident that must be resolved before executable admission can be certified.

## **1. Repository reconciliation**

I independently checked the remote `feat/const-data` branch. The supplied local handoff is slightly behind the current remote repository state.

| Item                         | State                                                                                                                     |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| Previous audited HEAD        | `868e44498`                                                                                                               |
| Current remote HEAD          | [`3e4e8a7d6`](https://github.com/telos-lang/telos/commit/3e4e8a7d6b7b25ad1a3a6c6cfae15925480e351d?utm_source=chatgpt.com) |
| New commits                  | 1                                                                                                                         |
| Commit message               | `fix: preserve generic case transfer through materialization`                                                             |
| Files changed                | 6                                                                                                                         |
| Immutable-binding provenance | Not implemented                                                                                                           |
| Full catalog verification    | Outstanding                                                                                                               |
| Formal-image admission       | Blocked                                                                                                                   |

The new commit contains the value-classifier correction, metadata-pool remapping changes, generated-property diagnostics, semantic regressions, and the architectural consultation document.

It does **not** implement the immutable-binding provenance extension.

### **1.1. What has changed since the previous audit**

| File                                      | Committed change                                                        | Assessment                                     |
| ----------------------------------------- | ----------------------------------------------------------------------- | ---------------------------------------------- |
| `checker/expression.rs`                   | Value-classified parameters acquire their classifier as expression type | Appropriate targeted correction                |
| `modules/materialize.rs`                  | Remap additional trait requirement call-environment recipes             | Appropriate runtime materialization correction |
| `generated_properties.telos`              | Explicit result diagnostics and three new probes                        | Necessary diagnostic improvement               |
| `case_call_transfer.rs`                   | Three immutable/mutable binding regressions                             | Two positive regressions remain failing        |
| `receiver_specialization.rs`              | Value-classified module-call regression                                 | Requires focused verification                  |
| `ecom-runtime-provenance-consultation.md` | Architectural ruling and investigation evidence                         | Correct direction; implementation outstanding  |

The latest changes can be reviewed in the [commit diff](https://github.com/telos-lang/telos/commit/3e4e8a7d6b7b25ad1a3a6c6cfae15925480e351d?utm_source=chatgpt.com).

### **1.2. Current evidence and remaining blockers**

| Investigation                 | Result                            | Interpretation                                                        |
| ----------------------------- | --------------------------------- | --------------------------------------------------------------------- |
| Inlined sorting comparator    | Passed                            | Existing direct-call trait dispatch works for the isolated comparator |
| One immutable result binding  | Failed                            | Branch-local rigid type handling is incomplete                        |
| Two immutable result bindings | Failed                            | Checked result correlation is not preserved                           |
| Mutable overwrite rejection   | Passed                            | Existing fail-closed behavior must be preserved                       |
| Case-provenance core suite    | 12 passed, 1 failed               | Formal export blocks one admission test                               |
| Permission correction         | Unverified in latest continuation | Implementation exists; runtime confirmation required                  |
| Generated-property correction | Unverified in latest continuation | Implementation and diagnostic probes exist                            |
| Full selected catalog         | Not rerun                         | No updated pass count can be claimed                                  |

The previous catalog contained 84 entries. The addition of three diagnostic and boundary tests brings the observed catalog to 87 entries. The original 81 selected tests and the new catalog selection must not be conflated.

## **2. Revised architectural diagnosis**

There are now two principal implementation workstreams, plus focused verification of the existing corrections.

**Workstream A — immutable case-result provenance**

Confirmed architectural deficiency. Requires coordinated semantic analysis, serialization, compiler anchoring, and executable validation changes.

Open

**Workstream B — owner-specialization invariant violation**

Canonical semantic export encounters conflicting receiver and callable specialization bindings. Exact underlying cause remains undetermined.

Class C

**Workstream C — verification of existing corrections**

Reverify permission issuance, generated execution, metadata-pool remapping, and the complete application catalog.

Unverified

**Workstream A is ready for implementation. Workstream B requires a focused causal diagnosis before its repair can responsibly be specified.** They should remain independent until evidence establishes a shared cause.

The formal-export incident is not a reason to weaken the provenance design or indefinitely defer its implementation.

# **3. Workstream A — immutable case-call result provenance**

## **3.1. Architectural ruling: authenticate the binding initialization**

I agree with the consultation's decision to introduce an authenticated initialization event.

The previous proposal allowed for the possibility of extending only the existing consumer-read anchor. That is insufficient.

Consider:

```
let first = project(left, on: context)
let second = project(right, on: context)

first <=> second
```

An executable artifact could retain the correct semantic identities on both final `GetLocal` instructions while changing which values were previously written to those slots.

An anchored consumer read does not independently prove:

- Which semantic binding owns the local slot.
- Whether the slot was initialized from the certified call.
- Whether that initialization happened on every incoming control-flow path.
- Whether the value has subsequently been overwritten.

The proof must authenticate the entire producer–initialization–consumer chain.

### **Required proof chain**

**1. Constructor witness**

Exact match expression, arm, variant, constructor parameter



**2. Checked producer**

Exact generic call, carrier argument, binder specialization



**3. Authenticated initialization**

Semantic BindingId + producer ExpressionId + fresh local slot

New proof boundary required

**4. Authenticated consumer**

Read of the same binding from the initialized physical slot



**5. Trait requirement invocation**

Both operand origins correlate with the live case witness



The initialization anchor is evidence metadata. It does not require a new executable operation.

The final runtime operation remains `InvokeCaseTraitRequirement`.

## **3.2. Explicit supported profile**

The initial implementation must support immutable, single-name, initialized runtime `let` bindings whose initializers are certified checked case calls.

Support the following:

```
// Existing profile
project(left, on: context) > project(right, on: context)

// Required extension: one binding
let first = project(left, on: context)
first > project(right, on: context)

// Required extension: two bindings
let first = project(left, on: context)
let second = project(right, on: context)
first > second
```

The implementation should also support repeated reads of the same valid binding, provided the case witness remains active and the binding remains live.

The following are not necessary for this remediation:

| Additional language feature                               | Scope decision                  |
| --------------------------------------------------------- | ------------------------------- |
| Mutable result bindings                                   | Exclude from checked provenance |
| Destructuring result bindings                             | Defer                           |
| Captured result bindings across closure boundaries        | Defer                           |
| Global or module-static storage                           | Exclude                         |
| Arbitrary alias chains                                    | Defer                           |
| Arbitrary computed values derived from correlated results | Defer                           |
| General interprocedural provenance analysis               | Defer                           |

These restrictions define the initial executable proof profile. They must not be interpreted as permission to silently miscompile other language constructs.

Unsupported cases requiring constructor-local dispatch should receive an appropriate semantic or executable-lowering rejection rather than fall back to unrelated dynamic dispatch.

# **4. Stage A1 — repair semantic producer certification**

## **4.1. Current implementation sites**

The existing checked case-call transfer is deliberately constrained to immediate trait operands.

The following source locations must be changed together:

| File and location                                                                                                                                        | Existing responsibility                    |
| -------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ |
| [`checker/call.rs:2080`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/checker/call.rs?utm_source=chatgpt.com#L2080)             | `checked_case_call_transfer`               |
| `checker/call.rs:2495`                                                                                                                                   | Capture checked argument facts             |
| `checker/call.rs:5753`                                                                                                                                   | `checked_case_call_result_remains_exact`   |
| `checker/call.rs:6356`                                                                                                                                   | Select and publish correlated local result |
| [`checker/expression.rs:6809`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/checker/expression.rs?utm_source=chatgpt.com#L6809) | Active case witness and operand context    |
| [`checker/statement.rs:986`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/checker/statement.rs?utm_source=chatgpt.com#L986)     | Analyze local binding initializer          |

The critical implementation requirement is to distinguish **where a checked producer may be certified** from **where the resulting value is eventually consumed**.

## **4.2. Replace the binary-operand-only eligibility flag**

Do not indiscriminately remove all checks of `checking_case_trait_operand`.

Instead, introduce an explicit scoped eligibility context that supports both current immediate operands and the new immutable initializer profile.

A suitable conceptual representation is:

```
enum CaseCallTransferContext {
    Disabled,
    DirectTraitOperand,
    ImmutableBindingInitializer,
}
```

For an initializer, the context should additionally identify the exact root expression being certified. This prevents nested unrelated calls inside an initializer from automatically receiving authority intended for the initializer itself.

The existing case-subject constraints remain mandatory:

```
Same callable
Same active match expression
Same constructor arm
Same closure depth
Same constructor parameter
Exact callable target
Exact carrier argument
Clean and ready semantic application
```

Introduce a scoped helper for entering and restoring this context. Avoid manually setting a global Boolean at multiple unrelated call sites.

### **Required initializer integration**

At `check_let_binding`, before analyzing the initializer, establish eligibility only when:

```
matches!(binding.kind, BindingKind::Let)
    && matches!(binding.pattern, Pattern::Name { .. })
    && binding.value.is_some()
    && /* active case in the same callable and closure */
```

Use the actual AST APIs and identity allocation conventions. This is schematic logic, not a compile-ready patch.

The initializer still passes through normal declaration reconciliation, annotation checks, contextual realization, causal validation, and publication.

A certified result must survive those steps before it can be associated with a binding.

## **4.3. Preserve exact local rigid results**

The existing helper at [`call.rs:1977–1985`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/checker/call.rs?utm_source=chatgpt.com#L1977-L1985), `local_type_from_arguments`, creates a reverse mapping from canonical argument types to local types.

That is not sufficient to authenticate a generic result.

For the applied-carrier shape:

```
fn project<T>(_ expression: Expression<T>, on context: Context) -> T
```

the result rigid must be obtained from the exact carrier's generic coordinate.

The more specific `opened_nominal_argument_result`, starting at line 1990, already handles this shape. However, it must continue functioning only as part of the existing checked transfer's consistency proof.

The invariant for a valid producer is:

\\[ \begin{aligned} \text{carrier type} &= F(\kappa)\\\ \text{callee binder} &= T\\\ T &\mapsto \kappa\\\ \text{declared result} &= T\\\ \text{checked local result} &= \kappa \end{aligned} \\]

Do not infer a rigid merely because an argument and result share an erased canonical `TypeId`.

This could incorrectly correlate independent existentially opened values.

## **4.4. Diagnose the one-binding&#x20;**`ExistentialEscape`

The reported diagnostic is:

```
branch-local type κ0 escapes into inferred result
```

The exact emitter is [`checker/context.rs:4573–4609`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/checker/context.rs?utm_source=chatgpt.com#L4573-L4609), `check_local_type_escape`.

One particularly relevant caller is [`checker/call.rs:820–835`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/checker/call.rs?utm_source=chatgpt.com#L820-L835):

```
let concrete_expectation =
    !matches!(expected, ExpectedType::Inference { .. });

if concrete_expectation {
    if let (Some(ty), Some(local_type)) =
        (typed.knowledge.ty(), typed.local_type.clone())
    {
        ctx.record_call_local_type(ty, local_type);

        if !ctx.check_local_type_escape(
            typed.local_type.as_ref(),
            expected.ty(),
            &[],
            argument.range(),
        ) {
            typed.knowledge =
                TypeKnowledge::Unknown(UnknownReason::ExistentialEscape);

            typed.local_type = None;
        }
    }
}
```

A call argument analyzed under `ExpectedType::None` is not necessarily escaping its lexical case scope.

However, the current code treats it as a non-inference expectation and performs an escape check without an outward target type.

This is a plausible secondary path to the observed diagnostic, particularly if the failed case requirement selection sends the operator into ordinary application analysis.

The supplied diagnostic alone does not establish that this is the actual emitting caller.

### **Exact implementation instruction**

First repair producer certification and binding provenance. Then rerun the one-binding regression.

If `ExistentialEscape` disappears, the diagnostic was a downstream consequence of missing case-trait selection.

If it remains, identify the exact invocation of `check_local_type_escape` using its call range and owning expression. Distinguish:

| Boundary                                     | Correct behavior                                 |
| -------------------------------------------- | ------------------------------------------------ |
| Immutable initialization inside the same arm | Retain scoped local rigid                        |
| Read of valid same-arm binding               | Retain scoped local rigid                        |
| Certified case trait operation               | Consume rigid through the exact case requirement |
| Return from the arm or callable              | Enforce escape rules                             |
| Capture into escaping closure                | Enforce escape rules                             |
| Assignment into broader storage              | Enforce escape rules                             |

**Do not globally exempt&#x20;**`ExpectedType::None`**&#x20;from existential escape validation.**

That could allow genuine escapes elsewhere in the checker. Any correction must be tied to a proven scope-preserving operation.

# **5. Stage A2 — publish a binding-to-producer semantic relation**

## **5.1. Recommended semantic data model**

The current `ExpressionAnalysis` already contains:

```
pub checked_case_call_transfer: Option<CheckedCaseCallTransfer>;
```

And `CallableAnalysis` contains independently indexed expressions and bindings.

The most natural place for the new durable relation is a callable-local binding-indexed analysis product.

Conceptually:

```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedCaseResultBinding {
    pub binding: BindingId,
    pub producer: ExpressionId,
    pub match_expression: ExpressionId,
    pub arm_index: u32,
    pub variant: VariantId,
    pub constructor_parameter: TypeParameterId,
}

pub type CheckedCaseResultBindingIndex =
    AnalysisMap<BindingId, CheckedCaseResultBinding>;
```

The exact identifier types should follow `CheckedCaseCallTransfer` and the existing semantic identity definitions.

Do not introduce a second independently inferred case subject. Derive all case fields from the certified producer transfer.

Some of these fields could be normalized away by referencing the producer's transfer directly. The essential relation is `BindingId → ExpressionId`, with independently validated case ownership.

## **5.2. Attach the relation only after successful binding creation**

The relevant implementation in [`checker/statement.rs:625–653`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/checker/statement.rs?utm_source=chatgpt.com#L625-L653) currently distinguishes:

```
let (binding_id, inserted) = match result {
    BindingDeclarationResult::Inserted(binding) =>
        (binding, true),

    BindingDeclarationResult::Redeclared(binding) =>
        (binding, false),
};
```

It also stores the binding's local type:

```
if let Some(local_type) = local_type {
    ctx.set_local_binding_type(binding_id, local_type);
}
```

The new provenance relation must only be created for `Inserted`.

Do not attach provenance to a redeclared binding merely because the initializer has a valid transfer.

The required publication predicate is:

```
Binding was newly inserted
AND binding is immutable
AND binding is runtime-local
AND binding is definitely initialized
AND initializer is ready
AND initializer is causally clean
AND initializer has a certified checked case-call transfer
AND final reconciled binding type is the exact case parameter
AND active case and closure boundary still match
```

A clean initializer whose declaration is invalid does not authorize the resulting binding.

## **5.3. Important staging detail**

The existing `CheckingContext` maintains pending checked transfers, but `record_expression` consumes them when building the expression analysis.

At approximately `context.rs:3924`:

```
analysis.checked_case_call_transfer =
    self.checked_case_call_transfers.remove(&id);
```

Therefore, the binding implementation must not assume that:

```
ctx.peek_checked_case_call_transfer(initializer_id)
```

will still return the transfer after `analyze_expression` has completed.

Use the finalized expression analysis, or add a carefully scoped accessor that reads the already published producer record.

Otherwise, the new binding logic will appear structurally correct while never actually finding an initializer's transfer.

Also observe `sync_expression_outcome`, which may invalidate previously published expression authority after declaration reconciliation.

## **5.4. Context lifecycle and publication**

The current `CheckingContext` initializes and clones multiple semantic side tables. The new relation must participate in all relevant construction and publication paths.

Inspect these locations:

| Location                                                                                                                                   | Required integration                  |
| ------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------- |
| `context.rs:1410–1427`                                                                                                                     | Context fields                        |
| `context.rs:1629–1642`                                                                                                                     | Context initialization                |
| `context.rs:1780–1792`                                                                                                                     | Alternate initialization              |
| `context.rs:1910–1924`                                                                                                                     | Context cloning                       |
| `context.rs:2257`                                                                                                                          | Probe-local state                     |
| `context.rs:4190–4194`                                                                                                                     | Lexical scope entry and exit          |
| `context.rs:4524–4540`                                                                                                                     | Binding-local type lookup             |
| `context.rs:6915`                                                                                                                          | Final `CallableAnalysis` construction |
| [`analysis.rs:869`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/checker/analysis.rs?utm_source=chatgpt.com#L869) | Durable callable analysis             |

There should be a distinction between facts retained for final analysis and facts currently available to authorize executable expressions.

A fact can remain in the completed callable analysis after its lexical scope closes, because artifact export may need it. It must not remain accessible as live authority outside the matching case.

The semantic lookup should therefore check current scope, exact binding identity, active case, and closure depth rather than relying only on whether a binding ID exists in a retained map.

## **5.5. Update trait operand selection**

Modify `case_trait_requirement` so that the final operand expression can be authenticated as either a direct case payload, an immediate certified call, or a read of a certified immutable result binding.

Preserve all existing checks involving exact `LocalType::Rigid` identity, canonical parameter identity, requirement selection, readiness, and causal cleanliness.

For the new regression fixture, the expected semantic graph is:

The final comparison certificate references the two consumer expressions. Each consumer resolves through its binding relation to the original producer.

## **5.6. Semantic stage acceptance**

Run the already committed regressions:

```
RUSTFLAGS='' cargo test \
  -p telos-semantic \
  --test semantic \
  case_call_result \
  -- --nocapture
```

The initial expected result is:

```
3 passed
0 failed
```

Expand the assertions in the two positive tests. They currently verify the producer transfers and matching case subjects, but the new implementation should also verify:

- Exact binding-to-producer identities.
- The consumer's `binding_read` identity.
- Distinct producers for the two-binding case.
- The presence of the case-trait dispatch certificate.
- Absence of branch-local type escape diagnostics.

Add a repeated-read case and negative tests for unsupported mutable binding, cross-arm use, and redeclaration.

Do not proceed to executable certification while these semantic invariants are failing.

# **6. Stage A3 — portable semantic representation and schema V52**

This stage is mandatory. A source-only implementation would not satisfy the architectural requirements of Telos's executable artifact system.

## **6.1. Confirmed serialization limitation**

The existing exporter contains another concrete restriction that was not fully addressed in the previous audit.

[`telos-semantic/src/artifact/export.rs:1275–1326`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/artifact/export.rs?utm_source=chatgpt.com#L1275-L1326), `export_callable_checked_case_calls`, first collects the immediate operands of all case-trait operations:

```
let mut operands = std::collections::BTreeSet::new();

for expression in analysis.expressions.values() {
    if let Some(dispatch) = expression.case_trait_dispatch.as_deref() {
        operands.insert(dispatch.left_expression);
        operands.insert(dispatch.right_expression);
    }
}
```

It subsequently exports checked transfers only for those operand expressions:

```
for id in operands {
    let expression = analysis.expressions.get(&id)
        .ok_or_else(/* ... */)?;

    let Some(transfer) = &expression.checked_case_call_transfer else {
        continue;
    };

    // Export checked case-call transfer.
}
```

Even if semantic analysis correctly publishes a checked transfer on an immutable initializer, the exporter will currently omit that transfer unless the producer expression is also an immediate trait operand.

That would make the new feature work in source analysis while failing after source-free semantic import.

This restriction must be removed through a precise dependency-closure extension.

## **6.2. Introduce a portable binding row**

**File:** [`telos-compiler-artifact/src/semantic/world.rs`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-compiler-artifact/src/semantic/world.rs?utm_source=chatgpt.com).

Add a versioned record adjacent to the existing checked case-call transfer records around lines 1942–1978.

Conceptual representation:

```
record!(CallableCheckedCaseResultBindingV1 {
    binding: u32,
    producer_expression: u32,
    match_expression: u32,
    arm_index: u32,
    variant: StableVariantRef,
    constructor_parameter: ParameterRef,
});
```

Use the existing wire identifier types employed by `CallableCheckedCaseCallTransferV1`, rather than assuming the placeholder types in this example are exact.

The portable row must never contain:

- A checker-local rigid allocation number.
- A raw `BindingId` or `ExpressionId` from a particular semantic session.
- A physical VM local slot.
- A source span serving as proof authority.

Use callable-local ordinals and the existing stable identity relocation mechanisms.

The physical local slot belongs to executable evidence, not canonical semantic analysis.

## **6.3. Extend the exact case-certificate dependency closure**

The existing portable semantic validator explicitly enforces immediate-operand membership.

At [`world.rs:3770–3778`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-compiler-artifact/src/semantic/world.rs?utm_source=chatgpt.com#L3770-L3778):

```
if !analysis.case_trait_dispatches.iter().any(|certificate|
    (
        certificate.left_expression == transfer.expression
        || certificate.right_expression == transfer.expression
    )
    && certificate.match_expression == transfer.match_expression
    && certificate.arm_index == transfer.arm_index
    && certificate.variant == transfer.variant
    && certificate.constructor_parameter == transfer.constructor_parameter
) {
    return Err(invalid(
        "checked case call is outside the exact case certificate dependency closure"
    ));
}
```

This validation rule would reject the proposed immutable-binding profile, even if the portable binding row and the checked producer row were otherwise correct.

The new dependency closure must include both direct and binding-mediated producers.

```
CaseTraitDispatch
    ├── Direct operand expression
    │       └── CheckedCaseCallTransfer
    │
    └── Binding-read operand expression
            └── CheckedCaseResultBinding
                    └── CheckedCaseCallTransfer
```

The recommended implementation is to collect three sets:

```
struct CaseCertificateDependencies {
    operand_expressions: BTreeSet<ExpressionId>,
    producer_expressions: BTreeSet<ExpressionId>,
    result_bindings: BTreeSet<BindingId>,
}
```

Construct them from certified case operations and exact semantic binding reads.

Only export checked producer rows and binding rows reachable from this dependency closure.

Do not export every provisional producer candidate encountered inside a match arm. That would create orphan proof records with no certified operation.

### **Required portable validation**

Each new binding row must establish that the referenced binding exists, is immutable, has appropriate local storage authority, and is associated with the exact checked producer and matching case subject.

The validator must additionally ensure that:

| Condition              | Requirement                                    |
| ---------------------- | ---------------------------------------------- |
| Binding ordinal        | Exists in owning callable                      |
| Producer ordinal       | Resolves to checked case-call transfer         |
| Consumer expression    | References the exact binding                   |
| Match expression       | Agrees with producer and operation certificate |
| Constructor parameter  | Exact identity agreement                       |
| Variant and arm        | Exact agreement                                |
| Canonical binding type | Corresponds to the case parameter              |
| Binding row inventory  | Unique and deterministically ordered           |
| Dependency closure     | Row is reachable from a certified operation    |

This must be checked independently during portable semantic validation.

## **6.4. Export and import implementation map**

| File                                                                                                                                                                  | Exact integration                                                  |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| `telos-compiler-artifact/src/semantic/world.rs`                                                                                                                       | New row, wrapper, wire implementation, schema constant, validation |
| `telos-semantic/src/artifact/export.rs:1275`                                                                                                                          | Extend checked-call export dependency closure                      |
| `telos-semantic/src/artifact/export.rs:6355–6362`                                                                                                                     | Populate callable-analysis portable rows                           |
| [`telos-semantic/src/artifact/import.rs:3259`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/artifact/import.rs?utm_source=chatgpt.com#L3259) | Existing checked transfer import; add binding relation import      |
| `telos-semantic/src/artifact/import.rs:6663–6736`                                                                                                                     | Restore expression authority and producer references               |
| `telos-semantic/src/artifact/import.rs:6825`                                                                                                                          | Construct callable analysis containing restored binding relation   |
| `telos-semantic/src/artifact/callable_expression_import.rs`                                                                                                           | Audit deferred expression authority if affected                    |
| `telos-semantic/src/artifact/callable_binding_import.rs`                                                                                                              | Reuse binding relocation and storage identity checks               |

The primary import implementation belongs alongside the current checked case-call import logic in `artifact/import.rs`, not in `semantic_import.rs`, which does not directly restore these checked-call records.

## **6.5. Schema requirements**

Advance the semantic-world schema:

```
pub const SEMANTIC_WORLD_SCHEMA_V52: u32 = 52;

pub const SEMANTIC_WORLD_SCHEMA_CURRENT: u32 =
    SEMANTIC_WORLD_SCHEMA_V52;
```

The current schema declaration is at `world.rs:5425–5428`.

Follow the existing V51 conditional wire representation conventions.

Required behavior:

| Operation                                  | Expected                                       |
| ------------------------------------------ | ---------------------------------------------- |
| Decode V51 artifact                        | New binding relation is absent                 |
| Decode V52 artifact                        | Read and validate new relation                 |
| Encode supported V51 representation        | Existing behavior preserved                    |
| Encode V52-only binding evidence under V51 | Reject                                         |
| Round-trip V52                             | Preserve exact binding and producer identities |
| Import without source                      | Restore complete authority                     |

Do not silently drop the binding relation when encoding an older schema.

A representation that loses proof metadata must not remain executable as though the proof were intact.

## **6.6. Fingerprinting and incremental analysis**

Because the new relation changes executable authority, include it in the relevant callable-analysis semantic product fingerprint.

The implementer must inspect how `CallableAnalysis::dependency_fingerprint` is derived and how canonical export and query products represent callable analysis.

Without that integration, a stale callable analysis could survive a change such as:

```
let first = project(left, on: context)
```

becoming:

```
let first = project(right, on: context)
```

The resulting type may be unchanged, but the certified producer relationship has changed.

This is not a request to redesign incremental compilation. It is a required integration consequence of adding a semantic evidence product.

# **7. Stage A4 — lowering and compiler initialization anchors**

## **7.1. Separate producer-site indexing from consumer-site indexing**

The current `project_case_trait_invocations` representation treats a checked call primarily as a trait operand.

The new profile requires independently addressable producer sites, initialization sites, and consumer sites.

A suitable lowering model is:

```
struct CheckedCaseCallSiteSpec {
    callable: CallableId,
    expression: ExpressionId,
    range: SourceRange,
    transfer: CheckedCaseCallTransfer,
    argument_reads: Box<[CaseCallArgumentReadSpec]>,
}

struct CheckedCaseResultInitializationSpec {
    callable: CallableId,
    binding: BindingId,
    producer: ExpressionId,
    declaration_range: SourceRange,
}
```

Add the exact case subject or a reference to its authoritative producer where needed.

Populate these specifications only for the dependency closure of certified case operations.

The compiler may use source ranges to attach specifications to AST compilation sites. It must validate uniqueness and identity agreement, and portable admission must not rely on those ranges.

### **Recommended indexing**

| Index                       | Key                               | Purpose                           |
| --------------------------- | --------------------------------- | --------------------------------- |
| Checked producer sites      | Callable and producer expression  | Locate original exact invocation  |
| Checked argument reads      | Callable and argument expression  | Authenticate actual arguments     |
| Result initialization sites | Callable and binding              | Locate declaration initialization |
| Consumer operand sites      | Callable and operand expression   | Authenticate final reads          |
| Case-trait operations       | Callable and operation expression | Emit final trait invocation       |

This also avoids repeatedly scanning every case operation to locate unrelated producer anchors.

## **7.2. Modify the actual named-binding compiler path**

The consultation correctly identifies the local initialization sequence.

The exact implementation is [`telos-core/src/compiler/lib/patterns.rs:849–876`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-core/src/compiler/lib/patterns.rs?utm_source=chatgpt.com#L849-L876), `compile_pattern_bind_top_of_stack`.

For a named local:

```
self.add_local(name_sym, mutable)?;

let slot = self.functions.last().unwrap().num_locals - 1;

self.emit(
    Bytecode::ReserveScratchLocal(slot as u16),
    *range,
);

self.emit(
    Bytecode::SetLocal(slot as u16),
    *range,
);
```

This is the correct insertion point for the initialization anchor.

Immediately after emitting the `SetLocal`, attach the new anchor if and only if the lowering product identifies this declaration as a certified case-result binding.

Conceptually:

```
self.emit(Bytecode::SetLocal(slot), range);

self.attach_case_result_initialization_if_present(
    range,
    slot,
)?;
```

The attachment helper must validate:

- The current callable matches the lowering product.
- The exact declaration is the certified binding.
- The binding is immutable and local.
- The current case scope matches the producer.
- The emitted instruction is `SetLocal`.
- The emitted destination is the newly allocated local slot.
- There is no competing provenance anchor at that instruction.

Do not attach this anchor to generic assignment compilation.

The anchor authorizes an initialization event, not an arbitrary local write.

## **7.3. Extend&#x20;**`CaseProvenanceAnchorKind`

**File:** [`telos-core/src/chunk.rs`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-core/src/chunk.rs?utm_source=chatgpt.com).

The existing anchor kinds are defined around line 41 and include:

```
VariantTest { /* ... */ }
Payload { /* ... */ }
BindingRead { expression: ExpressionId }
CheckedCall { /* ... */ }
```

Add an initialization kind:

```
BindingInitialization {
    binding: BindingId,
    producer: ExpressionId,
}
```

The semantic row already defines the case subject. Redundant fields in the anchor are unnecessary unless needed for unambiguous relocation.

Update `register_case_provenance_anchor_at`, around lines 978–991, so the new anchor is accepted only on `Bytecode::SetLocal`.

Retain all current restrictions for the other anchor kinds.

## **7.4. Update compiler anchoring functions**

The relevant functions in [`compiler/lib/scope.rs`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-core/src/compiler/lib/scope.rs?utm_source=chatgpt.com) are:

| Function                                   | Required work                                            |
| ------------------------------------------ | -------------------------------------------------------- |
| `active_case_trait_operand_for_range`      | Continue resolving final operand reads                   |
| `active_case_call_argument_read_for_range` | Search independently projected producer arguments        |
| `attach_case_binding_read_if_present`      | Accept certified correlated binding consumers            |
| `attach_case_checked_call_at`              | Resolve original producer independently of operand range |
| New initialization helper                  | Attach binding initialization authority                  |

A checked call referenced by multiple reads should produce exactly one producer anchor at its actual executable call site.

Each consumer read retains its own expression identity.

Avoid emitting duplicate producer anchors merely because a binding participates in several trait operations.

## **7.5. Instruction relocation and optimization**

The existing `chunk.rs` logic around lines 1125–1151 handles relocation and fusion of checked-call anchors.

The new anchor must participate correctly in instruction relocation when compiler transformations remove, insert, or fuse instructions.

A transformation may not relocate initialization authority onto:

```
GetLocal
Pop
ReserveScratchLocal
InvokeResolvedAssociated
```

It belongs specifically to the `SetLocal` implementing the certified binding initialization.

If a future optimization eliminates that physical initialization, it must also preserve or transform the semantic proof through a separately supported mechanism. The initial implementation should simply avoid such transformations on certified initialization sites.

# **8. Stage A5 — executable schema V32**

## **8.1. Wire representation**

**Primary file:** [`telos-compiler-artifact/src/executable/prototype.rs`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-compiler-artifact/src/executable/prototype.rs?utm_source=chatgpt.com).

The existing portable anchor enum begins around line 159:

```
pub enum PortableCaseAnchorKindV1 {
    // ...

    BindingRead {
        expression: u32,
    },

    CheckedCall {
        // ...
    },
}
```

Add the new wire variant:

```
BindingInitialization {
    binding: u32,
    producer_expression: u32,
}
```

Assign it a new wire discriminator without changing the existing discriminator values.

The decoding path currently recognizes anchor kinds independently of the higher-level prototype validation. Ensure the new discriminator is rejected when decoding an executable schema earlier than V32.

Checking only the writer is insufficient.

## **8.2. Required schema integration**

| File                                | Required change                                  |
| ----------------------------------- | ------------------------------------------------ |
| `executable/mod.rs`                 | Declare executable schema V32                    |
| `executable/compatibility.rs:450`   | Advance current schema                           |
| `executable/prototype.rs:159–238`   | New anchor kind and wire handling                |
| `executable/prototype.rs:438,707`   | Current default encode/decode version            |
| `executable/prototype.rs:479`       | Reject unsupported old-schema encoding           |
| `executable/prototype.rs:689–696`   | Version-aware anchor serialization               |
| `executable/prototype.rs:965–971`   | Version-aware anchor decoding                    |
| `executable/prototype.rs:1030–1035` | Anchor-to-instruction compatibility              |
| `executable/prototype.rs:1152–1190` | Structural validation and inventory rules        |
| `executable/image.rs:235`           | Detect V32-only executable evidence              |
| `executable/image.rs:538–562`       | Accept V32 with existing ABI                     |
| `executable/image.rs:617–623`       | Reject incompatible schema/evidence combinations |

Search for all remaining uses of `EXECUTABLE_SCHEMA_V31` and `SEMANTIC_WORLD_SCHEMA_V51`, including compatibility tests, format selection, and package construction.

Not every historical use should be replaced. Preserve the distinction between the minimum schema that introduced a feature and the current schema.

## **8.3. Bytecode ABI decision**

Keep:

```
PORTABLE_BYTECODE_ABI_V18
```

The new feature introduces an additional proof anchor, not a new instruction or a changed instruction encoding.

The compatibility relationship becomes:

| Executable schema | Bytecode ABI | Capability                                            |
| ----------------- | ------------ | ----------------------------------------------------- |
| V30               | V18          | Earlier case-local trait dispatch representation      |
| V31               | V18          | Existing authenticated case provenance                |
| V32               | V18          | Authenticated immutable result binding initialization |

A bytecode ABI bump would be unnecessary unless the implementation changes actual instruction semantics or encoding.

## **8.4. Capture and materialization**

Update:

- [`telos-core/src/artifact/semantic.rs:635–682`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-core/src/artifact/semantic.rs?utm_source=chatgpt.com#L635-L682), which relocates source-side anchors into portable callable ordinals.
- `telos-core/src/artifact/capture.rs`, which captures prototype proof metadata and maintains the existing case-capture policy.
- `telos-core/src/artifact/materialize.rs:703–708`, which retains portable case evidence during activation.
- `telos-core/src/artifact/materialize.rs:916–932`, which reconstructs runtime contexts for checked-call anchors.

The new initialization anchor is needed for executable admission. It does not normally need a runtime dispatch context.

In particular, do not treat a binding initialization anchor as a checked call and attempt to register it in `case_checked_call_contexts`.

The existing runtime context remains associated with the original resolved invocation.

# **9. Stage A6 — authenticated initialization in executable admission**

This is the highest-risk implementation stage.

The work should extend the existing abstract interpreter, not introduce a separate validation algorithm for the new profile.

**Primary file:** [`telos-core/src/artifact/validate/case_provenance.rs`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-core/src/artifact/validate/case_provenance.rs?utm_source=chatgpt.com).

## **9.1. Existing abstract state**

The current `ValueFact` includes:

```
enum ValueFact {
    Unknown,

    Parameter {
        binding: u32,
    },

    BindingRead {
        expression: u32,
        binding: u32,
    },

    // Existing case and payload facts.

    CorrelatedCallResult {
        origin: CaseOrigin,
        expression: u32,
    },
}
```

The abstract execution state contains:

```
struct CaseState {
    locals: Vec<ValueFact>,
    stack: Vec<ValueFact>,
    witnesses: BTreeMap<usize, WitnessFact>,
}
```

At present, `CorrelatedCallResult` authenticates the result of the producer, but does not establish the semantic identity of any local binding that subsequently stores it.

That is precisely the missing proof.

## **9.2. Introduce distinct initialization and read facts**

I recommend separating the fact stored in the local from the fact placed on the operand stack after a certified read.

```
enum ValueFact {
    // Existing variants.

    CorrelatedCallResult {
        origin: CaseOrigin,
        expression: u32,
    },

    InitializedCaseResultBinding {
        origin: CaseOrigin,
        producer: u32,
        binding: u32,
    },

    CaseResultBindingRead {
        origin: CaseOrigin,
        producer: u32,
        binding: u32,
        expression: u32,
    },
}
```

These variants have different responsibilities:

| Fact                           | Meaning                                                      |
| ------------------------------ | ------------------------------------------------------------ |
| `CorrelatedCallResult`         | Exact call executed under valid case authority               |
| `InitializedCaseResultBinding` | Specific semantic binding received that producer's result    |
| `CaseResultBindingRead`        | Specific consumer expression read that authenticated binding |

Do not allow an ordinary `GetLocal` to manufacture `CaseResultBindingRead`.

That fact must be established by the corresponding certified read anchor.

## **9.3. Prove fresh local reservation**

There is a subtle but important issue here.

The existing `reserve_local`, at [`case_provenance.rs:193–215`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-core/src/artifact/validate/case_provenance.rs?utm_source=chatgpt.com#L193-L215), inserts:

```
self.locals.insert(slot, ValueFact::Unknown);
```

This loses the distinction between:

- A newly reserved local awaiting initialization.
- An existing local whose value cannot be established.
- A slot whose earlier provenance was invalidated.

Consequently, the following condition is insufficient:

```
matches!(state.locals[slot], ValueFact::Unknown)
```

`Unknown` does not prove freshness.

### **Recommended solution**

Introduce reservation authority explicitly in the abstract state, for example:

```
struct CaseState {
    locals: Vec<ValueFact>,
    stack: Vec<ValueFact>,
    witnesses: BTreeMap<usize, WitnessFact>,

    fresh_reservations: BTreeMap<usize, ReservationOrigin>,
}
```

The reservation origin should identify the relevant reservation instruction or equivalent precise abstract event.

Alternatively, prove the adjacent reserve-and-initialize sequence structurally, including the absence of alternative CFG entry edges.

For the current compiler-generated shape, either approach can work. I prefer explicit reservation tracking because it integrates naturally with the existing CFG dataflow proof and is less dependent on syntactic adjacency.

### **Freshness requirements**

A local initialization anchor must be accepted only when:

```
The destination is freshly reserved on every incoming path.

The reservation has not previously been consumed.

The destination slot is not an existing witness slot.

The stack contains the exact certified producer result.

The producer result belongs to the live required case origin.

The semantic binding has not been initialized elsewhere
under incompatible authority.
```

Consume the reservation fact when the initialization occurs.

An ordinary write must also invalidate or consume freshness as appropriate. A reserved local must not remain marked fresh after its first initialization.

### **Slot shifting**

`ReserveScratchLocal` and `ReleaseScratchLocal` can insert and remove positions inside the live local prefix.

The existing implementation adjusts witness-slot mappings accordingly.

Apply equivalent shifting to reservation state and any additional slot-indexed facts. Otherwise, a reservation for one physical slot could incorrectly authorize initialization of another after insertion or removal.

## **9.4. Construct initialization authority**

Extend `CaseAuthority` with a binding-initialization authority inventory.

Conceptually:

```
struct CaseBindingInitializationAuthority {
    binding: u32,
    producer: u32,
    key: MatchArmKey,
    constructor_parameter: TypeParameterId,
}
```

Derive it from the portable semantic relation and the existing checked-call authority.

Do not derive it solely from the portable executable anchor.

The executable anchor claims an initialization. The semantic row independently establishes which binding and producer relationship may be authorized.

### **Existing authority-construction restriction**

At [`case_provenance.rs:776–786`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-core/src/artifact/validate/case_provenance.rs?utm_source=chatgpt.com#L776-L786), the validator currently verifies that all checked producer calls have unique executable anchors.

Preserve that uniqueness rule and extend the inventory checks to initialization anchors.

A semantic binding relation used by a certified operation must have an exact authenticated initialization site.

An initialization anchor without corresponding semantic authority must be rejected.

## **9.5. Extend&#x20;**`SetLocal`**&#x20;interpretation**

The current `SetLocal` path begins at line 1300.

The new logic should branch on the presence of the initialization anchor.

```
match initialization_anchor {
    Some(anchor) => {
        // Validate the semantic binding authority.
        // Validate fresh reservation.
        // Validate exact checked producer result.
        // Validate active witness origin.
        // Consume reservation.
        // Publish InitializedCaseResultBinding.
    }

    None => {
        // Preserve existing ordinary SetLocal semantics
        // and provenance invalidation.
    }
}
```

For a valid anchored initialization, the result stored in the destination local becomes:

```
ValueFact::InitializedCaseResultBinding {
    origin,
    producer,
    binding,
}
```

The validator must not produce this fact from an unanchored `SetLocal`, even if the source currently carries `CorrelatedCallResult`.

This prevents forged semantic binding relationships from being inferred from ordinary data movement.

## **9.6. Extend&#x20;**`validate_binding_read`

The current `validate_binding_read`, around lines 1630–1719, validates parameter reads and direct case payload reads.

Add a new `ReadRole` variant or equivalent representation:

```
ReadRole::CorrelatedResult {
    key: MatchArmKey,
    binding: u32,
    producer: u32,
}
```

The matching rule should require:

```
ValueFact::InitializedCaseResultBinding {
    origin,
    producer,
    binding,
}
```

with exact agreement between the local fact, portable semantic relation, and consumer expression.

Upon successful validation, return:

```
ValueFact::CaseResultBindingRead {
    origin,
    producer,
    binding,
    expression,
}
```

The semantic consumer's `binding_read` field remains authoritative for the binding identity.

## **9.7. Extend operand authority and final invocation checks**

The existing `CaseOperand` supports direct payloads and checked calls.

Add:

```
CaseOperand::CheckedResultBinding {
    expression: u32,
    binding: u32,
    producer: u32,
}
```

Then extend `operand_matches`, currently at [`case_provenance.rs:1837–1842`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-core/src/artifact/validate/case_provenance.rs?utm_source=chatgpt.com#L1837-L1842).

The new match must compare all four authorities:

```
Case origin
Producer expression
Binding identity
Consumer expression
```

The existing ordered stack-suffix verification remains unchanged.

Swapping the two operand reads must not be accepted merely because both happen to share the same case parameter.

## **9.8. Preserve witness invalidation**

The current state operations include:

```
fn kill_origin(...)
fn normalize_to_live_witnesses(...)
fn release_local(...)
```

And the helper:

```
fn fact_origin(...)
```

All new correlated binding facts must participate in origin invalidation.

One issue requires special attention: the existing `release_local` invalidates the case origin associated with a released correlated local. Extending `fact_origin` to new binding facts preserves that conservative behavior, but may also invalidate other still-live values sharing the origin.

Do not weaken this behavior indiscriminately.

For the immediate `ecom` profile, the two bindings remain live until their comparison. More sophisticated alias-lifetime handling is not required unless the actual valid regression exposes a necessary scope distinction.

## **9.9. Control-flow joins**

Use a conservative meet operation.

| Incoming path A                             | Incoming path B                | Joined authority |
| ------------------------------------------- | ------------------------------ | ---------------- |
| Same initialized binding and exact producer | Same fact                      | Retain           |
| Different producer                          | Same binding                   | Lose             |
| Same producer                               | Different binding              | Lose             |
| Initialized binding                         | Uninitialized reservation      | Lose             |
| Live case origin A                          | Different origin B             | Lose             |
| Fresh reservation A                         | Different reservation origin B | Lose             |
| Correlated fact                             | Unknown                        | Lose             |

The final case invocation must reject a path for which the required authority has been lost.

Do not use union-style merging of mutually exclusive provenance facts.

The validator's job is to establish an invariant that holds on every incoming path.

# **10. Stage A7 — hostile artifact coverage**

The existing positive and negative provenance tests must be extended substantially.

A successful application run is not sufficient evidence that the new proof system is sound.

## **10.1. Required positive fixtures**

| ID    | Fixture                                                     | Expected |
| ----- | ----------------------------------------------------------- | -------- |
| A-P01 | Existing direct payload comparison                          | Pass     |
| A-P02 | Existing immediate generic call comparison                  | Pass     |
| A-P03 | One initialized result binding and one immediate call       | Pass     |
| A-P04 | Two initialized result bindings                             | Pass     |
| A-P05 | Repeated reads of the same initialized binding              | Pass     |
| A-P06 | Valid branch paths preserving identical binding authority   | Pass     |
| A-P07 | Valid V52 semantic export/import round trip                 | Pass     |
| A-P08 | Valid V32 executable capture/admission round trip           | Pass     |
| A-P09 | Original `compareBySort` through package admission          | Pass     |
| A-P10 | Equivalent supported profile through formal-image admission | Pass     |

The positive fixtures must conform to the existing checked-call profile, particularly the restriction that noncarrier arguments are checked caller parameters.

Do not unintentionally combine this remediation with broader checked-call argument support.

## **10.2. Required negative fixtures**

| ID    | Manipulation                                               | Expected rejection                           |
| ----- | ---------------------------------------------------------- | -------------------------------------------- |
| A-N01 | Remove initialization anchor                               | Missing binding initialization authority     |
| A-N02 | Move anchor to ordinary `GetLocal`                         | Invalid anchor instruction                   |
| A-N03 | Change binding ordinal                                     | Incorrect semantic binding                   |
| A-N04 | Change producer ordinal                                    | Incorrect checked producer                   |
| A-N05 | Initialize from an unrelated value                         | Invalid producer fact                        |
| A-N06 | Initialize a previously occupied slot                      | Not freshly reserved                         |
| A-N07 | Branch directly into initialization, bypassing reservation | Freshness not established                    |
| A-N08 | Initialize the same binding through duplicate anchor       | Duplicate authority                          |
| A-N09 | Overwrite initialized binding                              | Correlation lost                             |
| A-N10 | Read wrong physical slot                                   | Incorrect binding fact                       |
| A-N11 | Swap final operands                                        | Incorrect ordered operand authority          |
| A-N12 | Release witness before final use                           | Missing live case                            |
| A-N13 | Use producer from different match arm                      | Incorrect case subject                       |
| A-N14 | Use producer carrying different constructor parameter      | Incorrect parameter identity                 |
| A-N15 | Merge different producers at CFG join                      | Conflicting provenance                       |
| A-N16 | Cross unsupported closure boundary                         | Foreign callable authority                   |
| A-N17 | Attach orphan portable binding row                         | Outside certificate dependency closure       |
| A-N18 | Encode V52-only evidence under V51                         | Unsupported semantic representation          |
| A-N19 | Encode V32-only anchor under V31                           | Unsupported executable representation        |
| A-N20 | Decode new anchor discriminator under V31                  | Invalid version-specific wire representation |

For hostile cases involving executable instructions, ensure the malformed prototype otherwise passes ordinary structural and stack preflight where practical. A failure at an unrelated earlier gate does not demonstrate that the new provenance check works.

# **11. Workstream B — receiver and callable specialization invariant violation**

## **11.1. Current incident**

The formal-image admission matrix encounters:

```
RelationInvariantViolation

receiver and callable specialization disagree
on an owner binding
```

Two owning callables were observed in the supplied investigation:

```
universe.collection.bytes::BufferedWriter.drainFrom(_,_)
```

and:

```
universe.collection.bytes::BytesWriter.write(_)
```

The controlled comparison established that the classifier correction in `expression.rs` is not necessary for this class of failure to occur under the tested configuration.

It did not establish that the issue existed on the clean predecessor commit.

It also did not establish that both failing owning callables have the same target invocation or conflicting parameter.

## **11.2. Exact invariant emitter**

I located the relevant implementation at [`telos-semantic/src/checker/call.rs:5595–5700`](https://github.com/telos-lang/telos/blob/3e4e8a7d6/telos-semantic/src/checker/call.rs?utm_source=chatgpt.com#L5595-L5700), `finalize_owner_call_specialization`.

The method begins by identifying the selected callable and its declaring generic owner.

It then takes a previously inferred callable specialization:

```
let existing = ctx.take_call_specialization(expression);
```

And constructs the initial binding map:

```
let mut bindings = existing
    .map(|specialization| {
        specialization.bindings
            .into_vec()
            .into_iter()
            .collect::<BTreeMap<_, _>>()
    })
    .unwrap_or_default();
```

For each declaration-owned generic parameter, it retrieves the binding from the selected receiver specialization:

```
let Some(argument) = target
    .specialization
    .as_ref()
    .and_then(|dispatch| {
        dispatch.environment.argument(parameter)
    })
else {
    // Missing owner binding incident.
    return;
};
```

The invariant failure is raised here:

```
if bindings
    .insert(parameter, argument)
    .is_some_and(|previous| previous != argument)
{
    ctx.publish_analysis_incident(
        "receiver and callable specialization disagree on an owner binding"
    );

    return;
}
```

This is not a VM dispatch failure.

It is a semantic inconsistency encountered when combining two sources of generic specialization information.

## **11.3. The invariant being enforced is correct**

Let:

- \\(\sigma_c\\) be the existing callable specialization.
- \\(\sigma_r\\) be the receiver-derived declaration specialization.
- \\(p\\) be a declaration-owned generic parameter.

The required merge invariant is:

\\[ p\in\operatorname{dom}(\sigma_c) \cap\operatorname{dom}(\sigma_r) \Rightarrow \sigma_c(p)=\sigma_r(p) \\]

An overlap is valid only when both sides establish the same argument for the same owner-qualified parameter.

A conflict is meaningful.

Do not resolve it by preferring one map, overwriting the first binding, or discarding all declaration-owned parameters from callable specialization.

Such changes could convert a detected semantic inconsistency into incorrectly specialized executable code.

## **11.4. First required investigation: establish a clean baseline**

Before changing semantic inference, run the formal-image regression against the untouched predecessor `868e44498` in an isolated worktree.

Use equivalent compiler configuration, dependencies, package sources, and test selection.

Compare three configurations:

| Configuration                               | Purpose                                                |
| ------------------------------------------- | ------------------------------------------------------ |
| Clean `868e44498`                           | Determine whether incident predates the recent changes |
| Clean `3e4e8a7d6`                           | Establish current committed behavior                   |
| Current implementation branch after Stage A | Detect any changes attributable to new provenance work |

The first two configurations are especially important.

The earlier controlled comparison restored only one source file. It was not an uncontaminated predecessor baseline.

## **11.5. Capture the exact conflicting semantic arguments**

Replace temporary ad hoc diagnostic output with a focused local diagnostic around the conflict site.

For example:

```
if let Some(previous) = bindings.insert(parameter, argument) {
    if previous != argument {
        eprintln!(
            "[OWNER_SPECIALIZATION_CONFLICT]
             expression={expression:?}
             call_range={call_range:?}
             callable={callable:?}
             owner={owner_id:?}
             parameter={parameter:?}
             existing={previous:?}
             receiver={argument:?}"
        );

        ctx.publish_analysis_incident(
            "receiver and callable specialization disagree on an owner binding"
        );

        return;
    }
}
```

This is an instrumentation sketch. Include the owning callable from the existing `CheckingContext` API.

Capture at least:

| Field                            | Why it matters                                      |
| -------------------------------- | --------------------------------------------------- |
| Owning callable                  | Establish where inference occurs                    |
| Selected target callable         | Establish which method is specialized               |
| Exact expression and range       | Locate the source operation                         |
| Stable parameter owner and index | Distinguish declaration, impl, and callable binders |
| Existing specialization argument | Identify solver-derived result                      |
| Receiver specialization argument | Identify dispatch-derived result                    |
| Static argument category         | Distinguish type, value, kind, or pack arguments    |
| Canonical type representation    | Identify normalization discrepancies                |
| Selected implementation owner    | Detect wrong impl substitution                      |
| Receiver type and applied form   | Establish source of receiver evidence               |

Do not settle for formatted types alone. Distinct owner-qualified generic parameters can share the same display name.

## **11.6. Diagnose according to the actual conflict class**

Once the two arguments have been captured, classify the discrepancy.

### **Owner-specialization diagnosis**

**Equivalent arguments, different representation**

Investigate canonical normalization and substitution boundaries.

**Different parameter owners**

Investigate declaration/impl/callable identity relocation or substitution.

**Same owner, incompatible concrete arguments**

Investigate inference constraints and receiver-derived seeds.

**Open parameter versus substituted parameter**

Investigate incomplete or incorrectly ordered substitution.

**Different static argument categories**

Investigate value-classifier and kind-domain handling.

### **Candidate A — equivalent arguments are represented differently**

The two arguments might be semantically equivalent but not normalized to the same canonical representation.

If demonstrated, normalize them at the point where they enter the specialization product.

Do not add a permissive equivalence fallback only at the final merge unless the canonicalization contract specifically requires that.

The preferred invariant is that two successful specialization paths publish canonical arguments before comparison.

### **Candidate B — incomplete receiver substitution**

The callable inference path may preserve an open owner parameter while dispatch has already specialized that parameter.

For example:

```
Callable inference:
    Owner::T → Impl::T

Receiver specialization:
    Owner::T → Int
```

This can arise when a substitution is applied in one domain but not composed through another.

If observed, correct the substitution composition where callable inference is seeded from the receiver environment.

Do not replace every open argument with the receiver argument indiscriminately. An open argument may belong to a different legitimate generic domain.

### **Candidate C — conflicting owner constraints**

The generic inference process may be solving a receiver-owned parameter as if it were an independently inferable callable parameter.

If demonstrated, the receiver's established owner binding should constrain the solver rather than be rediscovered from method arguments.

The distinction is:

```
Receiver-owned parameter:
    Fixed by selected receiver specialization.

Callable-owned parameter:
    Inferred from application arguments and expected result.

Impl-owned parameter:
    Derived from checked implementation-head matching.
```

These domains must not collapse into one unconstrained substitution map.

### **Candidate D — incorrectly mapped implementation binder**

A selected method could inherit an impl-owned parameter whose mapping to the nominal declaration owner is incomplete or incorrectly applied.

Inspect:

```
bind_impl_parameters_to_owner(
    ctx,
    target,
    &owner,
    &mut obligation_bindings,
);
```

The current implementation explicitly keeps impl bindings in the obligation environment while publishing declaration and callable domains.

That separation is architecturally appropriate. Verify that the earlier inference stages respect it.

## **11.7. Secondary static finding: specialization is removed before some early returns**

There is another implementation detail worth auditing.

`finalize_owner_call_specialization` takes the existing specialization at line 5641:

```
let existing = ctx.take_call_specialization(expression);
```

It then has several possible early-return paths, including recorded call status, missing receiver binding, incompatible argument category, binding conflict, and failed conformance discharge.

This can result in the previously published specialization no longer being available.

That may be intentional transactional invalidation when the complete specialization cannot be certified.

However, verify that every early-return path produces the intended expression status and does not leave a seemingly executable invocation without required specialization metadata.

Do not automatically restore the earlier partial specialization. That could publish an incomplete or invalid invocation.

The appropriate implementation depends on the existing semantic publication transaction contract.

## **11.8. Required incident resolution evidence**

Workstream B can be marked resolved only when all of the following are established:

| Requirement                                        | Evidence                  |
| -------------------------------------------------- | ------------------------- |
| Exact conflicting arguments identified             | Focused diagnostic        |
| First incorrect specialization producer identified | Source trace              |
| Root-cause implementation corrected                | Targeted code change      |
| Valid overlapping bindings merge successfully      | Regression                |
| Genuine conflicting bindings remain rejected       | Negative regression       |
| Canonical semantic export succeeds                 | Focused formal-image test |
| Formal admission assertions actually execute       | Test evidence             |

Until then, the incident remains Class C.

# **12. Workstream C — audit and verify the existing corrections**

## **12.1. Permission issuance correction**

The latest commit modifies the parameter-expression branch in `checker/expression.rs` to recognize:

```
TypeData::Parameter(parameter) =>
    ctx.store.type_parameter(*parameter).value_classifier
```

The resulting expression knowledge uses the value classifier when one exists.

This addresses the specific semantic defect identified in the previous audit.

It also preserves the parameter denotation used for runtime reification.

The new semantic regression is:

```
value_classified_parameter_is_checked_as_its_classifier_in_module_call
```

Run:

```
RUSTFLAGS='' cargo test \
  -p telos-semantic \
  --test semantic \
  value_classified_parameter_is_checked_as_its_classifier_in_module_call \
  -- --nocapture
```

Then verify both permission-related `ecom` tests.

### **Remaining architecture concern**

The previous audit identified the module-function projection status gate as a separate architectural concern.

The latest commit corrects the specific value-classifier defect, but does not change that projection gate.

If the corrected `P` expression makes `permits` ready and both permission tests pass, the broader projection redesign is not a prerequisite for this remediation.

Record it separately rather than expanding the current patch scope unnecessarily.

If either permission test still emits an implicit receiver send, return to the exact module invocation projection diagnosis.

## **12.2. Trait requirement metadata-pool remapping**

The latest commit adds:

```
fn remap_trait_requirement_invocation(
    spec: &mut TraitRequirementInvocationSpec,
    pool_id: MetadataPoolId,
) {
    if let Some(recipe) = &mut spec.call_environment_recipe {
        remap_call_environment_recipe(recipe, pool_id);
    }
}
```

It then applies the remapping to additional lowering products:

| Product                                 | Remapping added |
| --------------------------------------- | --------------- |
| Ordinary trait requirement invocation   | Yes             |
| Case-local trait requirement invocation | Yes             |
| Requirement-based iteration             | Yes             |
| Assumed callable family                 | Yes             |
| Pattern-assumed family invocation       | Yes             |

This is a legitimate correction. Runtime type recipes containing metadata references must use the installed module's metadata pool.

The previous implementation did not uniformly remap these requirement invocation paths.

The committed regression is:

```
trait_requirement_call_environment_uses_the_installed_module_pool
```

Run:

```
RUSTFLAGS='' cargo test \
  -p telos-core \
  --lib \
  trait_requirement_call_environment_uses_the_installed_module_pool \
  -- --nocapture
```

### **Additional verification gap**

The new regression directly tests the ordinary `trait_requirement_invocations` map.

The commit also changes several other remapping branches.

Add focused coverage for requirement-based iteration and assumed callable families if equivalent tests do not already exist. At minimum, verify that their nested recipes are relocated using the same mapping function.

Avoid refactoring the entire metadata-pool relocation architecture during this task.

## **12.3. Generated-property diagnostics**

The latest `generated_properties.telos` now contains:

```
fn requireGeneratedSuccess(_ result: PropertyResult<Int>) -> Unit
```

It distinguishes all five result variants and verifies both:

```
expectEqual(statistics.validExamples, 100)
expectEqual(statistics.discardedExamples, 0)
```

Three new diagnostic tests were also added:

| Test                             | Purpose                                                               |
| -------------------------------- | --------------------------------------------------------------------- |
| `stockRoundTripBoundaries`       | Execute stock invariant without Hypothesis                            |
| `signedFiscalRoundingBoundaries` | Execute exact half-even rounding values                               |
| `generatedIntegerExecution`      | Exercise shared generation pipeline with unconditional true predicate |

These are appropriate changes.

Execute them before the two original generated properties.

**Focused property verification**

0/5 verified

stockRoundTripBoundaries

signedFiscalRoundingBoundaries

generatedIntegerExecution

generatedStockRoundTrips

generatedSignedFiscalRounding

If the unconditional true property fails, the new assertion messages should reveal the actual generation or execution defect.

If all three diagnostic tests pass but an original generated property fails, the reported counterexample or runtime error should provide a much narrower investigation target.

The metadata-pool correction may already address the shared runtime problem. That remains to be demonstrated.

No further Hypothesis implementation changes are currently justified without the newly exposed result payloads.

# **13. Recommended implementation sequence**

The remaining work should be divided into small implementation checkpoints rather than one large unverified patch.

| Order | Checkpoint                | Implementation                                      | Acceptance gate                  |
| ----- | ------------------------- | --------------------------------------------------- | -------------------------------- |
| 0     | Baseline                  | Reconcile checkout and remote HEAD                  | Exact revision established       |
| 1     | Existing corrections      | Verify permission, materialization, property probes | Focused evidence collected       |
| 2     | Semantic producer context | Certify eligible immutable initializers             | Producer transfers published     |
| 3     | Binding provenance        | Publish binding relation and consume it             | All semantic regressions pass    |
| 4     | Semantic portability      | Export/import V52 rows and closure validation       | Source-free round trip           |
| 5     | Compiler anchoring        | Independent producers and initialization anchors    | Correct emitted sequence         |
| 6     | Executable portability    | V32 wire and capture integration                    | Compatible round trip            |
| 7     | Admission proof           | Freshness, binding facts, reads and joins           | Positive and hostile cases pass  |
| 8     | Formal incident           | Diagnose and repair conflicting specialization      | Formal export succeeds           |
| 9     | Sorting execution         | Original source, no inlining workaround             | All three sorting tests pass     |
| 10    | Catalog                   | Complete selected debug run                         | Zero failures                    |
| 11    | Release                   | Matched-release certification                       | Zero failures under release lane |

Workstream B can proceed alongside the semantic and artifact implementation if a separate implementer is available.

The important dependency is that the formal-image incident must be resolved before claiming complete admission verification.

### **Implementation dependency graph**

# **14. Exact verification gates**

## **Gate 1 — compile the affected Rust components**

```
cargo check \
  -p telos-semantic \
  -p telos-compiler-artifact \
  -p telos-core
```

Compile at each implementation checkpoint. Do not wait until all three crates and both wire formats have been changed.

## **Gate 2 — semantic regressions**

```
RUSTFLAGS='' cargo test \
  -p telos-semantic \
  --test semantic \
  case_call_result \
  -- --nocapture
```

Also run the existing `case_call_transfer` tests to ensure immediate operand behavior remains intact.

The new immutable binding profile must not regress existing existential escape protection.

## **Gate 3 — portable semantic and executable tests**

Run the affected compiler-artifact integration tests, including:

```
semantic_world_callable_analysis_test
```

And the relevant V51/V52 and V31/V32 wire compatibility tests.

Verify semantic export, source-free import, deterministic serialization, rejection of unsupported older schemas, and relocated binding identities.

## **Gate 4 — core provenance suite**

```
RUSTFLAGS='' cargo test \
  -p telos-core \
  --lib \
  case_provenance \
  -- --nocapture
```

The existing result of 12 passes and one failure is insufficient.

All original tests and new initialization-specific hostile tests must pass.

The formal-image test must reach its actual admission assertions rather than fail during prerequisite semantic export.

## **Gate 5 — original Ecom sorting implementation**

Run, in this order:

1. `typedSortUsesFieldSpecificOrderingEvidence`
2. `multiKeySortUsesLaterKeyWhenEarlierKeyIsEqual`
3. `fullQueryFiltersSortsProjectsAndLimits`

Verify that `query.telos` retains its original form:

```
let leftValue = read(field, from: left)
let rightValue = read(field, from: right)

let ordering = leftValue <=> rightValue
```

The emitted comparator must use:

```
InvokeCaseTraitRequirement
```

The successful inlining discriminator must not become a permanent source workaround.

## **Gate 6 — full selected debug catalog**

With three new tests and the previously observed 87-entry catalog, the expected selected count is 84 if the original three filtered entries remain filtered.

That count must be confirmed against the actual test-selection configuration.

Expected outcome under the unchanged filtering assumptions:

```
running test target `lib`
  plan: 84 of 87 catalog entries selected

  lib: 84 passed, 0 failed, 0 skipped, 3 filtered out
```

This is a projected acceptance target, not a verified result.

## **Gate 7 — matched-release lane**

Rebuild all required components and package artifacts using matching release configurations.

Run the application test lane through the supported release toolchain.

Do not use debug success to claim that release artifact construction, loading, and execution have been certified.

# **15. Definition of done**

Acceptance checklist

# **0 / 19**

&#x20;Copy checklist

**Semantic correctness**

One immutable result binding regression passes

Two immutable result bindings regression passes

Mutable overwrite remains unauthorized

Branch-local rigid escape protection remains intact

**Portable representation**

Semantic-world V52 implemented

Executable schema V32 implemented

Source-free export/import preserves binding provenance

Older schemas reject unsupported new evidence

**Executable admission**

Original producers have authenticated call anchors

SetLocal initialization anchors authenticate fresh bindings

Consumers require exact binding and producer identity

Hostile CFG, overwrite, reuse and forgery tests pass

Package and formal-image admission both pass

**Application verification**

Owner-specialization incident resolved

Permission-related tests pass

All three sorting tests pass without source workaround

Generated properties pass all 100 examples

Selected debug catalog has zero failures

Matched-release certification passes

# **16. Final implementation assessment**

## **Confirmed remaining work**

The immutable-binding extension is not a small change to `case_trait_requirement`. It is a coordinated extension of the existing semantic evidence system across the following layers:

| Layer                  | Remaining implementation                               |
| ---------------------- | ------------------------------------------------------ |
| Semantic analysis      | Producer eligibility and binding relation              |
| Semantic publication   | Scoped authority and durable callable analysis         |
| Semantic portability   | V52 rows, dependency closure, export and import        |
| Lowering               | Independent producer and initialization specifications |
| Compiler               | Authenticated initialization and consumer anchors      |
| Executable portability | V32 anchor representation                              |
| Artifact admission     | Reservation and initialized-binding abstract facts     |
| Runtime                | Reuse existing instruction and checked-call activation |

This is the correct implementation boundary. It is broader than a checker-only repair but much narrower than redesigning Telos's trait dispatch system.

## **Recommended architectural decisions**

Preserve the existing exact-call profile, stable parameter identities, callee return-integrity enforcement, constructor-local witness semantics, and shared package/formal admission proof.

Introduce the authenticated initialization anchor, semantic-world V52, and executable schema V32. Keep the current bytecode ABI.

Implement only the immutable single-name binding profile necessary to unblock `ecom`. Treat broader provenance capabilities as separate extensions.

## **Remaining uncertainty**

The receiver-specialization incident has been traced to its exact semantic merge invariant. Its underlying conflicting arguments have not yet been observed, so an exact corrective implementation cannot responsibly be selected.

The permission and generated-property corrections are now committed, but their current runtime results remain unverified.

## **Delivery status and limitations**

This audit was performed against remote HEAD `3e4e8a7d6`, not the stale `868e44498` recorded in the supplied local handoff.

I inspected the current implementation, the intervening commit, semantic export/import paths, compiler binding initialization, executable schema definitions, and abstract provenance validation. No repository files were modified, and no tests or compilation were executed during this audit.

The proposed structures and code fragments are implementation specifications, not compiled code.

**The immediate next implementation task is Stage A1–A2: make immutable initializer calls produce certified local results, publish the exact binding-to-producer relation, and pass the three existing semantic regressions.** After that, proceed through V52 semantic portability, compiler initialization anchoring, V32 executable portability, and authenticated admission in the specified order.