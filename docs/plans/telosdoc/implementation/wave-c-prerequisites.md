# Wave C production prerequisites

**Status:** implementation-ready plan; production source remains untouched.

Wave C contains the largest semantic surface in the first Telosdoc migration.
Its documentation is already staged, but several declarations must be corrected
or completed before the comments can become production truth.

The work divides into four independently reviewable tracks:

1. sealed/compiler-derived intrinsic traits;
2. Family exact/pattern reflection typing;
3. interception/call-site precision;
4. canonical SelectorPattern construction/parsing surface.

The previously recorded `TypeDescriptor.structural(viewedFrom:)` gap is closed:
current Universe source already exposes it and requires no prerequisite work.

---

# C1 — implement `intrinsic trait` as real source semantics

## Accepted model

Several dispatch evidence traits are public names but **compiler-derived**:

- `Protocol`;
- `Behavioral`;
- `CallSite`;
- `Call`;
- `ArmOf`;
- `Intercepted`;
- related canonical evidence traits in the typed-dispatch surface.

Source code may name these traits in bounds/projections, but user-authored
conformance implementations are not valid evidence.

The ratified spelling is:

```telos
intrinsic trait CallSite<S> {
  ...
}
```

Today those declarations are written as ordinary `trait` only because the
parser rejects implementation modifiers on traits.

## C1.1 Reuse existing modifier infrastructure

Do not introduce a new token.

Already present:

- lexer token `Token::Intrinsic`;
- `telos_common::modifier::ImplementationKind::Intrinsic`;
- top-level modifier parsing;
- structural hashing for `ImplementationKind::Intrinsic`.

The missing pieces are:

1. parser admission for `intrinsic trait`;
2. AST retention of trait implementation origin;
3. semantic enforcement.

## C1.2 AST

### File

`telos-ast/src/ast.rs`

`TraitDef` currently has no implementation-origin field.

Add:

```rust
pub implementation: ImplementationKind,
```

or a narrower field if the language deliberately allows only
`Telos | Intrinsic` for traits.

Prefer `ImplementationKind` because the parser already represents declaration
origin uniformly with that enum.

Update:

- constructors;
- clones/equality expectations as applicable;
- structural hashing;
- AST fixtures/snapshots;
- any serialization/presentation layer carrying TraitDef syntax.

The structural fingerprint must change when an ordinary trait becomes intrinsic,
because conformance admission semantics change.

## C1.3 Parser

### File

`telos-ast/src/parser.rs`

Current behavior:

```rust
if let Some(range) = modifiers.implementation_range {
    return Err(... "'trait' declarations cannot be marked 'native'")
}
self.parse_trait(...)
```

Replace this blanket rejection with explicit policy:

```text
trait
  allowed implementation origins:
    Telos
    Intrinsic

  rejected:
    Native
    Foreign
```

Pass the selected implementation kind/range into `parse_trait`.

The parser should accept:

```telos
intrinsic trait Protocol {}
```

and reject:

```telos
native trait T {}
foreign trait T {}
```

with diagnostics naming the actual illegal modifier rather than always saying
`native.illegal_target`.

### Trait member policy

`intrinsic trait` means the **conformance/evidence relation is compiler-owned**.
It does not automatically make every trait member an intrinsic callable.

Keep the existing trait member grammar unless the accepted spec says otherwise:

- declaration-only requirements remain requirements/projections;
- ordinary trait default bodies, if permitted for a specific intrinsic trait,
  must be explicitly justified;
- do not make `native` trait members legal merely because the trait is
  intrinsic.

For the canonical dispatch evidence traits, most behavior is compiler-derived
through type-member/evidence machinery rather than executable default methods.

## C1.4 Semantic trait metadata

### Files

- `telos-semantic/src/traits.rs`
- `telos-semantic/src/session.rs`
- trait header/surface tables as required

The semantic snapshot must retain whether a trait is intrinsic.

Possible representations:

1. add `implementation: ImplementationKind` to `TraitHeader`;
2. add `is_intrinsic: bool`;
3. maintain a dedicated intrinsic-trait identity set.

Prefer retaining the source implementation kind in the trait header, because it
is declaration metadata and can be projected to API/docs tooling.

The trait surface itself should remain the same contract shape; “intrinsic” is
authority/admission metadata, not a different member-row representation.

## C1.5 Reject authored conformance implementations

