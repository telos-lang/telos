# Telosc compiler artifact

Status: accepted container and architecture contract; payload implementation is in progress.

This document owns the `.telosc` container and portable compiler-image boundary.
Language semantics remain governed by their owning language specifications.
Implementation progress is recorded in PERF003.C2, not inferred from this specification.

## Purpose and authority

`universe.telosc` is a compiled dependency artifact for the builtin Universe.
An artifact build may parse, link, analyze, lower, compile, and execute Universe
in an isolated build VM. An artifact consumer loads completed canonical
products; it must not reconstruct them from source. Initializer execution is
fresh work in each receiving VM and is distinct from source compilation.

The artifact crate owns wire encoding and bounded decoding; modules owns
module-world projection; semantic owns formal type/static/query authority;
core owns executable projection, native binding, and VM materialization.
Raw snapshots, semantic databases, heaps, and live runtime objects are not wire payloads.
The [Bottom Intrinsics](../lang/intrinsics/README.md) specification owns intrinsic
semantics and the prohibition on serializing live probe identities or decline
markers; this document owns their portable executable encoding and compatibility
versioning.

## Container schema v2

All integers are fixed-width little endian. No host padding, pointer widths,
native enum discriminants, or native-endian memory appear on disk.
Strings are UTF-8 with a u32 byte-length prefix. Booleans use 0/1;
optional values and variants use explicit stable tags. Every decoded count,
length, graph depth, and total allocation is bounded by validation limits.

Magic: `54 45 4c 4f 53 43 01 00` (eight bytes; stable across container schema
revisions). Container schema and minimum reader schema are u32. This contract
uses schema 2; readers reject schema 1 because its header does not carry the
native catalog compatibility fingerprint. The header encodes package identity,
semantic-model version, stable-identity schema, module semantic ABI,
semantic artifact ABI, query fingerprint ABI, native-surface schema, the
trusted native catalog fingerprint `[u8; 16]`, type-metadata schema, capability
bits, six 32-byte digests, and section count.
Package tags are 0 (builtin namespace/version) and 1 (package name/version).
Digests are source, interface, semantic, query, metadata, and artifact, in that order.

Each directory entry is 68 bytes: kind u32, section schema u32, flags u32,
offset u64, encoded length u64, decoded length u64, and digest [u8;32].
Section order is ascending numeric kind. Payloads follow the directory and
must be nonoverlapping. Schema 2 writes uncompressed payloads; compression is
rejected.

| Tag | Section | Capability |
| --- | --- | --- |
| 1 | MODULE_WORLD | Required compiler authority |
| 2 | SEMANTIC_WORLD | Required compiler authority |
| 3 | QUERY_IMAGE | Required by CANONICAL_COMPILER_IMAGE_V1 |
| 4 | METADATA | Required by RUNTIME_PUBLIC_METADATA |
| 5 | PRESENTATION | Optional tooling |
| 6 | SOURCE_MAPS | Optional logical source mapping |
| 7 | EXECUTABLE | Required by PORTABLE_EXECUTABLE |
| 8 | STATIC_BODIES | Required by STATIC_CALLABLE_BODIES_V1 when static programs are published |

Capability bits 0 through 5 are compiler image, RuntimePublic metadata,
presentation, source maps, portable executable, and static callable bodies respectively.
Capability bit 5 is named `STATIC_CALLABLE_BODIES_V1`.
Section flag bit 0 means REQUIRED. Bit 1 reserves COMPRESSED and is unsupported
in schema 2. Unknown flag bits are rejected. Unknown required section kinds are
rejected; unknown optional kinds may be skipped. Known section schemas must
be supported before decoding. Declaring a capability never substitutes for
its required payload. A complete Universe artifact declares compiler-image,
RuntimePublic metadata, and portable-executable capabilities.

## Integrity and compatibility

Artifact integrity uses BLAKE3-256. Domain framing is u32 UTF-8 domain length,
domain bytes, `ff`, then payload. Domains use `telos.telosc.v1.` followed by
source, module-world, semantic-world, query-image, metadata, artifact, or section.
The whole-artifact digest hashes the header with its artifact-digest field
zeroed, directory bytes, and payload bytes in directory order.
Integrity digests are separate from internal semantic fingerprints.

