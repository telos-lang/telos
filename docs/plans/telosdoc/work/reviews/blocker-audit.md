# First-wave blocker audit

Status: active evidence audit over Waves A–E. No production files are modified by this review.

## Disposition vocabulary

| Status | Meaning |
| --- | --- |
| **RESOLVED** | Existing authoritative/runtime evidence is sufficient to finalize the staged documentation. |
| **SOURCE MISMATCH** | Accepted semantics are clear, but current Universe/runtime surface disagrees and must be reconciled before promotion. |
| **TOOLING DEPENDENCY** | Semantics are clear but source syntax/tooling cannot yet represent the ratified form. |
| **API DECISION** | Current implementation exposes a coherent behavior, but intended long-term public ownership/surface still needs a decision. |

---

## Wave A

### A1 — duplicate `intrinsic type Any`

**Disposition: SOURCE MISMATCH.**

Accepted model:

```text
primitive abstract base class Any
  = root class
  = top proper type

Any class object
  = runtime value denoting that top proper type
```

`packages/universe/src/type/type.telos` still declares and exports a second `intrinsic type Any`, and `docs/spec/lang/typing/type-values.md` still inventories it.

**Promotion requirement:** remove the duplicate declaration/export and reconcile the stale type-value inventory. The staged Telosdoc already follows the accepted one-`Any` model.

### A2 — `Object.hash` versus capability-gated `Hash`

**Disposition: SOURCE MISMATCH.**

Authoritative class-tower/hash rules say:

```text
Object surface
  identityHash

hash
  Hash conformers only
```

`packages/universe/src/object.telos` instead exposes:

```telos
primitive hash -> Int
```

and does not expose the specified `identityHash` member.

Only a small explicit set of current Universe declarations actually conform to `Hash` (`Int`, `String`, `Symbol`, `Selector`, `TypeConstructor`, `TypeDescriptor` in the audited source). Therefore member-name presence must not be treated as Hash evidence.

**Likely production direction:** restore `Object.identityHash` as the identity-specific primitive and expose ordinary `hash` through lawful `Hash` conformance/evidence only. Exact implementation belongs to the hashing/class-tower work, not this documentation pass.

**WIP consequence:** keep `Object.hash` documentation narrow/flagged; do not promote it as canonical API.

### A3 — `Behavior.superclass -> Option<Class>`

**Disposition: SOURCE MISMATCH.**

The normative class model requires parallel metaclass inheritance:

```text
(C.class).superclass == (C.superclass).class
```

Compiler-artifact validation independently models non-root metaclass superclasses as **metaclass references**, while `packages/universe/src/behavior.telos` declares the shared member:

```telos
native superclass -> Option<Class>
```

`Metaclass` is a sibling of `Class` under `Behavior`, not a subclass of `Class`.

**Likely canonical type:** `Option<Behavior>` is wide enough for ordinary class superclasses (`Class`) and metaclass superclasses (`Metaclass`), including the root special case where `Any.class` chains to `Class`. This is a source-model change and must be ratified/implemented before the member Telosdoc is finalized.

---

## Wave B

### B1 — inherent `hash` members versus actual `Hash` evidence

**Disposition: SOURCE MISMATCH / CONFORMANCE CLEANUP.**

Current source contains inherent `hash` members on several values that do **not** currently publish corresponding `impl Hash` evidence. The accepted hashing model is explicit that hashability is capability-gated and declaration shape does not imply `Hash`.

Examples requiring reconciliation include `Option`, `Result`, `Bool`, `Tuple`, `Record`, `Pack`, and `Vector` surfaces.

**Promotion rule:** Telosdoc may describe an inherent member only as an operation actually present; it must never say the type is usable under `T |= Hash` unless conformance exists for the exact applied type. Prefer production cleanup that aligns the member surface with conditional/derived conformance rather than teaching two competing notions of hashability.

### B2 — sticky iterator exhaustion

**Disposition: RESOLVED.**

Canonical ownership exists at:

`docs/spec/next/iteration/iterator.md`

which states:

```text
None denotes exhaustion, not temporary unavailability and not failure.
Once an iterator returns None, all later reads of next on that same iterator
return None.
```

