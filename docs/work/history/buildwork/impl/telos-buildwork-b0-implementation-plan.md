# Telos Buildwork — B0 Implementation Plan

**Program:** Buildwork structural upgrade  
**Phase:** B0 — Pre-step parser/type-system prerequisites  
**Target branch:** `next`  
**Remote repository:** `telos-lang/telos`  
**Baseline at planning time:** `next == main == c578b21e24ac1d19e81bfd741ac7f99decf219b0`  
**Status:** Implementation plan  
**Primary downstream consumer:** B1 — Errors  
**Secondary downstream consumer:** B2 — Class tower and core placement

---

## 1. Purpose

B0 is the language-enablement phase for the Buildwork migration.

Its job is not merely to make a handful of new spellings parse. B0 must make the source language and semantic model capable of expressing the first B1/B2 declarations in their intended final vocabulary without relying on transitional parser hacks or semantic placeholders.

The phase therefore establishes six foundational capabilities:

1. genuine bodyless `intrinsic type` declarations;
2. the initial `final` member model, including the legal `intrinsic native` combination;
3. supertraits written `trait A |= B`;
4. dispatchable existential types written `any Tr`;
5. combined conformance blocks written `impl A + B for C`;
6. the mechanical core/type naming migration required by the ratified Buildwork vocabulary.

B0 must end with these features working through the complete compiler pipeline: parsing, AST, semantic products, conformance/type checking, lowering where relevant, Universe source bootstrap, artifact generation, artifact-only bootstrap, tooling metadata, and focused regression tests.

B0 deliberately does **not** implement the class-tower rewrite, Error-as-trait migration, structural surfaces, route sets, typed dispatch, reflection descriptors, proxies, or interception. It creates only the language substrate those later phases require.

---

# 2. Why the original B0 row is insufficient

The original roadmap summary was:

> Pre-step parser/type-system prerequisites — `intrinsic type`, initial `final`, naming migrations compile.

That understates the actual dependency boundary.

On the current `next` baseline:

- `TraitDef` has no supertrait representation;
- `ImplKind::Conformance` carries exactly one `trait_ref`;
- `TypeAnnotationExpr` has no existential form corresponding to `any Tr`;
- current normative trait specifications explicitly state that trait objects/existentials and supertraits do not exist;
- `intrinsic` and `native` compete for one `ImplementationKind`, so `intrinsic native` is rejected;
- bodyless `intrinsic type` is not represented as an ordinary type-definition body form.

B1 immediately requires all of the following:

```telos
trait Error {
    message -> String
    cause -> Option<AnyError>
    final native raise() -> Never
}

trait NetworkError |= Error {}

type AnyError = any Error

impl Error + SomeOtherCapability for SomeError {
    ...
}
```

Therefore either B1 would have to absorb foundational type-system work, or B0 must be widened. This plan chooses the latter.

---

# 3. B0 exit definition

B0 is complete only when all of the following are true:

> Bodyless `intrinsic type`, ordinary `final`, the `intrinsic native` combination, supertraits, dispatchable `any Tr`, and combined conformances are semantic features rather than parser stubs; the mechanical naming migration is complete; canonical Universe source compiles from source; a freshly generated Universe artifact boots without source fallback; and no replaced type-form or trait names remain in active compiler/Universe code except deliberate migration compatibility points.

This exit definition is intentionally stronger than “the syntax compiles.”

---

# 4. Scope

## 4.1 In scope

### Syntax and AST

- `intrinsic type X`
- `final` modifier
- `intrinsic native` modifier composition
- `trait A |= B`
- multiple supertraits if the ratified grammar admits `+`
- `any Tr`
- `impl A + B for C`
- mechanical symbol/type/capability renames

### Semantic model

- intrinsic type declaration identity and formation
- final-member metadata and ordinary non-redefinition checks
- supertrait graph, cycle detection, elaborated closure, evidence implication
- existential formation for dispatchable traits
- existential conformance preservation
- combined conformance semantic expansion
- updated canonical builtin-name resolution after renames

### Toolchain integration

- parser tests
- semantic tests
- source indexing
- LSP/token/hover metadata where syntax or names are user-visible
- semantic fingerprints/products affected by AST shape
- compiler artifact schema/version only if persisted representation changes require it
- Universe source bootstrap
- Universe artifact regeneration and source-free bootstrap

## 4.2 Out of scope

B0 must not expand into:

- Error class → Error trait migration;
- `Result::Error` → `Result::Err`;
- `Any` becoming the runtime root class;
- `Value`, `Data`, `SumData`;
- product/sum runtime reparenting;
- `Sum`/`Product` compiler derivation;
- `Variant` reflection;
- structural protocols/surfaces;
- `DispatchWorld`;
- route sets;
- typed dispatch/interception;
- proxy synthesis;
- B3 descriptor/reified-type architecture;
- public `Hash` cutover and keyed-collection witness redesign;
- full operator route migration.