Compatibility uses stable package identity, explicit schemas/ABIs, and the
trusted native catalog fingerprint. The fingerprint covers the canonical
native row contracts and runtime surface facts that may change while an
individual borrowed row's transported effects, raises, flow, and lifecycle
remain equal. Readers compare it with the current trusted catalog immediately
after container parsing and before section materialization. They also validate
each borrowed row's exact stable key and transported symbolic payload before
borrowing catalog-owned static values. The fingerprint is a compatibility
discriminator, not an authenticity mechanism; artifact digests provide
integrity, not producer authentication.
Artifact loading relocates graph indices into fresh type/static stores and
stable owners into receiving-process semantic identities. It does not restore
WorkspaceId, project graph numbers, TypeStoreId, StaticValueStoreId, ClassId,
ObjRef, or MetadataPoolId. Source digest records provenance; raw source text
is not required to validate and consume completed authority.

## Compiler image

MODULE_WORLD transports completed interfaces, linked reads, module identities,
package exposure, topology, and dependency fingerprints. Its module-layer
materialization creates CanonicalExternalModuleWorld without a source provider.
External canonical imports are terminal; they cannot trigger parsed discovery,
BuiltinInterfaceBuilder, or canonical linking.

SEMANTIC_WORLD projects the exhaustive P5 persistence inventory and relocatable
type/static graphs. Secondary P6 indexes are rebuilt from validated primary
products without semantic reanalysis. QUERY_IMAGE uses the existing canonical
query eligibility authority and contains only closed, immutable, relocatable
products. METADATA transports the existing canonical RuntimePublic bundle;
loading does not invoke its exporter.

### Semantic-world payload schema 3

`SEMANTIC_WORLD` starts with a u32 payload schema. Schema 2 carries the complete
compiler-required callable-analysis owner graph. Schema 3 preserves that graph
and adds exact accepted callable-definition owners, including their complete
semantic signatures, origin, source member ordinal, body provenance, and
inherent body context. Schema-3 readers reject schema 2 semantic-world
payloads; the outer container remains schema 2. Every body-local expression,
binding, explanation, flow node/edge, diagnostic cause, and related handle uses
a deterministic artifact-local ordinal qualified by its stable callable owner.
Loaders validate owner/reference closure and relocate every handle into fresh
process-local identities before publishing the snapshot. Source ranges are
attachments, never identities; overlapping ranges remain distinct expressions.

The payload preserves exact expression judgments, binding state, selected
semantic products, control-flow and exit facts, diagnostics, causal sharing,
explanation graphs, and dependencies. The body result fingerprint is recomputed
after relocation, and query products/fingerprints are rebuilt from relocated
owners. Canonical images reject nonempty internal incidents, nonempty
call-resolution handles without a transported owner, and predicate references
without their owner. Empty optionals remain empty. The compiler-required
binding/site/target reader is reconstructed from the same callable owner facts;
the broad source index and raw syntax remain optional/omitted.

Each callable binding handle also carries an explicit storage origin. A
`BodyLocal` binding is qualified by its callable owner. A `ModuleValue` binding
retains the canonical module symbol and, for a selective import, the exact
module-local import slot validated against `MODULE_WORLD`. Its body-local
`BindingId` is only an analysis handle; it does not create a second global or
callable storage identity. Ambient copies of a module value never become local
declarations in that callable. Source ranges locate expression and declaration
sites but do not establish identity. Lowering and product planning compare
`BodyLocal { callable, binding }` or `ModuleValue { symbol }`, so equal numeric
binding handles in different callables remain distinct while copies of one
module symbol agree. Missing origins, mismatched import slots, and conflicting
qualified identities fail closed.

Readers reject semantic-world schemas 1 and 2. Schema 1 lacks the complete
callable-analysis owner graph; schema 2 lacks accepted callable-definition
authority required by source-independent lowering.

Semantic-world schema V10 adds coordinate-aware callable tuple-pattern proofs.
The new tuple node stores each child with either a positional index or an exact
label, plus an optional canonical component index. The existing positional-only
tuple node keeps its wire layout and meaning. A V10 reader rejects the new node
under V8 or V9, and older readers reject V10 at the section boundary.

Optional presentation/source provenance is a separate tooling capability.
Source-built images may retain it without requiring it for formal authority.

### Static bodies for `const` callables

A declared `const` callable ([Static Evaluation §15](../lang/typing/static-evaluation.md))
publishes its checked body as **static IR**: the normalized semantic program
over deterministic artifact-local ordinals qualified by the stable callable
owner, with no raw syntax, evaluator frames, VM values, or process-local
identities. Diagnostic provenance such as source ranges, paths, line/column
locations, AST node IDs, and call-site presentation is carried in a separate
optional source map; it is not part of semantic program equality or hashing.

