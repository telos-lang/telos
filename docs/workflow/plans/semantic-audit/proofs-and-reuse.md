# What survives a query

[Audit index](README.md) · [Package context](self-hosted.md) · [Probe](evidence/engine.telos) · [Results](evidence/engine.txt)

The question here is whether evidence remains valid after it has been
returned. The isolated engine run uses the package's real relation logic,
proof nodes, environment data and cache. It copies the two session methods
that answer subtype queries in an environment. The host supplies an empty
declaration index, no hierarchy, no conformance and a fixed budget. This
keeps the example independent of the failed library build. Each mutation
below is explicit caller activity at the API boundary. No ordinary edit
or production consumer has yet been shown to make that mutation.

## SA-11. A cached proof outlives its sole assumption

[T1029](../../../spec/lang/typing/type/type.inference-solver.md)
requires cache-independent results. A caller creates a list containing the
assumption `T <: Atom`, passes it into a [ConstraintEnvironment](../../../../packages/telos-semantic/src/constraint/environment.telos#L39)
and removes it from the original list after one successful query. The
environment now contains zero assumptions. Its ID, the store, the parameter
and the target are all unchanged. No ID is forged or reused for a second
environment.

| Step | Observation in lines 52–58 |
|---|---|
| Query with assumption | Proven |
| Read the environment after removing the caller's element | Size 0 |
| Ask the same session again | Proven |
| Invoke the evaluator directly | Blocked |
| Ask a new session over the same store and environment | Blocked |
| Derive a proof against that same environment | Blocked |

The declaration calls the environment immutable. Its `List` is shared.
The [cache key](../../../../packages/telos-semantic/src/session.telos#L99)
contains relation kind, environment ID and operand IDs. A [hit](../../../../packages/telos-semantic/src/session.telos#L335)
returns before assumption lookup. This explains why the hit diverges from
fresh evaluation. The [typed key definition](../../../../packages/telos-semantic/src/query/key.telos#L19)
is separate from the string actually used. Changing key syntax alone would
leave the same ownership problem.

A control using two distinct immutable inputs alternates Proven, Blocked,
Proven, Blocked (lines 28–32). It isolates the problem from cross-key
contamination. The [normal declaration builder](../../../../packages/telos-semantic/src/constraint/environment.telos#L201)
creates its own list. The counterexample exercises the public constructor.
Check the builder's returned view, child scopes and any deserialized
environment separately. An acceptable result either preserves the original
snapshot for all readers or changes authority for all of them together.

## SA-12. Readers can change the premises of a retained proof

Derive `(Atom, Atom) <: (Any, Any)`. The root has
two ordered premises and they share one child proof ID. There are exactly
two nodes (lines 33–36). For another derivation of the same judgment, read
the root, remove the first premise from the returned list and read the
original ID again. The root now has one premise (lines 49–51). No second
derivation or store append occurs between the two reads.

[RelationProofNode](../../../../packages/telos-semantic/src/types/proof.telos#L85)
contains a mutable list. The store returns the node with that list attached.
Append-only [arena storage](../../../../packages/telos-semantic/src/arena.telos#L17)
protects the slot, while the evidence reachable from it can still change.
A proof explaining both tuple positions has lost one supporting edge.
The test does not establish acceptance of that incomplete proof by a
compiler consumer.

The session [still routes subtype derivation](../../../../packages/telos-semantic/src/session.telos#L228)
through this arena. [SemanticProofStore](../../../../packages/telos-semantic/src/proof/store.telos#L91)
also stores a list directly, with an [environment-bearing judgment](../../../../packages/telos-semantic/src/proof/store.telos#L15).
That second path needs its own witness. Check both input aliasing and
retrieval, retain edge roles and IDs, and compare earlier roots after
later queries. [ADR-04](../packages/telos-semantic/implementation/04-decisions-register.md#L75)
describes the planned convergence. A plan to unify the stores cannot certify
either representation today.

## SA-13. A caller can erase an invalidation dependency

Insert two entries with the same dependency on
module 3. Supply the first dependency list from a caller variable and the
second as a fresh list. Remove module 3 from the caller's list, then advance
the generation with module 3 changed. The first entry survives. The control
is evicted (lines 46–48).

[QueryRuntime.insert](../../../../packages/telos-semantic/src/query/runtime.telos#L50)
stores the exact list it receives. The generation scan at line 58 reads
its later contents. The [session's dependency-taking API](../../../../packages/telos-semantic/src/session.telos#L329)
passes that list on a miss. A hit does not merge additional dependencies.
Determine which callers may supply partial sets before treating the latter
as a separate bug. The experiment used integer payloads. It proves that
invalidation can be lost, without demonstrating a stale conformance result
after a real module edit.

For a durable regression, retain or reuse the caller's buffer, edit the
provider and check a previously missing conformance against cold analysis.
Preserve an unrelated entry. The [generation method](../../../../packages/telos-semantic/src/session.telos#L194)
advances the cache and emits a trace. Establish where updated declaration
and conformance authority enter the session before relying on this as a
workspace edit test.

## Boundaries that still need a consumer

- Lines 59–68 show ordinary reflexive subtype proofs for Dynamic and Error,
  while equivalence blocks for both. The nominal control proves both.
  [Subtype identity](../../../../packages/telos-semantic/src/types/derive.telos#L1125)
  precedes the boundary checks. [Equivalence](../../../../packages/telos-semantic/src/types/derive.telos#L1632)
  checks the boundary first. [Generic constraints](../../../spec/lang/typing/generic-constraints.md#L943)
  limit what Dynamic can prove. Determine whether a consumer treats recovery
  or a boundary obligation as a proper-type theorem. The observed difference
  alone does not show a successful invalid call.
- Lines 69–73 show zero allocated proof nodes for both blocked and proven
  decision-only queries. The first has zero budget. The second uses 512.
  This checks the allocation split and a retry in independent evaluators.
- For the meet of two unions the package returns Blocked twice (lines 20–21).
  Its [union search](../../../../packages/telos-semantic/src/types/derive.telos#L357)
  and [intersection search](../../../../packages/telos-semantic/src/types/derive.telos#L433)
  preserve uncertainty after sufficient searches fail. This avoids the
  definitive false answers in [SA-02](rust-relations.md#sa-02-a-meet-fails-to-project-to-either-operand).
  Direct projection remains unproved.
- A Record with required Never refutes below Never in the package as in
  [SA-05](rust-relations.md#sa-05-required-never-fields-behave-differently-across-products).
  Both reverse inclusions succeed. The optional control refutes below Never.
  The package [collapses the Tuple at construction](../../../../packages/telos-semantic/src/types/store.telos#L231)
  and [retains the Record](../../../../packages/telos-semantic/src/types/store.telos#L265)
  (lines 22–27). Package keys currently model [Symbol only](../../../../packages/telos-semantic/src/types/row.telos#L10),
  so the Boolean singleton witness in SA-01 lies outside that comparison.
