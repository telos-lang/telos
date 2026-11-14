# Telos Specifications

`docs/specs/` is the authoritative specification corpus for the current Telos
language, platform, and implementation model. The canonical sequence-literal
and collection-type owners are maintained under `docs/spec/lang/collection`
and are explicitly named below.

The documents in this directory, together with the external owners named below,
define the semantics that implementations, tests, tooling, implementation
plans, and language documentation are expected to preserve. A page explicitly
marked **Proposed** or **Draft** records a prospective contract; it does not
change current semantics until accepted.

> **Authority rule**
>
> When a document in `docs/specs/` owns a semantic domain, it is the canonical specification for that domain. Historical specifications, design drafts, implementation plans, walkthroughs, audits, tests, and implementation details do not override it.

---

## 1. Specification layers

The specification corpus contains three distinct layers.

### Language specifications

Language specifications define source-visible and semantic behavior independent of a particular VM representation.

They include:

- [`bindings-and-fields.md`](bindings-and-fields.md) — runtime binding phase/mutability, uninitialized mutable storage, local initialization proof, and field initialization/mutability;
- [`name-resolution.md`](name-resolution.md) — source-name denotation, lexical/module lookup, shadowing/collisions, unresolved-name states, implicit-receiver fallback, and final resolution certification;
- [`static-evaluation.md`](static-evaluation.md) — compile-time constants, executable static `type` definitions, static control, static calls and the `const` contract, residualization, proof predicates, budgets, and materialization;
- [Sequence Literals](../spec/lang/collection/sequence-literals.md) — homogeneous bracket syntax, collection-family selection, contextual inference, and runtime/static defaults;
- [Collection Families](../spec/lang/collection/collection-families.md) — collection-family index, shared mutable hash-keyed rules, and links to each type contract;
- [`type-level-domains.md`](type-level-domains.md) — classifiers as proper types, the `Kind` language, bound telescope references, classifier elaboration, pack binder classifiers, telescopes and kind polymorphism, and canonical static terms;
- [`typing/type-values.md`](typing/type-values.md) — reified type values, `TypeForm`/`Type`/`SubtypeOf`/`Testable`, the `TypeTest` trait capability, and the type-value protocol; public runtime descriptors are specified in [`typing/runtime-reflection.md`](typing/runtime-reflection.md);
- [`type-members.md`](type-members.md) — type-member declarations, ownership, identity, lookup, application, result domains, and projection normalization;
- [`structural-products.md`](structural-products.md) — Pack/Product/OrderedProduct/UnorderedProduct semantics, ordered/unordered shapes, FieldKey, tails, lookup, and structural iteration (companion: [`tuple-and-record-typing.md`](tuple-and-record-typing.md));
- [`structural-sums.md`](structural-sums.md) — Sum/Variant/Variants reflection, variant families, specialization, and GADT reflection boundary;
- [`tuple-and-record-typing.md`](tuple-and-record-typing.md) — Tuple/Record typing details that compose with the general structural-product model;
- [`generic-constraints.md`](generic-constraints.md) — generic `where` constraints, conformance bounds, associated specialization, generic projection, equivalence, and subtyping constraints;
- [`associated-types.md`](associated-types.md) — trait-owned associated declarations, conformance bindings, and the trait specialization of general type members;
- [`objects/`](objects/) — values, the general class/metaclass model, class instance fields/construction, `object` singleton declarations, runtime algebraic data, traits, and implementation declarations;
- [`objects/characters.md`](objects/characters.md) — Unicode-scalar `Char` values, character literals, exactness, and scalar classifications;
- [`callables/`](callables/) — selectors, arguments, methods, module functions, callable values, closures, references, families, dispatch, execution context, binding, and callable reflection;
- [`bottom-intrinsics.md`](bottom-intrinsics.md) — the reserved bottom-producing calls, their flow and error semantics, bilateral candidate decline, and source/native/artifact correspondence;
- [Collection Families](../spec/lang/collection/collection-families.md) and its linked type pages — source-visible collection contracts; structural Tuple and Record semantics remain owned by [`structural-products.md`](structural-products.md) and [`tuple-and-record-typing.md`](tuple-and-record-typing.md).
- [`numerics/`](numerics/) — the optional `numerics` package and its special-function, statistics, probability, Bayesian, and Monte Carlo APIs.
- [`numeric-math.md`](numeric-math.md) and [`numeric-capabilities.md`](numeric-capabilities.md) — the canonical `universe.math` surface and reusable arithmetic capabilities.

