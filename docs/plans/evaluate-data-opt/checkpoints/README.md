# Checkpoints

## C0 — skeleton and baseline
- [x] Namespaced ticket decomposition created.
- [x] Rank/dependency order recorded.
- [ ] Reproduce current benchmark/counter baseline on implementation HEAD.

## C1 — bytecode and attribution
- [ ] `opt.bytecode.scratch-free-intrinsic`
- [ ] `opt.bytecode.store-pop-fusion`
- [ ] `opt.data.materialization-attribution`

## C2 — proof/call substrate
- [ ] `opt.proof.optimization-facts`
- [ ] `opt.call.selected-activation`

## C3 — exact-call exposure
- [ ] `opt.call.exact-inline`
- [ ] `opt.call.virtual-callable-capability`

## C4 — product continuation
- [ ] `opt.data.alias-propagation`
- [ ] `opt.data.lazy-materialization`
- [ ] `opt.data.inlined-call-scalarization`

## C5 — mandatory re-profile
- [ ] Re-run structural counters and matched Ecom release benches.
- [ ] Re-rank/close residual tickets before authorizing them.
