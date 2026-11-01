# Static Artifact Architecture

**Status:** Draft implementation architecture  
**Repository:** `telos-lang/telos`  
**Observed `main`:** `354308559e4d3d8172521390ffa5b782093fad18` — `merge: F01 foreign detached method artifact references`  
**Observed date:** 2026-10-31  
**Normative owner:** [Telosc compiler artifact](../../specs/compiler-artifacts/telosc.md)  
**Semantic owners:** [Static Evaluation](../../specs/static-evaluation.md), [Inference and Annotations](../../specs/typing/inference-and-annotations.md), [Source Declarations](../../specs/source-declarations.md)  
**Companion architecture:** [Static Callable Architecture](static-callable-architecture.md), [Static Value Architecture](static-value-architecture.md), [Const-Native Architecture](const-native-architecture.md)  
**Implementation program:** [P2 — Static data and the `const` contract](plans/P2-static-data-and-const.md)  
**Integration contract:** [`C00-static-callable-execution-integration-contract.md`](../../completion-planning/static-evaluation/C00-static-callable-execution-integration-contract.md)

---

## 1. Purpose and authority

This document defines the implementation architecture for publishing, loading, validating, hashing, and incrementally consuming **static executable callable bodies** in `.telosc`.

It owns the implementation design for:

- the `STATIC_BODIES` artifact section;
- stable callable ownership;
- canonical source-independent static program encoding;
- body-lane classification;
- publication closure for private/inferred helpers;
- direct semantic body hashes;
- transitive execution identities;
- static-use dependency records;
- source-free static execution;
- artifact validation and rejection;
- incremental invalidation;
- compiler-database integration;
- deterministic recursive-call graph hashing.

This is not the normative wire-format specification. `docs/specs/compiler-artifacts/telosc.md` remains authoritative.

The principal architectural laws are:

> **A static artifact publishes executable semantic meaning, not serialized source.**

> **Source/API visibility and artifact execution reachability are different properties.**

> **A body’s direct semantic hash and its transitive execution identity are different identities and must never be substituted for one another.**

> **Source-built and artifact-loaded static execution converge on the same `CanonicalStaticProgram` and the same evaluator.**

---

## 2. Normative contract summarized for implementation

The current `.telosc` specification already requires the following.

### 2.1 Declared `const` bodies publish checked static IR

The published form is a normalized semantic program over deterministic artifact-local ordinals qualified by stable callable identity.

It contains no:

```text
raw syntax
evaluator call frames
VM Values
ObjRefs
process-local IDs
query-local arena IDs
```

### 2.2 Diagnostic provenance is separate

Source ranges, paths, line/column information, AST IDs, and presentation details are optional source-map data.

They are not executable identity.

### 2.3 Semantic body hash commits to executable meaning

The direct semantic body hash includes every input in that body’s canonical program that can change execution or its static result.

It excludes presentation/provenance and raw session identities.

### 2.4 Exact callable identity owns a static body

Bodies are keyed by `StableCallableRef`, including:

```text
stable owner
dispatch side
selector
```

not merely declaration identity.

### 2.5 Direct hash and transitive execution identity differ

The direct hash identifies one body’s own executable meaning.

The transitive execution identity commits to:

```text
direct body hash
+
execution identities of reachable static callees
+
other execution-semantic dependencies
```

Recursive components are hashed as components.

### 2.6 Three lanes are distinct

The normative model now has:

1. **public entry**;
2. **reachable helper**;
3. **project/package-only body**.

This supersedes the older P2 two-array sketch (`public`, `internal`) as an implementation description.

### 2.7 Source-free execution is required

A downstream consumer must be able to execute an imported public `const` body, including its required provider-owned helper bodies, from artifacts without provider source.

---

## 3. Current repository state

At the observed revision, the normative model is ahead of the concrete artifact implementation.

### 3.1 Normative `STATIC_BODIES` tag is reserved; implementation is not landed

[Telosc](../../specs/compiler-artifacts/telosc.md) now reserves section tag **8**
for `STATIC_BODIES` and section schema **1** for the initial portable static
callable encoding.

`telos-compiler-artifact/src/section.rs` at the observed implementation
revision still registers only tags 1 through 7. Implementation must add the
normative tag 8; there is no remaining "choose the next free tag" design
decision.

### 3.2 Semantic world is already source-independent in design

The `.telosc` specification already requires semantic-world payloads to preserve checked semantic products without reconstructing them from source.

Static bodies extend that existing source-independent architecture.

### 3.3 P2’s artifact subsection is partially stale

P2 currently sketches:

```text
public
internal
semantic_hash
static_uses: (StableCallableRef, semantic_hash)
```

The normative `.telosc` spec has since refined this into:

- exact callable body ownership;
- separate direct body hash;
- separate transitive execution identity;
- three lanes;
- reachable helper publication.

This architecture follows the normative refinement.

### 3.4 Foreign executable method references are a separate solved concern

Current `main` includes F01, merging support for foreign detached method artifact references.

That executable-image work establishes a useful ownership principle:

```text
reference dependency-owned executable identity;
do not copy it as locally owned implementation.
```

`STATIC_BODIES` applies the same ownership philosophy at the compiler-semantic level, but it is a separate section and separate representation.

Static compilation must not depend on VM method objects.

---

## 4. Architectural invariants

| Invariant | Rule |
|---|---|
| **SA-SEMANTIC-NOT-SOURCE** | `STATIC_BODIES` stores canonical semantic programs, never source AST as executable authority. |
| **SA-EXACT-OWNER** | Every body is owned by one exact `StableCallableRef`. |
| **SA-ONE-PROGRAM-MODEL** | Source-built and artifact-loaded execution use the same canonical static program representation. |
| **SA-NO-PROCESS-IDENTITY** | Persistent programs contain no raw session/query/store/arena/object IDs. |
| **SA-PROVENANCE-SEPARATE** | Source maps and diagnostic provenance never affect semantic body equality or hashing. |
| **SA-DIRECT-HASH-LOCAL** | A direct body hash commits to one body’s own canonical executable meaning, not recursively to callee body hashes. |
| **SA-EXECUTION-ID-TRANSITIVE** | A transitive execution identity commits to the direct hash and execution-semantic dependency closure. |
| **SA-SCC-HASHING** | Recursive static-call components are hashed as canonical strongly connected components. |
| **SA-LANE-SEPARATION** | Public entry, reachable helper, and package-only lanes have distinct authority and loading rules. |
| **SA-HELPER-NOT-API** | Publishing a reachable helper does not export it, make it source-visible, or grant direct external call authority. |
| **SA-NO-FOREIGN-COPY** | A body owned by another package is referenced through that dependency artifact, not copied as locally owned static code. |
| **SA-PACKAGE-IDENTITY-STABLE** | Lane/access decisions use canonical package identity, never raw workspace/project/session numeric IDs as durable authority. |
| **SA-STATIC-USE-EXECUTION-ID** | Reuse of a downstream static result is validated against the consumed execution identity, not only the callee’s direct body hash. |
| **SA-TAMPER-FAIL-CLOSED** | Hash, identity, graph, schema, or dependency mismatches reject the artifact/static product. |
| **SA-SOURCE-DENIAL** | Successful dependency static execution does not require provider source. |
| **SA-DETERMINISTIC-ENCODING** | Equivalent semantic programs produce the same portable encoding/hashes regardless of query order or allocation order. |
| **SA-PRECISE-INVALIDATION** | Semantic changes invalidate consumers that depend on the changed execution identity; presentation-only changes do not. |

---

## 5. Ownership model

There are four different notions of ownership that must not be conflated.

### 5.1 Source/API ownership

Determines whether source code in another package may name/call a declaration.

Owned by normal module/package export and access control.

### 5.2 Static-entry authority

Determines whether another package may enter a callable during static evaluation.

Requires:

- ordinary source/API access;
- exact call resolution;
- declared `const` across the package boundary.

### 5.3 Artifact implementation ownership

Determines which package artifact publishes the static body.

A body is published by its defining package.

### 5.4 Artifact execution reachability

Determines whether an externally entered public body may transitively execute another body in the same defining package even though that helper is not source-visible externally.

This is the reachable-helper lane.

The core distinction is:

```text
reachable as implementation
    !=
callable as external source API
```

---

## 6. Stable body identity

### 6.1 Owner key

Each body is keyed by:

```text
StableCallableRef
```

whose semantic fields include the stable owner, dispatch side, and selector.

This avoids collisions such as:

```text
Owner.foo(_)
Owner.bar(_)
```

sharing one declaration owner.

### 6.2 No raw `CallableId`

`CallableId` is valid for in-session semantic queries.

Persistent encoding relocates to `StableCallableRef`.

### 6.3 Stable owner requirements

A stable callable reference must be resolvable without provider source.

It must be derivable from artifact semantic metadata.

### 6.4 Body version is not owner identity

A semantic body edit does not create a different callable owner.

It changes:

```text
direct semantic body hash
transitive execution identity
```

not the stable callable identity.

---

## 7. `STATIC_BODIES` logical schema

The exact Rust/wire types may vary, but the logical model should be equivalent to:

```text
StaticBodiesV1 {
    schema
    entries: [StaticBodyEntryV1]
}

StaticBodyEntryV1 {
    owner: StableCallableRef
    lane: StaticBodyLane
    program: SemanticStaticProgramV1
    direct_semantic_hash: Hash256
    execution_identity: Hash256
    dependency_summary: StaticExecutionDependencySummaryV1
    source_map_ref?: StaticSourceMapRef
}
```

with:

```text
StaticBodyLane {
    PublicEntry
    ReachableHelper
    PackageOnly
}
```

### 7.1 Canonical entry ordering

Entries are ordered by stable callable owner identity, not:

- source order;
- hash-map iteration;
- query completion order;
- local arena ID.

### 7.2 No duplicated source map

The semantic program and source provenance are separate.

`source_map_ref` may refer into a source-map section or an equivalent optional provenance table.

A source-free artifact may omit it.