A conforming implementation may choose different internal representations or algorithms provided that the language semantics remain unchanged.

### Platform specification

[`universe.md`](universe.md) defines the canonical Telos Universe package and the semantic relationship among builtin source ownership, module identity, native implementation, prelude visibility, reflection, and tooling.
[`toolchain/package-layout.md`](toolchain/package-layout.md) owns the package source-root convention, `.telos` source classification, and filesystem-to-namespace mapping.
The proposed [`toolchain/`](toolchain/README.md) specification set defines
package and registry authority, installed toolchain selection, build/cache
behavior, artifact inspection, diagnostics, and the Archon/Telos command
boundary. Its individual pages remain proposed until accepted.
The public UTF-8 text API is specified by [`text.md`](text.md). Runtime typing
descriptors, query contexts, capability boundaries, and query outcomes are
specified by [`typing/runtime-reflection.md`](typing/runtime-reflection.md).
Numeric math, random generation, and resource-backed I/O have dedicated owners
in [`numeric-math.md`](numeric-math.md), [`randomness.md`](randomness.md), and
[`io.md`](io.md).

Universe is part of the language platform, but its package architecture is not the general source-language grammar.

### Compiler artifact specification

[`compiler-artifacts/telosc.md`](compiler-artifacts/telosc.md) owns the versioned
portable compiler/executable artifact boundary and source-free loading contract.
Implementation status is tracked separately in PERF003.C2.

### VM and implementation-internals specifications

[`vm/`](vm/) defines the authoritative implementation contract of the Telos VM and runtime.

These specifications may intentionally prescribe internal invariants that are not observable source-language semantics, including bytecode behavior, execution machinery, runtime value/object representation, internal product representation, and singleton-object enforcement.

An implementation-internals rule must not silently redefine language semantics owned by a language specification.

---

## 2. Authority and precedence

Specification authority follows semantic ownership, not file age, implementation status, or textual specificity.

When documents overlap:

1. the specification that explicitly owns the semantic concept governs that concept;
2. a neighboring specification may rely on that concept but must not redefine it incompatibly;
3. VM specifications define realization, not alternative source-language semantics;
4. implementation plans describe how to reach the specification, not what the language means;
5. tests demonstrate behavior but do not become normative when they conflict with the specification.

If two current `docs/specs/` documents appear to make incompatible claims about the same owned concept, that is a specification defect. It must be resolved explicitly rather than by choosing whichever document, implementation behavior, or test is more convenient.

Feature-specific normative specifications remain authoritative over older
registry laws when reconciliation has not yet occurred. A registry divergence
is a specification defect to repair, not an alternate semantic interpretation.

For structural semantics, the intended relationship is:

```text
structural-products.md          semantic authority
tuple-and-record-typing.md      syntax/examples companion
typing/type/type.*              formal law registry, required to agree with the above
```

### Older specification trees

Material outside `docs/specs/` may remain useful for history, rationale, implementation archaeology, or unfinished design work, including directories such as:

```text
docs/spec/
docs/implementation/
docs/decisions/
docs/__unstructured__/
docs/audit/
docs/learn/
docs/theory/
```

Such material is not authoritative over `docs/specs/` unless this corpus
explicitly names a document as the semantic owner for a domain.

The former per-type pages in [`collections/`](collections/) are compatibility
links only; the canonical collection contracts are the pages listed in the
ownership map below.

An accepted decision or implementation checkpoint that changes current language semantics must be reflected in the owning specification. The decision record preserves rationale and history; the specification preserves the current contract.

---

## 3. Semantic ownership map

