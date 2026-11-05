# Closure labels

Status: ratified 2026-11-05. Overrides the closure parameter restrictions in
`docs/specs/callables/closures.md` and `arguments.md` where they disagree.

Closures gain labeled parameters, so a closure can implement any non-generic,
non-rest route.

```telos
|doc: Document, debug flag: Bool| { … }     // route (Document, debug: Bool) -> R
|x, y| { … }                                // unchanged
|x: Int| { … }                              // unchanged: typed and positional
```

- **CLO-LABEL-FORM.** A labeled closure parameter is written `label name` or
  `label name: T`, the two-word form methods use for a distinct label.
- **CLO-POSITIONAL-UNCHANGED.** `x` and `x: T` stay positional in a closure.
  This differs from methods, where `x: T` is labeled, but `|x: T|` is already
  in wide use and must keep its meaning.
- **CLO-SLOT-ORDER.** Labeled parameters follow positional ones
  (SEL-SLOT-ORDER). A terminal `*rest` stays positional and precedes them.
- **CLO-LABELS-IN-TYPE.** Labels are part of the closure's callable type and
  of its route, as for methods. They participate in activation:
  `f(doc, debug: true)`.

`**rest` and `***rest` in closures are not part of this decision.

## Invariants

| ID | Statement |
|---|---|
| CLO-LABEL-FORM | labeled closure parameters use the two-word form |
| CLO-POSITIONAL-UNCHANGED | `x` and `x: T` remain positional in closures |
| CLO-SLOT-ORDER | labeled closure parameters follow positional ones |
| CLO-LABELS-IN-TYPE | labels are part of a closure's callable type |