The semantic body hash commits to executable meaning and stable referenced
identities only. It excludes source ranges and paths, comments, whitespace,
diagnostic text/order, source-map entries, AST/session identity, query order, and
raw arena/store IDs. Referenced callables, declarations, types, static values,
and constructors use stable identity/fingerprint or canonical artifact-reference
encodings. The hash includes every input that can change execution or a static
result. A source-only move or formatting change therefore leaves the semantic
body hash unchanged. The hash is an input of the module's public API
fingerprint, so a semantic change to a published body invalidates exactly the
dependents that recorded a static use of it.

Undeclared callables that are statically eligible within their package may
publish package-internal static IR, which is excluded from the public API
fingerprint and visible only to modules of the same package. A dependent's
semantic world records the stable owner and semantic body hash its static
results consumed. Readers reject a static use whose recorded semantic hash does
not match the loaded artifact.

Static bodies are keyed by exact callable identity (`StableCallableRef`: owner, dispatch side,
and selector), not by declaration identity alone. Distinct callables declared on one owner
never share a program owner.

The direct semantic body hash identifies one body's own executable meaning. Dependent static
results record a separate transitive execution identity: it commits to the body hash and to the
execution identities of the static callees the body can reach, with each recursive component
hashed as a whole. A change to a reachable helper therefore invalidates its dependents even when
the entry's direct body hash is unchanged. The two identities are never interchangeable.

Static bodies use three artifact lanes that must stay distinct. A public entry is a declared
`const` callable that authorized cross-package static calls may enter. A reachable helper is a
non-public or inferred-static callable required by the execution closure of a public entry; it is
executable only as the target of an authorized static call edge. A project-only body is used only
within its package. Membership in the reachable-helper lane changes neither exports nor access
control.

### `STATIC_BODIES` payload schema 1

Section kind **8** is reserved for `STATIC_BODIES`. The section schema is
independently versioned; schema **1** is the first portable static-callable
encoding. An artifact that publishes at least one static body MUST set
`STATIC_CALLABLE_BODIES_V1`, include `STATIC_BODIES`, and mark that section
`REQUIRED`. An artifact with no published static body MAY omit both the
capability and the section. The outer container remains schema 2.

The payload begins with:

```text
u32 payload_schema = 1
u32 program_schema = 1
u32 body_count
StaticBodyEntryV1[body_count]
```

Entries are sorted by the canonical byte encoding of `StableCallableRef`.
Duplicate owners are invalid. Counts, recursive node depth, strings, tables, and
aggregate allocation remain subject to the container validation limits.

A body row is:

```text
StaticBodyEntryV1 {
    owner: StableCallableRef
    lane: u8
    direct_semantic_hash: [u8; 32]
    execution_identity: [u8; 32]

    parameter_count: u32
    local_count: u32
    result_domain: PortableStaticDomainV1

    root: StaticProgramOpV1
    calls: [StaticCallSiteV1]
    patterns: [StaticPatternV1]
    static_constant_reads: [StableModuleBindingRefV1]
    execution_dependencies: [StaticExecutionDependencyV1]

    source_map_ordinal: Option<u32>
}
```

`lane` uses stable tags:

| Tag | Lane | Authority |
| --- | --- | --- |
| 0 | PublicEntry | May be entered by an authorized cross-package static call |
| 1 | ReachableHelper | May be entered only through a published authorized body edge |
| 2 | PackageOnly | Available only to same-package static compilation |

`source_map_ordinal` is provenance only. It is excluded from direct semantic
hashes and execution identities and may be absent in a source-free artifact.

`StaticProgramOpV1` is a closed tagged semantic program tree. Schema 1 owns
stable tags for the operations required by the static language subset:

| Tag | Operation |
| ---: | --- |
| 0 | Constant |
| 1 | ReadParameter |
| 2 | ReadReceiver |
| 3 | ReadLocal |
| 4 | WriteLocal |
| 5 | ReadStaticConstant |
| 6 | TypeForm |
| 7 | AuthorizedPrimitive |
| 8 | StaticApplication |
| 9 | Call |
| 10 | StaticConstruction |
| 11 | MemberProjection |
| 12 | ComponentProjection |
| 13 | If |
| 14 | Match |
| 15 | While |
| 16 | For |
| 17 | Break |
| 18 | Continue |
| 19 | Return |
| 20 | Throw |
| 21 | Sequence |
| 22 | Tuple |
| 23 | Record |
| 24 | Pack |
| 25 | Closure |
| 26 | ApplyClosure |
| 27 | TypeTest |
| 28 | Block |