If any B0 feature appears to require one of these, stop and either introduce a narrow compatibility layer or move the work to the owning later phase.

---

# 5. Required specification adoption before implementation

Buildwork documents are future-proposal authority. B0 must not silently make future-proposal rules normative by implementation alone.

Before or together with each implementation slice, amend the current owning specifications narrowly.

| B0 capability | Normative ownership to amend |
|---|---|
| bodyless `intrinsic type` | source declarations; typing/type values; type-level domains |
| `final` | source declarations; class/callable member rules |
| `intrinsic native` | source declarations; native/intrinsic implementation rules |
| supertraits | objects/traits |
| `any Tr` | objects/traits; typing/type values/type formation |
| combined conformance | objects/impl; objects/traits |
| renamed core capabilities | owning Universe/core-trait/iterator/type-test specs |

Do **not** adopt unrelated later Buildwork semantics in the same specification cut.

Each B0 implementation subphase should have a traceable rule set and specification owner.

---

# 6. Implementation sequence

```text
B0.0  Baseline and ownership freeze
  │
  ├── B0.1  Bodyless intrinsic type
  │
  ├── B0.2  final + intrinsic/native modifier model
  │
  ├── B0.3  Supertraits
  │
  ├── B0.4  Dispatchable existential any Tr
  │
  ├── B0.5  Combined conformance impl A + B for C
  │
  ├── B0.6  Mechanical naming migration
  │
  └── B0.7  Universe/artifact/tooling certification
        │
        ▼
       B1
```

The implementation should be serialized where AST/type-representation changes overlap, but validation can be incremental after every subphase.

Recommended internal ordering:

1. B0.0
2. B0.1
3. B0.2
4. B0.3
5. B0.5
6. B0.4
7. B0.6
8. B0.7

The slight preference for combined conformances before existentials is pragmatic: supertrait/conformance data structures should be stabilized before existential witness packaging consumes them.

---

# 7. B0.0 — baseline and ownership freeze

## Objective

Create an exact implementation baseline on `next` before semantic changes begin.

## Required work

Record:

- branch HEAD;
- current `main` relationship;
- working tree cleanliness;
- active Buildwork decision IDs relevant to B0;
- current current-spec owners;
- current Universe artifact provenance/version;
- current compiler artifact schema versions;
- current test/build baseline;
- current Universe source bootstrap status;
- current source-free artifact bootstrap status.

Create or update a B0 checkpoint under the repository's normal implementation-document hierarchy.

Recommended checkpoint facts:

```text
branch: next
starting revision: c578b21e24ac1d19e81bfd741ac7f99decf219b0
main divergence: none at start
B0 authority: adopted current-spec amendments + ratified Buildwork decisions
```

## Required baseline probes

Before editing:

1. parse representative current `intrinsic type data` declarations;
2. confirm bodyless `intrinsic type Never` currently fails;
3. confirm `intrinsic native` currently fails with duplicate implementation modifier;
4. confirm `trait A |= B` currently fails or lacks AST representation;
5. confirm `any Error` currently fails type formation;
6. confirm `impl A + B for C` currently fails;
7. capture current canonical Universe source bootstrap result;
8. capture current artifact-only bootstrap result;
9. capture focused parser/semantic test baseline.

## Exit gate

No production semantic change yet. The team can answer exactly:

- what B0 changes;
- which specifications own each rule;
- which current tests prove the old behavior;
- which artifact/schema surfaces may be affected.

---

# 8. B0.1 — genuine bodyless `intrinsic type`

## 8.1 Required semantic form

The language must support:

```telos
intrinsic type Never
intrinsic type AnyForm
intrinsic type SubtypeOf<B>
```

as real static/type-level declarations with no executable body.

They must not be encoded as `data`.

## 8.2 AST design

Prefer an explicit body state:

```rust
pub enum StaticDefinitionBody {
    Expression(...),
    Block(...),
    Intrinsic,
}
```

over:

```rust
Option<StaticDefinitionBody>
```

Rationale: absence is semantic, not accidental. An explicit `Intrinsic` case prevents malformed/incomplete ordinary `type` declarations from being mistaken for valid compiler-owned forms.

The AST must retain:

- declaration name;
- generic/static parameters;
- result classifier, if any;
- `where` clause;
- source range;
- implementation ownership metadata;
- explicit intrinsic/bodyless state.

## 8.3 Parser rules

Required:

```telos
intrinsic type Never
```

Rejected unless separately specified:

```telos
type Never
native type Never
foreign type Never
```

The parser must distinguish:

```text
intrinsic type <header>             -> intrinsic bodyless declaration
intrinsic type <header> = <expr>    -> only if the source-declaration spec permits it
intrinsic type <header> { ... }     -> only if explicitly permitted
```

Do not accidentally broaden ordinary `type` declarations.

## 8.4 Semantic registration

A bodyless intrinsic type must still receive:

- canonical declaration identity;
- declaration category;
- kind/classifier information;
- generic binder identity;
- source-index identity;
- semantic fingerprints;
- import/export visibility;
- canonical builtin lookup where applicable.

