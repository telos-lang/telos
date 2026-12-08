# IASR research guidance

Follow ../AGENTS.md and repository-level guidance. This initiative is research-only unless implementation is explicitly authorized.

Analyze the exact upstream algorithms and code that make aggregates virtual, promote constituent values, propagate through use-def chains and control-flow joins, materialize on escape and preserve semantic/ownership obligations. For each language study, record actual IR nodes/types, pass entry points, analysis lattices, data structures, worklists, rewrite algorithms, profitability, fallback and emitted code. Include annotated, attributable source definitions and cohesive snippets where permitted. Compare mechanisms rather than assuming LLVM SROA, GHC CPR and Graal virtual objects are equivalent.

Trace Telos from source construction/projection through canonical semantics, lowering, artifacts and runtime representation. Audit existing opt.data, opt.proof and opt.call work before proposing new infrastructure. Start with bounded local projection-only cases; treat interprocedural scalarization, conditional materialization and ownership as extensions. Preserve field-expression evaluation, effects, failures, identity and managed-reference lifetimes. Measure allocation and actual runtime costs separately from compile/check costs.

Update STATUS, QUESTIONS and FINDINGS with evidence links. Do not claim parity or production design selection without equivalent measurements and semantic validation.
