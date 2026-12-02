# Wave C WIP review

Status: first authoring pass complete for dispatch, callables, interception, and runtime type reflection.

## 1. Current WIP artifacts

- `wave-c/selectors-messages.md`
- `wave-c/callables-methods.md`
- `wave-c/families-interception.md`
- `wave-c/type-reflection.md`

## 2. Core conceptual model now established

### Dispatch identity

```text
Selector
  one exact operation identity
  base + kind + ordered slots

SelectorPattern
  predicate/domain over exact selectors

Message<TSel,A,R>
  one first-class caller contract
  exact selector + argument pack + expected result
```

The WIP explicitly keeps parameter/result types out of selector identity and keeps rest declarations distinct from wildcard selectors.

### Callable capability categories

```text
Function
  erased/common runtime callable base

Closure
  lexical callable

Method
  one acquired exact implementation arm

BoundMethod
  same exact implementation + bound receiver

Family
  live receiver-bound selector-family capability

UnboundFamily
  live family capability awaiting receiver

AssociatedFamily
  callable capability over associated `::` surface; no instance receiver

Proceed
  repeatable continuation that starts fresh live sends
```

The most important distinction is now explicit: **Method is frozen exact implementation capability; Family is live virtual operation capability.**

### Call-site / arm evidence

```text
CallSite<S>
  represented caller contract; may be proven or checked

Call<S>
  statically proven CallSite

ArmOf<S>
  one instantiated declared arm contract

Intercepted<S>
  ArmOf that was actually selected for the intercepted call
```

This avoids the common mistake of treating any runtime checked call-site projection as static proof.

### Runtime type reflection

```text
Type / TypeForm
  reified type-level value itself

TypeShape
  one public structural layer of a TypeForm

TypeDescriptor
  runtime reflection description of semantic type structure

value.class
  exact runtime behavior object
```

The WIP repeats this distinction where substitution would be dangerous.

## 3. Public-entry-point cleanup

Several current module/type comments lead with implementation or compiler language:

- “method dictionaries”;
- semantic-layer evidence production;
- compiler-owned traits and source `impl` prohibition;
- VM authentication;
- hidden receiver storage;
- latest published world implementation phrasing;
- descriptor interning.

The WIP replaces those with observable semantics first. Advanced implementation facts remain valid for specifications/developer implementation docs but should not dominate public API entry points.

## 4. Active Wave C blockers

### BLOCK-C1 — compiler-derived traits temporarily spelled ordinary `trait`

`Protocol`, `Behavioral`, `CallSite`, `Call`, `ArmOf`, `Intercepted`, and related evidence are semantically compiler-derived/sealed, while current parser limitations prevent the ratified `intrinsic trait` spelling.

If production Telosdoc is migrated before syntax support lands, the comments must explicitly state that user conformances are not permitted where that restriction affects developers. Otherwise the ordinary source spelling would mislead readers.

### BLOCK-C2 — confirmed `Family.selector` / `pattern` result-type mismatch

Runtime inspection resolves the behavior: exact families return a selector and no pattern; pattern families return a pattern and no selector. The native primitives already return `None` for the absent alternative.

Current non-optional Universe signatures are therefore stale. The staged production direction uses `Option<Selector>` / `Option<SelectorPattern>` (or an equivalent explicit sum shape).

### RESOLVED-C3 — `TypeDescriptor.structural(viewedFrom:)`

Current Universe source now exposes the canonical viewer-scoped structural projection returning `StructuralObservation`, matching the authoritative runtime-typing model. The staged WIP documents the live member directly.

### BLOCK-C4 — `Invocation.message` precision mismatch

The authoritative interception specification types the projection as:

```telos
Message<Site::Sel, Site::Arguments, Site::Result>
```

while current source returns:

```telos
Message<Selector, Site::Arguments, Site::Result>
```

The latter erases the exact selector type despite the `Site` already carrying it. Determine whether this is deliberate implementation erasure or incomplete source precision.

### BLOCK-C5 — `MappedArmOf.Source` bound mismatch

Current source says:

```telos
type Source: Intercepted<S>
```

while authoritative prose describes mapped-arm source provenance as declared-arm evidence (`ArmOf<S>`) rather than necessarily selected source-arm evidence.

This distinction matters semantically: transformed exposed-arm selection should not fabricate a source selection event. Reconcile before documenting the associated type.

### BLOCK-C6 — selector-pattern source API smaller than canonical spec API

The selector spec defines canonical pattern parsing/helpers not present in current Universe source. WIP documentation only covers live source members.

## 5. Additional review questions

### `DispatchSide::Class` terminology

AssociatedFamily is explicitly **not** dot/class-object dispatch, yet `FamilySpec` uses `DispatchSide::Class`. Verify whether “Class” means associated surface, class-side dot behavior, or a historical conflation. Public docs should use one consistent term.

### `Function.arity` across families

A Family may cover multiple selector shapes. Clarify what erased/runtime arity means for such a callable before presenting it as universally straightforward.

### Message generic fixing

`Message` retains route-generic arguments. The WIP documents the user-visible rule—already-fixed generics are not silently re-inferred—but avoids VM storage detail.

## 6. Documentation density review

| Artifact | Assessment |
| --- | --- |
| selectors/messages | Appropriate; exact selector identity deserves explicit definition because many later APIs depend on it. |
| callables/methods | Rich but necessary to separate erased callable, lexical callable, exact implementation, and live family categories. |
| families/interception | Longest and most advanced; should remain sectioned so ordinary Family users can stop before evidence/interception details. |
| type reflection | Rich entry-point plus concise variants; correct balance for a large descriptor algebra. |

## 7. Strong editorial choices to preserve

- Use **live** versus **frozen exact** as the primary callable capability distinction.
- Use **caller contract** versus **selected arm contract** to explain Invocation.
- Use `text` diagrams for classification relations that are not ordinary source expressions.
- Keep authority consequences public but authority-token/VM implementation private.
- Do not call MethodDescriptor or MethodTable executable method objects.
- Do not call AssociatedFamily a class-side Family.
- Do not call `TypeDescriptor` a type value.

## 8. Next Wave C actions

1. resolve the remaining C1/C2/C4/C5/C6 source/tooling gaps during implementation/spec reconciliation;
2. validate cross-links and exact type/member names;
3. compile any future Telos examples before promotion;
4. inspect generated API pages because the family/interception material is dense and may need heading-level tuning;
5. continue to Wave D staging for structural products and core collections.