It has no executable static body.

The implementation must not manufacture a runtime class merely because the declaration is nameable.

## 8.5 Migration targets

Primary source targets:

```text
packages/universe/src/typing/types.telos
packages/universe/src/typing/domain.telos
```

Audit current uses of the `intrinsic type data` workaround, especially:

- `Any`
- `Never`
- `TypeForm`
- `AnyForm`
- `SubtypeOf`
- type-test forms
- `BoundType`
- pack/row facade forms

Only migrate declarations actually owned by B0. Do not delete unrelated transitional facades whose replacement belongs to another active type-system phase.

## 8.6 Known implementation seams

Audit at minimum:

```text
telos-ast/src/parser.rs
telos-ast/src/ast.rs
telos-semantic/src/session.rs
telos-semantic/src/typing_builtins.rs
telos-semantic/src/types/classifier.rs
telos-semantic/src/types/annotation.rs
telos-semantic/src/source_index/
telos-semantic/src/db/fingerprint.rs
telos-core/src/modules/semantic_lowering.rs
```

Any `is_intrinsic_facade`, `IntrinsicFacade`, `domain_facade`, or equivalent workaround must be classified as:

- still needed;
- migrated now;
- intentionally deferred.

## 8.7 Required tests

### Parser

- bodyless intrinsic type accepted;
- ordinary bodyless type rejected;
- generic intrinsic type accepted;
- intrinsic type with result classifier accepted where legal;
- malformed declaration produces targeted diagnostic.

### Semantic

- declaration enters canonical catalog;
- correct kind/classifier;
- no runtime class requirement;
- import/export works;
- type application works;
- static use resolves to canonical declaration identity.

### Regression

- existing expression-bodied and block-bodied `type` definitions unchanged;
- existing associated intrinsic type members unchanged unless deliberately migrated.

## 8.8 Exit gate

All B0-owned type forms are expressible without `data` parser workarounds, and source bootstrap reaches the same semantic identities with the new form.

---

# 9. B0.2 — `final` and the intrinsic/native modifier model

## 9.1 Core representation problem

Today `intrinsic` and `native` are mutually exclusive because both occupy one `ImplementationKind`.

Buildwork requires declarations such as:

```telos
final const intrinsic native >>(...)
```

and later:

```telos
final intrinsic is(_ ...)
final intrinsic ===(_ ...)
```

Therefore implementation mechanism and compiler ownership must be separated.

## 9.2 Recommended modifier model

Conceptually:

```rust
enum ImplementationKind {
    Telos,
    Native,
    Foreign,
}

struct DeclarationModifiers {
    implementation: ImplementationKind,
    intrinsic: bool,
    final_: bool,
    const_: bool,
    primitive: bool,
    ...
}
```

The exact structure may differ, but the semantic distinctions must exist independently.

Do not encode `intrinsic native` as an ad-hoc fourth/fifth enum variant. That does not scale to other orthogonal modifiers and recreates the same combinatorial problem.

## 9.3 Lexer/parser

Add/activate `final` as a modifier token in the canonical modifier order.

Required legal combination for B0:

```text
final
final native
final intrinsic
final intrinsic native
```

The exact legal matrix must follow the adopted source-declaration spec.

The canonical order should be enforced consistently.

`intrinsic native` must be accepted only where the Buildwork rule permits it; do not make arbitrary declarations dual-owned.

## 9.4 AST propagation

Every behavior-member shape that can legally be final must retain the flag:

- method;
- getter;
- setter;
- index method;
- class-side member;
- trait default/provided member where legal;
- impl member where legal.

Also propagate the separate intrinsic flag.

## 9.5 Semantic rules required in B0

B0 needs the ordinary finality rules:

- final member cannot be overridden in a subclass;
- final member cannot be replaced by an inherent impl fragment;
- final member cannot be replaced by a trait/conformance route when that would violate the adopted member-resolution rules;
- duplicate declaration diagnostics remain deterministic;
- visibility does not erase finality.

B0 does **not** need yet:

- proxy interception bypass;
- finality under generated protocol views;
- DispatchWorld publication compatibility;
- final-route transform preservation.

Those belong later.

## 9.6 Compiler/native surface

Audit:

```text
telos-core/src/compiler/lib/class_decl.rs
telos-core/src/compiler/lib/
telos-native-surface/
telos-native-meta/
native primitive descriptors/macros
```

The compiler must retain enough metadata to distinguish:

```text
native implementation
intrinsic semantic ownership
final restriction
```

where later phases need it.

## 9.7 Artifact impact

If final/intrinsic ownership is persisted in semantic or executable artifacts:

- bump the owning schema/version;
- update writers/readers;
- reject stale artifacts that would lose the restriction.

If it is not yet persisted, document why B0 does not need a schema bump.

## 9.8 Required tests

### Parser

- `final` accepted in legal locations;
- duplicate `final` rejected;
- order diagnostics;
- `intrinsic native` accepted only in legal form;
- illegal implementation modifier pairs remain rejected.

