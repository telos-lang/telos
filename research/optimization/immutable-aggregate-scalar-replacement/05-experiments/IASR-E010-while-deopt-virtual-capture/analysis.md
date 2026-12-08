# E010 source analysis

## Planner side

ProductPlanner::visit_expression handles Expr::While by:

- incrementing current_loop_depth;
- visiting condition and body;
- decrementing current_loop_depth.

It does not increment nested_block_depth.

A Var root observed as DataProjection therefore sets projections += 1 and does not set captured = true. decide_product_optimization rejects captured bindings, but this synthetic fallback capture is invisible to that decision.

## Code-generation side

Compiler::compile_while_expr creates two temporary Expr::Block nodes from the semantic while condition/body and calls compile_while_true.

compile_while_true emits:

- guarded inline fast path;
- loop body in the current function;
- with_deopt_fallback, which compiles the cloned blocks with ordinary inlining suppressed;
- an ordinary sacred whileTrue send using the materialized fallback blocks.

Compiling Expr::Block creates a new FunctionState. Product planning for that nested body cannot own the outer Pair binding.

## Upvalue mismatch

resolve_upvalue_in resolves the outer source symbol to exactly one enclosing local slot and records one UpvalueDescriptor.

LANG005's source symbol is attached only to head_slot; trailing leaves use compiler-private scratch names.

Therefore ordinary closure capture transports only the head leaf.

Within the fallback block, GetProperty(pair, first):

- cannot find pair as a current-function active virtual local;
- falls through to canonical GetDataComponent lowering;
- compile_expr(pair) resolves pair as an upvalue and emits GetUpvalueChecked;
- GetDataComponent receives the head leaf instead of a Pair.

## Architectural implication

“CapturedBinding” must include compiler-synthesized capture boundaries, not only source Block nesting.

This is also a warning for T0145: a mutable stable-leaf binding used inside semantic while cannot be made virtual until the fallback bridge is explicit. Otherwise assignment/projection behavior diverges between the inline and deopt paths.