| Domain | Owning specification |
| --- | --- |
| Runtime binding/field mutability and initialization | [`bindings-and-fields.md`](bindings-and-fields.md) |
| Source-name denotation, lexical/module lookup, shadowing, unresolved states, and final resolution certification | [`name-resolution.md`](name-resolution.md) |
| Static evaluation, constants, static `type` computation, residualization, proof predicates | [`static-evaluation.md`](static-evaluation.md) |
| Homogeneous sequence literal syntax, contextual family selection, and runtime/static defaults | [Sequence Literals](../spec/lang/collection/sequence-literals.md) |
| Collection-family index and shared mutable hash-keyed rules | [Collection Families](../spec/lang/collection/collection-families.md) |
| Proposed `Array<T>` fixed-size mutable sequence target | [`Array<T>`](../spec/lang/collection/Array.md) |
| `Bag<T>` persistent multiset | [`Bag<T>`](../spec/lang/collection/Bag.md) |
| `Bijection<K,V>` persistent partial bijection | [`Bijection<K,V>`](../spec/lang/collection/Bijection.md) |
| `Bound<T>` interval endpoints | [`Bound<T>`](../spec/lang/collection/Bound.md) |
| `Buffer<T>` bounded mutable construction sequence | [`Buffer<T>`](../spec/lang/collection/Buffer.md) |
| `Bytes` mutable octet sequence | [`Bytes`](../spec/lang/collection/Bytes.md) |
| Proposed `Entry<K,V>` explicit mapping association | [`Entry<K,V>`](../spec/lang/collection/Entry.md) |
| `IndexedDict<K,V>` ordered mutable mapping | [`IndexedDict<K,V>`](../spec/lang/collection/IndexedDict.md) |
| `Interval<T>` generic interval | [`Interval<T>`](../spec/lang/collection/Interval.md) |
| `List<T>` mutable dynamic sequence | [`List<T>`](../spec/lang/collection/List.md) |
| `Map<K,V>` mutable mapping | [`Map<K,V>`](../spec/lang/collection/Map.md) |
| `MutableBag<T>` mutable multiset | [`MutableBag<T>`](../spec/lang/collection/MutableBag.md) |
| `OrderedSet<T>` ordered mutable set | [`OrderedSet<T>`](../spec/lang/collection/OrderedSet.md) |
| `Range` lazy numeric interval and iteration source | [`Range`](../spec/lang/collection/Range.md) |
| `RangeMap<K,V>` persistent interval mapping | [`RangeMap<K,V>`](../spec/lang/collection/RangeMap.md) |
| `Set<T>` mutable set | [`Set<T>`](../spec/lang/collection/Set.md) |
| `Slice<T>` read-only sequence view | [`Slice<T>`](../spec/lang/collection/Slice.md) |
| Proposed `Vector<T,N>` immutable statically sized sequence target | [`Vector<T,N>`](../spec/lang/collection/Vector.md) |
| Map and Tuple literal syntax, reserved Set and Range sigils | [`collection-literals.md`](collection-literals.md) |
| Domains, kinds, carriers, pack binder domains, compile-time parameter domains, kind polymorphism | [`type-level-domains.md`](type-level-domains.md) |
| Reified type values and their protocol | [`typing/type-values.md`](typing/type-values.md) |
| Type-member declarations, ownership, identity, lookup, application, and projection normalization | [`type-members.md`](type-members.md) |
| Pack/Product structural typing, ordered/unordered shapes, FieldKey, tails, lookup, iteration | [`structural-products.md`](structural-products.md) — semantic authority (syntax/examples companion: [`tuple-and-record-typing.md`](tuple-and-record-typing.md); formal registry: [`typing/type/`](typing/type/), which must agree) |
| Sum/Variant/Variants structural reflection | [`structural-sums.md`](structural-sums.md) |
| Tuple/Record family typing details | [`tuple-and-record-typing.md`](tuple-and-record-typing.md) |
| Generic `where` constraints and generic evidence | [`generic-constraints.md`](generic-constraints.md) |
| Int, Float, and Rational values, conversions, equality, ordering, and numeric collection keys | [`numeric-types.md`](numeric-types.md) |
| `universe.math` functions, reductions, and numerical errors | [`numeric-math.md`](numeric-math.md) |
| Closed numeric capabilities and arithmetic identities | [`numeric-capabilities.md`](numeric-capabilities.md) |
| Complex values and principal complex mathematics | [Complex Numbers](../spec/lang/numeric/complex-numbers.md) |
| Quaternion values, basis tags, and real/basis embeddings | [Quaternions](../spec/lang/numeric/quaternions.md) |
| Optional `numerics` package index and module boundaries | [`numerics/README.md`](numerics/README.md) |
| Optional special functions | [`numerics/special.md`](numerics/special.md) |
| Optional descriptive statistics and online summaries | [`numerics/statistics.md`](numerics/statistics.md) |
| Optional probability laws, sampling, and support metadata | [`numerics/probability.md`](numerics/probability.md) |
| Bayesian helpers | [`numerics/probability/bayes.md`](numerics/probability/bayes.md) |
| Monte Carlo expectation | [`numerics/probability/monte-carlo.md`](numerics/probability/monte-carlo.md) |
| Explicit random generators and sampling protocol | [`randomness.md`](randomness.md) |
| Resource lifecycle, paths, and asynchronous byte streams | [`io.md`](io.md) |
| Telos package, toolchain, registry, build/cache, inspection, diagnostics, and CLI contracts | [`toolchain/README.md`](toolchain/README.md) — proposed platform specification set |
| Trait-owned associated declarations, bindings, and conformance evidence | [`associated-types.md`](associated-types.md) |
| Source declaration modifiers, access domains, implementation origin, and legacy namespace retirement | [`source-declarations.md`](source-declarations.md) |
| Reserved bottom calls, `Never` flow, structured runtime errors, bilateral candidate decline, and fatal `unreachable()` | [`bottom-intrinsics.md`](bottom-intrinsics.md) |
| Foundational value/object semantics and exactness | [`objects/values.md`](objects/values.md) |
| Unicode scalar values and character literal syntax | [`objects/characters.md`](objects/characters.md) |
| UTF-8 String/Text model and text utilities | [`text.md`](text.md) |
| General class/class-object/metaclass identity, inheritance, hierarchy stability, subclassability, and non-inheritable classes | [`objects/class-model.md`](objects/class-model.md) |
| Class instance fields, defaults, and constructor initialization | [`objects/classes.md`](objects/classes.md) |
| Source `object` declarations, attached classes, canonical-instance semantics, initialization, and typing | [`objects/object-declarations.md`](objects/object-declarations.md) |
| Nominal transparent data objects | [`objects/data-objects.md`](objects/data-objects.md) |
| Runtime closed sums, cases, exact-case semantics, and case construction | [`objects/enums.md`](objects/enums.md) |
| Traits, requirements, witnesses, defaults, conformance, coherence | [`objects/traits.md`](objects/traits.md) |
| Inherent and conformance `impl` declarations | [`objects/impl.md`](objects/impl.md) |
| Callable specification index | [`callables/INDEX.md`](callables/INDEX.md) |
| Selector identity | [`callables/selectors.md`](callables/selectors.md) |
| Argument/parameter shape, rest, and spread | [`callables/arguments.md`](callables/arguments.md) |
| Exact reified methods | [`callables/methods.md`](callables/methods.md) |
| Top-level `fn` module functions | [`callables/functions.md`](callables/functions.md) |
| Complete callable values and `Function` semantics | [`callables/callable-values.md`](callables/callable-values.md) |
| Closures | [`callables/closures.md`](callables/closures.md) |
| Callable-reference expressions | [`callables/references.md`](callables/references.md) |
| First-class callable families | [`callables/families.md`](callables/families.md) |
| Bound methods | [`callables/bound-methods.md`](callables/bound-methods.md) |
| Ordinary selector dispatch | [`callables/dispatch.md`](callables/dispatch.md) |
| Callable lexical/dynamic execution context | [`callables/execution-contexts.md`](callables/execution-contexts.md) |
| Callable reflection | [`callables/reflection.md`](callables/reflection.md) |
| Runtime type reflection and typing-query outcomes | [`typing/runtime-reflection.md`](typing/runtime-reflection.md) — semantic coherence laws remain in [`typing/type/type.reflection-pattern.md`](typing/type/type.reflection-pattern.md) |
| Canonical builtin Universe package | [`universe.md`](universe.md) |
| VM bytecode set and bytecode contracts | [`vm/bytecodes.md`](vm/bytecodes.md) |
| VM execution model | [`vm/vm-execution-model.md`](vm/vm-execution-model.md) |
| VM value/object representation | [`vm/values-and-objects.md`](vm/values-and-objects.md) |
| VM enforcement of `object` singleton cardinality and canonical materialization | [`vm/singleton-objects.md`](vm/singleton-objects.md) |
| VM product representation | [`vm/products.md`](vm/products.md) |

