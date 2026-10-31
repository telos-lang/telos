# F02 — Final Unresolved-Name Authority Boundary

**Status:** IN_PROGRESS
**Program:** Static callable execution completion  
**Baseline repository:** `telos-lang/telos`  
**Baseline revision:** `354308559e4d3d8172521390ffa5b782093fad18`  
**Primary subsystem:** `telos-semantic` semantic completion/publication  
**Depends on:** existing name resolution, causal-invalidity, flow/suppression, semantic-world publication  
**Blocks:** reliable S02/S03 executable call authority; portable static body publication; source-free executable semantic authority

---

## 1. Objective

Define and enforce the final boundary at which a provisional unresolved lexical name stops being a valid semantic intermediate state and becomes a publication failure.

The existing checker is allowed to represent:

```rust
UnknownReason::UnresolvedName(...)
```

during provisional analysis.

F02 must preserve that flexibility.

F02 does **not** make every unresolved name an immediate hard failure. It establishes the stronger invariant:

> No semantically required unresolved lexical name may survive into a callable/body that is published as complete executable, static-ready, or artifact-exportable authority.

The work must distinguish:

```text
provisional unknown
symbolic generic/static computation
suppressed/unreachable invalidity
dynamic boundary
final unresolved lexical dependency
```

and reject only the last category at the final authority boundary.

---

# 2. Why F02 is required

## 2.1 The semantic checker intentionally permits provisional unknowns

Current expression checking can create values equivalent to:

```rust
TypedExpression::unknown(
    UnknownReason::UnresolvedName(...)
)
```

This is useful and must remain useful for:

```text
incremental refinement
multi-stage import resolution
open generic checking
causal error suppression
editor/tooling partial snapshots
analysis under query cancellation/budgets
```

Therefore the fix cannot be:

```text
Unknown(UnresolvedName) => immediately Invalid everywhere
```

Such a change would collapse Telos's result-representation model.

## 2.2 Expression status and type knowledge are separate

The artifact model serializes expression status independently from expression knowledge.

Current wire status includes:

```text
Complete / Partial / Blocked / Cancelled / BudgetExceeded
```

for callable analysis, and expression rows include statuses such as:

```text
Ready
Invalid
Suppressed
Blocked
DynamicBoundary
Cancelled
BudgetExceeded
```

while type knowledge/unknown reasons are transported separately.

That separation is desirable, but it means a validation step must explicitly prevent the semantically invalid combination:

```text
final executable authority
+
required expression status Ready
+
TypeKnowledge::Unknown(UnresolvedName)
```

if such a combination is otherwise representable.

## 2.3 Source-free snapshot completion must not legalize incomplete lexical authority

`telos-semantic/src/canonical_image.rs` can reconstruct source-free snapshots and, when the artifact is complete, promote snapshot status to complete.

F02 must guarantee that this operation cannot turn a semantically incomplete callable into complete authority merely because its container tables are populated.

Artifact structural completeness and lexical semantic completeness are distinct.

---

# 3. Normative and architectural owners

F02 implements existing language/semantic architecture rather than defining a new name resolver.

Primary owners:

- ordinary Telos name/binding resolution;
- `ExpressionAnalysis` and callable analysis;
- causal invalidity / suppression;
- callable semantic completion status;
- canonical semantic-world publication;
- C00 exact checked-call authority.

F02 is specifically a **finalization/publication** work package.

It does not own:

```text
parser identifier syntax
lexical scope construction
import path grammar
generic inference
static residualization
conditional applicability
artifact body schema
```

---

# 4. Core semantic distinction

F02 must explicitly define three layers.

## 4.1 Provisional analysis

A query may legitimately contain:

```text
Unknown(UnresolvedName)
```

while:

```text
imports are still being refined
dependencies are unavailable
a query is partial
an editor snapshot is incomplete
a root diagnostic suppresses dependents
```

No new final diagnostic is required merely because such a provisional row exists.

## 4.2 Final semantic authority

A callable/body becomes final authority only when the compiler claims that it may be consumed as a complete semantic basis for:

```text
executable lowering
checked-call publication
static lowering
artifact export
source-free reconstruction
```

At this boundary, required lexical references must be complete.

## 4.3 Artifact integrity

An artifact may fail for two different reasons:

```text
source program had an unresolved required name
artifact is structurally corrupt/missing referenced authority
```