### Files

Primary admission lives in the conformance/impl path:

- `telos-semantic/src/session.rs`;
- `telos-semantic/src/impls.rs`;
- conformance-head admission helpers.

Before admitting:

```telos
impl CallSite<Foo> for Bar { ... }
```

resolve the target trait declaration.

If that trait is intrinsic, emit a dedicated semantic diagnostic such as:

```text
cannot author a conformance to intrinsic trait CallSite;
this evidence is compiler-derived
```

and do not create:

- conformance admission facts;
- witness plans;
- callable witnesses;
- derived-conformance rules.

This check must apply to:

- direct concrete impls;
- generic impls;
- combined conformance heads;
- extension/module-local impl forms if any alternate syntax reaches the same
  admission path.

Do not implement the restriction as a name list in the checker. The source
modifier must be the authority.

## C1.6 Compiler-derived evidence remains valid

Existing compiler evidence such as:

```rust
GenericConformanceEvidence::CompilerDerived(...)
```

must continue to satisfy intrinsic trait bounds.

The implementation should separate:

```text
authored conformance admission
  forbidden for intrinsic trait

compiler-derived evidence construction
  allowed / canonical
```

Do not globally mark intrinsic traits “uninhabited” or “unsatisfiable”.

## C1.7 Universe source migration

After syntax/semantic support is green, update the canonical dispatch traits in:

`packages/universe/src/callable/dispatch.telos`

from:

```telos
trait ...
```

to:

```telos
intrinsic trait ...
```

for exactly the compiler-owned traits.

Do not mark ordinary user-implementable traits intrinsic merely because the
compiler has special knowledge about them.

## C1.8 API presentation / Telosdoc

The intrinsic flag should be visible enough for generated API documentation and
source presentation to explain the declaration category.

If API artifacts already encode implementation/declaration origin, reuse that
field. Otherwise add the smallest stable declaration flag needed to distinguish
intrinsic traits.

Telosdoc text may then say “compiler-derived” without being the sole enforcement
mechanism.

## C1.9 Tests

### Parser

- accepts `intrinsic trait T {}`;
- preserves implementation kind/range;
- rejects `native trait`;
- rejects `foreign trait`;
- incremental/structural hash changes when intrinsic modifier changes.

### Semantic

- authored impl of ordinary trait succeeds;
- authored impl of intrinsic trait fails with dedicated diagnostic;
- generic authored impl of intrinsic trait fails;
- compiler-derived `CallSite` / `ArmOf` / etc. evidence still satisfies
  constraints;
- intrinsic traits remain usable in type bounds and projections.

### Artifact/presentation

- intrinsic declaration classification survives export/import;
- generated docs/source index can distinguish it.

---

# C2 — Family exact/pattern reflection result types

## Runtime truth

Current VM behavior in `telos-core/src/primitive/family.rs` is already:

```text
exact Family
  selector -> Some/exact selector value
  pattern  -> None

pattern Family
  selector -> None
  pattern  -> Some(pattern)

AssociatedFamily through this primitive
  both absent
```

The current Universe signatures are non-optional and therefore incorrect.

## C2.1 Universe source

### File

`packages/universe/src/callable/family.telos`

Change to:

```telos
native selector -> Option<Selector>
native pattern -> Option<SelectorPattern>
native isExact -> Bool
```

Use the Wave C shadow comments.

## C2.2 Native primitive signatures

### File

`telos-core/src/primitive/family.rs`

The primitive macros currently omit explicit type metadata:

```rust
#[primitive(Family, "selector")]
#[primitive(Family, "pattern")]
```

Add precise semantic/native surface signatures:

```text
() -> Option<Selector>
() -> Option<SelectorPattern>
```

Use the existing runtime return values unchanged.

If the native macro needs explicit `returns = "Option<Selector>"` plus
`types = "() -> Option<Selector>"`, provide both consistently.

## C2.3 Representation note

The runtime exact selector may currently be represented as a Symbol-like
selector value. Do not confuse physical runtime representation with semantic
return type.

The native surface should report `Selector`, not `Symbol`, if VM wrapping /
semantic decoding already treats selector values as the canonical Selector
data type.

Verify through the source/native conformance test.

## C2.4 Generated native surface

Regenerate `telos-native-surface/src/generated.rs`.

Assert both records expose Option returns and source/native conformance passes.