When a new specification is added, this table should be updated if the document becomes the canonical owner of a distinct semantic domain.

---

## 4. Cross-specification rules

### One concept, one owner

A semantic concept should have one primary owning specification.

Other specifications may summarize the rule needed for local context, but they should link to the owner rather than reproducing a second full definition.

For example:

```text
type-member declaration/projection identity and result domains
    owned by type-members.md

trait-associated ownership, bindings, and evidence
    owned by associated-types.md

structural Pack/Product formation and operations
    owned by structural-products.md

static compile-time execution and residualization
    owned by static-evaluation.md

generic T::Item / <T as Trait>::Item syntax
    owned by generic-constraints.md, using the projection model from type-members.md

trait conformance and witness selection
    owned by objects/traits.md
```

The three documents compose; none should invent a parallel conformance or projection model.

### Surface semantics before implementation mechanism

Language specifications state observable and semantic requirements. They should not prescribe:

- query scheduling;
- cache layout;
- incremental invalidation algorithms;
- cancellation propagation;
- solver worklists;
- internal IDs;
- bytecode encodings;
- object layout;
- GC strategy;

unless the implementation choice is itself part of the specified contract.

Such matters belong in implementation plans or `vm/` specifications as appropriate.

### Internal mechanisms cannot create language semantics

