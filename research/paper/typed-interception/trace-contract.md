# Production trace correspondence contract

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
| `parent_invocation_id` | outer invocation for stack correspondence; null for a root |\n| `parent_proceed_id` | exact parent `Proceed` whose dynamic target is this child invocation; required for nested calls |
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

- unique `proceed_id`;
- actual target-selected Arm.

The target Arm must preserve selector/G and refine the retained source Arm's argument/result contract.

### target_return

For a Proceed return to the handler, records:

- matching `proceed_id`;
- `return_to = "handler"`;
- dynamic result type.

Every Proceed must have exactly one corresponding target return in the promoted schema.

### handler_return

Must be the final lifecycle event for an intercepted call.

The dynamic result type must refine:

1. `handler_result_bound`;
2. at least one `caller_result_bounds` entry.

### final_bypass

Must be the first lifecycle event for a target-final invocation and records the same Site/source Arm/entry target Arm/exact call tuple as the manifest. A final invocation must not also contain handler entry, handler return, or Proceed selection.

The final path must contain exactly one `target_return` with `return_to = "caller"`. Its dynamic result type must refine both the entry target Arm result and the caller-result contract.

## 5. Stack correspondence

For a same-surface stack:

```text
Site_inner = Arm_outer
```

The oracle checks this using the independent invocation records, not by copying one trace field into another expected field.

Transformed stacks will need an extended parent relation once their exact caller-surface composition rule is mechanized.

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

The current v2 parent relation proves structural stack entry correspondence (`Site_inner = Arm_outer`) but does not yet establish a true nested child-return-to-parent timeline. Model/formal unwind semantics are authored; production promotion of TI-P6 still requires an explicit runtime event or VM correspondence showing the child's returned result is what resumes the suspended parent handler and remains inside the parent's retained Arm bound.