Every node refers only to body-local ordinals or portable semantic references.
Type references are artifact type-graph references; static values are artifact
static-value references; module constants use stable module/binding identity;
callable targets use `StableCallableRef`; constructors and variants use their
stable semantic identities. Raw `TypeId`, `StaticValueRef`, `CallableId`,
`BindingId`, `ExpressionId`, heap/runtime handles, source ranges, and AST
identities are forbidden in this section.

A `Call` node names a row in `calls`. `StaticCallSiteV1` retains the exact
checker-selected callable, dispatch side, canonical specialization, selected
conformance/witness and conditional-implementation evidence required for
execution, checked result domain, and ordered canonical argument mapping.
Static execution MUST NOT re-run overload, impl, trait, or witness selection.

A `Match` node names rows in `patterns`. `StaticPatternV1` contains the
portable frozen pattern authority and its local-slot binding map. A malformed
pattern reference, call ordinal, local slot, parameter index, type/static-value
reference, or evidence reference rejects the section before any body is
published.

### Static execution dependencies and hashes

`StaticExecutionDependencyV1` has three stable tags:

```text
0 Body {
    callable: StableCallableRef,
    execution_identity: [u8; 32],
}

1 ConstNative {
    callable: StableCallableRef,
    semantic_kernel_identity: [u8; 32],
}

2 StaticConstant {
    binding: StableModuleBindingRefV1,
    value_fingerprint: [u8; 32],
}
```

The direct semantic hash is BLAKE3-256 over the canonical schema-1 executable
program and its stable execution-relevant references, using the domain
`telos.telosc.static-body.semantic.v1`. It includes the identities of called
operations but not the current body hashes of callees. Source/provenance fields
are excluded.

Transitive execution identity is computed over the static-body dependency graph.
For an acyclic body it commits to the direct hash plus canonically ordered
execution dependencies. Recursive components are hashed as a whole:

```text
SccExecutionId =
  H("telos.static-execution-scc.v1",
    sorted member owners,
    sorted (member owner, direct hash),
    sorted internal edges,
    sorted outbound execution dependencies)

ExecutionId(member) =
  H("telos.static-execution-member.v1",
    SccExecutionId,
    member owner)
```

SCC algorithm numbering is never hashed. Only canonical stable identities and
contents participate.

A const-native dependency has no fabricated Telos body. Its semantic kernel
identity is supplied by the trusted const-native catalog and commits to the
deterministic operation semantics used by both static and runtime adapters.
Changing that identity invalidates every execution identity that depends on it.

### Static-use records

Persisted semantic results that consumed a dependency-owned static body carry
ordered records:

```text
StaticUseRecordV1 {
    callable: StableCallableRef
    execution_identity: [u8; 32]
    direct_semantic_hash: Option<[u8; 32]>
}
```

The transitive `execution_identity` is the reuse authority. The optional direct
hash is diagnostic information and MUST NOT be used as a substitute. Records
are deduplicated by `(callable, execution_identity)` and sorted by stable
callable identity.

Static-use records belong to the semantic product that owns the persisted
static result in `SEMANTIC_WORLD`. Adding those fields requires an explicit
semantic-world schema bump from the live writer schema; they MUST NOT be
silently appended under an existing schema number.

On load, each record resolves the dependency body by `StableCallableRef` and
compares the recorded execution identity with the dependency artifact. A
mismatch makes a cached product stale; an immutable published compiler artifact
that claims the stale product is rejected. No loader may repair missing or
mismatched authority by locating provider source.

### Source-free execution contract

The loader validates `STATIC_BODIES` only after the referenced semantic/type
graphs and dependency artifacts are available. It relocates portable references
into fresh receiving-process semantic identities, validates body/lane closure,
hashes, call/evidence authority, and execution dependencies, and then publishes
the programs into the same canonical static-program registry used for
source-built bodies.

A public entry's provider-local execution closure MUST be complete in its
artifact. A reachable helper does not become exported or directly callable by
a consumer merely because its body is retained. Cross-package body edges remain
references to the defining dependency's `StableCallableRef`; foreign bodies
are never copied as locally owned implementation.

