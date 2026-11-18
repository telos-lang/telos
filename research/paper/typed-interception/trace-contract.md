# Production trace correspondence contract

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


## 1. Purpose

Runtime traces are observational evidence. They do not become proof premises merely because the VM emits them.

The P3 oracle therefore consumes two inputs:

1. an **independently reviewed manifest** describing the expected Site, selected source Arm, caller-result contract, mapped Arm when relevant, finality, and expected Proceed cardinality;
2. a **runtime trace** describing what the instrumented implementation actually did.

The oracle compares the two.

## 2. Schema version

The typed-interception manifest and trace use schema version 2.

The v2 schema separates:

- source Site/Arm;
- semantic caller result bounds;
- concrete caller Result type and representation claim;
- handler result bound;
- mapped Rekey Arm;
- Proceed target selections;
- target returns.

This separation is required to avoid encoding the unsafe assumption that a mapped handler returns `F(Site.Result)`.

## 3. Manifest fields

Each invocation record contains:

| Field | Meaning |
|---|---|
| `site` | independently expected caller Site on the source surface |
| `arm` | independently expected selected source Arm |
| `entry_target_arm` | independently expected ordinary target selection used to classify finality at stub entry |
| `exact_call` | receiver, exact selector, fixed `G`, exact argument types |
| `parent_invocation_id` | outer invocation for stack correspondence; null for a root |
| `parent_proceed_id` | exact parent `Proceed` whose dynamic target is this child invocation; required for nested calls |
| `target_final` | whether interception must be bypassed |
| `expected_proceed_count` | expected number of Proceed target selections |
| `handler_mode` | `ordinary` or `mapped` |
| `handler_result_bound` | precise bound under which the handler returns |
| `caller_result_bounds` | semantic armwise accepted result alternatives/bounds at the caller boundary |
| `caller_result_type` | concrete static Result type exposed by the implementation |
| `caller_representation_claim` | `safe` or `exact`; exact requires a declared finite `type_universe` |
| `rekey_arm` | expected mapped Arm for mapped interception; null otherwise |

For an ordinary handler:

```text
handler_result_bound = Arm.Result
```

For a mapped handler:

```text
handler_result_bound = RekeyArm.Result
RekeyArm.selector = Arm.selector
RekeyArm.G = Arm.G
RekeyArm.arguments = Arm.arguments
```

The mapped handler bound must refine at least one semantic caller result bound. Independently, every semantic caller bound must refine `caller_result_type`. This is the preservation-safe representation gate.

If `caller_representation_claim = exact`, the manifest must provide a nonempty finite `type_universe`, and the oracle checks every declared type `T`:

```text
T <: caller_result_type
iff
exists bound in caller_result_bounds: T <: bound
```

Exactness is a precision claim. A `safe` caller Result may be broader.

## 4. Lifecycle events

### interception_enter

Records:

- Site;
- source Arm;
- entry target Arm;
- exact call.

It must be the first lifecycle event for an intercepted invocation.

### rekey

Required exactly once for a non-final mapped handler.

Records:

- source arm identity;
- mapped target Arm.

The target must equal the independent manifest's `rekey_arm`.

### proceed_select

Records:

- unique logical `proceed_id`;
- runtime `continuation_token` with `fiber_seq`, handler `frame_index`, handler-frame `generation`, and per-activation Proceed `ordinal`;
- actual target-selected Arm.

The target Arm must preserve selector/G and refine the retained source Arm's argument/result contract.

The logical `proceed_id` is the manifest-facing expected edge identity. The runtime continuation token is independently emitted execution identity. One handler activation may execute several Proceeds, so `FrameToken` alone is not sufficient; the ordinal (or an equivalent globally unique Proceed sequence) disambiguates them.

### target_return

For a Proceed return to the handler, records:

- matching `proceed_id`;
- the same runtime `continuation_token` emitted at `proceed_select`;
- `return_to = "handler"`;
- dynamic result type.

Every Proceed must have exactly one corresponding target return in the promoted schema. A mismatched continuation token is a correspondence failure even when the logical `proceed_id` matches.

### handler_return

Must be the final lifecycle event for an intercepted call.

The dynamic result type must refine:

1. `handler_result_bound`;
2. at least one `caller_result_bounds` entry.

### final_bypass

Must be the first lifecycle event for a target-final invocation and records the same Site/source Arm/entry target Arm/exact call tuple as the manifest. A final invocation must not also contain handler entry, handler return, or Proceed selection.

The final path must contain exactly one `target_return` with `return_to = "caller"`. Its dynamic result type must refine both the entry target Arm result and the caller-result contract.

## 5. Stack correspondence

For every nested result-only stack link:

```text
Site_inner = Arm_outer
inner.caller_result_bounds[*] <: Arm_outer.Result
```

The first equality preserves source call-key identity. The second is the transformed-stack boundary: the child is the dynamic target of the parent's `Proceed`, so its caller-visible semantic result contract must fit the parent's retained **source Arm**, not merely the parent's mapped HandlerBound.

Each nested invocation declares the independent logical relation:

```text
parent_invocation_id
parent_proceed_id
```

At runtime, the parent's named `proceed_select` also emits a generation-stamped continuation token:

```text
(fiber_seq, frame_index, generation, ordinal)
```

The child entry (`interception_enter` or `final_bypass`) must carry that token as `parent_continuation_token`, and the matching parent `target_return(return_to = "handler")` must repeat it.

The oracle therefore requires:

```text
parent Proceed continuation token
    = child parent continuation token
    = parent resume continuation token
```

in addition to the lifecycle ordering:

```text
parent proceed_select
    <
child lifecycle
    <= child caller-visible completion
    <
parent target_return(return_to = "handler")
```

and the dynamic-result equality:

```text
child caller-visible completion result type
    = parent resume result type
```

For an intercepted child, caller-visible completion is its `handler_return`. For a final-bypass child it is the direct `target_return(return_to = "caller")`.

This is intentionally staged. A mapped parent's later `handler_return` is independently checked against its own `Rekey<Arm>.Result`; the child completion is not automatically a mapped parent result.

The runtime continuation token is not supplied by the independent manifest because frame generations are execution-specific. The manifest says **which logical Proceed should parent the child**; the runtime token shows **which actual VM suspension edge did parent it**.

## 6. Explicit forbidden typed-path events

The v2 oracle rejects explicit events indicating:

- `untyped_message_dispatch`;
- `dynamic_result_cast`;
- `forged_invocation`.

This is a negative observation check, not a proof that no hidden erasure path exists. The compiler/runtime construction audit remains necessary.

## 7. Entry target finality and mapped routes

Finality is classified on `entry_target_arm`, not on the retained source Arm. The entry target may be strictly more specific than the source/proxy-selected Arm.

If a mapped invocation is target-final, the direct target result must still inhabit the transformed caller-result contract. In the current result-only model this generally forces the relevant final path to preserve result identity; a nonidentity mapped handler contract cannot justify transforming a handler that is never entered.

This is intentionally strict. A future semantics could define a different notion of final-route equivalence, but the current paper must not silently transform a route it simultaneously claims is non-interceptable/final.

## 8. Evidence promotion rule

A trace record is not promoted merely because the oracle exits successfully.

Promotion additionally requires:

- exact repository revision;
- exact instrumented binary/toolchain revision;
- clean/dirty state;
- command;
- manifest reviewer/source;
- raw trace artifact;
- oracle revision;
- paper claim/probe IDs;
- explicit conclusion.

The generic P3 run-record template captures these fields.


## 9. Nested unwind evidence status

The v2 oracle source now checks:

- structural Site/Arm parentage;
- logical `parent_proceed_id` identity and uniqueness;
- runtime continuation-token equality across parent Proceed, child entry, and parent resume;
- child lifecycle nesting within the Proceed target-drive window;
- child-completion/parent-resume dynamic result equality;
- transformed child caller-result containment within the parent retained source Arm.

The production VM already has generation-stamped `FrameToken` and synchronous target-drive windows, but it does not yet mint a unique per-Proceed token or propagate such a token into nested interception capture. Synthetic controls are authored but unrun.

Production promotion of TI-P6/TI-P6T therefore still requires instrumentation built from the real VM activation/Proceed path, with structured cleanup on normal and abnormal exits. An oracle over fabricated trace fields is not VM correspondence by itself.