## C2.5 Tests

- exact family selector returns Some;
- exact family pattern returns None;
- pattern family selector returns None;
- pattern family pattern returns Some;
- `isExact` agrees with optional observations;
- source-level typechecking forces callers to handle absence;
- associated-family behavior remains separate and is not accidentally modeled
  as an instance Family exact/pattern observation.

No VM algorithm change is expected.

---

# C3 — preserve typed interception/call-site precision

This track contains declaration/evidence precision corrections; it should not
change dispatch selection or runtime authority.

## C3.1 `MappedArmOf.Source` is declared-arm provenance

### File

`packages/universe/src/callable/dispatch.telos`

Current stale bound:

```telos
type Source: Intercepted<S>
```

Accepted bound:

```telos
type Source |= ArmOf<S>
```

Reason:

Mapping provenance identifies which **declared source arm** produced an exposed
mapped arm. It does not assert that source dispatch selected that arm in the
current intercepted invocation.

Selection evidence belongs to the exposed/intercepted side.

### Semantic audit

Search compiler-owned associated-type projection code for any assumption that
`MappedArmOf.Source` provides `Intercepted<S>`.

Replace such assumptions with the weaker/correct `ArmOf<S>` contract.

If some operation genuinely needs selected source-arm evidence, it must obtain
that from a separate proof path rather than smuggling it through provenance.

### Tests

Construct transformed-surface evidence where:

- exposed arm is selected;
- source provenance is available as ArmOf;
- no false source Intercepted proof can be extracted.

Add a negative proof test if the trait/projection test harness supports it.

---

## C3.2 `Invocation.selector` and `message` preserve `Site::Sel`

### File

`packages/universe/src/callable/dispatch.telos`

Target:

```telos
selector -> Site::Sel
message -> Message<Site::Sel, Site::Arguments, Site::Result>
```

The exact selector type is already carried by `Site`; widening it to
`Selector` throws away static information for no runtime benefit.

For the property body, use the type-level selector value directly if accepted:

```telos
selector -> Site::Sel { Site::Sel }
```

rather than re-reading an erased runtime message field merely to recover a
value the type index already proves.

### Native message projection

If `Invocation.message` is native, update its semantic signature metadata to
return the indexed Message specialization.

The runtime message value already carries the exact selector. No new payload
field is required.

---

## C3.3 Transformation projections preserve `Site::Sel`

Apply the same correction to:

```telos
Transformation.selector
Transformation.message
```

Target:

```telos
selector -> Site::Sel
message -> Message<Site::Sel, Site::Arguments, Site::Result>
```

This keeps transformed caller-site identity precise while source-arm provenance
remains separately available through `ExposedArm::Source`.

---

## C3.4 Semantic projection/evidence audit

### Likely files

- `telos-semantic/src/types/type_member.rs`;
- dispatch evidence/projection modules;
- generic evidence;
- interception/transformer checking;
- artifact/API surface projection.

Search for:

- hard-coded `Selector` return assumptions for these members;
- `MappedArmOf.Source` assumed as Intercepted;
- call-site projection code that unnecessarily erases exact selector types.

The desired invariant:

```text
CallSite<S>::Sel
  exact selector type

Invocation/Transformation caller-site projections
  preserve that exact type

ArmOf<S>
  declared arm evidence

Intercepted<S>
  selected arm evidence

MappedArmOf.Source
  declared source-arm provenance only
```

Do not widen/narrow these categories in runtime lowering just to satisfy source
typing; compiler evidence already owns the distinctions.

---

## C3.5 Artifact stability

If trait associated-type bounds or callable signatures are serialized into
semantic artifacts, update/export/import validation so:

- `MappedArmOf.Source` bound is ArmOf;
- selector/message public signatures retain Site::Sel projections.

Because these are type-level/projection changes, artifact validation is more
important than VM tests.

### Tests

- artifact round-trip of Invocation signature;
- artifact round-trip of Transformation signature;
- API presentation renders exact Site::Sel rather than erased Selector;
- conformance/projection validation rejects a stale artifact claiming stronger
  source Intercepted evidence if version validation covers this relation.

---

# C4 — complete the canonical SelectorPattern surface

## Current state

The underlying selector library is already capable:

`telos-common/src/selector.rs` provides:

- `SelectorPattern::try_decode_pattern`;
- `SelectorPattern::exact`;
- canonical encoding;
- matching/intersection/containment utilities;
- pattern kind/base/slot representation.

The VM already has:

`telos-core/src/primitive/selector_pattern.rs`

with:

- class `call(_)`;
- class `from(_)`;
- `matches`;
- `toString`;
- equality/hash;
- structural accessors.

The gap is the canonical **public convenience API** specified by the language
surface.

Worse, `Selector.parse` already tells pattern callers:

```text
Use SelectorPattern.parse.
```

while that method is absent.

## C4.1 First implement `SelectorPattern.parse`

This is the minimum correctness fix.

### Universe source

Add a class-side declaration matching the canonical spec, with a typed failure
surface consistent with Selector parsing.

If the spec expects a Result:

```telos
SelectorPattern.parse(_ text: String)
  -> Result<SelectorPattern, SelectorSyntaxError>
```

use that exact contract.

Do not make it raising-only while `Selector.parse` advertises a typed Result
unless the selector parsing API is deliberately revised together.

### Runtime

Add a native primitive in
`telos-core/src/primitive/selector_pattern.rs` that:

1. accepts String;
2. calls `SelectorPattern::try_decode_pattern`;
3. rejects exact selector syntax where appropriate;
4. allocates canonical `SelectorPatternObject`;
5. wraps success/error in the same typed Result discipline as the Selector API.

Note: current `Selector.parse` comments admit that typed SelectorSyntaxError
construction is not fully native yet and parse failure can raise. Before adding
a second inconsistent parser, decide whether to:

- finish the typed Result behavior for both Selector and SelectorPattern; or
- explicitly ratify/align both as raising APIs.

Preferred direction is to make source and runtime agree with the typed Result
signatures rather than perpetuate the current partial bridge.

## C4.2 `exactly`

The common library already provides:

```rust
SelectorPattern::exact(&selector)
```

Expose the canonical class helper, likely:

```telos
SelectorPattern.exactly(_ selector: Selector) -> SelectorPattern
```

or the exact ratified spelling from `selectors.md`.

Reuse the existing exact-pattern constructor; do not reconstruct pattern fields
by hand in another primitive.

The current `from(_)` coercion can remain as a convenience if it is part of
the public surface, but the canonical typed helper should exist.

## C4.3 Named setter / subscript-setter / everything helpers

Implement the exact canonical helpers from the selector specification:

- `setters`;
- `subscriptSetters`;
- `everything`.

Build them from canonical `telos_common::selector::SelectorPattern` values.

Do not encode special cases in Family acquisition code; these are ordinary
pattern values.

Where possible, add constructor helpers to `telos-common` first so both
runtime and semantic/static paths use one definition.

Examples of desirable library-level helpers:

```rust
SelectorPattern::all_named_setters()
SelectorPattern::all_subscript_setters()
SelectorPattern::everything()
```

The exact Rust names are internal; the important rule is single ownership of
pattern structure.

## C4.4 Static value / metadata compatibility

SelectorPattern is already supported by semantic static values and metadata
encoding/import.

New canonical helpers should yield the same canonical pattern representation as
literal/spec parsing, so no new static-value variant is needed.

Add equality/round-trip tests showing:

```text
helper-created pattern
  == parsed canonical pattern
  == metadata round-tripped pattern
```

## C4.5 Fix misleading Selector.parse guidance

Once `SelectorPattern.parse` exists, the existing runtime error message becomes
truthful.

If parse API semantics are revised, update the message to name the actual
public route.

---

# C5 — native/generated surface updates

After C2/C4 changes:

- update primitive macro semantic signatures;
- regenerate `telos-native-surface/src/generated.rs`;
- run source/native surface coherence checks.

C3 source-only typed projections may also affect generated API presentation even
without native primitive changes.

Do not manually edit generated native surface records.

---

# C6 — DispatchSide naming remains a separate decision

`AssociatedFamily` is intentionally not just dot dispatch on a class object.

Current `FamilySpec` contains:

```telos
DispatchSide::Class
```

Do not rename this enum during Telosdoc prerequisite implementation unless the
dispatch model owner explicitly ratifies whether `Class` means:

- associated `::` surface;
- class-object dot surface;
- some broader class-side category.

The docs can remain conservative meanwhile.

---

# Recommended implementation sequence