### 7.3 Program format

`SemanticStaticProgramV1` is the portable projection of `CanonicalStaticProgram`.

It preserves:

- exact semantic operations;
- canonical local ordinals;
- stable callable targets;
- stable type/value/constructor references;
- specialization/evidence required for execution;
- local/parameter layout;
- static constant reads;
- control-flow semantics.

It does not preserve source AST as executable meaning.

---

## 8. Section versioning

### 8.1 Section tag

Use normative section tag **8** for `STATIC_BODIES`. The artifact
implementation must not allocate a different tag.

### 8.2 Section schema

`STATIC_BODIES` has an independent schema version.

Bump it when the wire interpretation changes incompatibly.

### 8.3 Semantic program version

The portable semantic program may need its own encoding version if its operation vocabulary evolves independently of section envelope layout.

### 8.4 Hash domain includes semantic encoding version

Direct body hashes use a domain separator that commits to the semantic encoding contract.

Conceptually:

```text
H(
  "telos.telosc.static-body.semantic.v1",
  canonical-program-encoding
)
```

Changing only compression/container layout must not change semantic body hash.

Changing executable semantic interpretation must.

---

## 9. Lane classification

The three lanes are semantic artifact roles, not visibility modifiers.

### 9.1 Public entry

A body is a public/external entry when all are true:

1. it is declared `const`;
2. ordinary package/module access permits a consumer in another package to call it;
3. it may therefore be the root of an authorized cross-package static call.

“Public” here means cross-package static entry authority, not a new source visibility level.

### 9.2 Reachable helper

A body is a reachable helper when:

1. it is defined in the same package as an external entry;
2. it is statically eligible;
3. it is reachable through authorized static call edges from an external entry;
4. it is not itself an external entry.

It may be:

- private;
- internal/package-visible;
- undeclared/inferred-static;
- implementation-only.

Artifact inclusion grants **no direct external source authority**.

### 9.3 Package-only

A body is package-only when it is required for static execution inside the package but is not in the cross-package implementation closure of an external entry.

### 9.4 Single canonical classification

A body reachable from both external and internal roots is emitted once.

The strongest required artifact execution role wins:

```text
PublicEntry > ReachableHelper > PackageOnly
```

This precedence is about artifact retention, not source visibility.

---

## 10. Publication closure algorithm

Publication is graph-derived.

### Step 1 — build canonical local static-call graph

Nodes:

```text
exact callable bodies defined by this package
```

Edges:

```text
authorized static Telos-body calls
```

Const-native calls are semantic dependencies, not body nodes.

Cross-package calls are external body dependencies, not local nodes.

### Step 2 — identify external entries

Enumerate declared `const` callables that can legally be entered by another package.

### Step 3 — traverse provider-local execution closure

From each external entry, traverse statically executable provider-owned call edges.

Mark every non-entry reachable body as `ReachableHelper`.

### Step 4 — identify package-only bodies

Collect remaining eligible/published bodies needed by same-package static compilation.

### Step 5 — preserve external dependency edges

If provider A calls public const body in provider B:

```text
A program -> StableCallableRef(B)
```

A does not copy B’s body.

### Step 6 — validate closure completeness

Every provider-local body edge from a published public entry must resolve to:

- another public entry;
- a reachable helper;
- or another valid published local body in a role usable by that edge.

Missing body -> publication failure.

---

## 11. Package identity

The old P2 sketch proposes checking:

```text
loading ModuleId.project == artifact project
```

for internal decoding.

That is not a durable artifact authority rule.

### 11.1 Stable package boundary

The static-call contract is defined in terms of **package** boundaries.

Artifact lane access therefore uses the canonical package identity already owned by the toolchain/package graph.

It must survive:

- different workspaces;
- different local graph numbering;
- source-free loading;
- artifact distribution.

### 11.2 Raw project/session IDs are not portable authority

A local `ProjectId`, arena index, or graph ordinal may optimize an in-session comparison only after it is derived from and validated against canonical package identity.

It is never serialized as the durable access rule.

### 11.3 Reachable-helper loading

An external consumer may load reachable-helper bodies from a dependency because the external public entry’s artifact execution closure authorizes those edges.

This does **not** imply the consumer and provider are “same project”.

### 11.4 Package-only loading

Package-only bodies are available only to compilation/static execution inside the same canonical package.

An external dependent does not gain entry to them merely by possessing the artifact.

---

## 12. Portable semantic program

### 12.1 Canonical operations

The portable program encodes semantic operations selected by ordinary checking.

It does not encode raw source tokens as authority.

For example, an optimized addition node is legal only after the exact selected callable and const-native authorization are known.

### 12.2 Stable references

Persistent references use stable encodings for:

```text
callables
declarations
types
static values
constructors
module constants
proof/evidence identities where execution-semantic
```

### 12.3 Artifact-local ordinals

Large repeated objects may be assigned deterministic artifact-local ordinals.

Ordinal assignment follows canonical traversal/stable sorting.

It must not depend on allocation order.

### 12.4 No source requirement

Everything necessary to execute the program is either:

