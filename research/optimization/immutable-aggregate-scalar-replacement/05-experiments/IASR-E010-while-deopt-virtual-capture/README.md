# IASR-E010 — semantic while deopt fallback and virtual capture

## Question

Can a virtual product local referenced only through projections inside semantic `while` remain correct when the guarded while fast path deoptimizes to materialized block execution?

## Source-derived prediction

No, not with current LANG005.

For:

    data Pair(_ first: Int, _ second: Int)

    let pair = Pair(10, 20)
    while condition {
      consume(pair.first)
    }

ProductPlanner sees `Expr::While` directly. It increments loop depth and visits the condition/body without increasing nested_block_depth. A projection of `pair.first` therefore counts as a projection, not a capture, and the immutable binding remains eligible for virtualization.

Code generation later rewrites semantic `while` into compiler-synthesized condition/body blocks for the guarded sacred `whileTrue` implementation. The inline fast path reads `pair` as a local active virtual product and can emit a leaf GetLocal.

The deopt fallback compiles the same body as a real nested block closure. The nested FunctionState has no ActiveVirtualProduct for the outer binding. Ordinary upvalue resolution captures the source-named outer local only, which is the virtual product head leaf. The property emitter then emits ordinary GetDataComponent against that upvalue value.

For a Pair<Int,Int>, the head leaf is the first Int, not a canonical Pair Value. The fallback therefore treats a scalar leaf as the aggregate receiver.

## Qualification trigger

The fallback executes when the sacred Block whileTrue implementation guard fails, e.g. the relevant Block method world changes.

The source defect is present even if ordinary workloads never invalidate the guard.

## Required remediation classes

At least one must hold before virtual products may cross this synthesized fallback boundary:

1. planner marks semantic while references as capture-equivalent and materializes the binding;
2. fallback generation materializes the active virtual product before closure capture;
3. T0152-style virtual capture transports all leaves plus shape/provenance into the block;
4. deopt fallback receives an explicit bridge environment independent of ordinary source upvalues.

The first is the smallest conservative correctness repair. The latter options are optimization features.

## Status

SOURCE-CONFIRMED lowering defect; runtime deopt discriminator NOT RUN.
