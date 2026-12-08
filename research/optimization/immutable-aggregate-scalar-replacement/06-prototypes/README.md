# IASR research prototypes

These are implementation-shaped research cuts, not production authorization.

The purpose is to falsify the provisional M4 design with the smallest possible compiler changes once implementation is explicitly authorized.

## Order

1. virtual-aggregate-analysis — prove semantic value/storage/use planning works without full SSA;
2. local-scalar-replacement — repair current LANG005 correctness and establish private publication;
3. selective-materialization — validate materialization-frontier attribution/cache behavior;
4. control-flow-propagation — validate T0145/T0147 structured destinations and Ecom one-leaf loop flow.

Exact-inline/callable-capability work composes after these primitives and remains governed by T0070/T0022/T0023/T0026.

## Prototype rules

- no broad ticket activation from a prototype result;
- each prototype must have enabled/disabled semantic differential fixtures;
- every optimization claim needs structural evidence, not only output parity;
- represented Data and generic retained-environment variants remain gated;
- no runtime timing conclusions from attribution/counter builds;
- no general SSA, typed scalar locals or unboxed ABI unless a prototype explicitly falsifies the simpler design.