- inside the static body program;
- inside another required semantic artifact section;
- or referenced through a loaded dependency artifact by stable identity.

---

## 13. Direct semantic body hash

The direct semantic body hash answers:

> “Has this callable’s own executable semantic program changed?”

### 13.1 Included

Include every body-local semantic input that can change execution or result, including:

- canonical operation sequence/tree;
- local/parameter layout when semantically relevant;
- stable selected callable targets;
- selected constructor identities;
- stable type/static-value references;
- specialization/evidence encoded into the program;
- canonical static constant identities/values where directly embedded;
- control-flow structure;
- operation semantic discriminants.

### 13.2 Excluded

Exclude:

```text
source ranges
paths
line/column
comments
whitespace
diagnostic text
diagnostic ordering
source map
AST IDs
ExpressionId
BindingId if query-local
CallableId if session-local
DeclarationId if session-local
TypeId
StaticValueId
StaticValueStoreId
query order
hash-map iteration
allocator addresses
```

### 13.3 Do not recursively embed callee body hashes

The caller direct hash includes the **stable callee identity and call semantics**.

It does not include the callee’s body hash.

Otherwise direct hash and transitive execution identity collapse into the same concept.

### 13.4 Semantic-preserving refactor

If two compiler versions produce exactly the same canonical semantic program, direct hash remains the same even if source presentation differs.

---

## 14. Execution dependency graph

The transitive identity requires an explicit dependency graph.

For each body, classify execution dependencies.

### 14.1 Local Telos body edge

```text
StableCallableRef -> provider-local static body
```

### 14.2 Foreign Telos body edge

```text
StableCallableRef -> dependency artifact static body
```

Requires declared `const` at cross-package entry.

### 14.3 Const-native semantic edge

```text
StableCallableRef
+
ConstNativeSemanticIdentity
```

No Telos body exists.

### 14.4 Static constant/value edge

If the program consumes an imported static constant whose value may change independently of the body program, the dependency must be represented through the owning semantic product/fingerprint.

Do not assume embedding a local ordinal captures external semantic identity.

### 14.5 Type/evidence edge

If execution depends on imported associated/conformance/type-algebra evidence whose change can alter execution without changing the caller’s canonical program, record the appropriate semantic dependency.

Where the selected stable target/evidence is embedded in the program, the direct hash already commits to that selection.

---

## 15. Transitive execution identity

The transitive execution identity answers:

> “Is the executable semantic closure this body depends on unchanged?”

Conceptually:

```text
ExecutionId(body)
  = H(
      direct_semantic_hash(body),
      execution identities of reachable body dependencies,
      const-native semantic identities,
      other execution-semantic dependencies
    )
```

### 15.1 Separate type

Use a distinct type from `SemanticBodyHash`.

For example:

```rust
struct StaticBodySemanticHash([u8; 32]);
struct StaticExecutionIdentity([u8; 32]);
```

This prevents accidental interchange at compile time.

### 15.2 Stable edge ordering

Dependency identities are sorted by canonical dependency key before hashing.

Graph traversal order is not semantic.

### 15.3 Duplicate edges

Multiple call sites to the same dependency do not need repeated identity contribution unless call-site multiplicity itself changes executable meaning already captured in the direct body hash.

The dependency set can be deduplicated for transitive identity.

---

## 16. Recursive SCC hashing

Naive recursive hashing does not terminate for mutual recursion.

The normative spec requires recursive components to be hashed as a whole.

### 16.1 Build SCC graph

Run a deterministic SCC algorithm over static-body dependency edges.

The graph nodes are exact stable callable body identities.

### 16.2 Component local descriptor

For each SCC, build a canonical descriptor from:

```text
sorted member StableCallableRef
sorted (member, direct body hash)
sorted internal edges represented by member identity
sorted outbound execution dependencies
sorted const-native semantic dependencies
sorted other semantic dependencies
```

### 16.3 Component execution identity

Compute:

```text
SccExecutionId = H(
    "telos.static-execution-scc.v1",
    canonical component descriptor,
    outbound dependency execution identities
)
```

### 16.4 Per-member identity

Distinct bodies in the same recursive SCC should still have distinct entry identities.

Derive:

```text
ExecutionId(member)
  = H(
      "telos.static-execution-member.v1",
      SccExecutionId,
      member StableCallableRef
    )
```

This preserves entry identity while committing every member to the whole recursive component.

### 16.5 Determinism

SCC numbering assigned by the algorithm is never hashed.

Only stable member identities and canonical contents are hashed.

---

## 17. Public API fingerprint interaction

The normative `.telosc` spec states that a public const body’s semantic hash is an input to the module public API fingerprint.

The implementation should preserve precision by structuring that fingerprint.

Conceptually:

```text
PublicApiFingerprint {
    signature_component
    const_static_entry_component
    other semantic components
}
```

### 17.1 Overall fingerprint

The combined fingerprint still commits to public const body semantics, satisfying the normative contract.

### 17.2 Query-level dependencies

Ordinary import/type-check queries that only need signatures should depend on the signature component.

