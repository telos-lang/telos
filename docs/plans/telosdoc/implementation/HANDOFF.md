# Telosdoc first-wave production handoff

**Current mode:** plan-only. This handoff identifies the next production work; it does not authorize source edits by itself.

## Start here

The first production slice is **A1 — canonical `Any` ownership**.

Do not begin by copying Telosdoc comments.

The foundational comments assume one canonical public `Any`; production currently still has a duplicate intrinsic declaration and semantic bootstrap ownership tied to it.

Read in this order:

1. [`wave-a-prerequisites.md`](wave-a-prerequisites.md) — A1 section;
2. [`promotion-validation.md`](promotion-validation.md) — baseline + Wave A gates;
3. [`../work/shadow-universe/wave-a-review.md`](../work/shadow-universe/wave-a-review.md);
4. [`../work/shadow-universe/wave-a.patch`](../work/shadow-universe/wave-a.patch).

## First production slice: A1 canonical `Any`

### Required files to re-read immediately before editing

```text
packages/universe/src/any.telos
packages/universe/src/type/type.telos

telos-semantic/src/typing_builtins.rs
telos-semantic/src/declarations.rs
telos-semantic/src/session.rs
telos-semantic/src/checker/expression.rs
telos-semantic/src/types/annotation.rs
telos-semantic/src/prelude.rs

telos-semantic/src/metadata/export.rs
telos-semantic/src/artifact/type_import.rs
telos-compiler-artifact/src/semantic/**
```

Do not trust line numbers from this plan; parallel work may have moved code.

### A1 invariant

After the slice:

```text
canonical source declaration
  universe.any.Any

instance form
  TypeData::Any / store.any()

value-position Any
  ClassObject(universe.any.Any)
  with type-form denotation store.any()

type-position Any
  store.any()

removed identity
  universe.type.type.Any
```

Cold analysis, incremental analysis, artifacts, prelude resolution, and editor/API presentation must all agree.

### Implementation sequence

1. Add one declaration-layer helper that canonicalizes the root `Any` declaration's `Kind::Type` instance form to `store.any()`.
2. Route every cold/incremental source-nominal shell/header construction path through that helper.
3. Repoint `TypingBuiltins::any` from `universe.type.type.Any` to the canonical `UniverseKey::Any` declaration.
4. Remove `TypingBuiltin::Any` from the expression-level generic type-form shortcut so value-position `Any` follows normal class-object typing.
5. Keep annotation/type-position canonicalization to `store.any()`.
6. Remove `intrinsic type Any` and its export from `packages/universe/src/type/type.telos`.
7. Audit explicit imports/references to `universe.type.type.Any`.
8. Update stale spec/inventory references only where they are current authority, preserving historical decision documents.
9. Add cold/incremental/artifact/value-vs-type tests.
10. Run the A1 focused gates before touching A2.

### Must-not-change list

During A1, do not:

- rename `Object.hash` yet;
- change `Behavior.superclass` yet;
- edit Bool signatures;
- apply the Wave A documentation patch wholesale;
- add `@since`/`@deprecated` support;
- create a new runtime Any class;
- collapse `TypeV1::Any` into a nominal portable type.

Keeping A1 isolated makes regressions diagnosable.

## A1 focused proof obligations

### Semantic

Add exact tests proving:

```telos
let t: Type = Any
let c: Class = Any
let m: Meta<Any> = Any
```

and inspect the semantic identities, not only compile success.

Required assertions:

- `TypingBuiltins::any` is canonical root class declaration identity;
- declaration info form is `store.any()`;
- value expression type is class object;
- type annotation is top proper type;
- cold and incremental rebuilds produce identical form;
- no duplicate source declaration is required.

### Artifact

Round-trip both:

```text
Any as top type
Any as runtime class object
```

and prove they remain distinguishable.

### Source catalog

A repository search after A1 should find no live dependency on:

```text
universe.type.type.Any
```

except historical documentation/tests deliberately naming the removed identity.

## A1 gate commands

Use actual new test names once added; at minimum run:

```bash
RUSTFLAGS='' cargo check -p telos-semantic -p telos-core
RUSTFLAGS='' cargo test -p telos-semantic --test semantic foundations::canonical_universe_source_hierarchy
RUSTFLAGS='' cargo test -p telos-semantic universe
```

Then canonical Universe check/build into scratch:

```bash
target/debug/archon check --toolchain . --manifest-path packages/universe/Archon.toml

RUSTFLAGS='' cargo run -p telos-cli --bin telos -- universe build \
  --state packages/universe/.telos \
  --output /tmp/telosdoc-a1-universe.telosc \
  --fresh

target/debug/telos verify /tmp/telosdoc-a1-universe.telosc
```

Do not synchronize `artifacts/universe.telosc` during this focused slice.

## After A1

Proceed in order:

```text
A2 Object.identityHash split
A3 Behavior.superclass widening
A4 Wave A documentation transfer
B1 Bool typing
B2 Wave B documentation
C1 intrinsic traits
C2 Family reflection typing
C3 interception precision
C4 SelectorPattern canonical API
C5 Wave C documentation
D Wave D documentation-only
E Wave E documentation-only
```

Lifecycle metadata is an independent stream and does not block A–E documentation.

## Stop conditions

Stop the slice and investigate before advancing if:

- any incremental path recreates `Any` as `TypeData::Nominal`;
- value-position `Any` becomes a generic `Type` value rather than a class object;
- artifact import loses the top-type/class-object distinction;
- Universe source check requires reintroducing the duplicate intrinsic declaration;
- a broad unrelated source change appears necessary.

Do not compensate for one of these failures with documentation wording.

## Completion evidence

Record the exact commands, selected test counts, and any pre-existing failures in a production walkthrough/checkpoint. A plan statement is not test evidence.