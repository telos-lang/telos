---
ticket_code: T0053
---

# opt.semantic.constructor-position-uniqueness — Replace combinatorial constructor-position enumeration with linear uniqueness detection

**Status:** CLOSED
**Priority:** P0 quick win
**Classification:** Algorithmic scaling defect  
**Parent or related ticket:** opt.compile.inference-and-proof-work  
**Owning implementation program:** telos-semantic inference/checker; coordinate opt.runtime.observability-and-performance-qualification measurement  
**Dependencies:** None for correctness-preserving algorithm replacement; opt.runtime.observability-and-performance-qualification for package-level impact qualification  
**Audited source revision:** `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` plus concurrent dirty source, 2026-12-03

## 1. Problem statement

`InferenceSession::select_constructor_positions` maps a shorter formal constructor argument list onto an ordered subset of a longer actual argument list. The current implementation first materializes every increasing choice of `formal_len` positions from `actual_len`, stores each choice as a `Vec<usize>`, and only then filters the candidates against formal arguments whose type is already known.

For `n = actual_len` and `k = formal_len`, the candidate count is `C(n,k)`. Near `k = n/2`, this is exponential in input width. For example, `C(32,16) = 601,080,390` candidate vectors before filtering. The all-unknown case is especially wasteful: after enumerating every combination, the current semantics deliberately choose the trailing `k` actual positions whenever multiple candidates remain.

This is an algorithmic scaling defect independent of whether current packages frequently hit large arities. It can consume excessive host memory before ordinary inference/proof budgets provide a useful bounded failure.

## 2. Concrete evidence

Current source:

`telos-semantic/src/checker/inference.rs::select_constructor_positions`

```rust
let mut candidates = Vec::new();
Self::enumerate_constructor_positions(
    formal_arguments.len(),
    actual_arguments.len(),
    0,
    &mut Vec::new(),
    &mut candidates,
);
candidates.retain(|positions| {
    formal_arguments
        .iter()
        .zip(positions.iter())
        .all(|(formal, position)| {
            self.known_type_for_term(formal, store)
                .is_none_or(|known| known == actual_arguments[*position])
        })
});
```

`enumerate_constructor_positions` recursively emits every monotone `k`-subset and clones the complete position vector at every leaf.

The caller only consumes three semantic outcomes:

1. exactly one viable embedding: use it;
2. multiple embeddings with every formal unknown: use the established trailing-position convention;
3. otherwise: return ambiguity/no selection.

It never needs the complete candidate set.

## 3. Root cause

The implementation models position selection as exhaustive candidate generation followed by filtering. The semantic problem is smaller: determine whether the ordered wildcard/exact-type pattern has zero, one or multiple embeddings in the actual type sequence, with a special trailing convention when all formals are unknown.

Materializing the search space is therefore representation overhead, not required semantic work.

## 4. Current cost model

Let `n` be actual argument count, `k` formal argument count, and `C` the cost of `known_type_for_term`.

Current worst case:

```text
candidate count      = binomial(n, k)
candidate memory     = Θ(binomial(n, k) * k)
position generation  = Θ(binomial(n, k) * k)
filter work          = O(binomial(n, k) * k * C)
```

The current filter also recomputes `known_type_for_term` for the same formal across many candidate vectors.

For central binomial widths, the candidate term grows approximately as `2^n / sqrt(n)`.

## 5. Architectural solution

Do not enumerate combinations.

First compute each formal argument's known type once:

```text
known[i] = known_type_for_term(formal[i])
```

If every entry is unknown, directly return the trailing `k` positions. This exactly matches the existing convention for both the multiple-candidate case and the single possible embedding when `k == n` (and the empty case).

For mixed known/unknown formals, treat each formal as a subsequence predicate:

```text
matches(i, j) = known[i] is None || known[i] == actual[j]
```

Compute:

- the lexicographically leftmost viable embedding with one forward greedy scan;
- the lexicographically rightmost viable embedding with one backward greedy scan.

For an ordered subsequence problem with independent per-position predicates, greedy forward/backward scans produce the extremal viable embeddings. If either scan fails, no embedding exists. If both vectors are identical, the embedding is unique. If they differ, at least two embeddings exist and the current mixed-known semantics return `None`.

This gives `O(n + k + k*C)` work and `O(k)` memory. A capped dynamic-programming count is an acceptable fallback if the checker later adds position constraints that break the independent-predicate property, but it is unnecessary for the current exact/wildcard relation.

## 6. Alternatives and trade-offs

**Streaming DFS stopped after two candidates** removes the giant retained vector but can still explore exponential work before establishing uniqueness. It is insufficient.

**Capped dynamic programming** gives deterministic `O(n*k)` time and can reconstruct a unique solution. It is robust and general, but more work and memory than the current predicate structure requires.

**Hard arity limits** would hide the algorithmic problem and impose a new language/compiler restriction without semantic justification.

**Increasing query/proof budgets** does not address host allocation performed by this helper and is prohibited as an optimization substitute.