## Slice C1 — intrinsic trait syntax and authority

1. add implementation origin to TraitDef;
2. accept `intrinsic trait` in parser;
3. retain intrinsic flag in semantic trait headers;
4. reject authored conformances to intrinsic traits;
5. prove compiler-derived evidence still works;
6. migrate canonical dispatch traits to intrinsic spelling;
7. update API presentation/artifacts.

This slice should land before removing the temporary “user conformances are not
permitted” prose workaround from docs.

## Slice C2 — Family optional reflection

1. change source signatures;
2. add precise primitive semantic signatures;
3. regenerate native surface;
4. add exact/pattern source-level tests.

Runtime body should remain unchanged.

## Slice C3 — interception precision

1. weaken MappedArmOf.Source to ArmOf;
2. preserve Site::Sel on Invocation;
3. preserve Site::Sel on Transformation;
4. audit compiler evidence/projections;
5. run semantic/artifact/API tests.

No dispatch algorithm rewrite.

## Slice C4 — SelectorPattern canonical surface

1. settle typed parse-failure consistency with Selector.parse;
2. implement SelectorPattern.parse;
3. add exactly;
4. add setters/subscriptSetters/everything;
5. centralize common-library constructors;
6. regenerate native surface;
7. static-value/metadata/runtime tests.

## Slice C5 — Wave C Telosdoc promotion

1. refresh source shadow;
2. reapply reviewed comments;
3. regenerate Wave C patch;
4. audit non-comment lines against the implemented slices;
5. run Telosdoc reference/example/render checks.

---

# Verification matrix

| Layer | Required evidence |
| --- | --- |
| Parser | intrinsic trait accepted; native/foreign trait rejected |
| AST | trait implementation origin retained/fingerprinted |
| Semantic conformance | authored impl to intrinsic trait rejected |
| Compiler evidence | compiler-derived intrinsic evidence still satisfies bounds |
| Family runtime | exact/pattern option behavior unchanged |
| Family source/native | Option signatures agree everywhere |
| CallSite | Site::Sel preserved through Invocation/Transformation |
| Arm provenance | MappedArmOf.Source is ArmOf, not false Intercepted evidence |
| SelectorPattern common | canonical helpers use one representation |
| SelectorPattern runtime | parse/helpers produce canonical objects |
| Static metadata | helper/parsed patterns round-trip identically |
| Artifacts | revised trait/projection signatures validate |
| Native surface | regenerated records match source |
| Docs | Wave C links/rendering reflect final source |

---

# Failure modes

## intrinsic trait is syntax-only

Symptom:

```telos
intrinsic trait CallSite<S> {}
impl CallSite<Foo> for Fake {}
```

still admits a source conformance.

That defeats the entire purpose of the spelling.

## intrinsic trait blocks compiler evidence

Symptom: generic dispatch/interception code can no longer satisfy CallSite/ArmOf
bounds.

The authored-conformance restriction must not disable compiler-derived evidence.

## Family source says Option but native catalog says raw type

Symptom: source/native conformance failure or generated API still reports
`Selector`.

## Site::Sel is preserved in source but erased in artifacts

Symptom: source checking succeeds but imported metadata/API presentation widens
the selector again.

## Mapped provenance fabricates selection

Symptom: a mapped exposed-arm proof can be used to claim the source arm was
actually intercepted.

This is a soundness error, not just a documentation mismatch.

## SelectorPattern.parse remains pseudo-API

Symptom: `Selector.parse` tells users to call it, docs list it, but source or
native runtime does not expose it.

## Duplicate pattern parser logic drifts

Symptom: common-library parsing and runtime helper construction disagree on
canonical encode/match semantics.

All helpers should be defined in terms of `telos-common::selector`.

---

# Exit criteria

Wave C prerequisites are complete when:

- intrinsic trait is parsed, retained, and semantically sealed;
- canonical dispatch evidence traits use the intrinsic spelling;
- compiler-derived evidence still functions;
- Family selector/pattern observations are typed as optional across source,
  native metadata, generated surface, and tests;
- Invocation/Transformation retain Site::Sel;
- MappedArmOf.Source is declared-arm provenance only;
- SelectorPattern.parse and the ratified canonical helpers are genuinely
  available and use the common canonical representation;
- source/native/artifact/API tests pass;
- refreshed Wave C shadow contains no unresolved semantic fiction.
