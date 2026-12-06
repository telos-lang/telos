# Evaluate Data optimization questions

1. **What actually forces Ecom Data materialization?** Rank 3 must distinguish receiver, argument, result, callable capture, repeated-loop whole use, alias/opaque expansion, and dynamic escape.
2. **What representation does `&policy.apply(_)` actually use?** Trace it before designing capability virtualization.
3. **Which targets are stable enough for unguarded inlining?** Current-world selected targets may still require guards.
4. **How should inlined body structure feed LANG005 planning?** Prefer the smallest bridge that reuses existing analysis.
5. **How much residual one-field Data fits i32 after ranks 6–10?** This decides whether compact representation is worth its semantic-surface cost.
6. **Does Data projection remain material after virtualization?** If not, close/defer prepared projection.
7. **Do non-inlined exact calls remain hot enough for a specialized ABI?** If profitable calls are mostly inlined, defer it.
8. **What interpreter service cost remains after bytecode traffic shrinks?** Re-measure reactor/frame/dispatch/GC on the new executable shape.