This is sufficient authority for the staged `Iter.next` contract and for concrete iterator docs to rely on sticky exhaustion.

**WIP action:** remove the blocker flag and treat sticky exhaustion as a normative base Iter law.

### B3 — `Bool.ifTrue` / `ifFalse` branch semantics

**Disposition: SOURCE SURFACE MISMATCH; RUNTIME SEMANTICS RESOLVED.**

Accepted/runtime behavior is clear:

- branch arguments are activated as zero-argument callables;
- one-armed `ifTrue` / `ifFalse` return `None` for the untaken arm;
- the taken one-armed branch returns `Some(result)`;
- the paired form returns the selected branch result directly.

The accepted sacred-selector decision explicitly ratifies the one-armed `Some` lifting. The native primitive unconditionally activates the selected branch as a function.

Current Universe source uses broad `Dynamic` signatures and comments saying “value or callback,” which is wider than the primitive behavior.

**Promotion requirement:** reconcile the Bool source signatures/comments with the callable branch contract before presenting the broad `Dynamic` surface as intentional.

### B4 — stable public metadata surface of `Error`

**Disposition: RESOLVED for the current model.**

Accepted TDR-0062 explicitly makes the following user-visible:

- `Error#kind`: symbolic machine-readable condition classification;
- `Error#cause`: the single public causal chain;
- `Error#displaced`: the independent failure superseded by raising cleanup.

The staged Error docs now document these concepts and omit backing storage/traceback machinery. Planned future diagnostics work may replace this representation later, but it does not make the current accepted surface undocumented.

---

## Wave C

### C1 — compiler-derived evidence temporarily spelled ordinary `trait`

**Disposition: TOOLING DEPENDENCY.**

The authoritative typed-dispatch model uses publicly nameable but compiler-derived/sealed intrinsic evidence. Current parser limitations force ordinary `trait` spelling in Universe source.

**Promotion rule:** until `intrinsic trait` syntax is implemented, public Telosdoc on these declarations must explicitly state that user conformances are not permitted. Once syntax catches up, the source form itself will carry part of that meaning.

### C2 — `Family.selector` on non-exact families

**Disposition: SOURCE/RUNTIME TYPE MISMATCH.**

Current Universe declares:

```telos
native selector -> Selector
native pattern -> SelectorPattern
native isExact -> Bool
```

The native runtime implementation returns `None` from `selector` for pattern families and `None` from `pattern` for exact families.

That behavior is incompatible with the non-optional source result types.

**Likely production direction:** use `Option<Selector>` and `Option<SelectorPattern>` for these reflective convenience members, or replace them with a shape that makes exact/pattern alternatives explicit.

**WIP consequence:** do not promote unconditional selector/pattern member contracts until the source surface is corrected.

### C3 — `TypeDescriptor.structural(viewedFrom:)`

**Disposition: RESOLVED by current source.**

Current Universe now declares the canonical viewer-scoped structural projection returning `StructuralObservation`, matching the runtime-typing specification.

The staged Telosdoc can document this member directly; the earlier implementation migration gap is closed.

### C4 — `Invocation.message` exact-selector precision

**Disposition: SOURCE/SPEC MISMATCH.**

Authoritative interception semantics specify:

```telos
Message<Site::Sel, Site::Arguments, Site::Result>
```

Current source returns:

```telos
Message<Selector, Site::Arguments, Site::Result>
```

The current source erases selector precision already carried by `Site`.

**Promotion direction:** preserve `Site::Sel` unless there is an explicitly ratified reason to erase it.

### C5 — `MappedArmOf.Source` provenance bound

**Disposition: SOURCE/SPEC MISMATCH.**

Authoritative typed-dispatch and transformer specs define:

```telos
type Source |= ArmOf<S>
```

because mapping provenance identifies the **declared source arm** and does not claim source dispatch selected it.

Current source declares:

```telos
type Source: Intercepted<S>
```

which incorrectly strengthens provenance into selected-arm evidence according to the accepted semantics.

**Promotion direction:** source should return to declared-arm evidence (`ArmOf<S>`); staged Telosdoc should describe provenance accordingly.

