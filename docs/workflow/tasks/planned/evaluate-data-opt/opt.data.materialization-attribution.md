# opt.data.materialization-attribution — Attribute residual transparent-Data materialization by site and reason

State: **PLANNED / NOT AUTHORIZED**  
Rank: **3 of 17**  
Priority: **P0**  
Estimated effort: **S–M**  
Expected benefit: **Enabler / very high leverage**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Produce constructor/site-level accounting that reconciles source construction, virtualization, materialization reason, rematerialization, and runtime Data allocation.

## Problem

LANG005 scalar replacement is production-enabled, yet hot workloads still materialize Data. Aggregate allocation counts do not identify the semantic boundary responsible.

## Dependencies

Existing LANG005 product optimizer and runtime allocation telemetry.

## Planned implementation slices

1. Refine `MaterializationReason` to distinguish call receiver/argument/result, callable capture, repeated-loop whole use, alias/opaque expansion, and dynamic escape.
2. Add zero-cost-off compiler counters keyed by stable constructor/declaration and source site.
3. Correlate decisions with `ConstructData`, `DataObject`, and `ProductStorage` runtime counts.
4. Report `Money`, `DiscountPolicy`, `Rate`, and `FiscalAmount` separately.
5. Use the report to authorize or reject downstream representation/call-boundary tickets.

## Acceptance evidence

- Hot constructors have construction/virtualization/materialization accounting.
- Top Ecom materialization reasons are explicit rather than inferred.
- Instrumentation is negligible when disabled.
- The report establishes the baseline for the remaining queue.

## Start gate

Must precede representation work; does not reimplement scalar replacement.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
