# Candidate HOF analysis architecture

State: provisional M4 synthesis. No production design is ratified.

## Separate fact dimensions

Upstream evidence and the live Telos runtime require at least these independent dimensions.

### 1. Callable target shape

Reuse/extend advisory flow:

```text
exact target
bounded finite alternatives
unknown
```

For declared callables this can use CallableId. Nested block literals need a distinct source-local identity.

### 2. Target authority

Answers whether target selection may legally bypass ordinary dynamic resolution. Reuse existing selected trait/associated authority and T0070 products wherever possible.

### 3. Environment requirement

Track independently whether execution requires:

- captured values;
- shared mutable upvalue cells;
- home-frame token;
- lexical class / super anchor;
- foreign receiver guard;
- intrinsic member context;
- runtime type environment;
- runtime conformance environment.

An exact target says nothing about these requirements.

### 4. Escape/lifetime

At minimum distinguish nonescaping/local from unknown/escaping. Capture-cell elimination and block allocation removal require stronger lifetime facts than direct target invocation.

### 5. Body availability

Distinguish same-package checked body, portable optimization body/summary, restricted static program, and unavailable body. General CallableBody is not portable today.

### 6. Traversal contract

Distinguish canonical lazy Iter pipelines from eager collection operations. Lazy Iter fusion can preserve existing deferred consumption; eager deforestation requires separate materialization/effect proof.

### 7. Representation facts

IASR owns aggregate virtualization. HOF should expose environment/iterator/accumulator constituents to IASR rather than duplicate scalar replacement.

## Candidate pipeline

```text
formal semantic products
        +
advisory flow nomination
        |
        v
HOF admission facts
        |
        +-- exact selected/direct call
        +-- bounded finite dispatch
        +-- ordinary dynamic fallback
        |
environment + escape analysis
        |
        +-- materialized Block/Closure
        +-- explicit captures
        +-- virtual/scalarized captures
        |
lazy Iter specialization
        |
        +-- consumer-passing direct loop
        +-- internal Yield/Skip/Done stepper if needed
        |
IASR / existing lowering
```

## Pass-order requirements

- HOF target propagation should consume checker/advisory products, not re-run semantic resolution in the compiler.
- Selected direct activation (T0070) remains the non-inline exact-call seam.
- Exact body inlining (T0022) is stronger and optional.
- T0047 remains the owner of source cursor/allocation fast paths.
- IASR remains owner of product/state scalar replacement.
- No HOF pass should force specialization when its budget or authority is absent.

## Current gate

Do not ratify concrete Rust interfaces or artifact schemas until:
- E001/E002 structural baselines execute on a provenance-qualified binary;
- nested-block identity/projection requirements are validated with a prototype;
- source-free summary policy is selected.
