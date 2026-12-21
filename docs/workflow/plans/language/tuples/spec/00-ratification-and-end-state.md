# Stable Tuple ratification and end-state

**Status:** Draft implementation authority  
**Workspace:** `docs/workflow/plans/language/tuples`  
**Target branch:** `feat/const-data`
**Owns:** Program scope, identity invariants, migration direction and document authority map.

## Purpose

This document records the selected draft semantic direction of the Stable Tuples program; language-wide ratification remains governed by 43. It defines the end-state that all later specifications in this workspace must preserve while the implementation migrates away from first-class `Pack`.

The program is not a spelling cleanup. It removes a duplicated first-class ordered-product identity and consolidates its useful runtime machinery under `Tuple`, while preserving or improving the specialized compiler representations that make calls, variadics, reflection, slicing, and immutable products efficient.

The architectural rule is:

> **Telos has one first-class immutable ordered structural product: `Tuple`.**

`Record` remains the distinct unordered keyed structural product. Argument transport, symbolic variadic lanes, builders, views, scalar-replaced products, and metadata-backed products may use specialized compiler or VM representations, but none of those representations creates a second public ordered-product type.

## Historical architecture baseline

The design was grounded in the implementation inspected during the original architecture pass. The following observations explain the migration, not the current gate status. Read ../implementation/README.md and ../../../../logs/planning/language/tuples/logs/README.md for live implementation disposition; read the dated logs for evidence and limitations.

At that baseline the semantic store gave `TupleType` and `PackType` the same element representation, the same positional and labeled lanes, and the same anonymous remainder representation. `PackTypeElement` is literally an alias of `TupleTypeElement` in `telos-semantic/src/types/store.rs`.

The baseline subtype implementation projected Tuple and Pack through related ordered-product mechanics; this did not establish identical canonical identity or ordered membership correctness. Runtime Tuple and Pack roots both ultimately pair an anonymous-product descriptor with `ProductStorage`; Pack adds slice/view metadata. Static and executable artifacts duplicate the same shape under separate Tuple and Pack tags. Dynamic Tuple and Pack construction already share the same argument-product builder and differ primarily at finalization.

The invocation system already proves that argument shape and first-class Pack value are separate concepts: ordinary calls use stack argument windows plus `InvocationLayout`, dynamic calls can use a private builder, and shape-aware native consumers can avoid first-class Pack materialization entirely.

The generic product optimizer already supports Tuple but not Pack. Pack is heavily used in metadata APIs despite being the heavier materialized value representation. This is the wrong optimization boundary.

## End-state semantic model

The public value model is:

```text
Tuple
    immutable ordered structural product
    positional lane
    labeled lane
    open variadic type forms
    Unit = Tuple<>

Record
    immutable unordered keyed structural product
```

There is no final public `Pack` type, no `Pack()` value, no `PositionalPack<T>`, `LabeledPack<T>`, or `CompletePack<T>` collection family, and no `EmptyPack`.

The semantic Tuple type may be represented physically by several implementations:

```text
semantic Tuple
    ├── Unit immediate
    ├── compact materialized root
    ├── immutable slice/view
    ├── metadata-backed lazy view
    ├── argument-window-backed virtual value
    └── scalar-replaced compiler virtual product
```

Representation is not observable through type identity, equality, hashing, reflection semantics, or dispatch behavior.

## Call-transport separation

Calls remain specialized.

A fixed call does not allocate a Tuple merely because its arguments form an ordered product. Its physical representation remains a stack window and `InvocationLayout` or an equivalent optimized invocation representation.

A dynamic argument assembly operation may use an unobservable mutable builder. That builder is compiler/VM machinery, not a Tuple value.

A rest binding denotes a Tuple semantically, but may remain an argument-window view until an operation requires a durable first-class value.

The target architecture is therefore:

```text
language semantics
    Tuple
       │
       ├──────────────┐
       │              │
compiler values       invocation machinery
virtual Tuple         ArgumentView
Tuple slice           InvocationLayout
metadata view         ArgumentBuilder
materialized Tuple    stack window
```

The two columns may interoperate, but they are not the same abstraction.

## Structural access separation

Admitted dot component accesses are structural projections, not behavioral message sends. Named dot access is admitted only after the definitive behavioral miss rule of 07.