These must remain distinct.

A source unresolved-name error should use the ordinary language diagnostic and source provenance when available.

A malformed/dangling artifact reference is an artifact validation/integrity failure, not a synthetic source unresolved-name error.

---

# 5. Required invariant

Introduce one named invariant, used in code comments/tests:

**F02-FINAL-NAME-AUTHORITY**

> A callable or static body published as complete executable authority contains no semantically required expression whose lexical binding remains `UnknownReason::UnresolvedName`.

Corollaries:

1. a provisional callable may contain unresolved lexical names;
2. an invalid/suppressed dependent expression does not need a second unresolved-name diagnostic if its root cause is already owned elsewhere;
3. a provably unreachable/suppressed expression must not make an otherwise valid body unpublishable merely because its text contains an unresolved name;
4. a generic symbolic fact is not an unresolved lexical name;
5. a dynamic boundary is not an unresolved lexical name;
6. final source-free authority must satisfy the same invariant as source-full authority.

---

# 6. Required finalization API

F02 should introduce a reusable semantic finalization validator rather than duplicating checks at each consumer.

Conceptually:

```rust
pub fn validate_executable_semantic_authority(
    analysis: &CallableAnalysis,
    required_expressions: &RequiredExpressionSet,
) -> Result<(), ExecutableAuthorityViolation>
```

with a violation such as:

```rust
pub enum ExecutableAuthorityViolation {
    UnresolvedRequiredName {
        expression: ExpressionId,
        name: Box<str>,
        source: Option<SemanticSourceSpan>,
    },
}
```

The concrete API may differ, but it must satisfy the following.

### 6.1 It consumes semantic products; it does not re-run name resolution

The validator reads:

```text
ExpressionAnalysis
expression status
TypeKnowledge / UnknownReason
causal invalidity/suppression
existing flow/reachability authority
```

It must not resolve identifiers again from source syntax.

### 6.2 It validates only expressions required by final authority

Do not scan every source AST expression and reject any unresolved spelling.

The required-expression set must derive from existing semantic control-flow/body products.

The validator may treat expression states as:

```text
required + Ready + UnresolvedName
    -> violation

required + another incomplete terminal
    -> owned by that terminal's existing finalization policy

Suppressed / causally invalid dependent
    -> not a second F02 root violation

provably unreachable under existing canonical analysis
    -> not required solely because syntax exists
```

F02 must not invent a second reachability engine.

### 6.3 It is reusable at multiple publication points

The same invariant should be consumable by:

```text
callable completion
static body publication
artifact export
source-free semantic reconstruction validation
```

Do not implement four subtly different unresolved-name policies.

---

# 7. Reachability, invalidity, and suppression

This is the most important correctness detail in F02.

## 7.1 A syntactic expression is not automatically a required executable expression

Example shape:

```telos
if false {
    missingName
}
```

If the canonical semantic/flow system already proves the branch unreachable and suppresses its dependent semantic products, F02 must honor that result.

F02 must not add a naive AST sweep that turns intentionally suppressed unreachable content into a new publication error.

## 7.2 Causal invalidity remains authoritative

If:

```text
expression A owns root diagnostic
expression B is invalid only because A failed
```

F02 must not report a second unresolved-name failure for B unless B independently contains a required unresolved lexical dependency.

The final validator should use existing causal-invalidity/suppression information.

## 7.3 Ready is not sufficient by itself

A row marked `Ready` can only be final executable authority if all knowledge that the execution path requires is semantically usable.

Therefore F02 must specifically detect:

```text
Ready + Unknown(UnresolvedName)
```

for required expressions.

It should not redefine all other unknown states in this work package.

---

# 8. Final authority boundaries to patch

F02 must audit and cover the following boundaries.

## 8.1 Callable analysis completion

Where a callable analysis changes from partial/provisional to complete, validate F02-FINAL-NAME-AUTHORITY.

A callable must not advertise a complete executable semantic body while a required lexical binding remains unresolved.

## 8.2 Checked-call authority publication

When per-expression analysis publishes an exact call target as final authority, its callee/receiver/argument name dependencies must already satisfy ordinary name resolution.

F02 does not add call selection logic. It ensures the body containing that authority is lexically complete.

## 8.3 Static checked-body publication

Before a body is accepted as a static program candidate, validate the same final lexical authority.

Static lowering must never "repair" an unresolved name by:

