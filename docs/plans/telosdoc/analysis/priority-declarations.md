# Priority declarations for the first Universe documentation pass

This plan does not assign equal documentation depth to every exported declaration. The first pass targets declarations with the highest **semantic leverage**: APIs whose meaning determines how developers understand the rest of Telos, or whose misuse creates systematic errors across ordinary code.

## Selection criteria

A declaration is included in P0, P1, or P2 when several of these are true:

- it defines a foundational language concept rather than a narrow library facility;
- developers routinely encounter it in signatures, diagnostics, reflection, or generated documentation;
- it has a nearby abstraction that is easy to confuse with it;
- generic code depends on semantic laws not visible from the declaration syntax;
- the declaration is syntactically small but conceptually dense;
- incorrect assumptions about it propagate into many unrelated APIs;
- the current comment is absent, implementation-oriented, or too terse to support correct use.

The first wave deliberately progresses from **language-model foundations (P0)** through **everyday semantic contracts (P1)** to **high-leverage developer surfaces (P2)**. Specialized domain libraries remain deferred.

## P0 — language-model foundations

| Declaration | Why it needs rich documentation | Required developer outcome |
| --- | --- | --- |
| `Any` | Root class and top proper type. The duplicate `intrinsic type Any` must be removed so one declaration owns the public concept. Current docs also leak invariant IDs and compiler ownership. | Understand top-type role, universal operations, `class`, semantic `is`, value identity `===`, and that the `Any` class object is the runtime value of the top proper type. |
| `Object` | Root of reference-identity objects; easy to conflate with `Any` or `Value`. | Know when identity-bearing objects differ from structural values. |
| `Value` | Defines immutable structural-value stratum. | Know value semantics vs object identity and why value types are immutable. |
| `Data` / `SumData` | Root product/sum value categories. | Understand what ordinary `data` and sum declarations represent without VM terminology. |
| `TypeForm<K>` | Core classifier for reified type-level forms. | Understand a form as a value carrying a kind, and when to preserve `K`. |
| `AnyForm` | Heterogeneous supertype of forms. | Distinguish `AnyForm`, `Type`, and `Any`. |
| `Type` | Proper type values. | Understand that proper types classify values and are a subset of forms. |
| `Kind` | Classifier of type-level forms. | Distinguish kinds from types; understand `Type` vs arrow kinds. |
| `SubtypeOf<B>` | Static subtype-bounded type values. | Distinguish subtype evidence from runtime testability. |
| `TestOf<B>` / `Narrow<B>` | Runtime membership/narrowing capability. | Understand safe runtime membership and narrowing without compiler-kernel vocabulary. |
| `Meta<C>` | Statically typed class-object classifier. | Distinguish `Meta<C>`, `Class`, and `Metaclass`. |
| `Class` | First-class class objects. | Understand class objects as runtime values that denote instance domains. |
| `Metaclass` | Runtime classes of class objects. | Understand class-side behavior and parallel inheritance. |
| `Behavior` | Shared reflection surface for classes and metaclasses. | Understand what can be reflected and what `hasInstance` means vs semantic `is`. |
| `Never` | Bottom proper type. | Understand uninhabited type and its use in impossible/non-returning positions. |
| `Dynamic` | Gradual boundary, not a proper type. | Avoid treating dynamic typing as another `Type` value. |

These declarations should form one coherent conceptual graph. Each comment may repeat one or two sentences where doing so prevents a category error, but they should not each re-teach the entire model.

## P1 — everyday semantic foundations

