# Current implementation gaps

This file records deliberate incompleteness after the canonical-authority, alias, hierarchy, member-index and declaration-signature slices.

## G001 — Current 48-file state lacks executed verification

The last executed parser audit covered an earlier 30-file state. Current GitHub changes have only structural source review and no CI/workflow result.

Required when command execution is available:

1. parser syntax audit over every staged Telos file;
2. semantic `archon check` after reconciling the stale Universe artifact/schema;
3. staged runtime tests;
4. deterministic repeated workspace/index/signature fixtures;
5. real parser-corpus stress metrics.

## G002 — Production workspace adapter is missing

Pure semantic inputs now model package source, dependency aliases, Universe designation and canonical authority. The adapter from the actual Archon/telos-modules project graph is still required.

It must provide deterministic package/module identity, parsed modules, dependency alias mapping, canonical Universe selection, prelude locators and core-role locators without leaking filesystem spelling into semantic identity.

## G003 — Constraint targets are source anchors only

`ConstraintObligationSource` preserves subject/relation/term `TypeId` values, but there is no semantic target product yet.

Required next:

- canonical subject type;
- trait/protocol requirement identity distinct from proper types;
- classifier/static targets;
- subtype/equivalence type targets;
- blocked/invalid target formation separate from proof.

## G004 — Trait conformance is not proved

`where C |= GrammarContext` can be retained but not discharged. Implementation declarations are indexed, including owned methods, but no conformance candidate selection/coherence/witness authority exists.

## G005 — Nested data members are not indexed

`Member::NestedData` is deliberately skipped by the owned-member index. It needs nominal ownership and specialization semantics, not a generic Member head.

## G006 — Storage and type-member signatures are blocked

Member signature formation currently handles behavior members. Storage declarations, type members and nested data need dedicated products.

## G007 — External publication is incomplete

External selective/whole imports work. External reexport/expose and selector-qualified selections remain unsupported and must be implemented according to actual corpus demand.

## G008 — Stable cross-generation identity is unresolved

Dense semantic IDs are generation-local. C6 persistent fingerprints/artifacts need source-derived stable keys while retaining dense IDs for efficient in-generation storage.

## G009 — Pack/static-domain completion remains open

Pack binders, static-value generic application, projections, computed row keys and pack-aware callable relations remain blocked. These should be driven by parser/http/ecom stress evidence rather than implemented speculatively.