```text
guessing a static binding
reading a runtime global
looking through source text
```

## 8.4 Semantic artifact export

Before serializing complete callable analysis/body authority, assert the final-name invariant.

Do not export a callable as complete and leave the importer to discover unresolved lexical holes.

## 8.5 Source-free artifact import/reconstruction

A structurally valid artifact that claims complete callable authority must also satisfy the imported semantic equivalent of F02-FINAL-NAME-AUTHORITY.

Imported records must not be promoted from partial to complete solely because source is absent.

If the artifact contains a dangling stable identity, that is an artifact integrity error, not `UnresolvedName`.

---

# 9. Required expression classification

F02 must write down, in code/tests, a classification equivalent to:

| Expression state | `Unknown(UnresolvedName)` present | Final authority |
|---|---:|---|
| required, `Ready` | yes | reject |
| required, `Invalid` with unresolved name as root cause | yes | existing root-cause diagnostic owns failure; no additional F02 diagnostic |
| required, `Suppressed` due another root | yes | do not duplicate root; callable already not clean for the owning reason |
| provably unreachable/suppressed | yes | do not create F02 failure solely from syntax |
| partial callable | yes | allowed provisionally |
| complete tooling-only snapshot that is not executable authority | implementation-specific; must not be mistaken for executable completeness |
| generic symbolic/underconstrained fact, no lexical miss | no | outside F02 |
| dynamic boundary, no lexical miss | no | outside F02 |
| final artifact with dangling stable ref | not a lexical unknown | artifact validation failure |

The exact internal status names may differ from the table. The semantic distinctions must not.

---

# 10. Imported refinement is the key positive case

F02 must prove that the finalization point is late enough.

Required scenario:

```text
Phase 1:
    consumer expression refers to provider name
    dependency/import authority not yet available
    semantic query may be provisional

Phase 2:
    provider/dependency authority arrives
    import binding resolves to canonical provider identity

Phase 3:
    consumer callable finalizes
    no unresolved-name violation remains
```

An implementation that diagnoses in Phase 1 and prevents Phase 2 is incorrect.

The plan therefore requires both:

```text
provisional unresolved -> later resolved -> publication succeeds
provisional unresolved -> never resolved -> publication fails
```

in cold and incremental forms.

---

# 11. Implementation tasks

## F02.T0 — Lock current behavior with tests

Before production changes, add tests for:

1. reachable missing local name;
2. reachable missing imported name;
3. provisional missing import that later resolves;
4. suppressed/unreachable missing name;
5. causally suppressed dependent expression;
6. source-free imported callable authority.

The first two should demonstrate the current publication gap if one is observable.

## F02.T1 — Inventory every `UnresolvedName` producer

Search for:

```text
UnknownReason::UnresolvedName
TypedExpression::unknown
name lookup fallback
import resolution fallback
```

Classify each producer:

```text
provisional lexical miss
final source diagnostic
tooling-only unknown
artifact reconstruction issue
```

F02 must not globally reinterpret the enum based on one producer.

## F02.T2 — Define required-expression authority

Identify the existing semantic product that says which expression rows belong to the executable/final body.

Reuse:

```text
flow graph
suppression
causal invalidity
body ownership
```

as available.

If the current API does not expose the required-expression set cleanly, add a narrow projection from the existing canonical analysis.

Do not add an AST reachability walk.

## F02.T3 — Implement final executable-authority validator

Add one reusable validator that can detect unresolved required names.

The validator should return structured violations so callers can:

```text
emit a source diagnostic
mark analysis incomplete
reject artifact publication
```

without parsing diagnostic strings.

## F02.T4 — Integrate callable completion

At the point where a callable is published as complete executable analysis:

```text
run F02 validator
```

If unresolved required names remain:

```text
do not publish complete executable authority
preserve/emit the ordinary unresolved-name failure
```

The implementation must not mark the callable complete and rely on downstream lowering to fail.

## F02.T5 — Integrate static-body entry

Before S03/S04 static lowering consumes a callable body as checked authority, enforce the final-name invariant.

This integration should be a thin assertion/call into the same validator, not a separate name-resolution pass.

## F02.T6 — Integrate semantic artifact export

When exporting complete callable analyses/definitions used for executable authority, reject a callable that violates F02.

The error path should retain source provenance where available.

Do not serialize a partial callable as complete to satisfy artifact referential checks.