For:

```telos
let t = ("a", "b", other: "c")
```

the following are structural projections:

```telos
t.0
t.1
t.2
t.other
```

They must not require selector construction, method-table lookup, `doesNotUnderstand`, runtime label search, or a `Dynamic` result.

The semantic analyzer establishes the component and result type. Lowering carries a lane-relative Tuple slot proof (`Positional(i)` or `Labeled(i)`). The compiler either projects an active virtual product directly or emits a dedicated physical Tuple projection.

## Mandatory lookup typing

Explicit Tuple lookups with normative static keys derive their successful result type, presence and optional fixed-slot proof from the shared shape calculus in `25-tuple-lookup-and-slice-shape-calculus.md`. Static result specialization is mandatory independently of physical optimization. Applicable bare-property behavior wins over structural label projection; explicit Symbol lookup retains access to colliding labels.

## Native API separation

A public operation that is fundamentally a primitive representation operation should be directly declared as a typed native operation. The source must not introduce a private `rawX` native member only to wrap it in a public one-line forwarding member.

Composite operations may remain ordinary Telos implementations when they perform useful language-level composition and do not introduce an avoidable representation boundary.

Runtime intrinsics remain an optimization mechanism attached to exact semantic operations. They do not justify duplicate source members.

## Reflection separation

Reflection collections such as type arguments, parameters, members, and routes are semantically Tuples.

They need not be eagerly copied into materialized Tuple roots. Frozen semantic metadata may serve as the backing of a lazy Tuple representation. Size, projection, slicing, and iteration should operate on that backing directly and reify nested descriptors on demand.

## Artifact separation

Portable artifacts eventually contain one proper ordered-product semantic identity: Tuple.

Pack-specific proper-type nodes, static values, anonymous-product kinds, constant recipes, runtime type recipes, reflection variants, and Pack-value construction instructions are retired according to 34. Historical readers, if explicitly supported under 31, are not canonical producers.

Argument transport instructions survive where necessary (35). Their names are not the retirement criterion.

## Ratified invariants