### C6 — selector-pattern canonical API missing from source

**Disposition: CONFIRMED SOURCE/SPEC/RUNTIME GAP.**

The canonical selector specification defines `SelectorPattern.parse`, `exactly`, `setters`, `subscriptSetters`, and `everything`; current Universe source does not expose them.

Runtime `Selector.parse` already rejects pattern syntax with guidance to “Use SelectorPattern.parse,” making the gap directly user-visible.

**Promotion requirement:** implement/expose the canonical pattern API (or deliberately revise the spec/runtime guidance) before Telosdoc advertises those operations.

---

## Wave D

### D1 — Record unordered identity versus indexed implementation

**Disposition: RESOLVED.**

Runtime inspection shows the implementation already maintains two distinct coordinate orders:

```text
logical_keys
  canonical sorted key coordinates

presentation_to_logical
  presentation/source-order index -> canonical logical index
```

`RecordProductShape::from_presentation_keys` canonical-sorts `logical_keys` and records a separate presentation permutation. `rawSameKeys`, `rawLogicalValueAt`, and `rawKeyHashAt` operate on canonical logical coordinates.

Therefore current equality/hash code is compatible with unordered key-based Record identity; `labelAt`/`keyAt` may still expose presentation order separately.

**WIP action:** remove BLOCK-D1 and document presentation enumeration as observation, not identity.

### D2 — List iterator mutation behavior

**Disposition: API DECISION / DO NOT PROMISE YET.**

The List specification guarantees that `iter` returns a fresh iterator and delegates base behavior to canonical Iter/Iterate laws. It does **not** ratify mutation-during-traversal behavior.

Current implementation appears live because `ListIter.next` reads the current list size/elements without snapshot/version guarding.

**WIP action:** document fresh iterator acquisition and sticky exhaustion; do not promise visibility of later mutation until explicitly ratified.

---

## Wave E

### E1 — direct Future settlement versus `CompletionSource`

**Disposition: API DECISION.**

Current source coherently supports both:

- public `Future.settleValue` / `settleError`;
- `CompletionSource` as an explicit producer-side controller.

The accepted fiber/future decision establishes Future as a library layer over Fiber but predates/does not clearly own this newer producer-capability split.

**WIP action:** document the live behavior without claiming `CompletionSource` is the *exclusive* producer authority. A later API cleanup may make direct settlement internal if producer/consumer separation is desired.

### E2 — public `FutureSubscription` construction/delivery

**Disposition: API DECISION.**

Current Future internals create and deliver subscriptions through `subscribeReady`, but the subscription type itself exposes public constructors and `deliver()`.

The conceptual role is a detachable registration handle; public manufacture/delivery is a substantially lower-level capability.

**WIP action:** keep entry-point docs focused on observation/detachment and flag construction/delivery as low-level pending API ownership. Do not advertise those operations as ordinary application API until ratified.

---

## Cross-wave conclusions

### Resolved documentation blockers

- B2 — sticky exhaustion.
- D1 — Record canonical logical order versus presentation order.

### Confirmed source/spec or source/runtime mismatches

- A1 — duplicate `Any`.
- A2 — Object `hash` versus `identityHash`/capability-gated Hash.
- A3 — Behavior superclass result type.
- B1 — inherent hash surfaces versus evidence/conformance model.
- B3 — Bool branch source surface versus callable/Option runtime contract.
- C2 — Family selector/pattern optionality.
- C4 — Invocation message selector precision.
- C5 — mapped-arm source provenance.

### Tooling/source gaps

- C1 — intrinsic/sealed trait spelling.
- C3 — missing structural TypeDescriptor projection.
- C6 — missing canonical selector-pattern surface; runtime guidance currently points to unavailable `SelectorPattern.parse`.

### API-design decisions still open

- D2 — List mutation visibility during active iteration.
- E1 — direct Future settlement versus CompletionSource ownership.
- E2 — FutureSubscription public construction/delivery.

## Promotion rule

No staged comment should conceal a confirmed mismatch by documenting the current implementation as though it were the accepted language/API model. Where semantics are authoritative, the WIP follows the authoritative model and records the production source change required before promotion.