## F02.T7 — Integrate source-free import validation

When reconstructing a complete semantic snapshot from `.telosc`:

1. validate artifact structural references;
2. reconstruct semantic rows;
3. enforce that records claiming complete executable authority do not encode unresolved required lexical authority.

A dangling stable reference is still an artifact integrity error.

## F02.T8 — Cold/incremental parity

Add incremental tests where an imported name transitions:

```text
unresolved -> resolved
resolved -> removed/unresolved
```

and verify final publication matches a cold rebuild in both directions.

## F02.T9 — Document finalization ownership

Add comments/implementation docs at the finalization API and each boundary stating:

```text
ordinary resolver owns lookup
F02 owns final executable completeness
```

This is required to prevent later static/artifact subsystems from adding their own lookup fallback.

---

# 12. Diagnostic ownership

The live diagnostic catalog has no canonical diagnostic for an unresolved value
name. F02 adds `DiagnosticCode::NameUnresolved` with stable code
`name.unresolved` and uses it as the ordinary name-resolution diagnostic at
finalization. Lookup remains resolver-owned: a lexical miss stays provisional
and diagnostic-free until a required completed publication boundary.

The checker records lexical misses at the lookup producer. The finalizer must
not infer lexical provenance from every `UnknownReason::UnresolvedName` row;
synthetic sentinels and other unresolved constructs retain their existing
diagnostic ownership. As §6.2 specifies, blocked, cancelled, suppressed, and
other incomplete terminals remain under their existing finalization policy.
F02 does not add an outer-query diagnostic for a body that never produces
complete executable authority.

Requirements:

1. a required `Ready + Unknown(UnresolvedName)` expression that reaches complete-authority finalization reports `name.unresolved` at its recorded use site;
2. the primary source range is the unresolved use site;
3. invalid, suppressed, blocked, cancelled, and incomplete terminals retain their existing cause and diagnostic ownership; F02 does not promote them or add a duplicate name diagnostic;
4. artifact corruption reports an artifact integrity/validation error;
5. F02 does not invent `static.unresolved-name` for the same source error;
6. F02 does not invent a new generic "semantic publication failed" diagnostic when the root lexical cause is known.

The finalization validator may use an internal structured error type; user-visible diagnostics remain owned by the canonical language diagnostic layer.

---

# 13. Artifact representation constraints

No new unresolved-name wire representation is required.

Artifacts should transport:

```text
complete valid semantic authority
or
explicitly partial/non-executable products where the existing schema permits them
```

They must not transport:

```text
complete executable callable
+
required unresolved lexical name
```

F02 should prefer rejecting invalid export over adding a special wire marker for an impossible complete state.

If compatibility readers can load older artifacts that contain such a state, the importer must fail closed rather than silently promoting it to complete.

---

# 14. Incremental and query requirements

The finalization query must depend on semantic name-resolution inputs, not source ranges.

Changing:

```text
provider export appears/disappears
import binding target changes
local declaration appears/disappears
```

must invalidate affected final authority.

Changing only:

```text
source whitespace
equivalent source range layout
unrelated unreachable source
```

must not invalidate executable authority except where existing source/body fingerprints intentionally do so.

Cold and warm builds must agree on:

```text
whether callable is finalizable
exact unresolved root diagnostic
exact canonical resolved binding when successful
```

---

# 15. Prohibited fixes

1. **Turn every `Unknown(UnresolvedName)` into immediate `Invalid`.**
2. **Sweep the AST for unknown identifier spellings at artifact export time.**
3. **Reject provably unreachable/suppressed expressions merely because text contains a missing name.**
4. **Treat generic underconstraint as lexical unresolved name.**
5. **Treat dynamic boundary as lexical unresolved name.**
6. **Let static lowering resolve the identifier again.**
7. **Let artifact import resolve a missing stable reference from provider source.**
8. **Promote partial source-free analysis to complete without semantic validation.**
9. **Convert dangling artifact references into source unresolved-name diagnostics.**
10. **Duplicate root errors on every dependent expression.**

---

# 16. File-level implementation map

## Primary semantic owners

### `telos-semantic/src/checker/expression.rs`

- inventory `UnknownReason::UnresolvedName` production;
- preserve provisional semantics.

### `telos-semantic/src/checker/analysis.rs`

- host or expose the canonical final-authority projection if this is the correct layer;
- provide required expression/status/knowledge access without re-resolution.