### Semantic

```telos
class A {
    final f() -> Int = 1
}

class B is A {
    f() -> Int = 2
}
```

must fail.

Also cover:

- getter;
- setter;
- index member;
- class-side member;
- impl replacement.

### Native/intrinsic metadata

A dual-owned member must be distinguishable from:

- ordinary native;
- ordinary intrinsic;
- ordinary Telos member.

## 9.9 Exit gate

The member model can faithfully represent the later B1 form:

```telos
final native raise() -> Never
```

and the later B2 forms:

```telos
final intrinsic is(...)
final intrinsic ===(...)
```

without another AST redesign.

---

# 10. B0.3 — supertraits

## 10.1 Syntax

Required first form:

```telos
trait NetworkError |= Error {
    ...
}
```

If the adopted grammar allows multiple direct supertraits:

```telos
trait X |= A + B {
    ...
}
```

implement it in the same parser shape rather than adding a one-supertrait limitation that immediately needs removal.

## 10.2 AST

Extend `TraitDef` with explicit direct supertrait requirements.

Conceptually:

```rust
pub struct TraitDef {
    ...
    pub supertraits: Vec<TraitRequirementSyntax>,
    ...
}
```

Preserve source ranges per supertrait for diagnostics.

## 10.3 Semantic graph

Build:

```text
direct supertrait edges
        ↓
cycle validation
        ↓
canonical transitive supertrait closure
        ↓
effective requirement/default contract
```

Do not flatten away provenance.

The semantic system must retain enough information to distinguish:

- requirements declared directly by the trait;
- requirements inherited/refined through each supertrait;
- default/provider source;
- associated-type ownership.

## 10.4 Evidence implication

Required rule:

```text
T |= Child
Child |= Parent
----------------
T |= Parent
```

The evidence system should derive this through canonical supertrait elaboration.

Do not create separate ad-hoc conformance rows for every transitive parent unless the existing evidence architecture specifically requires materialized derived evidence. Prefer a canonical derived proof/product.

## 10.5 Cycles

Reject:

```telos
trait A |= B {}
trait B |= A {}
```

and longer cycles.

Diagnostics should show the cycle path.

Self-supertrait:

```telos
trait A |= A {}
```

must be rejected.

## 10.6 Requirement/default collisions

The implementation must define behavior when two supertraits contribute:

- same selector, equivalent contract;
- same selector, incompatible contract;
- same associated-type name;
- defaults from multiple paths;
- diamond supertrait graph.

Use existing trait coherence/member-resolution machinery. Do not invent a parallel supertrait-specific method dispatch model.

## 10.7 Required tests

- direct supertrait;
- transitive supertrait;
- generic supertrait;
- associated specialization through supertrait if supported;
- diamond without conflict;
- conflict;
- direct cycle;
- indirect cycle;
- conformance to child satisfies parent bound;
- absence of child does not imply parent in reverse.

## 10.8 Exit gate

B1 can define error grouping traits entirely through supertraits, with ordinary generic constraints and trait dispatch observing the derived parent evidence.

---

# 11. B0.4 — dispatchable existential `any Tr`

## 11.1 Purpose

B1 requires:

```telos
type AnyError = any Error
```

and catch-all handlers that retain an arbitrary Error-conforming value.

This cannot be represented as `Dynamic`, a nominal wrapper class, or a union of loaded implementors.

## 11.2 AST

Add an explicit type form:

```rust
TypeAnnotationExpr::Existential {
    trait_requirement: TraitRequirementSyntax,
    range: SourceRange,
}
```

or equivalent.

Do not lower `any Tr` syntactically to an ordinary generic application. Existential identity and formation restrictions are semantic.

## 11.3 Type-store representation

Introduce or reuse a canonical semantic type node representing:

```text
∃ T. T |= Tr
```

with the concrete Telos restrictions for dispatchable traits.

The representation must be canonicalized by trait requirement identity and associated specializations.

## 11.4 Formation rule: dispatchable traits only

B0 must implement the minimal ratified dispatchability predicate.

At minimum reject existential formation when the trait contract requires unsupported existential behavior such as:

- associated type information that cannot be retained/selected;
- class-side requirements;
- unsupported `Self` use in argument position;
- other object-safety/dispatchability violations explicitly ruled by Buildwork.

Diagnostics should say *why the trait is not dispatchable*.

Do not silently fall back to Dynamic.

## 11.5 Runtime/witness representation

B0 needs only the representation necessary for B1 and ordinary trait dispatch.

The existential value must preserve:

```text
underlying value
+
conformance/evidence sufficient for dispatch through Tr
```

Avoid baking in the B3 reified-type descriptor ABI.

The B0 representation must be designed so B3 can later replace/enrich exact runtime type metadata without changing user semantics.

## 11.6 Subtyping/conformance behavior

At minimum:

```text
T |= Tr
value: T
      ↓ pack
any Tr
```

and:

```text
any Tr |= Tr
```

for dispatchable `Tr`, as adopted by Buildwork.

The existential must not imply unrelated conformances of the underlying exact type.

## 11.7 Type tests

The implementation should support the adopted visible check form needed by later core-trait work:

```telos
if d is any Tr {
    ...
}
```

If full runtime existential type-test implementation is not yet possible without B3, B0 must at least establish the semantic formation and explicitly document the runtime cut. However, B1's `AnyError` path must be executable before B1 exits.

## 11.8 Required tests

- `any Tr` parses and canonicalizes;
- non-dispatchable trait rejected;
- concrete conformer packs to existential;
- existential dispatch calls trait requirement/default;
- `any Tr` satisfies `Tr`;
- unrelated trait evidence is not exposed;
- generic `T |= Tr` values can be returned/stored as `any Tr`;
- exact underlying value survives a round trip;
- no Dynamic fallback.

## 11.9 Exit gate

An Error-like dispatchable trait can be existentially stored and invoked without requiring the future reified-type descriptor system.

---

# 12. B0.5 — combined conformance blocks

## 12.1 Syntax

Required:

```telos
impl A + B for C {
    ...
}
```

with generic forms:

```telos
impl<T> A<T> + B for C<T>
where ...
{
    ...
}
```

## 12.2 Semantic meaning

This is **not** a single intersection-trait conformance.

It is source sugar for multiple ordinary conformances sharing a declaration body.

Conceptually:

```text
source impl block
  ├── C |= A
  └── C |= B
```

Each conformance retains:

- trait identity;
- target identity;
- generic substitution;
- associated bindings;
- requirement satisfaction;
- coherence ownership;
- diagnostics.

## 12.3 AST options

Either:

1. change `ImplKind::Conformance` to carry `Vec<TraitRequirementSyntax>`, or
2. retain one source `ImplDef` with an explicit list of conformance heads.

Do not eagerly clone the AST block in the parser.

## 12.4 Semantic expansion

Expand one source declaration into canonical per-trait conformance products.

Source ranges and shared-body provenance must remain available so diagnostics do not appear to originate from synthetic duplicate source blocks.

## 12.5 Member satisfaction

A member in the shared block may satisfy:

- a requirement of A;
- a requirement of B;
- equivalent requirements of both.

A member that is meaningful to neither trait must obey the normal rule for conformance-local extra behavior.

Associated-type bindings must be resolved against the owning trait. Ambiguous same-name associated types across A/B require either explicit qualification or a targeted diagnostic according to the adopted spec.

## 12.6 Coherence

Coherence checks run per resulting conformance.

If `C |= A` already exists but `C |= B` does not, the combined block must fail the A side rather than silently treating the whole block as one unique combined identity.

## 12.7 Interaction with `final`

If the combined block attempts to replace behavior prohibited by a final contract/member, the ordinary finality rule applies per conformance route.

## 12.8 Required tests

- two-trait combined conformance;
- generic combined conformance;
- one method satisfying both equivalent contracts;
- distinct methods;
- associated binding ownership;
- duplicate existing conformance;
- one valid + one invalid side fails deterministically;
- coherence diagnostics reference original source block.

## 12.9 Exit gate

B1 can write one concise implementation block for error values that satisfy `Error` plus another ordinary capability without compiler-specific handling.

---

# 13. B0.6 — mechanical naming migration

## 13.1 Principle

Perform vocabulary changes only after the new type/trait substrate is stable.

This phase should be mechanically reviewable. Do not mix semantic redesign into rename patches.

## 13.2 Required B0 rename set

Current Buildwork vocabulary requires at least:

| Old | New |
|---|---|
| `Addable` | `Add` |
| `Subtractable` | `Sub` |
| `Multipliable` | `Mul` |
| `Negatable` | `Neg` |
| `IntegerPower` | `Pow` |
| `Iterable` | `Iterate` |
| `Iterator` | `Iter` |
| `IterableSupport` | `IterSupport` |
| `RealEmbeddable` | `EmbedReal` |
| `BasisRealizable` | `RealizeBasis` |
| `Testable` | `TestOf` |
| `TypeTest` | `Narrow` |
| iterator implementation type suffixes | `...Iter` |

Use the ratified Buildwork documents as the authoritative rename ledger.

## 13.3 Compiler-known identities

Do not search/replace source only.

Audit:

```text
telos-semantic/src/typing_builtins.rs
telos-semantic/src/types/classifier.rs
telos-semantic/src/core_surface/
telos-native-meta/
telos-core compiler special cases
Universe source imports/exports
test fixtures
docs/specs current owners
LSP/hover/keyword docs
```

Example current code that must change:

```rust
testable: find("types", "Testable")?
```

and classifier logic that treats `TypingBuiltin::Testable` specially.

The semantic identity must remain canonical after the rename; do not retain a second active builtin identity under the old name.

## 13.4 Compatibility policy

Prefer a hard source migration inside the repository unless a current public compatibility policy requires aliases.

