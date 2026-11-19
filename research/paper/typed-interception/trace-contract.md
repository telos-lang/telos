# Production trace correspondence contract

Status: current schema-3 contract for the dispatch suite ratified 2026-11-16.

Runtime traces are observational correspondence evidence. They do not become proof premises merely because the VM emits them. The oracle therefore consumes an independently authored manifest plus a production trace and checks the relation between them.

## 1. Schema

Typed-interception manifests and traces use **schema version 3**.

Schema 3 removes the pre-ratification fields and events:

- no `arm` / `entry_target_arm` split;
- no `handler_mode` or `handler_result_bound`;
- no `rekey_arm`;
- no `rekey` event;
- no final-route bypass event.

The semantic identities are instead:

- `site`: caller Site on the exposed surface;
- `site_mode`: `proven` or `checked`;
- `exposed_arm`: the selected arm seen by the handler;
- `source_arm`: the retained source arm used by Proceed;
- optional `transform`: the uniform FA/FR correspondence between source and exposed arms.

For plain interception, `exposed_arm == source_arm`. For transforming interception, the source arm is retained `MappedArmOf` provenance; it is not rediscovered by reverse structural search.

## 2. Manifest call record

Each invocation contains:

| Field | Meaning |
|---|---|
| `site` | independently expected caller Site |
| `site_mode` | `proven` or `checked` |
| `exposed_arm` | independently expected selected exposed Arm |
| `source_arm` | independently expected retained source Arm |
| `transform` | null for plain interception; otherwise FA/FR finite maps |
| `exact_call` | receiver, exact selector, fixed `G`, exact argument types |
| `parent_invocation_id` | enclosing invocation, null for roots |
| `parent_proceed_id` | logical parent Proceed edge for nested invocations |
| `target_final` | reflection metadata only; it does not alter mediation |
| `expected_proceed_count` | expected number of Proceed target selections |
| `caller_result_bounds` | independently authored semantic caller bounds |
| `caller_representation_claim` | `safe` or `exact` |

All of Site, ExposedArm, SourceArm and exact call must carry the same exact selector and fixed generic descriptor.

For a transformed call:

```text
ExposedArm.Arguments = MapPack(SourceArm.Arguments, FA)
ExposedArm.Result    = FR(SourceArm.Result)
```

At a proven Site:

```text
ExposedArm.Result <: Site.Result
```

At a checked Site, that fact is deliberately not required or fabricated.

The standalone manifest validator is:

```bash
python3 research/paper/probes/evidence/validate_typed_interception_manifest.py MANIFEST.json
```

It checks manifest self-consistency only; it is not production evidence.

## 3. Lifecycle

Every mediated invocation has the ordered shape:

```text
interception_enter
(proceed_select target_return)*
handler_return
deliver | boundary_reject
```

### `interception_enter`

Records the runtime Site, selected exposed Arm, retained source Arm, exact call, and for a nested invocation the actual parent continuation token.

The trace values must exactly match the independent manifest.

### `proceed_select`

Records:

- logical `proceed_id`;
- runtime `continuation_token`;
- replacement/current exact arguments;
- freshly selected target Arm.

The arguments must remain inside `SourceArm.Arguments`. The selected target Arm may be more specific than SourceArm but its result must refine `SourceArm.Result`. Selector and fixed `G` remain unchanged.

### `target_return`

Records the matching logical `proceed_id`, the same runtime continuation token, and the dynamic target result type. The result must fit the freshly selected target Arm.

### `handler_return`

The dynamic result must fit `ExposedArm.Result`. This is the handler authority boundary.

### `deliver`

For a proven Site the delivery is unchecked. For a checked Site the trace must record the outer Site-result boundary check and the delivered value must inhabit `Site.Result`.

### `boundary_reject`

Only a checked Site may reject. The rejected value must still inhabit `ExposedArm.Result` but must not inhabit `Site.Result`.

## 4. Transformed selection and provenance

The trace contract does not accept a source-preselection event.

A transforming implementation must:

1. select `ExposedArm` in the admitted transformed surface;
2. obtain `SourceArm` from retained compiler derivation provenance;
3. use SourceArm only for lowering/Proceed.

The schema explicitly forbids `rekey` and `source_preselect` events.

A nonidentity-FA control is required because result-only transforms cannot distinguish exposed-first selection from an implementation that accidentally preselects the source arm.

## 5. Stack correspondence

For each nested invocation:

```text
Site_child = SourceArm_parent
```

and the child must be associated with exactly one logical parent Proceed.

The runtime continuation token emitted at the parent `proceed_select` must equal:

- the child's `parent_continuation_token`;
- the matching parent's `target_return.continuation_token`.

The child lifecycle must occur inside the parent Proceed suspension window, and the child's caller-visible completion result must equal the result used to resume the parent handler.

For transformed stacks this is intentionally staged: the child completion first refines the parent's retained source Arm. Only after that resume may the parent produce its own exposed result.

## 6. Finality

Finality has **no mediation semantics**.

`target_final` is accepted only as metadata. Marking a target final must not change the required lifecycle. A `final_bypass` event is a schema violation.

## 7. Forbidden typed-path events

The schema-3 oracle rejects explicit events indicating:

- `untyped_message_dispatch`;
- `dynamic_result_cast`;
- `forged_invocation`;
- `final_bypass`;
- `rekey`;
- `source_preselect`.

This is negative observational evidence, not a proof that no hidden path exists. Static source audits and production construction correspondence remain separate obligations.

## 8. Caller-result representation

`caller_result_bounds` describe the semantic accepted result family. A concrete Site result is preservation-safe when it contains those bounds.

If `caller_representation_claim = exact`, the manifest must declare a finite `type_universe`, and the oracle checks the finite equivalence:

```text
T <: Site.Result
iff
exists bound in caller_result_bounds: T <: bound
```

Exactness is a precision claim, not a prerequisite for handler preservation.

## 9. Evidence promotion

An oracle PASS is not sufficient to promote a production claim. Promotion also requires the run record to identify:

- exact repository revision and dirty-state identity;
- toolchain/instrumented binary identity;
- exact acquisition command;
- independently reviewed manifest source;
- raw trace artifact;
- oracle revision;
- claim/probe IDs;
- explicit exclusions.

Conjunctive parent claims TI-P1, TI-P2, TI-P5C and TI-P8 additionally follow the child-level promotion rules in `probes/evidence/typed-interception-subclaim-ledger.md`.

## 10. Canonical tooling

- schema-3 oracle: `research/paper/probes/runtime/interception_trace_oracle.py`
- standalone manifest validator: `research/paper/probes/evidence/validate_typed_interception_manifest.py`
- manifest template: `research/paper/probes/evidence/typed-interception-manifest-template.json`
- trace template: `research/paper/probes/evidence/typed-interception-trace-template.json`
- fast paper-side controls: `research/paper/probes/quick_typed_interception_checks.py`
