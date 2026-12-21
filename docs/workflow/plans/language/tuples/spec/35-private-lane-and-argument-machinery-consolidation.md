# Private lane and argument machinery consolidation

**Status:** Draft normative boundary and implementation migration specification.
**Depends on:** 03-variadic-binders-as-tuple-values.md, 05-tuple-type-member-algebra.md, 16-tuple-realization-materialization-and-escape.md, 17-invocation-windows-and-tuple-rest-capture.md, 18-private-argument-assembly-and-forwarding.md, 26-portable-tuple-semantic-type-graphs.md, 30-tuple-executable-instructions-and-validation.md, 31-artifact-versioning-compatibility-and-publication.md, 32-universe-tuple-surface-migration.md, 33-variadic-and-rest-producer-cutover.md, 34-proper-pack-identity-retirement.md.
**Owns:** Classification, consolidation and optional terminology migration of surviving lane/transport machinery. Does not change language grammar, kind algebra or public Tuple API.

## Purpose

Pack retirement must not sacrifice specialized compiler representations or make fixed calls allocate a Tuple. The desired separation is a proper immutable ordered-product value, kinded lane composition, admitted argument transport, and private construction state. Existential packing and other unrelated concepts are not part of proper Pack retirement.

## Classification procedure

For every Pack-named declaration, enum case, field, opcode, schema tag, diagnostic or function, classify its actual producer, consumer and authority rather than its spelling.

| Class | Test | Disposition |
| --- | --- | --- |
| Proper value/type | Can source observe a separate ordered-product class/type/value? | Migrate and retire under 34 |
| Proper Tuple bridge | Produces canonical Tuple from kinded lane composition? | Preserve and extend |
| Kinded lane IR | Represents compile-time variadic sequence, classifier, mode or concatenation? | Preserve if meaning is valid |
| Invocation transport | Represents admitted argument lanes/layout or call-key evidence without guest identity? | Preserve |
| Private mutable assembly | Reserved labels, staged values, builder state before publication? | Preserve, enforce lifecycle |
| Physical backing/view | Representation of immutable product storage, not type identity? | Transfer to Tuple |
| Existential packing | Trait witness/carrier or existential coercion unrelated to ordered product? | Out of scope |
| Historical wire/diagnostic | Supported reader, rejected tag, historical test or migration text? | Isolate under 31 |
| Ambiguous | Mixed role or unclear public reachability? | Inspect; no deletion or unchecked retention |

A shared structure may have multiple roles. Split or adapt its boundaries when a proper-value producer and a private lane producer are currently conflated. Classify field by field if necessary; a name such as PackFromPacks is not proof that the node is kinded. Its result kind and public identity determine disposition.

## Current lane machinery

| Source | Surviving mechanism or boundary |
| --- | --- |
| telos-semantic/src/types/kind.rs | KindData::PackRepr { lane, element }, PackLane |
| telos-semantic/src/types/parameter.rs | GenericParameterMode |
| telos-semantic/src/types/id.rs | Positional/labeled/complete lane kind IDs |
| telos-semantic/src/types/store.rs | TypePack, LabeledTypePack, CompleteTypePack, TupleFromPacks, CallableFromPacks, classifier_of_kind, extraction and concat |
| telos-semantic/src/types/projection.rs | normalize_pack_concat and kinded lane projections |
| telos-semantic/src/types/fits.rs | Kind/argument fitting |
| telos-semantic/src/types/type_lambda.rs | Scoped kinded lane terms, projections and shared shape carriers |
| telos-semantic/src/types/artifact.rs | KindV1::PackRepr and legacy kind import/export |
| telos-semantic/src/static_value/store.rs | PackRepr-kind handling; distinguish lane reification from proper static values |
| telos-ast/src/ast.rs | RestMode, syntax mode and static classifier syntax |
| telos-type-meta/src/kind.rs, generic.rs, declaration.rs | PackLaneRef, GenericParameterModeRef, RestModeRef |
| telos-compiler-artifact/src/semantic/type_store.rs | Kinded lane and proper Tuple-from-lanes wire cases |
| telos-compiler-artifact/src/executable/semantic.rs | TypePack/LabeledTypePack/CompleteTypePack recipes; callable rest contracts |