Do not add aliases merely to keep stale internal fixtures passing if they would create two semantic identities.

If compatibility aliases are necessary, mark them explicitly transitional and schedule deletion.

## 13.5 Deferred naming work

Do not pull B2/B6/B7 changes into B0 unless they are in the ratified mechanical-rename slice.

In particular, avoid mixing:

- full relational-operator relocation;
- `hash` universal-surface removal;
- route-set conversion;
- Number generic routes.

## 13.6 Required tests

- canonical builtin lookup under new names;
- old names absent/rejected where migration is hard cut;
- Universe imports resolve;
- trait constraints continue to work;
- iterator/iteration source fixtures compile with new vocabulary;
- type-test classifier rules still work under `TestOf`/`Narrow`.

## 13.7 Exit gate

No active compiler or Universe semantic rule depends on the superseded B0 names.

---

# 14. B0.7 — Universe, tooling, artifact and certification pass

B0 is not complete when focused unit tests pass.

## 14.1 Universe source gate

Compile canonical Universe from source, bypassing any configured committed artifact.

This gate must prove that:

- new intrinsic type declarations are consumed from source;
- supertraits/combined conformances used by Universe parse and elaborate;
- renamed builtin identities resolve canonically;
- no stale artifact masks source failures.

## 14.2 Artifact regeneration

Regenerate `artifacts/universe.telosc` through the repository's canonical artifact-build path.

Do not manually patch or copy an artifact from a different commit.

Record:

- source revision;
- artifact schema versions;
- build command;
- fingerprint/hash if the repository records one.

## 14.3 Source-denied artifact gate

Boot/compile using the freshly generated artifact with Universe source unavailable or explicitly denied through the repository's existing source-denied test path.

This proves that B0 metadata survived serialization.

## 14.4 Tooling

Audit at minimum:

- syntax highlighting/token classification for `final` and `any`;
- hover/keyword documentation;
- declaration/source index for intrinsic type and supertraits;
- doc rendering of combined conformance;
- formatter/printer round trip if the project has an authoritative formatter;
- semantic fingerprint determinism.

## 14.5 Artifact schema decision

Explicitly record whether B0 required schema changes.

Possible persisted changes include:

- new AST-derived semantic declaration category;
- final flag;
- intrinsic ownership flag separate from native;
- supertrait edges;
- existential type nodes;
- multi-conformance source provenance.

If any existing reader would deserialize the new artifact while losing semantics, the schema must change.

---

# 15. File-level workset

This is an implementation census, not a guarantee that every file must change.

## 15.1 Parser / AST

```text
telos-ast/src/lexer.rs
telos-ast/src/token.rs
telos-ast/src/ast.rs
telos-ast/src/parser.rs
telos-ast/tests/
```

Primary work:

- `final`;
- `any`;
- bodyless intrinsic type;
- supertrait header;
- combined impl head;
- modifier representation.

## 15.2 Semantic type system and declarations

```text
telos-semantic/src/session.rs
telos-semantic/src/declarations.rs
telos-semantic/src/typing_builtins.rs
telos-semantic/src/types/
telos-semantic/src/traits.rs
telos-semantic/src/impls.rs
telos-semantic/src/trait_dispatch.rs
telos-semantic/src/checker/
telos-semantic/src/source_index/
telos-semantic/src/db/fingerprint.rs
telos-semantic/src/export.rs
telos-semantic/src/artifact/
```

Primary work:

- intrinsic type category;
- supertrait graph;
- conformance derivation;
- existential type;
- combined conformance expansion;
- finality checks;
- renamed builtin identities.

## 15.3 Compiler/runtime integration

```text
telos-core/src/compiler/lib/
telos-core/src/modules/semantic_lowering.rs
telos-core/src/native/
telos-core/src/artifact/
telos-core/src/vm/bootstrap.rs
```

B0 should avoid runtime redesign. Changes here should be limited to carrying semantic facts or executing existing trait dispatch through new forms.

## 15.4 Native metadata

```text
telos-native-meta/
telos-native-surface/
```

Only change if B0 semantics are represented in canonical native declarations or persisted native surface metadata.

## 15.5 Universe source

```text
packages/universe/src/typing/
packages/universe/src/collections/
packages/universe/src/
```

Targets include:

- type-form declarations;
- type-test forms;
- renamed traits;
- iterator vocabulary;
- any early B0-only uses of supertraits/combined conformance.

Do not perform B1 Error migration here yet.

## 15.6 Specifications/docs

```text
docs/specs/
docs/work/history/buildwork/
docs/implementation/
```

Create one B0 checkpoint and, if project convention warrants it, per-subphase implementation plans/walkthroughs.

---

# 16. Internal data-model requirements

## 16.1 Do not let syntax dictate semantic identity

These are distinct semantic entities:

```text
trait A + B in an impl head
```

does not create an “A+B trait”.

Likewise:

```text
any Tr
```

is not a nominal declaration and not Dynamic.

And:

```text
intrinsic type X
```

