## Current package evidence

The [December 21 checkpoint](../../../../integration/checkpoints/2026-12-21-consolidation-closure.md)
records 133 passing runtime tests and a passing facade check on the recorded
debug binary. Earlier blocker lists below describe the December 8 baseline.
[The implementation handoff](../implementation/HANDOFF.md) owns the remaining
proof, inference, incremental and differential qualification gates.

# Status

## Phase

**C1 package/workspace indexing is materially implemented through owned member identity; C2 canonical type/signature formation is materially implemented; the first C3 relation/hierarchy slice supports generic superclass templates.**

The semantic implementation is promoted to `packages/telos-semantic`. The
standalone `packages/telos-parser` remains available, and `packages/telos`
provides a unified `telos.parser` / `telos.semantic` facade over both packages.

## Promotion and package checks — 2026-12-08

The promoted semantic package contains **68 Telos source/test files**. The
standalone parser remains at `packages/telos-parser`, and the unified
`packages/telos` facade exposes both APIs under `telos.parser` and
`telos.semantic`.

Focused package checks:

- `packages/telos-parser/Archon.toml`: **passed**.
- `packages/telos-semantic/Archon.toml`: **passed** with no errors.
- `packages/telos/src/{.telos,parser.telos,semantic.telos}`: parser audit
  **passed**, 3 files and 0 syntax diagnostics.
- `packages/telos/Archon.toml`: **blocked during dependency resolution** by
  `artifact.canonical_image.invalid`: the semantic dependency's
  `PackageIndex.metrics` call to `Iterate.fold` lacks a runtime conformance
  recipe for `Iter.chain` in the selected Universe artifact. The same error
  occurred with both a symbol re-export facade and a module-alias facade.
- Runtime test suites were not run.

The historical 30-file parser audit and earlier Universe semantic-model
version mismatch below describe prior checkpoints; they are not current
verification of the promoted source.

## Style modernization — M0–M3

A GitHub tree inventory counted 63 Telos files (including tests). The first traversal batch changes seven central source modules: 76 explicit `while` statements become 18, using direct `for`, `find`, `any`, and eager materialization of `map`. Added a workspace regression for empty input, traversal order and shared allocator identity. The second traversal-only batch covers 17 further modules (140 explicit while statements to 30). Analysis map/flatMap/traverse, lazy relation aggregation, List copy/appendAll/findLast candidate dependencies, and typed interning/substitution indexes are staged. See [modernization](modernization/README.md) and [Universe additions](modernization/universe/README.md). Source changes are not locally compiled; no checkpoint certification follows from this refactor. Later conformance source is present in the tree; the older C1–C3 status below is not a fresh verification of that work.

## C1 — package/workspace semantic indexing

Implemented:

- parsed `ModuleInput` / `PackageInput` boundary;
- deterministic module ordering and workspace package ordering;
- workspace-generation semantic ID allocation;
- global `ModuleId` uniqueness validation;
- top-level declaration heads and generic binder identities;
- declaration/attribute provenance;
- package-local relative imports matching `telos-modules`;
- declaration/module symbol targets;
- direct exports, local selective imports and whole-module aliases;
- package-local export/reexport/expose surface fixpoint;
- external dependency alias -> `PackageId` authority;
- distinguished Universe absolute import root;
- external selective/whole import overlays;
- binding provenance and declared > import > prelude precedence;
- canonical import-target deduplication;
- workspace-wide declaration/module lookup;
- owned trait/class/implementation member declarations;
- child member scopes without flattening members into module scope;
- legal overloaded member names without false duplicate-module diagnostics;
- package/workspace indexing metrics.

Still open:

- nested `data` member declaration formation;
- external reexport/expose;
- selector-qualified module selections;
- production package-loader/compiler adapter;
- stable cross-generation source keys;
- final module-ID allocation policy.

## C2 — canonical type, alias and signature formation

Implemented:

- canonical `TypeStore` and row store;
- allocation-independent in-generation structural keys;
- union/intersection structural normalization;
- tuples, callables and closed/explicit-tail records;
- package/workspace nominal lookup;
- canonical prelude/core declaration authority;
- Any/Never/Dynamic formation by resolved declaration identity;
- empty tuple / source Unit structural semantics;
- default FieldKey from canonical Symbol/String/Int/Bool roles;
- semantic generic parameter domains;
- canonical semantic substitution with memoization;
- transparent alias source authority;
- bounded alias-template fixpoint;
- generic alias application through shared substitution;
- workspace type-elaboration query;
- top-level function callable signatures;
- owned behavior-member callable signatures;
- owner + member generic visibility;
- source-backed `where` constraint obligations retained independently of proof;
- deterministic function/member signature metrics.

Intentionally incomplete:

- semantic elaboration of constraint obligation targets;
- trait conformance proof/witnesses;
- storage/type-member signature products;
- nested-data signature products;
- pack-domain applications;
- computed/static record keys;
- projections and associated types;
- full static-value argument semantics.

## C3 — relation/hierarchy slice

Implemented:

