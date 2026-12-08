# Separate-compilation and incremental authority

Status: SOURCE-GROUNDED / DERIVED. This document defines which IASR legality facts survive source-free artifacts and where incremental fingerprinting must be strengthened.

## Represented Data authority

The semantic artifact already preserves the facts needed for a source-free represented-component gate.

Portable privileged attribute applications retain:
- exact AttributeOwnerId;
- optional AttributeStorageId;
- completed staged hook outcomes;
- StagedHookEffect::Represent representation/evidence.

Export/import restores AttributeStorageId::DataComponent with exact owner declaration + component index.

Therefore a source-free SemanticSnapshot can reconstruct:

    Set<DataComponentId> represented_components

without provider source text.

The optimizer should derive representation sensitivity from this canonical admitted semantic authority, not from runtime layout IDs or caller-local source syntax.

## Attribute publication fingerprints

AttributePublication input fingerprinting is strong enough to notice a local privileged-application target change:

- AttributeArgumentId is hashed;
- AttributeArgumentId.owner includes DataComponentId;
- source diagnostics/range are additionally tracked for privileged applications.

Thus the AttributePublication provider will recompute when an attribute moves between components.

However, the reusable product fingerprint has a completeness gap.

compute_publication_digest hashes:
- application attribute name/occurrence/declaration;
- source ordinal/stage/effect categories;
- attribute/host types;
- protocol/configuration information;
- hook effect discriminants and effect payloads such as the Represent static representation.

It does not hash:
- AttributePublicationApplication.application_id.owner;
- PrivilegedAttributeApplication.storage.

For component attributes, application_id.owner and storage contain the exact DataComponentId.

attribute_publication_product_fingerprint then hashes product_digest plus collection counts, not the omitted target identity.

## Incremental consequence

Semantic DB dependency edges record only the observed ProductFingerprint.

Currentness/staleness checks compare:

    current dependency product fingerprint
    ==
    edge.observed_fingerprint

Therefore this sequence is possible in principle:

1. @Rep is on Data component A;
2. a dependent observes AttributePublication fingerprint F;
3. source changes so the same privileged representation application targets component B while retaining the same normalized ordinal/effect/value profile;
4. AttributePublication input fingerprint changes, so the provider recomputes;
5. the recomputed product carries a different application owner/storage target;
6. product fingerprint can remain F because target identity is omitted;
7. a downstream dependency keyed only on F need not invalidate.

This is a fingerprint-completeness defect independently of IASR. IASR would make it correctness-sensitive if represented-component eligibility were cached behind this product fingerprint.

## Required fingerprint correction

The publication digest should include canonical target identity.

At minimum hash:

    app.application_id.owner

For privileged storage-sensitive applications also hash:

    priv_app.storage

or prove one is a canonical function of the other for every supported attribute site.

Hash stable semantic identities, never source ranges or process-local IDs.

A focused incremental test should move the same representation attribute between two same-typed Data components while keeping all other effect/configuration facts equivalent and assert:
- publication product fingerprints differ;
- dependent represented-component constraint/query invalidates;
- consumer IASR decision changes.

## IASR rule before that correction

Do not introduce a reusable represented-component eligibility query whose dependency closure relies only on the current AttributePublication product fingerprint.

Safe temporary options:
- derive directly from the current admitted SemanticSnapshot each compilation and keep the result compiler-local;
- or fix the publication fingerprint before making the derived constraint reusable/incremental.

Source-free artifacts themselves retain the full target identity, so this is an incremental reuse issue rather than an artifact-information-loss issue.

## Generic variant authority

Checked case-call transfer and result-binding authority is explicitly serialized in the semantic world.

Artifact import restores:
- exact target callable;
- generic binder;
- match expression identity;
- arm index;
- exact VariantId;
- constructor parameter;
- exact argument/formal mappings;
- carrier expression.

The artifact layer has hostile validation for malformed certificates and source-free round-trip tests proving the checked case result/call-transfer relation survives import.

Therefore E013's conservative gate can rely on source-free semantic authority.

Constructor-local generic bindings also remain part of semantic variant/call analysis from which ModuleLoweringSemantics recipes are projected.

## Source consumer versus source-free executable

Two cases must stay separate.

### Source consumer over source-free dependency

The consumer is semantically analyzed against imported dependency products. IASR planning consumes reconstructed canonical identities/evidence and should make the same legality decision as a source-backed dependency.

This is where represented-component target fingerprint invalidation matters.

### Already compiled source-free executable

Product planning has already happened. Executable bytecode/artifact must preserve the selected canonical/virtual lowering and all runtime recipes. Loading the executable should not rerun IASR from incomplete runtime metadata.

## Anonymous product authority

Static Tuple/Record/Pack construction specs are executable semantic side tables and participate in source/artifact serialization. Their exact structural type/layout recipes can survive source-free execution.

Future anonymous-product IASR use recognition must similarly depend on semantic operation authority that survives artifacts, not AST-only selector spelling.

## Validation matrix

Separate-compilation qualification should include:

1. represented Data provider source + consumer source;
2. represented Data provider artifact only + consumer source;
3. consumer executable artifact only;
4. add/remove/move representation attribute and incremental consumer rebuild;
5. generic variant checked case call after source-free semantic import;
6. anonymous static product construction source-free parity;
7. hostile/tampered artifact rejection for any new IASR proof record.

## Design rule

IASR proof inputs must be either:
- canonical semantic products with complete fingerprints; or
- compiler-local projections rebuilt from current canonical snapshot state.

Never make optimization legality depend on an advisory/partial artifact field whose identity or invalidation contract is weaker than the semantic fact being optimized.