KindData::PackRepr is useful, but its existing classifier_of_kind constructs a proper open Pack. Retain the kind and replace the classifier boundary with the proper Tuple lane classifier under 03/33. Likewise a scoped carrier named ScopedPackType can encode OpenTuple; its name does not require removing the shared representation before its users migrate.

The source Universe currently exports intrinsic TypePack, LabeledTypePack and CompleteTypePack in tuple.telos, with Map and complete lane projections. They are not the same declarations as proper Pack aliases. Audit their public source reachability and result kinds separately. Under 03/05, public proper classifiers and Tuple type members return proper Tuple forms; internal lane algebra survives. Do not leave an independently observable proper lane product under a new name. If explicit kind syntax or kind reflection exposes a lane representation concept, preserve the legitimate kind semantics and ordinary kind diagnostics; retiring a proper product is not a decision to delete expressive kind syntax. Remove or isolate obsolete Universe lane exports only after the canonical expansion/normalization paths and actual callers no longer need them. Any change to public kind syntax requires separate language authority.

## Proper/kinded boundary

~~~text
Proper Tuple shape or static Tuple of Type values
    -> checked lane extraction / static domain classification
    -> kinded positional, labeled or complete lane
    -> concatenate, map, substitute, normalize
    -> checked proper application or value reification
    -> canonical Tuple / Unit
~~~

A proper Tuple TypeId cannot be substituted directly for a kinded lane ID. A lane kind classifier is a proper type but not the kind itself. Exact symbolic composition, ordered labels, independent open bounds and binder scope remain intact through the bridge. Do not convert a symbolic term into a concrete finite vector just to reuse old TypePack code; do not discard tail bounds. Unresolved and invalid are not empty.

TupleFromPacks may remain a proper Tuple-producing bridge; PackFromPacks is a proper legacy Pack producer and is migrated/removed. CallableFromPacks describes callable parameter composition, not a proper product owner. Keep its callable semantics. A private lane name may survive in stable artifacts under the compatible schema (26/31).

## Call-key and rest metadata

GenericParameterMode, RestMode and their portable equivalents preserve positional/labeled/complete mode, element-vs-lane constraint and lexical ownership. These facts exist even for empty Unit capture. Do not derive mode from runtime value identity. A private call-key record may retain separate generic and argument lanes, exact selector, selected arm and substitutions; a public associated projection returns the proper classifier under 32. The live RuntimeCallKeyPack enum in telos-core/src/typing/overlay.rs distinguishes Caller and Lanes; typing/environment.rs currently reduces CALL_REQUIREMENT_PACK and CALL_REQUIREMENT_ARGUMENTS through the same Caller branch. Preserve that shared authority while migrating the proper result, not the legacy carrier identity.

Do not merge CallSite and selected Arm identities just because both now return Tuple arguments. Preserve caller expectations, arm contracts, transformed source/exposed identities, route coverage and viewer-relative access. Private evidence remains independently validated (27/30). Setter value handling is separate from structural selector slots.

## Private argument assembly

The actual VM builder is ArgumentPackBuilderObject in telos-core/src/heap/pack_builder.rs, stored as Object::PackBuilder in heap/object.rs, with dedicated heap accessors and interpreter paths in vm/dispatch.rs. compile_dynamic_pack_items in compiler/lib/expr.rs emits its operations.

It is mutable, owns staged Values and reservation state, and is not a proper Pack or Tuple. Preserve tracing, lifetime, exact Symbol uniqueness, reservation-before-payload effects, single fill/consume, exceptional cleanup and no guest escape (18/30). A finalizing operation can construct a proper Tuple; invocation can drain admitted values without allocating one. Never type the builder as Tuple just because its eventual value finalizer emits Tuple.

~~~text
Fixed call -> admitted argument window / InvocationLayout -> target
Dynamic call -> private builder -> admitted argument layout -> target
Tuple literal -> checked contribution plan -> direct construction
                                        or private builder -> Tuple/Unit
Rest binding -> admitted residual values -> durable Tuple/Unit
                                        or qualified virtual window
~~~

The optimizer may bypass an assembly only with equivalent checked and executable authority. In particular, a fixed call must not allocate a first-class carrier merely for a shared API. Physical window virtualization depends on lifetime/content stability (17), not merely identical frame identity.

## Terminology policy

