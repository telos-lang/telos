# Canonical authority correctness gaps

This file records design defects or deliberately blocked behavior that must be resolved before the staged package is semantically complete.

## G001 — Generic Type classification is still spelling-based

Current declaration indexing classifies T: Type as ProperType by reading token text and comparing it with Type. This is inconsistent with canonical authority.

Required correction: declaration indexing preserves constraint syntax/provenance only. A later parameter-domain query locates the owner module, resolves the classifier through normal visible-name authority, compares the target with CoreDeclarationRole::TypeClassifier, and publishes a semantic parameter-domain product. Only that product may authorize ordinary proper-type application.

Until then, generic application support based on ProperType is provisional.

## G002 — Unit and default FieldKey authority are not consumed

Core roles for Unit, Symbol, String, Int and Bool can be resolved, but type formation does not yet use them. Next steps are zero tuple -> canonical Unit and open-record default key domain -> canonical Symbol | String | Int | Bool, with no spelling fallback.

## G003 — External public-surface propagation is incomplete

External selective and whole imports are represented. External reexport/expose and selector-qualified selections remain unsupported. These must be implemented as required by parser/http/ecom corpus sources.

## G004 — Workspace module IDs are adapter-supplied

The workspace validates global ModuleId uniqueness but does not allocate IDs itself. The production adapter must allocate deterministic workspace-generation IDs or the model must move to composite/stable module identity.

## G005 — Dense IDs are not cross-generation fingerprints

Canonical type structural keys currently contain dense declaration IDs. That is valid inside one deterministic generation but not as a persistent incremental fingerprint. C6 needs stable source-derived keys while retaining dense IDs for efficient in-generation storage.

## G006 — Prelude/core adapter is not wired to compiler metadata

WorkspaceAuthorityInput is policy-neutral. The adapter from the current compiler's Universe source catalog, curated prelude policy and typing builtins still needs implementation.

## G007 — Type aliases remain blocked

A resolved DeclarationKind::Type currently blocks type elaboration. Large-package analysis requires guarded alias expansion, recursive-cycle policy, source identity retention and non-duplicating representation.

## G008 — Generic superclass templates remain blocked

Child<T> is Base<T> is intentionally blocked because substitution/template authority is not implemented. Substitution must be reusable by aliases, hierarchy, conformance and inference rather than embedded ad hoc in the relation engine.

## G009 — Current 34-file GitHub state has no executed verification

The last executed parser audit predates workspace authority. GitHub-side work has received structural review only, and the latest commits have no CI status. When command execution is available, rerun the full parser audit, reconcile the stale Universe artifact before archon check, run staged tests, repeat determinism fixtures, and collect package-corpus indexing metrics.