| ID | Invariant |
| --- | --- |
| `ST-I01` | Tuple is the sole first-class ordered structural product. |
| `ST-I02` | Record remains the separate unordered keyed structural product. |
| `ST-I03` | Unit is exactly the nullary Tuple value and type. |
| `ST-I04` | No proper public Pack type/value identity exists in the completed implementation; legitimate kinded lanes and isolated historical readers are separate. |
| `ST-I05` | Invocation transport is compiler/VM machinery, not a first-class product value. |
| `ST-I06` | A fixed call does not allocate Tuple solely to transport arguments. |
| `ST-I07` | A rest binding denotes Tuple but may remain physically virtual. |
| `ST-I08` | Admitted dot component access is structural projection; canonical explicit lookups remain callable operations even when optimized to the same read. |
| `ST-I09` | Statically proved labeled Tuple access never requires Tuple-specific `doesNotUnderstand`. |
| `ST-I10` | Tuple physical representation is not source-observable. |
| `ST-I11` | Qualified root-backed slices and lane projections share immutable backing with O(1) physical mapping work (15); type reconstruction and other observations have separate costs. |
| `ST-I12` | Reflection Tuple sequences may remain metadata-backed and lazily reified. |
| `ST-I13` | The final artifact model contains no proper Pack identity. |
| `ST-I14` | The final VM contains no Pack object and no EmptyPack representation. |
| `ST-I15` | Internal symbolic variadic-lane IR may remain specialized without becoming a second public type. |
| `ST-I16` | Compatibility Pack syntax is temporary migration syntax only and canonicalizes to Tuple semantics. |
| `ST-I17` | Required entries are ordered lane prefixes; unknown contributions cannot move later fixed entries ahead of them. |
| `ST-I18` | Static-key typing is mandatory, independent of presence, slot and optional physical acceleration. |
| `ST-I19` | Named dot uses ordinary behavioral resolution first; only definitive miss permits structural fallback. |
| `ST-I20` | Portable types preserve canonical declaration identity, not just admission equivalence. |
| `ST-I21` | Serialized semantic facts do not by themselves establish executable authority. |
| `ST-I22` | Portable checked products preserve operation identity independently of physical lowering. |
| `ST-I23` | Scoped Tuple validation is contextual to lexical binder authority. |
| `ST-I24` | Static portability distinguishes visible semantic identity from backing dependencies. |
| `ST-I25` | Portable residual construction preserves unresolved dependencies and required evaluation order. |
| `ST-I26` | Native result recipes establish compatibility with the actual constructed runtime value. |
| `ST-I27` | Private argument assembly cannot become a first-class guest value. |
| `ST-I28` | Executable coordinate limits do not redefine abstract Tuple shape semantics. |
| `ST-I29` | Compatibility translation preserves complete ordered-product authority or rejects the input. |
| `ST-I30` | Representation-only changes do not inherently invalidate canonical semantic facts. |
| `ST-I31` | Invalid artifact products cannot become published trusted authority. |
| `ST-I32` | Universe source, compiler-derived contracts, native anchors and actual runtime producers migrate coherently. |
| `ST-I33` | Proper rest binding types, admitted argument mappings and kinded lanes are distinct products. |
| `ST-I34` | Proper Pack retirement requires absence of canonical identity publication, not absence of Pack spelling. |
| `ST-I35` | Private lane, invocation and builder machinery retains specialized authority without creating a second proper product. |
| `ST-I36` | Static product definition, lexical binding/version, dynamic value instance and physical storage are distinct; optimization preserves complete evaluation and checked authority. |
| `ST-I37` | Product fusion composes visible coordinates and authenticated operation capabilities without changing semantic types or effects. |
| `ST-I38` | Realization reconstructs evaluated constituents with validated exact type, lifetime and path authority; optional optimization failure uses checked fallback. |
| `ST-I39` | Storage transfer requires validated ownership, layout, rooting and publication; allocation, encoding, copying and retention are separately measured. |
| `ST-I40` | Conformance observations do not contextualize the tested source; only actual qualified observations count as passes. |
| `ST-I41` | Source-denied and incremental qualification requires independent receiving authority, actual acquisition/reuse evidence and cold-control parity. |
| `ST-I42` | Physical qualification requires nonvacuous positive path witnesses and separates semantic parity, emitted proof, measured work, complexity and observer-off performance. |
| `ST-I43` | Release requires complete applicable gate evidence, coherent publication and explicitly ratified normative supersession. |

## Normative authority map

These documents form a coordinated draft, not competing specifications. Resolve any remaining conflict by subject ownership:

| Subject | Owning specification |
| --- | --- |
| Public identity, end state, migration invariants | 00 |
| Value topology, equality, labels, construction semantics | 01 |
| Shape formation, canonicalization, ordered-prefix subtyping and inferred construction bounds | 02 |
| Variadic binders and symbolic lane composition | 03 |
| Unit and empty values | 04 |
| Public type members and structural transformations | 05 |
| Dot ordinal grammar and admission | 06 |
| Named dot resolution and behavioral precedence | 07 |
| Canonical checked projection identity and site-specific semantic obligations | 08 |
| Executable structural lowering | 09 |
| Universe declarations and public API | 10 |
| Native binding and ABI | 11 |
| Optional runtime intrinsic authority | 12 |
| Explicit lookup runtime/error contracts | 13 |
| Physical runtime carriers | 14 |
| Runtime view coordinate algebra | 15 |
| Realization, lifetime and escape | 16 |
| Invocation admission and residual capture | 17 |
| Private builder execution | 18 |
| Static backing, interning and dependencies | 19 |
| Static evaluation and residualization | 20 |
| Type reflection descriptor algebra | 21 |
| Metadata backing and acquisition snapshot | 22 |
| Reflection fusion | 23 |
| Runtime type recipes, membership and validation | 24 |
| Lookup facts, mandatory static result refinement and slice typing | 25 |
| Portable proper/scoped semantic graphs, contextual relocation | 26 |
| Portable checked products, site dependencies and semantic verification | 27 |
| Portable static values, backing closure and residuals | 28 |
| Portable runtime type/value recipes and native result adaptation | 29 |
| Executable use-site validation, operand and builder protocol | 30 |
| Artifact versioning, compatibility, publication and reuse | 31 |
| Universe and package source migration, native coherence | 32 |
| Variadic/rest producer and reification cutover | 33 |
| Proper Pack identity deletion and negative authority gate | 34 |
| Private lane/transport classification and optional consolidation | 35 |
| Virtual product provenance, scalar replacement and eligibility | 36 |
| Shared operation composition, fusion and elision | 37 |
| Realization planning, compiler integration and path-valid caching | 38 |
| Allocation accounting, storage transfer and scratch reuse | 39 |
| Functional conformance, observation and coverage | 40 |
| Source-denied, adversarial and incremental qualification | 41 |
| Physical complexity, allocation and benchmark qualification | 42 |
| Final acceptance, normative supersession and release | 43 |

