# Portable Tuple semantic type graphs

**Status:** Draft normative portability specification.
**Depends on:** 02-tuple-type-shape-and-open-lanes.md, 03-variadic-binders-as-tuple-values.md, 04-unit-nullary-tuple-identity.md, 05-tuple-type-member-algebra.md, 24-runtime-tuple-type-representation-and-recipes.md, 25-tuple-lookup-and-slice-shape-calculus.md.
**Owns:** Semantic type-graph wire identity, contextual graph validation, canonical relocation and graph dependency closure. Compatibility and publication are owned by 31.

## Purpose and boundary

A portable type graph is a description of semantic entities, not a process-local interner dump or proof of executable legality. Its receiving authority must reconstruct the same canonical declaration identities and kinded terms. The shape rules in 02, the proper/kinded bridge in 03, the canonical join in 05, and the lookup calculus in 25 are not redefined here.

The contract applies to standalone graphs, semantic worlds, attached metadata, interface graphs, body-local type products and every graph subset exported for reuse. An omitted child or binder dependency cannot be supplied by guessing from a display name or an admission-equivalent type.

## Current source evidence

| Production source | Existing structure or boundary |
| --- | --- |
| telos-compiler-artifact/src/semantic/type_store.rs | TypeV1 tags 8 Tuple, 15 TupleFromPacks, 16 Pack, 17 PackFromPacks; scoped tags 4 Tuple, 9 Pack, 28 OpenTuple |
| telos-semantic/src/types/store.rs | Canonical checked constructors try_tuple and try_open_tuple; borrowed tuple_shape |
| telos-semantic/src/types/artifact.rs | Type graph export/import, scoped conversion and canonical reconstruction |
| telos-compiler-artifact/src/semantic/world.rs | Semantic world enclosing graph and owner references |
| telos-type-meta/src | Base/scoped metadata, lexical binder validation |
| telos-core/src/typing/context.rs | Registry-aware try_tuple_ref for runtime construction |

G1e/G1f logs report type graph V12, semantic world V56, contextual binder validation, metadata relocation and source-free recipe tests. These are existing implementation foundations, not proposals for another parallel graph. G1 certification remains separate. The surviving raw trusted interner and general application classifier obligations are not discharged by wire result-kind checks.

## Canonical proper shape

Logical schema (illustrative names, not a mandated Rust layout):

~~~rust
struct WireTupleShape<T> {
    fixed: Vec<WireTupleElement<T>>,
    positional_remainder: WireTupleTail<T>,
    labeled_remainder: WireTupleTail<T>,
}
struct WireTupleElement<T> {
    label: Option<WireSymbol>,
    payload: T,
}
enum WireTupleTail<T> { Closed, Unconstrained, Typed(T) }
~~~

T denotes a reference in the appropriate base or scoped type graph, not an arbitrary type/value union. Reuse the existing TupleV1 and ScopedPackV1 shape carriers where they can encode the contract. A shared carrier name does not establish a proper Pack identity.

New canonical producers emit one proper Tuple family (Unit for empty closed). Compact closed representations and a distinct open encoding are permitted only if their semantic identity is equivalent to the logical model. Open encodings with both tails closed are noncanonical; the accepted reader policy is schema-specific (31).

Fixed entries are positional first, then labeled in declared order. Duplicate exact Symbols are invalid. Never sort the fixed labels to reconstruct a Tuple. Every fixed payload and every typed tail must denote a proper type. Both tails are independently preserved. An unknown tail is not an absent tail, and a typed tail is not a binder of lane kind.

| Input declaration | Canonical exported shape |
| --- | --- |
| () | Unit |
| (*: Never) | Unit after normalization |
| (Int, *: Never) | (Int,) |
| (Never,) | Required Never entry retained |
| (*:) | Unconstrained positional tail |
| (*: Any) | Typed(Any) positional tail |
| (Int, *: String, z: Bool, a: Int, **: Char) | Exact order and both typed tails |

Admission equivalence does not imply declaration identity. A proof of uninhabitance does not erase declared topology. No serializer substitutes Never for a non-Never declaration solely because it has no inhabitants. Alias elimination and literal-bottom-tail normalization use the canonical semantic constructor, not a wire-specific approximation.

## Exact Symbol authority

Labels encode the exact canonical Symbol defined by 02, including selector shape when applicable. A label is not a display string, base selector name, local symbol table ordinal, or Record field key. Existing wire strings are admissible only if their encoding is lossless and canonically validated. Decode and relocate through the shared Symbol authority; reject invalid or ambiguous encodings. Test distinct symbols with identical base spelling and duplicate detection after canonical decoding.

## Scoped shapes and kinded lanes

A scoped shape has the same topology as a base shape but its child references may refer to lexical binders. A bound payload is proper only in the context where its bound kind establishes Type; a typed tail obeys the same requirement. A scoped node index alone cannot authorize that property.

Preserve the semantic distinctions among resolved finite lanes, open lane terms, bound lane variables, ordered concatenation, and dependent lane projections. The proper result of Tuple-from-lanes is not the kinded lane itself. A conservative admission envelope may accompany a symbolic term, but cannot replace its identity or be used as exact expansion evidence.

