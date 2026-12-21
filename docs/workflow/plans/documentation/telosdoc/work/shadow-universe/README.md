# Shadow Universe source

This directory contains **plan-local source shadows** used to stage eventual Telosdoc migration. It is not part of the production Universe package and is not compiled as source.

## Purpose

A shadow file starts from the current production Telos source, then applies:

1. reviewed public `//!` / `///` documentation;
2. only those source-signature corrections already proven necessary by the blocker audit;
3. no speculative implementation body rewrites.

This gives the future production pass an exact source-shaped diff instead of requiring manual transfer from prose snippets.

## Wave A

`wave-a/` mirrors the language-model foundation files:

```text
packages/universe/src/any.telos
packages/universe/src/object.telos
packages/universe/src/value.telos
packages/universe/src/data.telos
packages/universe/src/class.telos
packages/universe/src/metaclass.telos
packages/universe/src/behavior.telos
packages/universe/src/type/type.telos
packages/universe/src/type/domain.telos
packages/universe/src/type/boundary.telos
```

### Semantic prerequisite changes staged in the shadow

- remove the duplicate `intrinsic type Any` and its export from `type/type.telos`;
- rename the stale universal `Object.hash` surface to accepted `Object.identityHash` semantics;
- widen `Behavior.superclass` from `Option<Class>` to `Option<Behavior>`.

Those changes are staged here because the reviewed Telosdoc would otherwise contradict accepted semantics. They still require real implementation/compiler/runtime reconciliation before production promotion.

### Documentation-only changes

The remaining differences are module/declaration/member Telosdoc improvements. Existing executable bodies are preserved.

## Wave B

`wave-b/` mirrors the everyday semantic foundation files for `Option`, `Result`, iteration, core relation traits, `Ordering`, `Error`, `Unit`, and `Bool`.

### Semantic prerequisite change staged in the shadow

The three Bool branch-helper signatures are tightened from erased `Dynamic` arguments/results to their accepted callable/Option contracts:

```telos
ifTrue<R>(() -> R) -> Option<R>
ifFalse<R>(() -> R) -> Option<R>
ifTrue<R>(() -> R, ifFalse: () -> R) -> R
```

`wave-b.patch` contains no other non-comment source changes. Conditional `Hash`/inherent-hash cleanup remains intentionally unstaged.

See `wave-b-review.md` for the source-diff audit.

## Wave C

`wave-c/` mirrors selectors/messages, callable/family/interception declarations, and runtime type-reflection source.

### Semantic prerequisite changes staged in the shadow

- `MappedArmOf.Source` is restored to declared-arm provenance (`ArmOf<S>`);
- Invocation/Transformation selector and message projections preserve `Site::Sel`;
- Family exact-selector/pattern reflection uses optional result types matching runtime behavior.

`TypeDescriptor.structural(viewedFrom:)` is already present in current production source and is documented directly rather than added by the shadow.

Missing SelectorPattern helpers and intrinsic-trait syntax remain deliberately unstaged implementation/tooling gaps.

See `wave-c-review.md` for the source-diff audit.

## Wave D

`wave-d/` mirrors `Tuple`, `Record`, `Pack`, and the primary sequence/keyed collection files.

`wave-d.patch` is documentation-only: automated auditing found zero non-comment source changes.

This is intentional. Record's logical/presentation-order model is already implemented correctly, while unresolved mutable-iterator behavior remains conservatively unspecified.

See `wave-d-review.md` for the source-diff audit.

## Wave E

`wave-e/` mirrors `Future`, `CompletionSource`, `FutureSubscription`, and `Fiber`.

`wave-e.patch` is documentation-only: automated auditing found zero non-comment source changes.

Remaining producer/subscription ownership questions are intentionally left as policy decisions rather than silently changed by the documentation shadow.

See `wave-e-review.md` for the source-diff audit.

## Combined first-wave artifacts

- `all-waves.patch` — concatenation of the normalized Wave A–E patches.
- `MANIFEST.md` — per-wave file/patch/source-change summary and promotion ordering.

## Important limitation

The shadow is **not expected to compile independently yet**. In particular, semantic prerequisite changes such as `identityHash`, the one-`Any` bootstrap, and the widened superclass surface require corresponding production compiler/runtime/native support.

Do not treat a shadow compile failure caused by those known prerequisites as a documentation regression.

## Generated patches

`wave-a.patch` through `wave-e.patch` are generated from current production files versus their corresponding shadow trees using production path labels.

`all-waves.patch` concatenates those five normalized wave patches in promotion order. These are review artifacts only; do not apply them blindly. Waves A–C contain audited prerequisite source-shape corrections in addition to Telosdoc, while Waves D–E are documentation-only.

## Promotion rule

Before production use:

1. refresh each shadow from the then-current source and reconcile drift;
2. reapply/review the intended documentation and source corrections;
3. implement prerequisite runtime/compiler changes;
4. run Universe compilation, Telosdoc reference/example checks, and rendered-doc review;
5. only then transfer the patch into production.