is not a data declaration with zero fields.

The internal representation must preserve these distinctions explicitly.

## 16.2 Provenance

Every synthesized/derived semantic product created by B0 needs source provenance:

- supertrait-derived evidence → child trait edge;
- combined conformance → original source impl;
- existential conformance package → underlying conformance evidence;
- intrinsic type → original declaration.

This matters for diagnostics, IDE navigation, incremental invalidation, and artifact stability.

## 16.3 Incrementality

New dependencies must be represented in fingerprints/dependency graphs.

Examples:

```text
trait B |= A
```

means changes to `A` invalidate elaborated contracts and conformances of `B`.

```text
any Tr
```

formation depends on the dispatchability shape of `Tr`.

```text
impl A + B for C
```

depends independently on A, B, C, the block body, and generic constraints.

Do not hide these dependencies in session-local caches.

---

# 17. Diagnostics requirements

B0 introduces foundational syntax; diagnostics must be usable before later IDE work.

Required targeted classes include:

- bodyless non-intrinsic type;
- illegal modifier combination;
- illegal modifier order;
- override/redefinition of final member;
- supertrait cycle;
- non-trait supertrait target;
- non-dispatchable existential trait;
- illegal existential associated/class-side requirement;
- duplicate trait in combined conformance;
- ambiguous associated binding in combined conformance;
- coherence collision on one side of combined conformance;
- use of retired builtin name where migration is a hard cut.

Avoid collapsing these into generic parse errors or “analysis blocked.”

---

# 18. Test matrix

## 18.1 AST/parser

| Feature | Positive | Negative |
|---|---|---|
| intrinsic type | bodyless intrinsic | bodyless ordinary type |
| final | legal member | duplicate/illegal order |
| intrinsic native | legal sanctioned member | arbitrary duplicate implementation modifiers |
| supertrait | one/transitive/multiple | cycle/non-trait |
| any Tr | dispatchable trait | non-dispatchable trait |
| combined impl | two traits | malformed/duplicate trait head |

## 18.2 Semantic

- canonical declaration identity for intrinsic type;
- supertrait closure;
- transitive conformance evidence;
- coherence;
- existential formation and trait dispatch;
- combined conformance expansion;
- final override rejection;
- renamed builtin resolution.

## 18.3 Compiler/runtime

- trait-provided method invoked through concrete conformer;
- same through existential;
- combined conformance witness callable;
- no new runtime class for intrinsic type/existential;
- no regression to ordinary class/method dispatch.

## 18.4 Incremental

Change:

- a supertrait requirement;
- trait dispatchability;
- one combined-conformance trait head;
- an intrinsic type declaration.

Verify affected semantic products invalidate and unrelated products remain reusable.

## 18.5 Universe/artifact

Mandatory:

```text
canonical Universe from source
fresh artifact generation
fresh artifact source-free bootstrap
```

B0 does not pass if only artifact-backed `VM::new()` works.

---

# 19. Recommended validation commands

Use the repository's current canonical commands at implementation time. At minimum, the implementer should run the equivalent of:

```bash
cargo test -p telos-ast
cargo test -p telos-semantic
cargo test -p telos-core
cargo build --workspace --all-targets
```

Run more focused targets while iterating.

For Universe certification, use the repository's existing canonical:

```text
source bootstrap path
Universe artifact builder
source-denied artifact bootstrap path
```

Do not invent a parallel artifact-generation script for B0.

If the working environment requires the repository's established resource limits or environment variables, preserve them.

---

# 20. Suggested commit structure

Keep semantic review units narrow.

```text
1. buildwork/b0: adopt intrinsic-type and modifier specs
2. buildwork/b0: implement bodyless intrinsic type
3. buildwork/b0: separate intrinsic ownership and add final
4. buildwork/b0: add supertraits
5. buildwork/b0: add combined conformances
6. buildwork/b0: add dispatchable existential any Tr
7. buildwork/b0: migrate core/type vocabulary
8. buildwork/b0: regenerate Universe artifact and close certification
```

If specification changes are conventionally committed with implementation, fold each spec amendment into the corresponding feature commit.

Avoid one giant B0 commit. These changes affect the AST and type system deeply enough that bisectability matters.

---

# 21. Risk register

| Risk | Severity | Mitigation |
|---|---:|---|
| B0 becomes parser-only | Critical | semantic exit gates for every feature |
| `intrinsic native` implemented as enum explosion | High | split implementation mechanism from intrinsic ownership |
| supertraits flattened without provenance | High | retain graph + derived evidence |
| supertrait cycle causes recursive queries | Critical | explicit cycle detection before elaboration |
| `any Tr` implemented as Dynamic | Critical | dedicated existential semantic type |
| existential ABI prematurely frozen before B3 | High | minimal witness representation, no descriptor ABI dependency |
| combined impl becomes synthetic intersection trait | High | expand into independent conformances |
| finality stored only in AST | High | semantic member products carry flag |
| stale artifact hides source failures | Critical | source bootstrap + fresh artifact + source-denied bootstrap |
| renamed builtin identity duplicated by aliases | High | one canonical identity; aliases only if explicitly required |
| B0 drifts into B1/B2 | High | enforce out-of-scope list |
| incremental invalidation misses supertrait changes | High | explicit dependency products/fingerprints |
| tooling silently ignores new syntax | Medium | B0.7 tooling audit |