Unknown operation tags, lane tags, dependency tags, unsupported program-schema
versions, missing required helpers, invalid stable identities, hash mismatches,
or const-native catalog mismatches reject the section fail-closed.

## Executable image

Portable bottom-intrinsic operations and bilateral probe instructions follow
the semantics in [Bottom Intrinsics](../lang/intrinsics/README.md) and
[VM Bytecodes](../arch/vm/bytecodes.md). Their executable tags and ABI changes are
versioned here; live ControlIds and decline outcomes are never artifact data.

EXECUTABLE has an independently versioned header: executable schema,
portable-bytecode ABI, emitter ABI, native ABI digest, and compilation profile.
The native digest covers canonical primitive identities/signatures and the
explicit native runtime ABI version. The default Universe profile is Debug.
Machine-native instructions are outside this contract.

Portable-bytecode ABI V4 assigns `JumpIfUnsupported` its private
candidate-probe-state meaning. Conforming writers emit ABI V4. Executable
loading MUST reject ABI V2 and V3 images rather than execute them with V4
semantics. A decoder MAY retain V2/V3 support for inspection, but such images
MUST remain non-executable; no legacy execution path or translation to V4
semantics is permitted. This ABI gate is independent of executable-schema
compatibility.

Executable schema 1 defines the closed constant-recipe vocabulary through tag
21. Schema 2 adds tag 22, `DetachedMethodRef { callable: StableCallableRef }`;
the rest of the image layout and the portable-bytecode ABI are unchanged.
Current writers emit schema 2, and readers continue to accept schema 1 images.
A schema 1 image containing tag 22 is invalid, and unknown constant tags fail
decoding.

Locally owned detached methods remain embedded as `Method` recipes, with local
detached-method rows pointing to those recipes. A foreign detached-method
reference may appear only in a dependent image. Its dependency must be loaded
first and provide the same callable in its canonical detached-method table.
Materialization resolves the stable identity through the existing runtime
registry and reuses that exact method object; a missing target or a target that
is not a method fails closed. A foreign detached-method reference does not
transfer implementation ownership to the referencing artifact. The dependency
artifact remains responsible for the method implementation. This change does
not alter the bytecode ABI.

The build adapter reuses the existing emitter in an isolated VM and captures
code before initializer execution. Portable prototypes describe all importable
Universe modules, module initializers, nested callables, explicit opcode tags,
parameter/local/upvalue layouts, literal constants, symbolic references,
linked reads, executable semantic recipes, native anchors, and bootstrap order.
Constants referring to callables use prototype indices; class/type/native
references use stable identities or construction recipes. Floating-point bits
and all observable ordering are preserved.

The loader validates opcode operands, branches, frame limits, prototype and
constant references, upvalues, semantic-pool entries, native bindings, and
cross-section identities before initialization. Each VM receives fresh symbols,
objects, closures, chunks, metadata pools, and empty caches. Relocation maps
preserve required sharing inside that VM. Mutable globals, captured live values,
heap state, GC state, resources, caches, and fibers are never persisted.

Executable type recipes preserve the ordering semantics of their source
constructors. Proper/global unions are unordered and are encoded by sorting
their recursively stable portable member keys; sorting preserves cardinality
and repeated members. Tuple elements, applied arguments, callable parameters,
type-lambda parameters, pack positionals, record fields under their existing
contract, and static arguments retain their established order. Scoped type
graphs retain their existing representation contract and are not normalized
by executable type-recipe projection. Portable type-recipe IDs are canonical
publication coordinates: their numbering and all rewritten references are
independent of graph discovery order, runtime pool numbering, and hash-map
iteration. Runtime typing/semantic identity owns which constructors are
unordered; executable projection owns only stable publication order and
artifact-local ID assignment.

Native/primordial installation and Universe initializers retain existing order
and failure behavior. Later imports consume stored prototypes without fallback
to source compilation. Logical URIs and source mappings identify runtime frames
without making raw source a compiler dependency.

## Explicit compilation and loading

The implementation target is `telos artifact build-universe --output PATH`
and `telos --universe-artifact PATH USER.telos`, backed by explicit build/write/load
APIs and a fallible artifact-backed VM constructor. These entry points are not
claimed implemented by this document. Explicit artifact errors must not silently
fall back to source. Automatic discovery, caches, and distribution belong to P9.