Static-result queries that execute a public const body depend on the relevant static execution identities.

This prevents a const-body implementation edit from forcing unrelated consumers to redo every interface-only query.

### 17.3 No semantic weakening

Componentized fingerprints are an incremental precision technique.

They do not make const bodies less public as static contracts.

---

## 18. Static-use records

A static-use record captures which external executable semantic contracts a persisted static result consumed.

### 18.1 Required identity

The invalidation authority is the **transitive execution identity**.

Conceptually:

```rust
pub struct StaticUseRecordV1 {
    pub callable: StableCallableRef,
    pub execution_identity: StaticExecutionIdentity,
}
```

An optional direct body hash may be retained for diagnostics, but it is not sufficient for reuse validation.

### 18.2 Why direct hash is insufficient

Suppose:

```text
public const A()
    -> private helper B()
```

and only B changes.

Then:

```text
DirectHash(A) unchanged
ExecutionId(A) changed
```

A consumer result from `A()` must invalidate.

### 18.3 Recording policy

The static evaluator/dependency recorder registers a use when it enters an externally owned static execution root.

Within a fully captured transitive identity, provider-local helper dependencies need not appear as separate consumer records.

### 18.4 Specialized/witness dependencies

If generic specialization selects an execution body not already represented by the entered body’s fixed artifact dependency closure, record that selected external execution identity as an additional static-use root.

This is especially relevant for exact trait/conformance witness execution.

### 18.5 Deduplication

Records are deduplicated by stable callable identity plus execution identity and stored in stable order.

---

## 19. `SEMANTIC_WORLD` integration

The semantic-world payload records static uses of semantic products whose persisted results depend on dependency static execution.

### 19.1 Schema bump

Adding static-use records requires an explicit semantic-world schema evolution.

Do not silently append fields under an unchanged schema.

### 19.2 Product granularity

Prefer attaching static uses to the semantic product/module that owns the persisted static result rather than one undifferentiated process-global list.

### 19.3 Validation

On load:

```text
for each recorded StaticUseRecord:
    resolve dependency body by StableCallableRef
    compute/read current execution identity
    compare
```

Mismatch means the persisted result is stale.

### 19.4 Mismatch behavior

Depending on artifact role:

- compiler cache artifact -> invalidate/recompute;
- immutable published compiler artifact whose semantic products claim the old dependency -> reject as incompatible/stale;
- executable-only artifact path -> follow its separate executable compatibility rules.

Never silently accept the old static result.

---

## 20. Source-free loading model

Source-free loading is a primary acceptance requirement, not an optimization.

### 20.1 Provider build

```text
provider source
    -> ordinary checking
    -> canonical static programs
    -> lane classification
    -> direct hashes
    -> execution graph/SCC identities
    -> STATIC_BODIES
    -> .telosc
```

### 20.2 Consumer load

```text
provider .telosc
    -> validate container/schema
    -> load semantic world
    -> load STATIC_BODIES
    -> relocate stable refs
    -> validate hashes/dependencies
    -> publish artifact-backed static program registry
```

### 20.3 Consumer static call

```text
consumer source
    -> ordinary imported call resolution
    -> exact StableCallableRef
    -> const boundary check
    -> artifact-backed canonical program
    -> same static evaluator as local source body
```

### 20.4 No fallback to source

If required static authority is absent or invalid, loading/static execution fails with a typed compiler diagnostic.

It does not ask the filesystem for provider source as a repair strategy.

---

## 21. Reachable helper execution

This is the central reason the three-lane model exists.

Example:

```telos
// provider package

private fn normalizeImpl(...) -> Rational {
    ...
}

public const fn normalize(...) -> Rational {
    normalizeImpl(...)
}
```

Assume `normalizeImpl` is inferred static-eligible.

### 21.1 Publication

Artifact emits:

```text
normalize      -> PublicEntry
normalizeImpl  -> ReachableHelper
```

### 21.2 Consumer source authority

Consumer may call:

```text
normalize(...)
```

if ordinary access/import rules allow.

Consumer may **not** call:

```text
normalizeImpl(...)
```

because artifact reachability did not change source visibility.

### 21.3 Evaluator authority

While executing `normalize`, its canonical authorized call edge may enter `normalizeImpl`.

### 21.4 Source denial

Provider source may be absent.

Execution still succeeds because both programs are present in the provider artifact.

---

## 22. Foreign dependency body references

When package A’s public const body calls package B’s public const body:

```text
A::f -> B::g
```

A’s static body program stores a stable reference to `B::g`.

A’s artifact does **not** copy B’s static program.

### 22.1 Load order

B’s compiler artifact must be loaded and validated before A’s static dependency edge is considered executable.

### 22.2 Ownership

B remains the implementation owner.

### 22.3 Execution identity

A’s transitive execution identity commits to B’s execution identity.

### 22.4 Dependency update

If B’s execution identity changes, A’s execution identity changes even if A source and direct body hash do not.

Consumers of A therefore invalidate transitively.

---

## 23. Const-native dependencies

A static body that calls an authorized const-native operation has no body edge for that operation.