The G2a6 V57/G2b log records focused proper open Tuple solver shape preservation, including canonical/scoped conversion and independent typed tails. It explicitly rejects open proper Tuple capture into internal kinded packs rather than flattening the prefix. That is interim fail-closed behavior, not the required open kinded bridge. New wire variants for G2b are required only if existing kinded carriers cannot preserve these distinctions. A representation of a symbolic open lane must encode its scope, kind, required prefix and unresolved composition as applicable. Do not serialize an inference variable, solver-local arena reference or placeholder as a resolved proper type. Export a valid scoped/dependent term, or classify the product as unavailable for reuse.

## Contextual graph validation

Validation consists of bounded local graph checks, contextual semantic checks and canonical reconstruction. They may interleave in implementation but none is optional.

1. Decode under the existing byte, allocation, count, depth and graph traversal limits. Reject unsupported variants, dangling indices, illegal cycles and checked-arithmetic overflow.
2. Validate local topology: lane order, canonical label encoding, uniqueness, required presence, legal tail states and declared canonical encoding constraints.
3. Resolve each root's stable owner and binder environment. Validate payload and tail kinds in that environment. Validate lexical depth/index bounds and application argument fit using the existing classifier/semantic authority; checking only the result kind of an application is not a complete classifier proof.
4. Relocate all child and owner references; construct through checked canonical TypeStore entry points or a verified equivalent staged path. Normalize semantically as required after substitution. Never call an assertion-only constructor directly on untrusted wire fields.
5. Validate graph root roles (proper type, kinded lane, static term, etc.) before making them eligible for checked product validation under 27.

A memoization key for scoped validation includes node, lexical context and relevant authority revision, or an equivalent context-independent proof. For example, the same Bound(0,0) shape fragment may be valid with a Type binder and invalid with a lane-kind binder. Memoizing the first success by node alone is unsound. Unreferenced fragments are subject to local structural checks; they cannot be published as independently valid scoped roots without an owning context. Reject or keep inaccessible unreachable fragments under the enclosing schema's policy.

## Graph closure and relocation

Traverse fixed payloads, both typed tails, lane terms, binder kinds, application origins/arguments, declaration owners and all relevant static dependencies. Use stable owner references and explicit graph IDs. No raw TypeId, local Symbol ID or source-store index crosses a receiving-store boundary. A stable digest must resolve against authenticated declaration/type authority; it is not a license to invent a node.

Relocation may allocate canonical nodes in an interner, but no invalid root, semantic world, registry entry or reusable checked product becomes visible. If an append-only interner retains harmless unreachable nodes on failure, they must not be externally discoverable as certified authority. For transaction and rollback semantics see 31.

After substitution, e.g. T := Never in (*: T), reconstruct Unit through the canonical formation path; do not preserve a stale open-node tag. Recompute the canonical fingerprint after semantic normalization. Keep typed Any versus Unconstrained distinct across export, import, metadata and runtime recipes.

## Fingerprint contract

Fingerprint a versioned canonical semantic shape including ordered labels, payload identities, tail states and typed tail identities. For unresolved terms include their kinded composition and lexical binder authority according to the existing scoped identity rules. Encode lane distinctions and sequence boundaries unambiguously. Exclude graph table allocation order, backing/carrier representation, physical coordinates and compatibility spelling.

Use existing canonical identity infrastructure; do not define a second competing hash algorithm. Two graph encodings of the same canonical identity may differ in byte digest. A byte digest authenticates those bytes, not the semantic correctness of the graph. Collisions or incomplete digest resolution must not authorize reuse.

## Metadata boundary

The durable base/scoped metadata and runtime type recipe adapters must preserve the same shape contract, but remain separately versioned products (24, 29, 31). Validate on their actual import/materialization paths, not only through a semantic graph unit test. Runtime-only nominal compatibility retained in G1 is not permission to manufacture a missing Tuple payload kind or declared shape.

## Qualification obligations

| Test class | Required evidence |
| --- | --- |
| Proper graph round trip | Unit, fixed/open/mixed shapes; ordered labels and both tails |
| Scoped round trip | Nested binders, same fragment in different contexts, substitution to Any/Never |
| Kinded lane round trip | Concrete/open/bound/concatenated lanes and exact proper bridge when supported |
| Malformed input | Duplicate/noncanonical labels, optional presence, wrong kind, missing child, incorrect context, illegal application |
| Cross-store relocation | Different table insertion order; equal canonical identity, not equal local IDs |
| Dependency traversal | Tail-only edit, owner/binder kind change, nested type substitution |
| Capacity | Checked widths, bounded traversal, no key-magnitude-dependent allocation |
| Legacy | Preserve only authenticated equivalent forms; reject incompatible proper Pack authority (31) |

Qualification includes production export and receiving import; a test of the local wire codec alone is insufficient. Existing G1 evidence may be referenced with exact provenance, but future G2b symbolic forms and broad graph closure remain to be qualified.