Cross-document summaries are informative restatements of the owner rules, not independent alternatives. Specs 26–31 own portability and publication, not a new shape calculus or public API. Specs 32–35 own coherent source/producer migration, proper identity retirement and surviving private machinery. Specs 36–39 own the optimizer integration and physical cost model, not a second semantic calculus or a mandatory general SSA optimizer. Specs 40–43 own the functional, portable, physical and release qualification contracts. Existing language semantics and final Tuple surface remain owned by 01–25. In particular 31 governs all historical artifact admission statements elsewhere; authorized compatibility conversion is conditional, not a universal Pack-to-Tuple rewrite. In particular 25 does not redefine invocation admission, value identity, public error semantics or physical representation. All draft contracts remain subject to implementation qualification; specification completion is not a claim of production implementation or final language-wide ratification.

## Migration rule

During migration, old Pack source syntax may be accepted through explicitly documented canonical elaboration paths. Historical compiled products are a separate compatibility problem: spec 31 owns their admission, with reject/rebuild as the default for incompatible proper Pack artifacts. A successful legacy decode or recoverable label order alone does not authorize semantic or executable translation. New semantic producers should progressively stop creating Pack identity.

The migration is complete only when the source, semantic store, runtime, reflection model, optimizer, static evaluator, executable schema, portable artifact schema, and canonical specifications all agree on the single Tuple identity. Follow the producer/consumer sequence in 32–34; classify retained private machinery using 35 rather than deleting it by name.

## Non-goals

This program does not require every Tuple operation to become native, every Tuple to become heap allocated, every symbolic variadic compiler node to be renamed immediately, or every call to materialize a Tuple.

It also does not merge Record with Tuple. Ordered and unordered structural products retain distinct topology and semantics.

## Supersession

This workspace intentionally conflicts with currently accepted Pack-specific language rules, including the first-class Pack identity and `Pack() != Unit`. Those documents remain historical evidence of the previous architecture. Stable Tuples must eventually amend or supersede their normative statements as part of the final documentation migration.

## Specification completion and conformance gate

The following decisions close the remaining semantic alternatives for this draft:

- Arity is abstractly unbounded but every inhabitant is finite; physical capacity is a resource boundary, not a source type rule (02, 25).
- Canonical declaration identity, relation equivalence and executable inhabitance are distinct (02, 05, 24). Preserve required bottom entries and distinct unconstrained/typed-Any descriptors.
- One canonical join and one lookup calculus own result typing. Proven canonical union calls construct a compatible Option of the joined payload, rather than relying on ADT variance (25, 11).
- Ordinary source diagnostics are determined by checked source evidence, not later optimizer specialization; required static evaluation must not silently widen on exhaustion (20, 25).
- Legacy Dynamic default/orElse multiplexors and get(Int) are not part of the final API (10). Migration can use typed source adapters only.
- Final portable products carry authenticated canonical authority and reject incompatible legacy evidence; physical representation is never a semantic identity (08, 24).

These are target contracts, not assertions that the current compiler implements them. Implementation choices may vary where this document family specifies equivalent admissible mechanisms; variation must not change checked types, value observations, diagnostics, or portable authority.

### Conformance obligations

The source fixtures under ../fixtures are executable target examples, not a second normative specification. An expectation conflict is resolved by the owning specification and the fixture corrected; never weaken a contract to match an incidental compiler result. TelosDoc Expectations is a separate observational tooling feature (general authority in ../../../tooling/expectations/spec/00-overview-and-authority.md; Tuple corpus integration in ../impl-spec/08-expectations-migration-and-qualification.md), not a Tuple language construct. Historical fixture syntax is a migration input.