Correctness and semantic cutover precede cosmetic rename. The following are candidate internal names, not mandatory changes or new source syntax.

| Current | Candidate | Migration class |
| --- | --- | --- |
| TypePack | TypeLane / PositionalTypeLane | Kinded lane |
| LabeledTypePack | LabeledTypeLane | Kinded lane |
| CompleteTypePack | CompleteTypeLanes | Kinded lane pair |
| TypePackConcat / LabeledTypePackConcat | TypeLaneConcat / LabeledTypeLaneConcat | Symbolic composition |
| PackRepr / PackLane | LaneRepr / LaneMode | Kind and mode |
| TupleFromPacks | TupleFromLanes | Proper Tuple bridge |
| CallableFromPacks | CallableFromLanes | Callable composition |
| ScopedPackType / ScopedPackRemainder (shared carrier) | ScopedOrderedShape / ScopedLaneRemainder | Shape carrier |
| RuntimePackRemainder (shared) | RuntimeTupleRemainder | Shape carrier |
| ArgumentPackBuilderObject | ArgumentBuilderObject | Private mutable assembly |
| Object::PackBuilder | Object::ArgumentBuilder | Private mutable assembly |
| compile_dynamic_pack_items | compile_dynamic_argument_items or compile_product_contributions | Inspect actual caller roles before rename |
| NewArgumentPack / PackReserve* / PackFill* | NewArgumentBuilder / ArgumentReserve* / ArgumentFill* | Private bytecode |
| InvokePack / SuperSendPack | InvokeArguments / SuperSendArguments | Private invocation |
| FinishTuplePack | FinishTuple | Proper Tuple finalization from assembly |

Do not rename all Pack strings or globally substitute TypePack with Tuple. Proper Pack, EmptyPack, PackFromPacks and proper Pack construction operations are retirement targets, not private survivors to rename cosmetically. Existential Pack coercion is not a Tuple value. Package-local helper names are a separate source/API decision.

Rename a stable wire variant or discriminant only through 31's explicit compatibility policy. Rust enum naming may change without changing its numeric wire encoding if meaning and validation remain exactly compatible; a rename that changes a stable declaration, public associated member, digest or native binding requires the corresponding identity migration. Keep old tags reserved where needed. Do not couple broad mechanical rename to an active G2 solver modification.

## Consolidation sequence

C1 — classify and document; maintain the live producer/consumer ledger from 34. Identify mixed-role structures and public leak paths.

C2 — establish canonical proper/kinded bridges in G2b and type-member projections in G3; preserve mode, tail and scope. Do not expand the public API.

C3 — migrate actual proper value and type producers in G4–G6; retain private transport. Remove obsolete proper classification paths only after their consumers migrate.

C4 — consolidate shared backing/kernel and builder adapters; ensure all canonical guest observations use Tuple/Unit, while private assembly can still drain into calls. Remove dual-family branches no longer needed.

C5 — optionally rename remaining private terminology in narrowly scoped changes after correctness/qualification. Audit docs, diagnostics, schema names, tooling and cache identity; do not introduce avoidable artifact invalidation for a cosmetic rename.

C6 — qualify optional window/scalar/metadata optimizations under their owning specs. The optimizer architecture may use common logical product provenance but never treats a mutable builder or kinded term as a guest immutable value.

## Qualification and retention ledger

For every retained Pack-named mechanism record semantic class, kind or operand role, exact producer/consumer boundary, whether exposed to source and why, migration disposition and qualification. Test:

- Exact open and symbolic lane identity, application fit, lexical relocation, proper reification to Tuple/Unit and both-tail preservation.
- Rest mode distinction despite empty capture; static vs runtime binding authority and exact ordered labels.
- Private builder state and hostile guest escape, duplicate failure timing, tracing and exceptional cleanup.
- Fixed invocation no-carrier allocation; dynamic assembly drain; repeated/partial forwarding and stable backing under reentry.
- Canonical new artifact output and isolated legacy reader behavior; unrelated existential coercion remains correct.
- Optional rename leaves canonical semantic identity, checked types, native authority and compatible wire meaning unchanged unless explicitly versioned.

Do not count removal of private Pack spelling as semantic progress. Do not count a retained private kind or invocation record as a failure of proper Pack retirement.
