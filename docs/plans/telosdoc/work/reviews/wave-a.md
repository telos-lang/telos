# Wave A WIP review

Status: first authoring pass complete for the language-model foundations. This review records what is ready, what was improved from the conceptual drafts, and what must remain blocked before production migration.

## 1. Current WIP artifacts

- `wave-a/any.md`
- `wave-a/object-value-data.md`
- `wave-a/type-values.md`
- `wave-a/kinds.md`
- `wave-a/class-model.md`
- `wave-a/dynamic.md`

These are production-shaped comment patches, not merely descriptions of future documentation.

## 2. Strongest improvements from the planning drafts

### `Any` now owns one coherent top-level story

The staged comment explicitly says that `Any` is both the root class and top proper type, and that the `Any` class object is the runtime value denoting the top proper type. It also avoids the earlier false dichotomy between ordinary values and reified forms: forms are values and therefore also belong to `Any`.

The `Any` member comments now distinguish:

```text
value.class        exact runtime behavior
value.is(type)     semantic type membership
value == other     ordinary semantic equality
value === other    exact sameness
```

This is substantially more useful than the current invariant-ID and compiler-owned wording.

### Value strata are explained by observable semantics

`Object`, `Value`, `Data`, and `SumData` now form one readable ladder. The comments avoid physical-allocation definitions except where allocation independence is itself the observable guarantee.

The most useful decision rule is now explicit:

```text
class / Object  -> identity or mutable instance state belongs to the abstraction
data / Data     -> complete semantic state is the declared components
```

### Type-value docs now distinguish capability from classification

`SubtypeOf<B>` and `TestOf<B>` are no longer documented as nearly synonymous refined type values. The WIP says:

```text
SubtypeOf<B>  static subtype bound on a type value
TestOf<B>     runtime membership capability for a type value
Narrow<B>     reusable capability over the same semantic membership relation
```

This distinction should be maintained consistently throughout diagnostics and guide material.

### `Meta<C>` is now written to resist the `Metaclass` confusion

The WIP uses a short classification diagram rather than executable-looking source:

```text
Animal : Meta<Animal>
Dog    : Meta<Animal>    when Dog <: Animal

Dog.class  -> Dog's Metaclass
```

This is clearer and less likely to become syntactically stale.

### `Kind` is now layered

The main `Kind` comment teaches the value/type/kind mental model. `Bound`, `BoundType`, `Parameter`, and `BinderMode` own the dependent/binder detail. This keeps IDE hover useful without hiding the advanced concepts.

## 3. Production blockers discovered by documentation work

### BLOCK-A1 — duplicate `Any` specification inventory

The accepted class-tower model and project decision require one `Any`, but `docs/spec/lang/typing/type-values.md` still lists:

```telos
intrinsic type Any
```

Production migration must remove the source declaration/export and reconcile the authoritative type-value inventory. The WIP documentation already follows the one-`Any` model.

### BLOCK-A2 — confirmed `Object.hash` source mismatch

The accepted class-tower/hashing model assigns identity hashing to `Object` as `identityHash` and reserves ordinary `hash` for lawful `Hash` conformers.

Current source instead declares:

```telos
primitive hash -> Int
```

and lacks the accepted `identityHash` surface.

This is a source mismatch, not an open documentation interpretation. The staged Object WIP now documents the intended `identityHash` contract and deliberately refuses to bless the current `Object.hash` spelling as canonical API.

### BLOCK-A3 — confirmed `Behavior.superclass` result-type mismatch

The class-model specification requires parallel metaclass inheritance:

```text
(C.class).superclass == (C.superclass).class
```

and compiler-artifact validation represents non-root metaclass superclasses as metaclass references. Current source nevertheless declares:

```telos
native superclass -> Option<Class>
```

while `Metaclass` is a sibling of `Class` under `Behavior`.

The shared result is therefore too narrow. The staged WIP uses `Option<Behavior>` as the direct type that can represent both ordinary class and metaclass superclass behavior. Production source must be corrected before promotion.

## 4. Readability review

The staged comments now follow the intended information order:

```text
one-sentence category definition
→ nearest important contrast
→ public semantic guarantee
→ when-to-use guidance if there is a real choice
→ high-value member details
```

Not every type receives an example. The class/type/kind relationships use `text` diagrams where executable source would add syntax risk without adding semantic value.

### Repetition retained intentionally

The following repetition remains because each declaration is a plausible independent hover entry point:

- `AnyForm` says forms also belong to `Any`;
- `Any` says `AnyForm` is the more specific form type;
- `Meta<C>` distinguishes itself from `Metaclass`;
- `Metaclass` distinguishes itself from `Meta<C>`;
- `Behavior.hasInstance` contrasts with `is`;
- `Any.is` contrasts with `Behavior.hasInstance`.

This is useful redundancy, not documentation bloat.

## 5. Density review

| Artifact | Density assessment | Action |
| --- | --- | --- |
| `any.md` | Rich but justified: root entry point carries several universal distinctions. | Keep; rendered hover must show first paragraph cleanly. |
| `object-value-data.md` | Good hierarchy density; no unnecessary examples. | Keep. |
| `type-values.md` | Longest Wave A artifact, but split across many declarations. | Keep declaration-local sections; do not copy editorial notes into source. |
| `kinds.md` | Appropriate; advanced details pushed down. | Keep. |
| `class-model.md` | Rich by necessity; blocker prevents misleading `superclass` docs. | Resolve blocker before final approval. |
| `dynamic.md` | Compact and sufficient. | Keep. |

## 6. Promotion actions

1. Correct A1/A2/A3 in production source/spec before promoting the affected comments.
2. Run Telosdoc declaration-link resolution over the staged cross-references.
3. Compile the one actual Telos source example in `Class`; all other classification diagrams are `text`.
4. Inspect rendered API/hover output after staged comments are installed.
5. Promote Wave A as one coherent class/type/value-model unit rather than piecemeal comments that temporarily contradict each other.

## 7. WIP conclusion

Wave A is now materially authored rather than merely planned. The prose is close to production-ready; remaining promotion work is concentrated in the three confirmed A1/A2/A3 source/spec mismatches plus mechanical validation.