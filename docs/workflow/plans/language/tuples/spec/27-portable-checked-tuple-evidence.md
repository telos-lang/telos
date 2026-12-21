# Portable checked Tuple evidence

**Status:** Draft normative portability specification.
**Depends on:** 02-tuple-type-shape-and-open-lanes.md, 03-variadic-binders-as-tuple-values.md, 08-structural-accessor-semantic-identity.md, 09-structural-accessor-lowering.md, 11-direct-native-tuple-members.md, 17-invocation-windows-and-tuple-rest-capture.md, 20-static-tuple-evaluation-and-slicing.md, 25-tuple-lookup-and-slice-shape-calculus.md, 26-portable-tuple-semantic-type-graphs.md.
**Owns:** Checked-product portability, site identity, dependency closure, relocation and receiving semantic validation. 08 owns canonical structural identity; 25 owns the calculus.

## Purpose

Portable checked products must carry enough authority to reproduce canonical checked semantics without provider source. Serialization is not a proof by itself. Separate mathematical facts (shape, payload, presence), operation selection (structural or callable), site dependencies and executable authority. The latter belongs to 30.

## Current implementation anchors

telos-compiler-artifact/src/semantic/world.rs defines CallableExpressionRowV1 with expression ordinal/range, type knowledge, selected callable, status, denotation and specialization; CallableAssociatedResolutionV1 carries expression, owner_form, lookup_owner, family and kind, including DataExpansionField { logical_index, value_type }. CallableSequenceLiteralV1 already models checked expansion entries. These provide existing attachment/export patterns, not evidence that the proposed Tuple products exist.

Extend the checked product and supplemental-row infrastructure in the existing semantic world, exporter/importer, checked snapshot, fingerprint/reuse and lowerer consumers. No second checker or parallel selector resolver. Do not overload DataExpansionField with an ambiguous total-order coordinate, nor invent a source getter for structural access.

## Site identity and canonical facts

A canonical fact may be shared by multiple expression sites; each site's applicability and dependencies remain separately authenticated. Use the existing stable callable/body/module ownership, source revision or authenticated source attachment, and owner-local expression identity. A span alone, variable name or local ExpressionId is insufficient across bodies. Source-free imports use the portable owner's authenticated checked product mapping; they need not possess original text to validate its declared site roles and proof dependencies.

A source spelling change can preserve canonical projection identity while changing site-resolution authority. A body edit can invalidate a site without changing the canonical receiver shape. Store a separate site dependency fingerprint or equivalent authenticated dependency record. No raw arena references survive relocation.

## Checked product families

| Product | Required portable meaning |
| --- | --- |
| Construction | Source-ordered contributions, inferred proper or symbolic shape |
| Structural projection | Receiver authority, fixed lane coordinate, payload |
| Explicit lookup | Selected canonical route/arms, key classification, semantic result |
| Slice | Canonical static range or runtime key, specialized shape, proven transform if present |
| Dependent lookup | Scoped receiver/key term and substitution authority |
| Rest admission | Admitted residual lanes and selected call mapping |
| Native result | Actual checked reified result contract and recipe linkage |

The following sketches are logical products, not fixed wire discriminants.

~~~rust
struct SiteEvidence<P> {
    owner: StableBodyRef,
    site: PortableExpressionId,
    dependencies: PortableDependencySet,
    product: P,
}
struct Projection {
    receiver: ArtifactTypeId,
    slot: TupleSlot,
    payload: ArtifactTypeId,
}
enum TupleSlot { Positional(u32), Labeled(u32) }
~~~

A site identity can be reconstructed from its containing validated record rather than stored redundantly. The V57 callable-local checked application rows and matching operational application rows are existing adjacent authority for exact static application targets, signatures and ordered arguments; retain their distinct owners and relocate each table. They are not a durable Tuple construction plan. A checked exact Symbol or application result alone cannot supply the source contribution schedule, expansion admission or reservation-before-payload evidence below. The physical encoding may use supplemental rows keyed by the existing expression ordinal. Require unique ownership, coverage of all required rows, no duplicate/conflicting rows, and exact consistency with the primary checked expression product.