| Declaration | Why it matters | Required developer outcome |
| --- | --- | --- |
| `Option<T>` | Standard absence model. | Know when absence is appropriate, how transformations preserve absence, and why `None` is not a null object. |
| `Result<T,E>` | Standard recoverable failure model. | Know when to return `Result`, propagation behavior, and when extraction is appropriate. |
| `Iter` | Stateful traversal cursor. | Understand consumption, exhaustion, laziness, and one traversal in progress. |
| `Iterate` | Source-side iteration capability. | Understand creation of cursors, distinction from `Iter`, and that the trait alone does not guarantee fresh/repeatable traversal. |
| `Eq` | Equality law used by generic code. | Understand equivalence laws and semantic equality vs identity. |
| `Hash` / `KeyEq` | Canonical key semantics for hashed collections. | Distinguish public `==`, exact sameness `===`, key equivalence, and compatible hashing. |
| `PartialOrd` / `Ord` / `Ordering` | Ordering contracts. | Understand unordered comparisons, total ordering, and consistency with equality. |
| `Error` | Root raised-error control flow. | Distinguish raised errors from `Result`-based recoverable outcomes. |
| `Unit` / `Bool` | Foundational scalar/control values. | Understand Unit as the one-valued empty tuple and Bool as a closed two-variant truth type. |

## P2 — high-leverage developer surfaces

| Area | Declarations | Required developer outcome |
| --- | --- | --- |
| Dispatch identity | `Selector`, `SelectorPattern`, `Message` | Understand exact message identity, selector families, and typed first-class invocation values. |
| Callable reflection | `Function`, `Closure`, `Method`, `BoundMethod` | Distinguish general callable values, lexical closures, reflected implementations, and receiver-bound methods. |
| Family dispatch | `Protocol`, `Family`, `UnboundFamily`, `AssociatedFamily`, `Invocation`, `Proceed` | Understand callable-surface capabilities, live dispatch, binding, associated surfaces, and interception continuation. |
| Type reflection | `TypeDescriptor`, `TypeShape`, `DeclarationRef` | Distinguish semantic type value, one-level type shape, runtime type descriptor, and runtime class. |
| Structural products | `Tuple`, `Record`, `Pack`, type-pack projections | Understand shape as part of type and choose tuple vs record vs pack vs nominal data. |
| Core sequences | `List`, `Array`, `Vector`, `Buffer` | Choose by mutability, growth, static dimension, and bounded construction semantics. |
| Keyed collections | `Map`, `MutMap`, `Set`, `MutSet` | Choose persistent value vs mutable identity and understand key equivalence/encounter order. |
| Concurrency | `Future`, `CompletionSource`, `Fiber`, `FutureSubscription` | Distinguish consumer outcome, producer settlement, low-level cooperative execution, and detachable readiness observation. |

## P3 — deferred second wave

After production migration of P0–P2, continue with detailed reflection/declaration metadata, attributes, numeric/algebraic protocols, text/indexing, ranges/slices, specialized collections, resources/I/O, and other domain-specific Universe APIs. These are important but are not prerequisites for the initial coherent developer model.

## Richness budgets

The target is not uniformly long comments.

| Category | Typical target |
| --- | --- |
| P0 category boundary | 3–7 short paragraphs, 1 compact example/diagram, explicit contrast |
| P0 simple extremal type (`Never`) | 1–3 paragraphs plus one use example if valuable |
| P1 foundational data type | 3–5 paragraphs, one usage example |
| P1 law-bearing trait | 2–4 paragraphs focused on laws and interoperability |
| P2 high-leverage surface | 2–5 short paragraphs centered on category, choice, and one critical semantic distinction |
| Individual obvious member | one sentence or no comment |
| Critical member with non-obvious semantics | summary + one short explanatory paragraph |

## Editorial constraints

The planned comments must:

1. make the opening two or three lines valuable in an IDE hover;
2. define a concept before introducing its edge cases;
3. use one canonical public vocabulary;
4. put “when to use” guidance only where a real choice exists;
5. avoid implementation terms such as “canonical kernel”, witness synthesis, registry ownership, or invariant IDs;
6. avoid overloading class-level docs with every method detail;
7. prefer one contrastive example over several trivial examples;
8. keep advanced details on the declaration that owns them.

The source drafts in this directory are intended to be close enough to production Telosdoc that they can later be transferred into `packages/universe` with only syntax/support adjustments such as `@since`.