## 7. Exact implementation requirements

1. In `select_constructor_positions`, retain the existing `formal_len > actual_len => None` behavior.
2. Compute `known_type_for_term` once per formal argument and retain the resulting `Option<TypeId>` vector.
3. If all formals are unknown, return `actual_len - formal_len .. actual_len` directly.
4. Implement a forward greedy matcher that finds the earliest valid actual position for each formal while preserving order.
5. Implement a backward greedy matcher that finds the latest valid position for each formal while preserving order.
6. Return the forward vector only when forward and backward embeddings are identical; otherwise return `None`.
7. Remove production use of `enumerate_constructor_positions`. Retain an exhaustive reference helper only under tests if useful for differential verification.
8. Add structural counters if opt.runtime.observability-and-performance-qualification needs attribution: formal width, actual width and whether result was unique/ambiguous/no-match. Do not add per-combination counters because combinations should no longer exist.
9. Do not change constructor selection, type equality, fallback ordering or inference diagnostics outside this helper.

**Non-goals:** global inference caching, conformance proof caching, overload indexing, query scheduling, or changes to higher-kinded application semantics.

## 8. Correctness invariants

- Formal arguments preserve order in the selected actual positions.
- A known formal may select only an exactly equal canonical `TypeId`, matching current behavior.
- Unknown formals remain wildcards.
- All-unknown inputs preserve the established trailing-slot convention.
- Mixed-known inputs return a selection only when exactly one viable embedding exists.
- No-match and ambiguous outcomes remain `None`.
- `known_type_for_term` is evaluated against the same inference/store state as the current algorithm; precomputation must not commit new semantic facts.
- The optimization must not alter inference variable identity, canonical type identity, diagnostic provenance or solver convergence.

## 9. Verification

Add focused unit tests around `select_constructor_positions`:

- `k > n` no-match;
- `k == 0`;
- `k == n`;
- all unknown with `n > k` returns trailing positions;
- unique known pattern;
- no matching known pattern;
- mixed known/unknown unique embedding;
- mixed known/unknown multiple embeddings returns `None`;
- repeated equal actual types creating ambiguity;
- sparse known anchors with unknown gaps.

Add a test-only exhaustive reference implementation for small widths and differential-check optimized vs reference results across generated actual-type sequences and known/unknown formal patterns, for example all cases up to `n <= 8`.

Add an adversarial scaling fixture such as `n=64, k=32` all-unknown and a mixed-known ambiguous case. The test must complete without allocating candidate vectors proportional to `C(n,k)`.

Run the directly affected inference/semantic integration tests and higher-kinded/value-parameter fixtures. Broader package qualification belongs to opt.runtime.observability-and-performance-qualification.

## 10. Performance acceptance criteria

Production code performs no complete combination enumeration and allocates no `Vec<Vec<usize>>` candidate set.

For fixed `known_type_for_term` costs:

```text
position matching work = O(n + k)
position storage       = O(k)
```

The adversarial `64 choose 32` shape must complete with work proportional to its input widths, not candidate count.

No numerical wall-clock speedup is required until package profiling establishes frequency.

## 11. Integration and closure

opt.semantic.constructor-position-uniqueness is a focused child of opt.compile.inference-and-proof-work. It can be implemented independently of opt.compile.incremental-query-locality query scheduling and opt.compile.static-evaluation-reuse-and-cost static evaluation.

Mark VERIFIED when:

- optimized/reference differential tests pass;
- adversarial scaling demonstrates bounded work;
- directly affected semantic tests pass;
- no production caller retains `enumerate_constructor_positions`.

Mark CLOSED after the correction is integrated into the owning inference workstream and, if it produces a measurable package improvement, record that improvement separately under `docs/workflow/logs/opt/`.

## 12. Implementation and verification — 2026-12-05

`InferenceSession::select_constructor_positions` now computes each formal's known type once. All-unknown formals return the established trailing positions directly. Mixed known/unknown formals use forward and backward greedy scans; a result is selected only when both extrema match. Production combination enumeration and its candidate-vector allocation are gone.

The test-only exhaustive reference agrees with the optimized result for every two-type actual sequence and unknown/first-type/second-type formal pattern through width 5. A width-64/formal-32 regression covers the all-unknown trailing rule, `k > n`, and a mixed-known ambiguous case. Four existing constructor-alignment tests pass, covering binary and higher-order kinds, non-suffix evidence and fixed middle positions. A value-specialized data-constructor integration test also passes. Feature-gated metrics record formal/actual widths and no-evidence, unique, ambiguous and no-match outcomes; a recorder test verifies each category.

See the [verification record](../../logs/planning/optimization/program/evidence/OPT-020/verification.md) and [achieved improvement log](../../logs/opt/2026-12-05-semantic-inference-linear-constructor-position-selection.md). Formatting and whitespace checks pass. These are debug focused tests; package-level release timing, allocation and workload frequency remain unmeasured.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)
