# E012 analysis

## Top-level Tuple

build_virtual_shape recognizes a static Tuple literal through anonymous_products metadata.

visit_expression does not classify MethodCall at(_) as a projection. It visits the Tuple receiver using UseContext::Value.

For one at(_) call, the binding therefore has one whole-value use and zero projections. Transparent-product policy returns NoProfitableVirtualUse.

## Top-level Record

The same applies to Record get(_): the receiver is visited as a whole Value. No Record-specific logical-key projection is added to ProductUseSummary.

## Nested anonymous product

Recursive shape construction can embed Tuple/Record as NestedProduct. emit_virtual_materialization knows how to rebuild them with BuildStaticTuple/BuildStaticRecord.

This means anonymous-product infrastructure is not dead code; its current strongest use is recursive flattening/rematerialization under a virtual root whose uses the planner already recognizes, primarily Data.

## Measurement requirement

T0019 attribution should report shape-discovered-but-no-virtual-safe-use separately. Otherwise Tuple/Record will appear simply as NoProfitableVirtualUse and obscure that missing use recognition, not cost, is the limiting factor.