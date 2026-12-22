# Checkpoints

## C0 — skeleton and baseline
- [x] Namespaced ticket decomposition created.
- [x] Rank/dependency order recorded.
- [ ] Reproduce current benchmark/counter baseline on implementation HEAD.

## C1 — bytecode and attribution
- [x] [opt.bytecode.scratch-free-hot-lowering](../../../../../tasks/closed/opt.bytecode.scratch-free-hot-lowering.md) — closed/verified existing substrate
- [ ] [opt.bytecode.store-pop-fusion](../../../../../tasks/planned/opt.bytecode.store-pop-fusion.md)
- [ ] [opt.data.materialization-attribution](../../../../../tasks/planned/opt.data.materialization-attribution.md)

## C2 — proof/call substrate
- [ ] [opt.proof.optimization-facts](../../../../../tasks/planned/opt.proof.optimization-facts.md)
- [ ] [opt.call.statically-selected-direct-invoke](../../../../../tasks/open/opt.call.statically-selected-direct-invoke.md) — existing owner

## C3 — exact-call exposure
- [ ] [opt.call.exact-inline](../../../../../tasks/planned/opt.call.exact-inline.md)
- [ ] [opt.call.virtual-callable-capability](../../../../../tasks/planned/opt.call.virtual-callable-capability.md)

## C4 — product continuation
- [ ] [opt.data.mutable-local-scalarization](../../../../../tasks/planned/opt.data.mutable-local-scalarization.md)
- [ ] [opt.data.alias-propagation](../../../../../tasks/planned/opt.data.alias-propagation.md)
- [ ] [opt.data.lazy-materialization](../../../../../tasks/planned/opt.data.lazy-materialization.md)
- [ ] [opt.data.cfg-product-joins](../../../../../tasks/planned/opt.data.cfg-product-joins.md)
- [ ] [opt.data.inlined-call-scalarization](../../../../../tasks/planned/opt.data.inlined-call-scalarization.md)

## C5 — mandatory re-profile
- [ ] Re-run structural counters and matched Ecom release benches under [performance qualification](../../../../../tasks/open/opt.runtime.observability-and-performance-qualification.md).
- [ ] Re-rank/close residual tickets before authorizing them.