## Construction contribution evidence

Specs 36/38/39 consume this checked ordered mapping for optional lowering: source events, logical lane coordinates, constructor input order and physical storage offsets are separate. Do not infer the mapping or discard evaluated keys from AST entry position alone.

Preserve source contribution order independently of final positional/labeled layout. For each entry retain a stable source site, contribution mode, payload or expansion checked type, static label/key classification and relevant dependencies, lane admission and any exact coordinates actually proved.

~~~rust
enum Contribution {
    Positional { value: ExprRef, ty: TypeRef },
    Labeled { label: LabelEvidence, value: ExprRef, ty: TypeRef },
    Expand { value: ExprRef, mode: ExpansionMode, source: TypeRef,
             admission: LaneAdmission },
}
enum LabelEvidence {
    Literal(SymbolRef),
    ComputedExact { key: ExprRef, symbol: SymbolRef },
    Dependent { key: ExprRef, term: ScopedStaticTermRef },
    Runtime { key: ExprRef },
}
~~~

Only successful checked construction products enter executable authority; blocked, invalid or incomplete contributions use existing diagnostic/knowledge outcomes rather than forged successful rows. The logical sketch omits error variants deliberately. Exact computed labels retain key evaluation/static-demand evidence where required, not just the resulting Symbol.

A portable plan records the reservation-before-payload contract from 02/18/20. A computed unknown label is labeled, not positional. A later fixed contribution after an unknown extent in its lane cannot be falsely placed in a fixed prefix. Known scalar extent is independent of payload readiness and exact label identity: a known one-entry scalar may advance contextual coordinates even while its payload knowledge is pending; an unknown label still prevents claiming a fixed labeled identity. Retain that distinction in the contribution evidence, and publish only complete admitted products. Expansion mode must agree with the source lane contract. Recompute or validate the result shape with the same checked construction algebra; a list of payload types is insufficient.

For a source order such as positional effect A, computed label K and payload B, expansion C, a decoder must not reorder B before K or group C ahead of B by lane. Preserve evaluation count and failure order even if final layout is lane-separated.

## Structural projection

Structural ordinal and named accesses may share a canonical Projection when receiver, coordinate and payload agree. A named site additionally carries exact label and definitive behavioral-miss authority under 07/08, including applicable resolution domain, candidate visibility/applicability and negative dependency. An ordinal site has no such behavioral dependency.

For a union receiver validate every inhabited applicable alternative under 25; a fixed common coordinate is required for structural admission. Differing fixed coordinates do not become a common structural slot by joining payloads. A named-site payload type and coordinate alone do not justify bypassing a newly applicable getter.

The receiving product never invents a callable target for a structural projection. Source spelling and source coordinates remain tooling metadata, not the canonical fact's fingerprint.

## Explicit lookup and slicing

~~~rust
enum LookupAuthority {
    Resolved {
        key: CanonicalStaticKey,
        payload: TypeRef,
        result: TypeRef,
        presence: LookupPresence,
        slot: Option<TupleSlot>,
    },
    Dependent { term: ScopedLookupTerm, result: TypeRef },
    RuntimeKey { declared_result: TypeRef },
    Uninhabited { result: TypeRef },
}
struct CheckedLookup {
    receiver: TypeRef,
    route: CanonicalRouteAuthority,
    authority: LookupAuthority,
}
~~~

This is a successful-product model; blocked, cancelled, exhausted and invalid static demand are separate non-success outcomes, not RuntimeKey or Conditional. CanonicalStaticKey preserves arbitrary-precision Int, exact Symbol and valid Range endpoint/inclusivity semantics without host-width truncation. A range result uses its own shape/transform product; do not pretend it is a scalar presence/slot fact.

The selected canonical callable and its semantic contract revision, generic substitutions, and common canonical union-route evidence where applicable are mandatory. An ordinary same-name user method, erased callable, or optimizer-resolved target cannot manufacture dependent lookup authority. A static key is determined by normative static evaluation, not later constant folding. Store dependencies that justify this classification.

