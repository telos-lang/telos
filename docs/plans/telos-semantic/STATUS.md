# Status

## Phase

**C1 package/workspace indexing is substantially implemented; C2 canonical type authority is in progress; the first C3 relation/hierarchy slice remains implemented in staged source.**

All candidate source remains under docs/plans/telos-semantic/source/packages/telos-semantic. Production packages/telos-semantic has not been created.

## Current staged inventory

The GitHub branch now contains **34 Telos source/test files** in the staged package.

The latest executed parser audit was the earlier local checkpoint:

    30 files, 0 syntax diagnostics

That audit predates the new workspace graph/authority files and binding-precedence refactor. The current 34-file GitHub state has received structural source review but has **not** been executed through the parser/compiler from this connector.

The previous local semantic-check blocker also remains relevant until reverified: the checkout Universe artifact reported semantic_model_version 1 while the compiler expected 2. No shared artifact was regenerated during that checkpoint.

## C1 — package/workspace semantic indexing

Implemented:

- parsed ModuleInput/PackageInput boundary;
- deterministic module ordering and workspace package ordering;
- workspace-generation semantic ID allocation;
- global ModuleId uniqueness validation;
- declaration heads and generic binder identities;
- declaration/attribute provenance;
- package-local relative import semantics matching telos-modules;
- declaration/module symbol targets;
- direct exports, local selective imports and whole-module aliases;
- export/reexport/expose package-local surface fixpoint;
- external dependency alias -> PackageId authority;
- distinguished Universe absolute import root;
- external selective/whole import overlays;
- binding provenance and declared > import > prelude precedence;
- canonical import-target deduplication;
- workspace-wide declaration and module-product lookup.

Still open:

- external reexport/expose;
- selector-qualified module selections;
- production package-loader/compiler adapter;
- stable cross-generation source keys;
- final module-ID allocation policy.

## C2 — canonical type model and authority

Implemented:

- canonical TypeStore and record-row store;
- allocation-independent in-generation structural keys;
- union/intersection structural normalization;
- tuples, callables and closed/explicit-tail records;
- package-wide nominal declaration lookup;
- generic binder metadata and initial generic applications;
- WorkspaceAuthorityInput;
- canonical PreludeBindingInput -> actual Universe DeclarationId resolution;
- CoreDeclarationRole -> actual Universe DeclarationId resolution;
- explicit local/external/prelude type environment;
- Any/Never/Dynamic special formation by resolved declaration identity;
- elaborateWorkspaceType query-shaped orchestration;
- MissingAuthority query blocking.

Critical correctness gate:

- generic T: Type classification is still recognized by token spelling in declaration indexing. This is provisional and must move to a post-resolution parameter-domain authority before C2 is considered correct.

Intentionally blocked or incomplete:

- canonical Unit/zero tuple;
- default FieldKey open rows;
- computed/static record keys;
- pack semantics;
- type aliases;
- trait/protocol existentials and conformance;
- projections;
- static/higher-kinded arguments.

## C3 — first relation kernel

Implemented:

- bounded Proven / Refuted / Blocked relation results;
- Any/Never lattice laws;
- partial union/intersection proof rules;
- fixed tuple covariance;
- fixed callable contra/co-variance;
- same-origin declaration-site generic variance;
- explicit local superclass hierarchy;
- transitive local class subtyping;
- blocked generic superclass templates;
- missing hierarchy/conformance/bounds remain blocked rather than refuted.

## Current next boundary

Highest priority is **semantic generic-parameter domain authority**:

1. preserve generic constraint syntax/provenance without classifying Type by spelling;
2. resolve the constraint classifier in the owner module's visible workspace environment;
3. compare it with CoreDeclarationRole::TypeClassifier;
4. publish a reusable parameter-domain product;
5. make generic application consume that product.

Then continue with:

- Unit and FieldKey core-role consumption;
- external reexport/selector completion required by corpus packages;
- type-alias expansion and reusable substitution;
- generic superclass templates;
- first parser package indexing/stress metrics;
- C4 solver-local inference.
