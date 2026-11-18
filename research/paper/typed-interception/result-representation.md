# Transformed caller Result representation

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


## Status

**AUTHORED_NOT_RUN / UNCHECKED**

This note fixes the boundary between the P3 semantic theorem and Telos's concrete static Result representation.

## 1. Three different result objects

For a result-mapped operation, do not conflate:

1. **selected handler bound**

   `Rekey<Arm,T>::Result = F(Arm.Result)`;

2. **armwise semantic caller envelope**

   the downward closure of all reachable `F(R_i)`;

3. **concrete caller Result**

   the actual Telos type exposed at the transformed call site.

Only the first is indexed by the runtime-selected Arm. The second is the finite semantic aggregate used by the proof. The third is an implementation/type-representation choice constrained by the second.

## 2. Preservation-safe representation

Let the finite armwise caller bounds be `B_1 ... B_n`, and let Telos expose concrete caller Result `C`.

The minimum soundness requirement is:

```text
forall i:
  B_i <: C
```

Because the semantic caller relation is downward closed, this implies:

```text
semantic_caller_accepts(R)
    => R <: C
```

This is sufficient for type preservation when the handler remains bounded by the selected mapped Arm:

```text
handler result R
    <: F(Arm.Result)
    <: some semantic caller bound
    <: C
```

The concrete caller Result may therefore be wider than the exact armwise envelope.

## 3. Exact representation

A stronger precision claim is:

```text
for every known finite type R:

R <: C
iff
semantic_caller_accepts(R)
```

This means the concrete Result has no known extra inhabitants relative to the finite armwise semantic contract.

Exactness is useful for:

- static precision;
- exhaustiveness/reasoning about possible returned types;
- avoiding unnecessary widening in downstream inference;
- documenting that the transformed surface's static type exactly reflects its reachable mapped arms.

It is **not required by the core preservation theorem**.

## 4. Why broad caller Result does not revive the Site-only rule

Suppose:

```text
ArmExpr.Result = ExprId
F(ExprId)      = BoxExprId

Site.Result    = Result
F(Result)      = BoxResult
```

and `BoxExprId <: BoxResult`.

Telos may choose `BoxResult` as a preservation-safe concrete caller Result.

That does not permit the handler for the selected Expr Arm to return arbitrary `BoxResult`.

The handler remains:

```text
around<Site, ArmExpr>(...) -> BoxExprId
```

not:

```text
around<Site>(...) -> BoxResult
```

The second rule is the caller-site-only rule rejected by TI-N1.

Thus:

```text
broad caller Result
!=
broad handler authority
```

This distinction is central.

## 5. Canonical finite-model behavior

The canonical mapped fixture has reachable mapped bounds:

```text
BoxExprId
BoxStmtId
```

with both below `BoxResult`.

Therefore `BoxResult` is a safe nominal caller representation.

It is not exact in the finite model because the downward closure of `BoxResult` contains additional known types not admitted by the two branch alternatives.

For a narrowed Expr-only Site, `BoxExprId` is both safe and exact.

The authored model controls in `test_interception_result_representation.py` capture this distinction.

## 6. Formal contracts

`TypedInterceptionResultRepresentation.v` defines:

### SafeResultRepresentation

Requires:

- the concrete represented Result is a known type;
- every semantic caller bound refines it.

The formal source derives that every semantically accepted caller result, including the selected rekeyed Arm result, inhabits the concrete Result.

### ExactResultRepresentation

Adds:

- every known type admitted by the concrete Result is semantically admitted by the armwise caller contract.

The source derives equivalence on the finite known type universe and excludes spurious represented results.

## 7. Production manifest

The runtime/correspondence manifest separates:

```text
caller_result_bounds
caller_result_type
caller_representation_claim
```

where `caller_representation_claim` is:

- `safe`; or
- `exact`.

For `safe`, the oracle checks that every semantic bound is below `caller_result_type`.

For `exact`, the manifest must also provide a nonempty finite `type_universe`; the oracle checks equivalence of semantic and concrete acceptance across that universe.

Runtime observation does not itself prove that the declared universe is compiler-complete. Exactness promotion therefore also requires a compiler/type-universe correspondence audit.

## 8. Compiler design consequence

The compiler is free to choose among several concrete representations:

- exact structural union/join of mapped branch results;
- a nominal common supertype;
- a compiler-internal result-set/view type;
- another representation proven to safely contain the armwise envelope.

The P3 theorem does not force allocation, nominalization, or a particular union encoding.

What it does force is:

```text
handler bound = selected mapped Arm result
```

and:

```text
selected mapped Arm result
    is safe for the concrete caller Result
```

## 9. Evaluation consequence

Report caller-result representation separately from handler typing.

For each representative transformed surface record:

- semantic armwise bounds;
- concrete emitted caller Result;
- whether representation is safe;
- whether exactness is claimed;
- extra known inhabitants when imprecise;
- downstream inference/ergonomic consequences;
- whether any handler path was typed from the broad caller Result.

A broad-but-safe caller Result is a precision cost, not a soundness failure.

Using that broad Result as handler authority is a soundness failure.


## 10. Current production representation located

The production source audit in
[production-caller-result-correspondence.md](production-caller-result-correspondence.md)
now identifies the concrete ground representation used by the current checker.

For a result-mapped protocol row, `ProtocolMapResults` rewrites each
interceptable arm signature from:

```text
A_i -> R_i
```

to:

```text
A_i -> F(R_i)
```

without changing its argument domain. Ordinary typed-route application then
computes:

```text
Static { arm = i }
    -> caller Result = F(R_i)

Residual { results = L }
    -> caller Result = Union { F(R_i) | i in L }
```

where `L` is the route checker's least-covering result-arm set.

The union is represented by `TypeStore::union`, which flattens/deduplicates
members, removes redundant `Never`, lets `Any` absorb other members, and
otherwise interns `TypeData::Union`.

Thus the earlier broad nominal examples in this document are useful design
controls, not descriptions of the currently audited ground implementation. The
current checker is materially more precise: it constructs the mapped branch
result directly or a canonical union of mapped least-covering branch results.

This closes the source-level **where is the transformed caller Result?**
question for ground result mapping. It does not close executable transformed
interception. The current Universe `Proxy.transforming` body still returns
`target`, no dedicated proxy synthesis primitive/compiler hook was identified,
and runtime `Rekey<Arm,T>` construction remains absent. Static caller-result
representation and executable mapped-handler authority therefore remain
separate evidence lanes.