For a resolved scalar lookup validate payload, result, presence and slot against 25. Conditional and Guaranteed-without-slot are distinct; an absent slot is not absent analysis. For an uninhabited receiver preserve the checker result but publish no executable successful read. For an impossible raising source access preserve the ordinary static rejection; an accepted generic body's later runtime specialization retains its required raising behavior. Safe impossible calls return the specified Option<Never>, after required evaluation.

A range product records valid bound values and endpoint semantics, exact/envelope result, and optional proven coordinate transform. The transform must be entailed by the same range calculus and applicable visible receiver domain. A range envelope is a successful type bound, not permission to invent a constant offset.

## Native and rest linkage

A specialized native result must be linked to the exact selected route and checked result, including generic environment, safe/raising convention and Option payload adaptation. Do not infer this link from a compatible-looking return type or selector spelling. Recipe validation belongs to 29.

Rest evidence references the admitted argument layout, selected callable arm and residual mapping; it distinguishes positional/labeled/complete capture and fixed parameter consumption. A proper Tuple binding type is separate from the private invocation layout and lifetime of any physical window. The checked product cannot authorize a raw stack reference or bypass invocation admission (17).

## Dependency and reuse matrix

| Fact/site | Mandatory relevant dependency |
| --- | --- |
| All | Canonical receiver/result graph and owning body/declaration revision as appropriate |
| Construction | Child knowledge, expansion admission, exact Symbol/static dependencies, source order |
| Named projection | Behavioral lookup domain, negative result, label, owner visibility |
| Ordinal projection | Receiver shape and source coordinate admission |
| Explicit lookup | Selected route/contract, key authority, static dependencies, substitution, calculus revision |
| Slice | Range normalization contract and result policy |
| Rest | Invocation mapping, residual shape and callable contract |
| Native result | Result recipe contract, generic environment and canonical native binding |

Dependency precision matters: a body revision is not necessarily a dependency of a consumer that only observes an unchanged exported interface. Record the actual semantic dependency closure using existing acquisition/reuse infrastructure. A physical layout change alone does not change canonical semantic evidence; lowering may still require revalidation.

A const value edit can invalidate a static lookup without changing its Int/Symbol/Range type. Introduction of an applicable getter invalidates a named fallback even if its result would have the same type. A change of calculus or ABI invalidates the corresponding authority. Fingerprint equality alone is not verification of dependency completeness.

## Receiving validation

1. Validate wire record shapes, bounded counts, owner/site references and uniqueness; reject unknown mandatory fields/variants under incompatible schemas.
2. Relocate all type, symbol, operation, expression and generic owner references through authenticated receiving authority (26).
3. Validate primary and supplemental checked rows agree on result knowledge, operation, owner and status. Do not allow an unverified supplemental row to override primary semantics.
4. Establish dependency validity and operation selection authority; reconstruct the fact with production semantic logic or verify an equivalent authenticated proof tied to the exact graph and environment.
5. Validate all claimed results/coordinates, construction order, range transforms, rest mappings and native result linkage. A locally plausible coordinate is not sufficient.
6. Publish validated checked products only under 31. On stale dependencies invalidate/recompute if authoritative source/products are available; on malformed evidence reject. A source-denied load without adequate authority is not allowed to silently widen or invent a fallback checked result.

The receiver need not re-run all provider source analysis. It must have sufficient independently validated authority to certify each claim. A content hash or self-asserted producer flag is not such authority.

## Qualification obligations

Test source and relocated products with different local IDs, all lane contribution modes, static/runtime/dependent labels and keys, both tails, union coordinates, nested generic owner substitution, ordinary erased/same-name calls, impossible safe and raising cases, and range exact/envelope transforms. Mutate receiver, operation, key, static dependency, presence, slot, payload, result, label, expression owner, contribution mode/order, and residual mapping independently. Reject missing/conflicting supplemental rows and a recipe targeting a different checked site.

Incremental tests edit const values, getter candidates, receiver shape, generic substitutions and implementation-only bodies. Verify actual dependency invalidation/reuse, not only successful compilation. Source-free tests require independently authenticated provider products and compare canonical facts, not display text or process-local IDs. See 31 and impl-spec/08 for publication and qualification.
