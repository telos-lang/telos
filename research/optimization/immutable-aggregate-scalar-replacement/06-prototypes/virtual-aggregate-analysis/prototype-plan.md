# Prototype A — virtual aggregate analysis

## Question

Can one per-callable planner represent roots, immutable aliases, subshape aliases, mutable value versions and structured joins using canonical BindingId plus compact virtual-value IDs, without a general SSA/points-to graph?

## Minimal model

    VirtualValueId -> {
      shape,
      version,
      storage_plan,
      uses,
      cache_plan
    }

    BindingId -> VirtualProductRef {
      value,
      subshape_path
    }

Planner records use kinds:
- scalar/subproduct projection;
- decomposition;
- alias;
- assignment;
- join incoming;
- capture/deopt boundary;
- whole-value boundary with cause.

## First sources

Use E001, E004, E006, E011 and E014 only.

Do not emit optimized bytecode in the first analysis-only cut. Compare the planner's expected decisions with current LANG005 behavior.

## Success

- direct Data root normalized once;
- alias chains collapse to one semantic value;
- mutable rebinding creates new versions;
- snapshot alias does not alias reusable mutable storage;
- if/match same-shape values create one join plan;
- source/synthetic capture is visible;
- nested coordinates are subshape-relative;
- planner complexity stays bounded by small leaf/edge counts.

## Falsification

Reconsider structured/local planning if any target case requires:
- cyclic value equations not expressible as stable mutable storage + versions;
- unbounded iterative dataflow;
- source-independent phi identities that cannot be lowered as edge transfers;
- semantic facts unavailable through current BindingId/lowering products.

Until then, do not introduce SSA.
