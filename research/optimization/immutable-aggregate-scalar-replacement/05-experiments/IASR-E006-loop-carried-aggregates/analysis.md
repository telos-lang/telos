# E006 analysis

## Stable destination model

For a binding such as:

    let mut pair = Pair(1, 2)

reserve a leaf region once. Each legal same-shape reassignment publishes a new semantic value/version into that region.

The storage location may be reused, but value identity/version must change.

## Parallel-copy discriminator

    pair = Pair(pair.second, pair.first)

must produce (old.second, old.first). Writing pair.first first and then evaluating pair.first for the second RHS leaf would produce the wrong result.

Correct first implementation can stage all RHS leaves in temporary Value slots/operands, then commit them to stable destinations. A later parallel-copy scheduler can reduce temporary traffic.

## Alias snapshot discriminator

    let old = pair
    pair = Pair(...)

`old` denotes the pre-assignment immutable value. It cannot remain a reference to mutable destination storage that is later overwritten.

The compiler must either preserve old leaves independently, materialize old, or otherwise retain a value-version-safe snapshot.

## Zero-trip discriminator

A loop may not execute. Entry leaves must remain the initial value when the backedge never publishes a successor version.

## Exceptional RHS

If RHS evaluation raises before all leaves are ready, no partially updated binding may become visible to a handler. This is another reason to separate staging from publication.

## Semantic while deopt requirement

The canonical T0145/Ecom case uses semantic while, whose compiler lowering has a guarded inline path and materialized block fallback.

A stable mutable leaf region in the outer frame is insufficient by itself. If the fallback is compiled with ordinary capture, it captures only the virtual head leaf and loses the aggregate shape.

To preserve the fast-path optimization without materializing the binding before the loop, the synthetic fallback blocks need a leaf-level capture bridge. The narrow design in 04-design/synthetic-deopt-virtual-capture.md uses one ordinary upvalue cell per virtual leaf, so fallback condition/body blocks share mutation with the outer frame and remain correct if an override retains them.

Therefore E006 qualification must cover both pristine GuardBlock execution and forced deopt execution.

## Ecom first-slice cost

The canonical Ecom accumulator type, `Money`, contains one logical component: `minorUnits: Int`.

A correctness-first T0145 implementation can therefore use:

    persistent Money leaf: 1 Value slot
    RHS staging:           1 Value slot
    peak product-specific: 2 Value slots = 32 bytes

There is no multi-leaf copy cycle to schedule. The swap/cycle fixture remains necessary for general T0145 correctness, but a parallel-copy optimizer is not needed to qualify the first Ecom accumulator win.

`reporting.summarize` has two independent one-leaf Money accumulators and direct `Money.plus` calls, making it the clean first integrated T0145/T0026 workload. `priceBatch` should follow because its bound `apply` family introduces an additional callable-devirtualization boundary.
