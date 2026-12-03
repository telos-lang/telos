# SCO-012 — Safely extend cross-process persistence to checked bodies and proof products

Priority: **P1/P2**  
State: **OPEN / design limit confirmed**  
Parents: OPT-005, OPT-024  
Primary sources: `telos-semantic/src/incremental/policy.rs`, `telos-semantic/src/canonical_image.rs`, query product serialization/fingerprinting, package incremental graph code  
Depends on: SCO-014; should follow stable retained-session behavior for SCO-001–SCO-011.

## Problem

The compiler already persists structural semantic products and incremental dependency evidence, but several expensive products remain intentionally session-only/open-world, including callable bodies, generic conformance, conformance dispatch, effective witness routes, trait dispatch buckets and checked static bodies.

This is the correct conservative choice today. However, it means a compiler restart cannot achieve the same reuse level as a long-lived LSP/semantic session.

## Principle

Do **not** persist a product because it can be serialized. Persist it only when every semantic authority that can change the result is represented as a revalidatable dependency.

The objective is to convert “open world” assumptions into explicit world fingerprints.

## Recommended staging

### Stage 1 — checked callable body

This is likely the lowest-risk expensive product.

A persisted body product must record:
- source/body input fingerprint;
- callable declaration/signature/contract fingerprint;
- exact linked-name/public-export/candidate-set dependencies observed;
- field/constructor/static dependencies observed;
- conformance/proof dependencies observed;
- relevant type-store/canonical authority version;
- semantic producer/schema.

On resume, dependencies must be current or recursively revalidated before body reuse.

### Stage 2 — checked static body

Add static evaluator/program authority:
- static definition fingerprint;
- exact static dependencies;
- evaluator/language producer fingerprint;
- any resource-limit-sensitive semantics that affect result.

### Stage 3 — generic conformance/proof

A proof must record world-sensitive roots such as:
- exact subject/trait ref;
- trait surface;
- candidate catalog fingerprint;
- hierarchy edges/fingerprint relevant to candidate applicability;
- associated type plans/surfaces;
- antecedent proofs/evidence;
- negative-proof authority.

A negative proof is reusable only if the candidate universe it ruled over is proven unchanged.

### Stage 4 — dispatch/effective witness route

Persist only after selection candidate-set and proof authority are explicit and stable.

## Persistence classification

Extend `IncrementalQueryPersistence` policy deliberately:

- `ValueAndEvidence`: serialized value + dependencies sufficient for direct validated reuse;
- `EvidenceOnly`: dependencies/fingerprint survive but value must be reconstructed;
- `SessionOnly`: world authority is still incomplete.

Every promoted query kind needs a short proof in code comments/tests explaining why its dependency closure is sufficient.

## Stable identity and TypeStore lineage

Persisted products may reference canonical `TypeId`-like identities. Reuse is valid only if:
- IDs are from the validated frozen/canonical lineage expected by the resumed store; or
- the product is relocated/rebound through stable serialized type identity.

Never reuse raw workspace-local IDs across an unrelated store.

## Security/integrity

The persisted graph/artifact is not semantic authority until:
- content digest validates;
- producer/schema matches;
- canonical artifact authority validates;
- dependencies revalidate.

Malformed or incompatible state must produce a safe cold fallback, not partially trusted semantics.

## Tests

For each promoted query kind:

- restart process/session with unchanged inputs -> validated reuse;
- body-only unrelated edit -> reuse remains;
- exact dependency edit -> product invalidates;
- candidate catalog add/remove -> generic negative proof invalidates;
- hierarchy change -> relevant proof invalidates;
- producer/schema change -> product rejected;
- corrupted sidecar/product -> fallback;
- source deletion -> retired query cannot resurrect;
- cold vs resumed diagnostics/semantic fingerprints equal.

## Counters

- persisted entries by query kind;
- resume candidates;
- validated reuse;
- dependency mismatch;
- incompatible producer/schema;
- decode/rebind failure;
- value reconstruction count;
- cold fallback reason.

## Acceptance

A query kind may move out of `SessionOnly` only when:
- its complete semantic authority is explicit;
- adversarial invalidation tests exist;
- restart reuse and cold-build equivalence are demonstrated;
- malformed/stale state fails closed;
- memory/disk size impact is measured.

## Non-goals

- persisting arbitrary checker scratch/memos;
- treating incremental evidence as trusted without validation;
- maximizing persistence rate at the expense of correctness.