Compiler, semantic-analyzer, VM, LSP, reflection, or runtime implementation machinery may realize a language rule, but cannot independently invent a competing rule.

In particular:

```text
parser shape
AST representation
semantic IDs
lowering products
bytecodes
runtime metadata
reflection descriptors
```

are representations of semantic decisions, not independent sources of language meaning.

---

## 5. Source-language conventions

Examples in language specifications must use current Telos syntax and semantic categories.

In particular:

- Telos has no source-level free-function declaration form;
- named user-defined executable behavior is method-based;
- runtime/value category names such as `Function` do not imply a source-level function declaration category;
- ordinary method references use `&object.method(...)` forms;
- associated callable references such as `&Option::Some(_)` refer to supported associated callables;
- trait conformance, subtyping, kinding, and type equivalence are distinct relations.

A specification example that requires unsupported syntax is a specification bug, not permission to extend the language implicitly.

---

## 6. Normative and non-normative content

A specification may contain explanatory examples, diagrams, or implementation notes, but its normative contract should remain identifiable.

Terms such as **must**, **must not**, **is**, **is not**, **requires**, and explicitly named invariants express normative requirements when used to define language or VM behavior.

Examples illustrate the rules. An example does not create a new rule that contradicts the surrounding normative text.

Conceptual data structures or pseudocode are non-normative unless the document explicitly states that their shape is part of the implementation contract.

---

## 7. Specification changes

A change to language or VM semantics should update the owning specification as part of the same design transition.

When changing a specification:

1. identify the semantic owner;
2. update the normative rule there;
3. update dependent specifications only where their local summaries or examples become stale;
4. update this index if ownership or the specification set changes;
5. keep historical plans and decision records as history rather than rewriting them to appear current;
6. update tests and implementation to conform to the resulting specification.

A new feature should not be considered fully specified merely because an implementation plan, ADR, test, or implementation exists.

---

## 8. Specification quality

Authoritative specifications should be:

- **concise** — state the contract without reproducing implementation planning;
- **complete** — cover the syntax and semantic edge cases owned by the document;
- **non-redundant** — delegate neighboring concepts to their owners;
- **representation-independent** for language semantics;
- **explicit about boundaries** — say what the document owns and what it does not;
- **internally consistent** — examples and terminology must obey the rules they illustrate;
- **composable** — related specifications should describe one semantic system rather than parallel models.

The goal of `docs/specs/` is not to preserve every design discussion. It is to provide the smallest complete authoritative description of the current Telos contract.