- bounded Proven / Refuted / Blocked results;
- Any/Never lattice laws;
- partial union/intersection proof rules;
- fixed tuple covariance;
- fixed callable contra/co-variance;
- declaration-site generic variance;
- local superclass authority;
- transitive nominal subtyping;
- generic superclass templates;
- workspace-authoritative superclass formation;
- superclass instantiation using the same semantic substitution engine as aliases.

Still open:

- trait conformance;
- protocol structural subtyping;
- record-row subtype completion;
- pack-aware callable/tuple relations;
- parameter-bound relation discharge.

## First corpus stress milestone — packages/telos-parser

A GitHub source audit found **38 Telos source modules** under `packages/telos-parser/src`.

The corpus is dominated by:

- data declarations;
- module functions;
- callable/type annotations;
- relative/facade imports;
- a central `GrammarContext<S>` trait;
- many generic functions with `where C |= GrammarContext`;
- trait/implementation behavior members.

It has little direct class-hierarchy/type-alias pressure, making it the correct first large semantic corpus.

### Gate A — C1 package index

Index all parser modules under real workspace/Universe authority and report:

- module count;
- declaration count, including owned members;
- scope/binding/surface counts;
- local/external dependency counts;
- syntax and semantic diagnostic counts.

No false import/export/member duplicate diagnostics are acceptable.

### Gate B — declaration signatures

Form all top-level function and owned behavior-member signatures and report:

- total;
- ready;
- blocked;
- invalid;
- retained constraint obligation count.

Blocked results are expected until trait/static/pack authority is complete. Invalid results must correspond to real source defects, not missing compiler capability.

## Current next boundary

Highest leverage is now **semantic constraint target formation** for parser-style `where` clauses:

1. elaborate the subject under declaration generic authority;
2. keep conformance targets distinct from proper semantic types;
3. resolve trait/protocol declaration identity canonically;
4. retain blocked proof state separately from target formation;
5. do not represent a trait requirement as a nominal proper type merely to reuse the subtype engine.

After that:

- build the production package/compiler adapter needed for the real parser stress run;
- complete external publication features required by corpus imports;
- add storage/type-member signature products;
- start conformance proof authority;
- then move toward C4 solver-local inference.

### Native iteration and ordered structures

Third pass stages native indexed/parallel for lanes, bare variants in typed contexts, stable sorting and byte ordering proposals, and ordered BTreeMap builders. The BTreeMap interface is not implemented in production Universe. Candidate semantic source requires U1–U3 before executable qualification. The user subsequently approved refutable `for let pattern in source`; the staged package uses it with an explicit compiler implementation dependency. No runtime timing or compiler pass is claimed.

### Fourth modernization pass

Five refutable filtering loops, Analysis projections and typed Arena storage are staged. Compiler refutable-lane support and Universe U1–U4 are prerequisites for parsing/checking/running the candidate. See modernization/refutable-for.md and modernization/universe/arena.telos. Structural interning identity and immutable ownership remain open; no runtime evidence yet.

### Fifth modernization pass — M3/M4

Compact local child-ID interning keys, lazy legacy canonical rendering, FrozenList shape ownership, same-store equality and generation-owned declaration/owner lookup are staged. WorkspaceIndex retains constructor shape but changes from data to class, and packages returns FrozenList. Nested package products still require read-only publication discipline. New Universe U5, prior U1–U4 and for-let compiler support remain blockers for executable qualification. See modernization/structural-interning.md.

### Sixth modernization pass

Scope, ModuleIndex, PackageIndex, ModuleSurface and external module binding publication now use FrozenList; local resolution uses indexed name buckets. Module-link source/path and previous-round surface directories replace repeated whole-inventory searches. Union/intersection deduplicate immediate canonical IDs before legacy ordering, avoiding expanded keys for absorbing and singleton cases. Full dependency worklists, deep nested authority immutability and nontrivial DAG-aware ordering remain open. No executable qualification.

### Seventh modernization pass

Reusable BindingIndex for external/prelude and local authority, private alias/domain lookup indexes, and dependency-directed alias retries are staged. Alias scheduler uses candidate BTreeMap.popFirst; publication order and final diagnostic pass retained. WorkspaceAuthority and TypeElaborationAuthority are class products, and indexed elaboration uses a typed template lookup. Module dependency worklists, full DAG-aware ordering, deep ownership and executable qualification remain open. See modernization/alias-worklists.md.

### Eighth modernization pass

Dependency-directed synchronous module linking and compressed canonical ordering are staged. Module propagation uses reverse edges and round barriers; no monotone export assumption. TypeKeyCodec<K> shares local, legacy rendered and compressed representations; exact decimal length comparison removes expanded-string sorting from nontrivial union/intersection normalization. Explicit legacy rendering remains potentially unbounded, recursive key comparison requires stack qualification, deep workspace ownership and incremental query invalidation are still open. See modernization/module-worklists.md and modernization/compressed-ordering.md.

### Ninth modernization pass

Bounded canonical output and iterative compressed comparison are staged. Binder, alias parameter, constraint term and signature obligation sequences use FrozenList. Function/member/implementation authorities have private first-wins indexes and inventory snapshots. Legacy unbounded renderer and recursive compressed graph construction remain; diagnostic payload and other nested authority immutability, relation memoization, incremental query invalidation and compiler qualification are open. See modernization/bounded-products.md.