---

# 22. Stop conditions / escalation triggers

The implementer should stop and escalate rather than improvise if any of these arise:

1. `intrinsic type` requires redefining the static `Kind` model beyond the adopted B0 rule.
2. existential dispatch requires committing to the future B3 descriptor ABI.
3. supertraits require a new dispatch mechanism rather than ordinary trait/default dispatch.
4. combined conformance creates ambiguous associated-type ownership not covered by the adopted spec.
5. `final` requires DispatchWorld or proxy semantics to enforce ordinary subclass/impl redefinition.
6. a proposed mechanical rename changes trait laws or runtime behavior.
7. artifact readers cannot preserve new semantics without an unplanned schema migration.
8. canonical Universe source fails for reasons that imply B1/B2 semantics must be pulled forward.
9. an old compatibility alias would create two canonical semantic identities.

---

# 23. B0 completion checklist

## Specifications

- [ ] bodyless intrinsic type adopted
- [ ] final adopted
- [ ] intrinsic/native composition adopted
- [ ] supertraits adopted
- [ ] existential `any Tr` adopted
- [ ] combined conformance adopted
- [ ] rename ledger adopted in current owners

## Parser/AST

- [ ] bodyless intrinsic type
- [ ] final
- [ ] independent intrinsic/native representation
- [ ] supertrait list
- [ ] existential type form
- [ ] combined conformance head
- [ ] parser diagnostics

## Semantics

- [ ] intrinsic type identity/kind
- [ ] finality validation
- [ ] supertrait closure
- [ ] cycle detection
- [ ] supertrait-derived evidence
- [ ] existential formation predicate
- [ ] existential evidence/dispatch
- [ ] combined conformance expansion
- [ ] per-trait coherence
- [ ] incremental dependencies/fingerprints
- [ ] new canonical builtin names

## Universe

- [ ] B0-owned type forms migrated
- [ ] type-test names migrated
- [ ] iterator/core names migrated
- [ ] no accidental B1 Error migration
- [ ] no accidental B2 tower migration

## Tooling

- [ ] source index
- [ ] semantic tokens
- [ ] hover/keyword docs
- [ ] formatter/printer if applicable
- [ ] doc semantic representation
- [ ] diagnostics

## Artifacts

- [ ] schema impact classified
- [ ] schemas bumped where required
- [ ] fresh Universe artifact generated
- [ ] source-free artifact bootstrap succeeds
- [ ] stale incompatible artifact rejected where semantics require it

## Gates

- [ ] parser suite
- [ ] semantic suite
- [ ] core/runtime focused suite
- [ ] workspace build
- [ ] canonical Universe source bootstrap
- [ ] artifact regeneration
- [ ] source-denied artifact bootstrap

---

# 24. Handoff condition to B1

B1 may start only when this exact source vocabulary is both semantically meaningful and executable where applicable:

```telos
intrinsic type Never

trait Error {
    message -> String
    cause -> Option<any Error>
    final native raise() -> Never
}

trait NetworkError |= Error {}

data ExampleError(_ message: String)

impl Error for ExampleError {
    message -> String = self._message
}

type AnyError = any Error
```

The `Error` declarations above are **not** to be landed during B0. They are the acceptance fixture proving that B0 has eliminated foundational language blockers for B1.

A second fixture should prove combined conformance independently:

```telos
trait A {
    a -> Int
}

trait B {
    b -> Int
}

data Both()

impl A + B for Both {
    a -> Int = 1
    b -> Int = 2
}
```

And a third fixture should prove finality independently:

```telos
class Base {
    final f() -> Int = 1
}

class Derived is Base {
    // must be rejected
    f() -> Int = 2
}
```

When those language mechanisms are validated through canonical semantics and the Universe source/artifact gates pass, B0 is closed and the branch is ready for B1.

---

# 25. Final implementation recommendation

Treat B0 as a **semantic foundation release**, not a syntax-prep patch.

The critical architectural choices are:

1. represent bodyless intrinsic types explicitly rather than as degenerate data;
2. make `intrinsic`, `native`, and `final` orthogonal metadata;
3. model supertraits as a canonical graph with derived conformance evidence;
4. model `any Tr` as a real existential type rather than Dynamic or a wrapper class;
5. model `impl A + B for C` as multiple ordinary conformances sharing source provenance;
6. make the rename phase mechanically separate;
7. certify every change against both Universe source bootstrap and a freshly generated source-free artifact.

If those boundaries are respected, B1 can concentrate on the Error model and B2 can concentrate on the physical class/value ontology without reopening foundational parser/type-system representation decisions.