### callable/body semantic completion path

Audit the code that changes a callable analysis from partial to complete and integrate the validator there.

### `telos-semantic/src/snapshot.rs`
### `telos-semantic/src/canonical_image.rs`

- ensure snapshot completeness does not bypass callable lexical completeness;
- source-free completion must preserve the same invariant.

## Artifact publication

### `telos-semantic/src/artifact/export.rs`

- reject export of invalid complete executable authority.

### `telos-compiler-artifact/src/semantic/world.rs`

- validators should reject impossible complete semantic-world combinations if they are representable at the wire layer;
- avoid unnecessary schema change.

## Import/reconstruction audit

Relevant semantic artifact import modules that reconstruct callable analyses and module binding authority.

The importer should distinguish:

```text
semantic unresolved source program
artifact referential corruption
```

---

# 17. Required test matrix

| Test | Required result |
|---|---|
| reachable missing local | ordinary unresolved-name failure; no complete executable authority |
| reachable missing imported name | same |
| import initially unresolved then resolved | final publication succeeds |
| resolved import removed incrementally | final publication fails; cold result agrees |
| impossible branch contains missing name | preserve existing suppression/reachability semantics |
| required derived expression also carries unresolved-name knowledge | one `name.unresolved` at the direct lexical use; no dependent duplicate at complete-authority finalization |
| open generic underconstraint | not classified as F02 lexical failure |
| dynamic boundary | not classified as F02 lexical failure |
| complete callable with injected Ready+UnresolvedName fixture | validator rejects |
| static-body publication with required unresolved name | denied before static lowering |
| artifact export with invalid complete authority | rejected |
| source-free imported valid authority | succeeds without provider source |
| artifact with dangling stable declaration/callable ref | artifact integrity failure, not source unresolved-name diagnostic |
| cold vs incremental | same final state and root diagnostic |

---

# 18. Verification commands

The user narrowed this execution to focused tests and verification. Do not run
package-wide or workspace-wide test, build, format, or lint gates when closing
F02. Record the completed focused evidence and leave broader certification
deferred.

```bash
cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-semantic --test semantic final_name_authority::

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-semantic --lib callable_export_rejects_complete_ready_unresolved_name_authority

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-semantic --lib source_free_import_rejects_ready_unresolved_name_in_complete_callable
```

Run these checks serially. Broader workspace gates are deferred for this
execution by user direction.

---

# 19. Exit criteria

F02 is complete only when:

- [ ] `UnresolvedName` remains a valid provisional semantic result.
- [ ] one reusable final executable-authority validator exists.
- [ ] the validator consumes semantic products rather than source lookup.
- [ ] required reachable `Ready + Unknown(UnresolvedName)` cannot be published as complete executable authority.
- [ ] suppressed/unreachable expressions preserve existing semantics.
- [ ] causal invalidity avoids duplicate root diagnostics.
- [ ] callable completion invokes the final-name invariant.
- [ ] static body entry invokes the same invariant.
- [ ] artifact export cannot serialize invalid complete authority.
- [ ] source-free import cannot promote invalid lexical authority to complete.
- [ ] dangling artifact references remain artifact validation failures.
- [ ] provisional imported names may resolve before finalization.
- [ ] cold and incremental finalization agree.
- [ ] focused and workspace verification evidence is recorded.

---

# 20. Downstream handoff contract

After F02, S02/S03 may assume:

```text
a callable/body accepted as complete executable semantic authority
has no required unresolved lexical name
```

They must still handle:

```text
generic symbolic facts
conditional applicability terminals
dynamic boundaries
blocked/cancelled/budget states
```

according to their own contracts.

A01 may assume that a callable body exported as portable static authority has already passed F02. A01 must not add source lookup to compensate for missing lexical authority.

---

# 21. Completion statement

The final architecture is:

```text
ordinary name resolution
        │
        ▼
provisional semantic analysis
        │
        ├── unresolved name may remain while partial
        │
        ▼
existing flow / suppression / causal analysis
        │
        ▼
F02 final executable-authority validation
        │
        ├── valid ──> callable/static/artifact publication
        │
        └── required unresolved lexical name ──> `name.unresolved` / no publication
```

F02 closes the gap between "the checker can represent uncertainty" and "the compiler is claiming complete executable authority" without destroying Telos's provisional semantic model.