Writers publish through an atomic temporary-file replacement. Loaders publish
only after complete validation; partial or failed loads do not poison a global
cache. Unsupported projections and incompatible images are typed failures,
never requests to repair missing authority by analyzing Universe source.

## Module-world payload v1

The section starts with a u32 payload schema, initially 1. ArtifactModuleId is
a u32 index into the sorted Universe-path module table, separate from ModuleId.
The payload contains entry, initializer order, module rows, semantic graph rows,
and the module-ABI topology fingerprint. Module rows retain unlinked and linked
interfaces, inert metadata, import surfaces, binding indices, linked reads,
runtime/reference edges, parent/children, and interface/private-link fingerprints.
Source spans use checked u64 byte offsets; no physical source path is required.
Module kind tags are 0 (module) and 1 (package). Linked target tags are 0
(module) and 1 (binding). Binding semantics tags are 0 (runtime plus mutability),
1 (static constant), and 2 (declaration). The explicit codec field/tag tables
are maintained in telos-compiler-artifact/src/module_world.rs.

Loading validates closed references, symbol ownership, unique layouts, matching
public surfaces, package exposure, topology fingerprints, and runtime DAG/order.
It materializes completed LinkedProgram/ModuleTopology directly without linking
or discovering source. Decoder allocation, item, string, and depth budgets are
cumulative across nested module metadata.

## Type-graph payload v1

The graph starts with a u32 payload schema, initially 1. Distinct artifact-local
u32 IDs address types, kinds, parameter versions, scoped nodes, lambdas, record
rows, families, variants, static domains, and static constructors. Stable owners
use explicit project/module/declaration/callable codecs; session project identity
is nonpersistent. Node tags and fields are maintained explicitly in
telos-compiler-artifact/src/semantic/type_store.rs.

All native TypeData, KindData, and ScopedTypeData cases have explicit portable
forms. Parameter arena versions and current owner-slot selection are different
products: historical versions retain distinct references, while current slot
selection is transported separately. Variance overrides are likewise explicit.
Parameter/lambda source presentation is omitted from this compiler payload.

Loading uses a fresh TypeStore and checked relocation for every graph edge.
Normal interning restores immutable type/kind/row/family/scoped/lambda products.
Parameter versions are allocated at the store ownership boundary and current
slots are restored after relocation. Structural cycles, invalid references,
noncanonical duplicate arena nodes, missing primitive nodes, checked structural
kind mismatches,
and escaped de Bruijn binder references are rejected before returning the store.
Global unions normalize relocated member order. Their structural fingerprints
use the sorted multiset of stable child fingerprints, so process-local
`TypeId` ordering does not affect persistent identity. Scoped union body order
and repeated contributions remain as represented by the existing compiler.

These payload implementations have compiler-check evidence only. Cross-process
determinism, semantic parity, complete image loading, and execution acceptance
remain unverified; their implementation records are authoritative for progress.

Declaration/signature-dependent type formation and full cross-section consistency
remain responsibilities of completed semantic-world import before image publication.

## Object declaration recipes

Portable executable artifacts retain stable object-declaration and attached-
class identities plus the recipe needed to materialize each canonical object in
a receiving VM. They MUST NOT store `ObjRef`, `ClassId`, heap snapshots, GC
state, or the mutable state of a live singleton object.

Each receiving VM materializes one canonical instance per declaration during
module initialization. Validation rejects duplicate recipes, mismatched object
and class identities, subclassable attached classes, and recipes that inherit
from a non-inheritable class. Any serialized reference to an object declaration
resolves to the receiving VM's canonical instance rather than allocating a new
one. The artifact format does not transport singleton identity across VMs.

## CLI schema and registration sections

`CLI_SCHEMA` uses section tag 12 and the `CLI_SCHEMA` capability bit.
The container requires the section and capability to occur together.
The reader accepts schema versions 1 and 2 and upgrades the former to the
current descriptive model. The codec in
`telos-compiler-artifact/src/cli_schema.rs` bounds counts, depth, text and
allocation and validates references. Command and binding numbers are local
to the section. Source references carry descriptive source identity where
available.

The compiler publishes schemas from verified derivation plans. A manual
parser may have no static schema. The section contains no decoder closures or
live VM handles. The separate `REGISTRATION_ENTRIES_V1` section carries
registration authority and requires its matching capability bit. Invocation
checks that authority against the loaded callable and its contract.

See [CLI platform architecture](../arch/cli-platform.md) for the producers and
consumers.