| Contract domain | Owner(s) | Principal source inputs |
| --- | --- | --- |
| Value topology, equality, runtime identity | 01, 14, 24 | tuple-value-identity, tuple-escape-and-forwarding |
| Formation and ordered admission | 02, 18, 24 | tuple-construction, tuple-subtyping, negative/*label*, negative/*tail* |
| Generic lane capture and substitution | 03, 17 | tuple-variadic-lanes, tuple-rest-capture, tuple-type-members-and-generics |
| Empty and bottom shapes | 04, 05 | tuple-unit-and-bottom, tuple-type-reflection |
| Dot access and behavioral resolution | 06–09 | tuple-structural-projection, tuple-union-receivers, negative/*ordinal*, negative/*projection* |
| Static/runtime key and operation authority | 10–13, 25 | tuple-lookup, tuple-key-authority, tuple-option-results, tuple-extreme-coordinates, tuple-runtime-errors |
| View topology, realization, effects | 14–18 | tuple-slicing, tuple-evaluation-order, tuple-escape-and-forwarding |
| Static values and evidence | 19–20 | tuple-static-evaluation |
| Descriptor and metadata semantics | 21–23 | tuple-type-reflection, tuple-reflection-sequences |
| Portable types, checked evidence, static values, recipes and executable validation | 26–30 (semantic contracts 08, 09, 19, 24, 25) | artifact-roundtrip/provider and consumer; host corruption tests |
| Compatibility, publication and reusable authority | 31 | source-denied acquisition, rollback, version and dependency mutation tests |
| Universe, rest producers and proper identity retirement | 32–35 | package dependency closures, reified Message/Invocation, variadic replay, negative proper Pack emission/publication |
| Physical acceleration | 09, 12, 15–17, 22–23, 36–39 | optimization/tuple-fusion; uninstrumented compiler/VM observations, enabled/disabled parity and allocation attribution |
| Functional observation and coverage | 40 | Independent oracle, actual host and source observations, stable negative phases |
| Source-denied and incremental authority | 41 | Hermetic package chain, cold-control comparison, mutation and publication checks |
| Performance qualification | 42 | Dynamic work, complexity, memory and matched observer-off measurements |
| Final release and normative supersession | 43 | Versioned evidence manifest, complete mandatory gate ledger, canonical language documentation and explicit ratification |

Source fixtures with expected rejection must fail at the specified phase for the specified reason; arbitrary failure does not satisfy the gate. The independent algebra in ../scripts/cases is a restricted reference model, not the full production type lattice. Semantic, runtime, static, artifact and performance conformance must be qualified separately. No parser-only result or correct stdout is evidence of exact inferred types, validated recipes, or eliminated allocations.

Final release requires the complete implementation and qualification gates in ../impl-spec/00-implementation-architecture.md and portable authority, migration, applicable optimization and qualification requirements in 26–43, source-free round trips, malformed artifact rejection, preservation of ordinary source and runtime behavior under optimization toggles, and migration/supersession of earlier language-wide Pack specifications. The initial semantic scope is bounded by the ratification below; passing the independent reference suite is not production conformance. Later richer slice precision, public Symbol type projections, and more aggressive physical optimizations are not implicit requirements of this scope.

## Targeted audit reconciliation — initial scope decisions (2026-12-10)

The raw-affine slice proof in 25 is normative; finite sampling of descending-normalized bounds is not sufficient. Semantically equivalent proven upper bounds receive identical prefix-removal precision. Preserve the existing declared Unconstrained versus Typed(Any) reflection distinction and equal admission domains (02/24), and the common-coordinate structural dot admission rule (06/07/25). A union whose required label has differing coordinates remains available via explicit Symbol subscript/get, not named structural dot. Preserve prefix/tail proper types and the deterministic initial slice envelope; retain exact symbolic variadic composition where already supported. Richer fixed-suffix/cardinality evidence, finite-union synthesis from a single open slice image (not ordinary per-alternative union receiver typing required by 25), partial per-lane slice refinements, and guaranteed variable-coordinate named projection are separate future semantic extensions, not prerequisites or optimizer-dependent type changes. These scope decisions deliberately avoid changing ratified identity and projection semantics during a correctness repair. The implementation review may propose subsequent explicit revisions.