Instead its execution identity commits to:

```text
selected StableCallableRef
ConstNativeSemanticIdentity
```

A const-native semantic revision can therefore invalidate static results without fabricating a serialized Telos body.

---

## 24. Source maps

### 24.1 Optional

Source maps are optional for correctness.

### 24.2 Separate hash domain

They are not part of:

```text
direct semantic hash
execution identity
static-use identity
```

### 24.3 Diagnostics

When available, they map canonical program sites back to:

```text
logical URI
range
call-site presentation
```

### 24.4 Source-free diagnostics

Without source maps, the compiler must still be able to report:

```text
stable callable owner
selector
dependency package/module
canonical operation/call chain
```

It must not fail execution because pretty source provenance is unavailable.

---

## 25. Static values and types in body artifacts

Static programs may reference static values and types.

### 25.1 No raw store IDs

Persistent encoding cannot use raw:

```text
TypeId
StaticValueId
StaticValueStoreId
```

### 25.2 Coupled relocation

Static value/type graph relocation follows the companion static-value architecture.

### 25.3 Stable references

Use:

- artifact-local canonical ordinals;
- stable type fingerprints/identities;
- portable static-value encodings;

according to the owning artifact graph schema.

### 25.4 Hashing

The body hash commits to the **semantic portable identity**, not the destination process’s relocated index.

---

## 26. Evidence and specialization persistence

A canonical static call may depend on:

```text
generic substitutions
conformance/witness evidence
associated bindings
conditional implementation selection
```

If these facts affect execution, the portable semantic program must retain them or retain a stable canonical reference to the certified semantic product.

### 26.1 No proof re-solving on load

Artifact loading does not rerun generic inference or open-world conformance search to reconstruct the meaning of the provider body.

### 26.2 Validation

The loader validates referenced proof/evidence identities against the loaded semantic world.

### 26.3 Hash contribution

Execution-relevant selected evidence participates in the direct semantic body hash when it is part of the body’s checked executable meaning.

---

## 27. Artifact validation

Before publishing loaded static bodies to the semantic session, validate all of the following.

### 27.1 Section envelope

- known schema;
- supported flags;
- size/allocation limits;
- checksum/integrity.

### 27.2 Entry identity

- unique `StableCallableRef`;
- owner belongs to the publishing package;
- lane is valid;
- no duplicate body entry.

### 27.3 Program structure

- operation tags valid;
- local/parameter indices in range;
- branch/control targets valid;
- table ordinals valid;
- canonical ordering constraints satisfied.

### 27.4 Semantic references

- callables resolve;
- types resolve;
- static values resolve;
- constructors resolve;
- evidence references resolve;
- imported constants resolve.

### 27.5 Lane closure

For every provider-local call from an external public entry closure, required helper body exists in an executable lane.

### 27.6 Hashes

Recompute and verify:

```text
direct semantic hash
execution graph/SCC identity
```

unless the container integrity design already authenticates a separately validated canonical hash table; even then semantic consistency must be checked.

### 27.7 Static-use records

Verify every recorded dependency execution identity.

Any mismatch fails closed.

---

## 28. Resource limits

Artifact parsing and static execution are separate resource domains.

The `STATIC_BODIES` loader must have bounded:

```text
entry count
program node count
string bytes
table sizes
dependency edges
SCC graph nodes/edges
nesting/decode depth
source-map size when present
```

Limits are artifact-decoder safety limits, not language-semantic static evaluation budgets.

They must produce typed artifact errors, not partial semantic publication.

---

## 29. Incremental invalidation model

### 29.1 Source-only edit

Examples:

```text
whitespace
comments
source path
line movement
diagnostic source-map change
```

Expected:

```text
direct hash unchanged
execution identity unchanged
static consumers not invalidated
```

### 29.2 Entry body semantic edit

Expected:

```text
direct hash(entry) changes
execution identity(entry) changes
static consumers of entry invalidate
```

### 29.3 Reachable helper semantic edit

Expected:

```text
direct hash(entry) unchanged
direct hash(helper) changes
execution identity(helper) changes
execution identity(entry) changes
static consumers of entry invalidate
```

### 29.4 Unreachable package-only helper edit

Expected:

```text
external entry execution identity unchanged
external consumers remain valid
same-package consumers that used helper invalidate
```

### 29.5 Const-native semantic revision

Expected:

```text
body direct hash may remain unchanged
execution identity changes through const-native dependency
consumers invalidate
```

### 29.6 Signature-only change

Ordinary interface fingerprints and semantic checking invalidate according to the type/signature system independently of static body hashing.

---

## 30. Deterministic serialization

Two builds of the same semantic package state must produce semantically identical static-body payloads and hashes.

Canonicalize:

```text
entry order
table order
dependency order
record order
SCC member order
stable reference encoding
integer/float/static-value encoding
```

Do not rely on:

```text
HashMap iteration
thread scheduling
query completion order
filesystem traversal
allocator address
```

Byte-for-byte deterministic section output is strongly preferred and should be tested, but semantic hash determinism is the minimum correctness requirement.

