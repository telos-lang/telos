# Stable Tuples implementation architecture and delivery gates

> [T0233 — Complete stable Tuple and Range qualification](../../../../tasks/open/lang.stable-tuples-qualification.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


**Status:** proposed implementation architecture; no production implementation claimed.
**Authority:** ../spec/00–43; ../scratch/implementation-architecture-verification.md.
**Baseline:** feat/const-data, HEAD c444b3e7670cf6b76e9f4fe9971f90b818411355, dirty working source.
**Relationship:** ../implementation/README.md retains the high-level ST-01–09 roadmap.
This directory refines it into implementation contracts, prerequisites, and exit gates.
Language rules belong to spec/, not here. Use ../README.md and spec/00 for normative ownership and implementation/README.md plus dated logs for live status. A proposal that changes them requires
a separate normative decision. Illustrative Rust names are not binding.

## Architecture

Use one canonical proper Tuple family and Unit. Keep the internal variadic
lane algebra, invocation layouts, and private builders distinct. Extend
existing TypeStore, type-member normalization, callable application,
semantic publication, metadata validation, product observation and optimizer
mechanisms. No new parallel relation engine, selector dispatch engine,
type lattice, or reflection materializer.

    source AST / generic lane terms
          -> checked construction and canonical shape
          -> shared shape queries (payload, presence, lane slot, slice)
          -> checked structural / callable evidence
          -> validated portable products and runtime recipes
          -> representation-neutral executable kernels
          -> optional scalar / view / rest / metadata specialization

    checked static evaluator consumes the same semantic evidence
    runtime membership and runtime recipe adapters enforce the same topology
    independent fixtures observe all layers without influencing inference

Three different kinds of authority must not be conflated:
- mathematical/type authority: receiver shape, key, successful result bound;
- operation authority: selected callable arm or admitted structural access;
- executable authority: verified carrier, coordinate, type environment and
  effects/lifetime constraints. A semantic proof is not an unboxed layout proof.

## Implementation document map

| Doc | Implementation subject | Existing workstream |
| --- | --- | --- |
| 01 | Canonical shape, relation, membership and validation | ST-01 |
| 02 | Construction, Symbols, generics and rest domains | ST-02 / ST-06 |
| 03 | Lookup and type-member calculus | ST-03 |
| 04 | Checked call refinement, static demand, native result ABI | ST-04 |
| 05 | Dot syntax, semantic products, artifacts and lowering | ST-05 |
| 06 | Runtime carriers, invocation, lifetime and optimization | ST-06 / ST-07 / ST-09 |
| 07 | Static value backing, reflection and metadata fusion | ST-06 / ST-08 |
| 08 | Expectations, migration, verification and qualification | all |

## Settled target contracts and implementation choices

The completed target specifications settle the language contracts for arity,
bottom-tail closure, ordered labeled prefixes, Unit, distinct declared
Unconstrained/Typed(Any) reflection states, mandatory static typing, and
canonical Option compatibility. The following implementation choices realize
those contracts; only an explicit normative revision can change them.

D1. Keep abstract unbounded-tail language typing; separate physical capacity.
The language Int domain is arbitrary precision. Physical u32 layout limits
are resource/representation checks, not an incidental type rule. Presence
is an abstract-domain fact, not a promise to allocate arbitrary arities.
Do not remove checks based on abstract Conditional. A portable semantic
maximum is outside the initial scope; encoding limits are validated resource
boundaries (specs 02/24/25).
D2. Start inhabitance with directly proven required bottom entries and
normalization, preserving fixed topology. Do not infer arbitrary
disjointness from failed relation/solver queries. Extend the existing
relation's proof logic for bottom-like source domains, not canonicalize
all such TypeIds to Never.
D3. Extend internal variadic lane carriers to preserve open/symbolic
segments where needed; do not encode open tails as invented fixed elements
or public TypePack classifiers. Reuse existing kinded representation if it
can faithfully express the domain.
D4. Use source-owned canonical signatures and narrowly authenticated
native result recipes as the initial implementation. If existing native binding
cannot prove dependent ABI equivalence, add explicit dependent metadata before
publication. Canonical union safe calls construct the Option of joined payload;
ordinary unrelated union calls remain governed by the existing relation. No
wildcard binding (specs 11/25).
D5. Initially ship checked VM slot operations and validation; omit only
user-visible lookup failure where semantically proved. Never omit safety
checks merely because stack-effect validation passed.
D6. Reject/rebuild incompatible historical proper Pack artifacts by default (31); recoverable order alone does not authorize translation. Explicit compatibility policy must establish complete relocated authority. Source aliases elaborate to Tuple at the producer boundary; no dual public identities at cutover.
D7. Use the shared observational driver and canonical dotted syntax of the separate TelosDoc Expectations plan. Historical Stable Tuples fixture spellings are migration inputs, not another target grammar; direct Rust tests need not wait for that runner. No source rewriting that
affects the checked products. The final Tuple API removes legacy Dynamic default/
orElse and get(Int), with typed source adapters only during migration (10).

## Delivery graph (gates, not calendar)

G0 baseline/decisions: exact source/Universe/binary provenance, fixture
inventory, compile/run/check harness. G0 does not require implementing all
expectation namespaces before beginning direct Rust tests.

G1 shape safety: 01 canonical constructor + Unit/relation + membership +
metadata validation and runtime conversion; prove current regressions.
G2 formation safety: 02 canonical Symbol, shared static demand, checked contribution shape, kinded solver and portable owner dependencies (02/03/20/27/31);
prove expansion/contextual typing and runtime duplicate behavior. Work
can overlap G1 behind internal interfaces, but publication requires G1.
G3 type calculus: 03 intrinsic members and dependent lane substitutions;
direct semantic differential tests before public typing changes.
G4 callable/type authority: 04 exact canonical arms, reuse of G2 static demand for lookup,
specialized recipes, public getters and typed API. Source and native
registry change together. No post-publication TypeId patch.
G5 projection safety: 05 parser, behavioral miss proof, checked projection,
portable semantic/executable validation. G4/G5 share G3, may run in parallel
after prerequisite contracts settle; full named collision qualification
requires G4's canonical getter surface.
G6 semantic cutover: 02/06/07 proper Tuple rest capture, private assembly,
static backing, full descriptor topology, type recipes, Universe and package
migration, versioned artifact boundary. Can implement dense/checked baseline
before virtual/view optimization. Remove public Pack only after all producer
and consumer paths migrate; reflection descriptor migration is part of G6,
not deferred to a later performance tranche.
G7 physical improvements: 06 root/view, scalar/rest/forwarding; 07 metadata
carrier and fusion. Root/view fast path and static typing correctness do not
depend on lazy reflection. Introduce carrier only after all observations and
GC/escape consumers are qualified. Specs 36–39 own optimizer planning; 42 P01–P13 require positive selected-path evidence.
G8 final qualification: spec 40–43 and impl-spec/08 govern independent algebra, Rust tests, source fixtures,
source-free artifacts, negative cases, counters, benchmarks and canonical
documentation supersession.

Each gate has reviewable proof products and a revertible coherent boundary.
Do not publish a source ABI that is unsupported by a corresponding executable
runtime. Intermediate development may retain legacy-only Pack internals;
final producers and portable schemas must agree on Tuple/Unit.

## Historical planning evidence

Reopened the 523-line architecture audit and current specs/fixtures. The
specification fingerprint comparison differs from the earlier reconciliation
for 15, 22, 23 and 25; the current files are normative for this plan. Fresh
source spot-checks confirm check_structural_product still searches labeled
entries by name and synthesize_tuple_literal/tuple_linear_index are still
present at their audit anchors. Existing compiler changes are dirty; no
baseline production build or fixture execution was done here.

Historical independent Python result: 4,187 cases passed (94 explicit, 4,093 generated); superseded by the targeted raw-affine reconciliation evidence in logs/2026-12-10-semantic-reconciliation.md.
The earlier architecture snapshot had 20 root positive, 14 negative,
2 runtime failures, 2 cross-package modules, 1 optimization input;
471 @expect directives. The 40–43 authoring baseline has 21 root positives and 505 lexical directives across 40 files (see spec 40 and ../fixtures/README.md). Artifact and optimization source inputs exist;
their harnesses and physical qualification remain outstanding. Expectations
are not yet executable tests. See 08 and ../fixtures/README.md for the
current inventory. source-manifest.json is a historical snapshot of the
original architecture-planning pass (30 source files), not current hashes.
The specification-completion verification record in ../scratch records
the subsequent normative revisions.

## Original first implementation change set (historical)

The original G1 plan began with direct Rust regression tests and canonical shape/membership
safety: compare Unit to open shapes, reordered closed and open labeled
membership, Typed(Any)/Unconstrained, bottom tails, malformed base/scoped
metadata. Then implement the narrowest fixes under G1. No public
Universe API edit, Pack deletion, or new unchecked bytecode before those
tests pass. Do not preempt unrelated dirty worktree changes.

## Detailed integration contract (second architecture pass)

The subsequent implementation appendices in 01–08 contain source-level
integration sketches, not patches already applied. The executable reference
in code/shape_kernels.rs is a standalone geometry/model kernel, not a new
production type checker. See code/README.md and detailed-source-manifest.json.
Preserve source-manifest.json as the earlier planning snapshot.

### Authority objects and consumers

| Product | Owning phase | Must be immutable after | Consumers |
| --- | --- | --- | --- |
| Validated canonical shape | TypeStore / imported type validator | interning | relation, inference, query, metadata export |
| Checked construction plan | expression checker | body publication | static evaluator, lowering, explanation, portable import |
| Lookup facts | projection/shape query | complete query result | member normalization, call and structural admission |
| Checked call result | callable checker | call application publication | expected result, rigid evidence, lowering, artifact |
| Structural site proof | expression checker | body publication | static evaluation, lowering, artifact |
| Type recipe | semantic lowering | executable validation | VM/native adapters |
| Stable backing / virtual plan | runtime or optimizer | representation publication | reads, GC, materialization |

An implementation may represent the checked construction/lookup product
inside existing expression analysis or sparse side tables. Do not create
multiple canonical authorities. Prefer sparse products because the vast
majority of expressions are not Tuple lookups. Preserve query-local
ownership while checking; atomically publish the final checked result
with its derivations, local type, status and consumed dependencies.

### Dependency discipline

Keep the crate dependency graph acyclic. A canonical AST Symbol adapter
can live in telos-ast using telos-common::selector; telos-common must not
import telos-ast. Semantic shape algorithms use TypeStore and never VM
values. Runtime recipe instantiation may reuse the existing semantic
relation bridge or share a pure coordinate algorithm; it must not call
the entire source checker. The runtime key normalizer consumes concrete
length only, not the abstract type query. Portable metadata is the
contract between these domains; validate it before trusted publication.

### Vertical integration slices, more precise than file lists

| Slice | Required changes together | Acceptance before next publication |
| --- | --- | --- |
| G1a | semantic Unit/tail rules, relation tests, membership prefix | wrong-order runtime rejection and Unit/open parity |
| G1b | checked shape constructor, normalization/import consumers | invalid input diagnostic, canonical identity after substitution |
| G1c | metadata/runtime topology and recipe conversion | topology and runtime recipe round trip |
| G1d | production oracle adapter, scoped Tuple preservation | semantic/runtime decisions and scoped round trip |
| G1e | contextual canonical authority, overlay and V39 open recipes | contextual malformed rejection and relocation |
| G1f | attribute schema, static normalization, source-denied package chain | auxiliary authority and focused source-denied execution |
| G2a (first slice) | exact Symbol encoder, prefix-safe formation | label identity and prefix bounds |
| G2a2 | construction admission, contextual tails, native effects | valid expansion/key/effect paths |
| G2a3 | coordinate vs payload readiness, imported static demand | preserved associated lookup and source-denied dependency closure (the latter blocked in recorded log) |
| G2a4 | dependency-only portable StaticConstant closure | exact relocated owner/value edge and source-denied probe |
| G2a5 | ordinary callable demand and selective replay | exact owner, warm/cold parity, unrelated-body reuse |
| G2a6 | mixed-owner static application execution, V57 checked/operational tables | complete executable authority, including outstanding external acquisition and general scheduling |
| G2a7 (per latest implementation log) | durable checked construction contribution plan and consumers | complete checked publication, portable validation, static/runtime evaluation and failure order |
| G2b | proper open solver shape (focused-tested), kinded open lanes, complete binder/rest adapters | canonical/solver round trip, open binder substitution and correlated complete lanes |
| G3a | closed/open Int and Symbol facts, union outcomes | Rust differential and projection result parity |
| G3b | public lane/Element/Map/At and static range policy | actual type-member and slice fixture types |
| G4a | exact callable authority, shared static demand consumption, checked publication | no late result rewrite or runtime-key misclassification |
| G4b | native binder and ground result recipes, public API | safe reified Option and baseline runtime execution |
| G5a | lexical ordinal and structural proof, named miss dependencies | syntax and checker tests |
| G5b | executable op, portable schemas, mutation qualification | trusted checked reads, no truncation, fail closed |
| G6a | dense rest, static backing, descriptors, typed Universe consumers | end-to-end value identity before proper Pack retirement |
| G6b | canonical migration/artifact version cutover | one public Tuple owner, cold/source-free package parity |
| G7 | root views, virtual products/rest, stable metadata and fusion | carrier-independent semantics and mandatory P01–P13 evidence (42) |
| G8 | coherent release products, functional/source-denied/incremental/physical matrix and documentation | evidence manifest and complete gate obligations (40–43) |

This table aligns historical G1/G2 slice names with dated logs, not a status ledger or a newly imposed numbering scheme. G2b is a prerequisite for generic G3/G4 result tests. The original fixed-only InferenceTerm::Tuple limitation has been addressed by InferenceTupleShape; the open kinded lane bridge and complete binder/rest adapters remain outstanding (02 and the V57/G2b log). G1a and G1b may
be developed together; no public result authority before both qualify.
The source audit is not an exhaustive inventory of every compiler
match arm. Use exhaustive enum matching, searches, compiler diagnostics,
and explicit traversal tests to finish integration, not wildcard arms.

### Non-negotiable failure model

Reject malformed external input before indexing or asserting. Incomplete
source evidence is a checker outcome, not a valid default shape. Invalid
runtime keys raise only the specified guest/host error, while malformed
carrier/recipe/slot authority is an internal or artifact failure. Runtime
physical resource exhaustion is not semantic Impossible. Cancelled and
exhausted queries publish no exact proof. Optional optimization rejection
falls back to the baseline path, not to a widened type.

Do not remove a production implementation path simply because new source
fixtures parse. Require direct regression tests and a coherent source,
semantic, runtime, artifact and Universe baseline for each cutover.
