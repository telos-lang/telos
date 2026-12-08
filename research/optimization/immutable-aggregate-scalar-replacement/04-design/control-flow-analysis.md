# Control-flow representation analysis — provisional

Status: DERIVED from current structured lowering plus T0145/T0147 and external Flambda2/MLton/Graal mechanisms. No SSA decision is ratified.

## Existing useful structure

Telos already has:
- stable local-slot numbering within scopes;
- explicit forward branch jumps and common labels;
- loop base_num_locals and scope cleanup;
- pre-loop scratch slots such as while-let value storage;
- RHS-before-SetLocal publication for scalar assignment;
- source ranges and canonical BindingId facts.

This can support a first edge-transfer design without a new general IR.

## Join plan

Conceptually:

    ProductJoinPlan {
        semantic_shape
        demanded_leaves
        destination_storage
        predecessors
    }

Each predecessor owns a transfer recipe per demanded leaf:
- forward existing leaf;
- write constant;
- canonical project from exact materialized product;
- write inlined-call result;
- canonical fallback / reject join virtualization.

All predecessor-local temporaries must be released only after required leaf transfers complete.

## Parallel-copy requirement

For loop/backedge or reassignment cases:

    old = Pair(x, y)
    new = Pair(old.second, old.first)

must not lower as sequential writes into the same destinations. Use one of:
- stage all RHS leaves in temporary stack/slots then commit;
- compute a parallel-copy schedule with cycle scratch;
- reuse non-overlapping sources proven dead.

First slice should prefer staging for correctness; optimize move count only after measurement.

## Mutable binding versus general phi

A mutable local with one stable leaf region is simpler than arbitrary value joins and should remain T0145's common loop mechanism. T0147 handles expression/match joins and differing incoming roots.

Do not force every mutable reassignment through a generic phi structure.

## Mixed materialized/virtual predecessor

Exact semantic compatibility is required. The materialized edge may project logical components using canonical projection behavior. Do not read raw ProductStorage words because represented components may require read adapters.

Cost model must include those projections. If the continuation immediately needs a whole value, retaining the materialized incoming representation may be cheaper than decomposing it.

## Loop convergence

The common stable mutable-product loop does not require iterative shape inference when initialization and every assignment are statically same-shape. For more general loop-header joins, use a monotone bounded analysis and explicit bailout. Do not import Graal's general loop PEA iteration machinery unless E006 demonstrates the need.

## First qualification

E004:
- one/multi-leaf if;
- match join;
- early-return predecessor;
- mixed materialized bridge;
- represented component.

E006:
- zero/one/many iterations;
- RHS reads old value;
- leaf swap;
- alias snapshot;
- whole-value exit;
- forced GC.

Success criterion is semantic parity plus zero intermediate product construction where structurally expected, not a timing threshold.

## Source-confirmed implementation substrate

The first-slice “no new SSA IR” hypothesis now has direct compiler precedent rather than only architectural analogy.

### Branch result storage

compile_match_expr already reserves one $match_result scratch slot before arm compilation. Every successful arm writes that slot, releases arm-local scratch, and jumps to one end label. The continuation reads one result slot. A product join generalizes this from one Value destination to a small fixed leaf region.

### Deferred publication

Pattern execution is an exact model for preserving lexical visibility. setup_pattern_frame reserves future visible locals under synthetic names plus staging slots. commit_pattern_frame changes the compiler-local names to the source symbols only after successful matching and then copies staged values into the visible destinations.

For a let initializer that is itself a product-producing branch/match, do not reserve the source-visible product name before compiling the initializer. Reserve private destination leaves, compile predecessor transfers, then promote the head local metadata to the source symbol at the join. This preserves the current rule that the initializer cannot resolve the binding being declared.

### Scratch index stability

ReserveScratchLocal inserts a Value at its explicit frame index; ReleaseScratchLocal removes that index and shifts only higher stack/upvalue indices. Therefore persistent virtual destination leaves remain numerically stable when all staging scratch is reserved after them and released top-down. Never insert/release scratch below a live virtual region without updating its slot identity.

### Mutable publication

A mutable product binding cannot use direct predecessor writes when the RHS may read the old value. First implementation:

1. keep stable persistent destination leaves;
2. reserve RHS staging leaves after them;
3. evaluate every RHS leaf against the old environment;
4. if evaluation completes, copy staged leaves to destinations;
5. release staging leaves.

An exception/non-local exit before step 4 leaves the old binding intact. This is the product analogue of the existing pattern commit discipline.

## Deopt/capture boundary: semantic while

Semantic while introduces a boundary outside ordinary structured edge transfer.

compile_while_expr synthesizes condition/body Expr::Block nodes only during code generation. ProductPlanner sees Expr::While and therefore does not increase nested_block_depth for those bodies. The guarded fast path executes them inline in the current FunctionState, but with_deopt_fallback compiles their clones as materialized block closures.

An outer active virtual product has no multi-leaf upvalue representation. resolve_upvalue_in captures the one local carrying the source symbol: the virtual head leaf. A fallback projection then uses canonical GetDataComponent against that captured leaf.

Consequences:

- structured T0145/T0147 remains viable for same-function fast paths;
- semantic while references to virtual outer products require an explicit boundary policy;
- conservative first policy: treat such uses as CapturedBinding/synthetic capture and decline virtualization;
- optimized policy: T0152-style multi-leaf capture or a cold fallback materialization bridge;
- do not solve this by adding general SSA.

E010 is the qualification fixture.