---

## 31. Database integration

### 31.1 Source-built query product

A source callable query yields:

```text
CanonicalStaticProgram
direct semantic hash
execution dependency summary
```

### 31.2 Artifact-backed query product

Artifact import publishes the same logical product shape into the semantic database.

The evaluator should not need to know whether the program came from source or artifact.

### 31.3 Identity key

Database lookup uses exact callable semantic identity.

### 31.4 Dependency edges

A query that evaluates an external body records its `StaticExecutionIdentity`.

### 31.5 No broad source digest dependency

A consumer static result should not depend on the provider’s raw source digest when an accepted semantic artifact supplies the authoritative program.

That would defeat source-independent compilation and over-invalidate presentation changes.

---

## 32. Relationship to compiler interface artifacts

Static bodies are part of the compiler semantic contract but should not collapse all interface consumers onto body contents.

Recommended logical decomposition:

```text
module semantic interface
    - exported declarations/signatures
    - const entry manifest
    - static execution bodies
    - semantic static-use records
```

The container may place these in different sections.

The incremental database should depend on the narrowest semantic component that the consumer actually uses.

---

## 33. Relationship to `EXECUTABLE`

`STATIC_BODIES` and `EXECUTABLE` are different artifacts with different consumers.

### `STATIC_BODIES`

Used by:

```text
compiler semantic/static evaluation
downstream compilation
type/static generic computation
const evaluation
```

Contains:

```text
semantic static IR
```

### `EXECUTABLE`

Used by:

```text
runtime VM loading/execution
```

Contains:

```text
portable bytecode/runtime recipes
```

A compiler must not execute `EXECUTABLE` bytecode to evaluate a const body.

A VM must not treat `STATIC_BODIES` as runtime bytecode.

The recent detached-method reference work belongs to `EXECUTABLE`; it should not be reused as the static body representation.

---

## 34. Publication and privacy

Reachable helper bodies may contain implementation details not exposed as source API.

The artifact is therefore an implementation artifact, not an obfuscation boundary.

The compiler guarantees language access control, not secrecy of artifact bytes.

However:

- helper lane metadata must not populate external name-resolution/export tables;
- reflection APIs must not accidentally expose helpers merely because static code was transported;
- documentation/export generators ignore reachable-helper status as an API signal.

---

## 35. Error model

Use typed errors that distinguish:

```text
UnsupportedStaticBodiesSchema
DuplicateStaticBodyOwner
ForeignStaticBodyOwner
MissingReachableHelper
MissingForeignStaticDependency
InvalidStableCallableRef
InvalidProgramReference
SemanticBodyHashMismatch
ExecutionIdentityMismatch
StaticUseMismatch
InvalidLaneAccess
PackageIdentityMismatch
ConstNativeSemanticMismatch
ArtifactBudgetExceeded
```

Names are illustrative.

A stale dependency identity is not a parser error.

A missing helper is not “source file not found”.

---

## 36. Migration from P2 draft architecture

The implementation should explicitly correct these older simplifications.

### 36.1 Two lanes -> three lanes

Replace:

```text
public
internal
```

with:

```text
public entry
reachable helper
package-only
```

### 36.2 Direct body hash -> separate execution identity

Keep `semantic_hash` as the body-local hash.

Add a separately typed transitive execution identity.

### 36.3 `static_uses` body hash -> execution identity

Static-result reuse validates the consumed transitive execution identity.

### 36.4 Raw project equality -> canonical package identity

Do not use session `ModuleId.project` as persistent authority.

### 36.5 Public fingerprint -> componentized fingerprint dependencies

Preserve the normative aggregate API commitment while letting queries depend on the narrow static component they consume.

---

## 37. Implementation decomposition

### SA-A — Section and codecs

Deliver:

- new section kind/tag allocated at landing;
- schema envelope;
- entry/lane codecs;
- stable callable refs;
- decoder budgets.

### SA-B — Portable program projection

Deliver:

- `CanonicalStaticProgram -> SemanticStaticProgramV1`;
- deterministic local ordinals;
- stable type/value/constructor/evidence references;
- import relocation.

### SA-C — Lane closure

Deliver:

- public-entry discovery;
- provider-local call graph;
- reachable-helper closure;
- package-only classification;
- closure completeness validation.

### SA-D — Direct semantic hashing

Deliver:

- canonical semantic encoding;
- domain separation/versioning;
- source/provenance exclusions;
- stable hash tests.

### SA-E — Execution identities

Deliver:

- dependency graph;
- const-native dependencies;
- foreign body dependencies;
- deterministic SCC hashing;
- per-member execution IDs.

### SA-F — Static-use recording

Deliver:

- evaluator/query recorder;
- semantic-world schema update;
- deduplication/stable order;
- load-time validation.

### SA-G — Source-free loading

Deliver:

- artifact-backed static program registry;
- dependency load ordering;
- helper resolution;
- no-source fallback prohibition.

### SA-H — Incremental integration

Deliver:

- component fingerprints;
- query dependency keys;
- stale-result invalidation;
- cold/warm parity tests.

---

