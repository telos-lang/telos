# ACQ-037 C — Portable and complete EnumDeclaration fingerprints

Date: 2026-12-08  
Branch: `feat/const-data`  
Qualification: **PORTABILITY_AND_COMPLETENESS_VERIFIED for the implemented EnumDeclaration authority; selected Ecom frontier remains stable.**

## Defect

The prior enum input/product fingerprints hashed arena-local identities directly, including `root_form`, `VariantTypeId`, result templates and exact-case templates. Equivalent enum semantics reconstructed into a different `TypeStore` could therefore fingerprint differently.

The audit also found semantic omissions beyond portability. The old digest did not cover the enum generic signature/default result type, variant family, payload kind, case environment, constructor parameter contracts/templates, or variant visibility.

This combination creates both false-red invalidation risk and false-green completeness risk.

## Repair

A single `hash_enum_declaration` implementation now backs both input and product fingerprints. It uses `PortableIdentity::new_uncached(store)` and hashes:

- enum owner;
- root form for the input fingerprint;
- portable generic signature and constraints;
- portable static domain and static constructors;
- static capability;
- portable default result type;
- stable variant and variant-family identities;
- stable meaning of each arena-local `VariantTypeId`;
- variant family, shape and payload kind;
- field identities/names/labels and portable declared types;
- portable result/exact-case templates;
- portable case-environment bindings/equalities;
- constructor identity, portable generic signature, parameter contracts, result and exact-case templates;
- name/construct/payload visibility.

Source spans remain excluded consistently with the prior structural fingerprint policy.

The fingerprint API now requires the correct `TypeStore`, and that store is threaded through native query publication, canonical artifact query reconstruction, dependency-evidence reconstruction and compatibility tests.

## Causal regression

`enum_declaration_fingerprints_survive_independent_store_allocation_and_cover_semantics` constructs:

1. an enum in one store;
2. equivalent enum semantics after unrelated nominal/variant/static-domain allocations;
3. a semantic payload-type edit using equivalent arena positions;
4. a visibility-only semantic edit.

The retained exact legacy algorithms diverge for (1) vs (2). The portable algorithms are equal for equivalent semantics and unequal for both semantic edits. This demonstrates the repaired portability and one previously omitted completeness axis.

## Qualification

- focused enum portability/completeness regression: 1/1 pass;
- structural query artifact reconstruction compatibility: 1/1 pass;
- neighboring fingerprint suite: 10/10 pass;
- debug `archon` build: pass;
- Ecom cold/edit matrix: pass;
- selected frontier: 219/219 observations in both runs;
- cold→edit removed/added/changed observations: 0/0/0;
- selected currentness: true for all three bodies in both runs;
- checked-value/source/body product parity: 6/6.

The final C debug executable was `07f9a6031e6b0233cc5c55f97e686ac45de89504c7be84d26547c3ef433861b6`. Universe authority and the isolated clone retained SHA-256 `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

## Remaining fingerprint audit

This slice does not assert that every one of the 15 frontier product families is independently store-portable and complete. The next fingerprint work should be evidence-driven. In particular, the previously identified DataDeclaration shape/constructor expansion completeness question remains separate from the ACQ-037 A raw-slot repair.

Evidence: `../../../../../logs/planning/optimization/compiler/archon/evidence/acq-037c-20261208/`.