## 38. Verification matrix

### 38.1 Semantic body hash

Test that each changes the hash:

- selected callable changes;
- control-flow changes;
- literal/static value changes;
- specialization/evidence changes;
- constructor target changes.

Test that each does not:

- source file rename;
- line movement;
- comments;
- whitespace;
- source-map-only edit;
- diagnostic text change.

### 38.2 Lane behavior

Test:

- external declared const entry -> `PublicEntry`;
- private helper reachable from entry -> `ReachableHelper`;
- inferred helper used only locally -> `PackageOnly`;
- same helper used by public and local roots -> emitted once as reachable helper;
- helper remains unnameable externally.

### 38.3 Source denial

Build provider artifact.

Delete/deny provider source.

Compile a consumer that performs a new static computation through the provider const API.

Expected: success.

### 38.4 Reachable helper source denial

Same as above, but public entry calls private/inferred helper.

Expected: success without helper source.

### 38.5 Cross-package dependency

A public const entry in A calls a public const entry in B.

Expected:

- A stores stable ref to B, not copied body;
- source-free consumer loads B then A;
- A execution identity commits to B.

### 38.6 Recursive component

Mutually recursive eligible callables.

Expected:

- deterministic SCC identity;
- no hash recursion;
- one member edit changes whole component execution identity;
- unrelated component unchanged.

### 38.7 Static-use invalidation

Consumer persists a static result.

Provider helper changes.

Expected:

- entry direct hash may stay the same;
- entry execution identity changes;
- consumer static use invalidates.

### 38.8 Const-native revision

Change a synthetic const-native semantic operation revision.

Expected only consumers whose execution closure uses that operation invalidate.

### 38.9 Deterministic artifact

Build same semantic source twice under different query/thread order.

Expected identical canonical static-body hashes and execution identities.

### 38.10 Tamper rejection

Modify:

- body bytes without hash update;
- hash without body update;
- execution identity;
- lane;
- owner;
- dependency stable ref.

Expected fail-closed typed artifact error.

---

## 39. `measure` acceptance proof

The static-artifact architecture is not complete until it supports a real source-free generic downstream workload.

A high-value acceptance scenario is:

1. build `measure` provider artifact;
2. deny provider source;
3. load exported constants/types/static bodies;
4. compile a new third-party consumer;
5. execute a public generic `const` operation;
6. traverse provider-owned helper bodies where required;
7. select exact generic/conformance evidence;
8. produce a new static `Quantity`/unit result;
9. record static-use execution identities;
10. materialize the runtime value;
11. verify static/runtime agreement;
12. repeat warm/incremental;
13. change one consumed private helper;
14. verify precise invalidation.

No compiler-owned units registry or measure-specific artifact opcode is permitted.

---

## 40. Security and trust boundary

Compiler artifacts are untrusted serialized input until validated.

The static-body loader must protect against:

- oversized allocation claims;
- invalid ordinals;
- cycles in structures that are required acyclic;
- malformed stable references;
- forged package ownership;
- body/hash mismatch;
- execution graph mismatch;
- helper-lane privilege escalation;
- stale static-use dependencies;
- unsupported semantic program opcodes.

No partially decoded body enters the semantic database.

---

## 41. Non-goals

This architecture does not define:

- remote artifact distribution;
- package signing policy;
- cryptographic authenticity beyond existing container integrity;
- source-code secrecy;
- runtime executable bytecode format;
- native ABI;
- numeric suffix syntax;
- user-defined compile-time plugins;
- authored `const` trait requirements;
- arbitrary runtime reflection serialization.

---

## 42. Completion criteria

Static artifact architecture is implemented when all of the following are true:

1. `.telosc` has a versioned `STATIC_BODIES` section;
2. bodies are keyed by exact stable callable identity;
3. portable programs contain no raw source/session/runtime authority;
4. source maps are optional and excluded from semantic identity;
5. public entry, reachable helper, and package-only lanes are implemented distinctly;
6. a public entry’s provider-local helper closure is complete in the artifact;
7. external dependency bodies are referenced, not copied;
8. package/lane authority uses canonical package identity;
9. direct semantic body hashes are deterministic and body-local;
10. transitive execution identities are separately typed and include reachable semantic dependencies;
11. recursive call components use deterministic SCC hashing;
12. const-native semantic operation identities participate in execution identity;
13. semantic-world static-use records validate transitive execution identities;
14. a helper-body semantic edit invalidates consumers of the entry even when the entry direct hash is unchanged;
15. source-only edits do not invalidate semantic static results;
16. artifact-loaded bodies enter the same evaluator representation as source-built bodies;
17. provider source is unnecessary for downstream static execution;
18. tampered/stale artifacts fail closed;
19. cold, warm, and source-free builds produce the same semantic static results;
20. the `measure` source-denial acceptance scenario passes without domain-specific compiler behavior.

At that point `.telosc` contains a durable semantic execution contract for `const`: externally callable static entry points, their provider-owned implementation closure, deterministic execution identities, and exact dependency records sufficient for source-free and incrementally precise downstream compilation.
