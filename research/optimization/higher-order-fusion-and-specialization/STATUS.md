# HOF status

- State: investigating; source architecture checkpoint advanced through HOF-F036 on 2026-12-08.
- External studies: R001 OCaml Flambda, R002 MLton, R003 GHC fold/build, R004 stream fusion, R005 Rust iterator specialization all have initial evidence-gated checkpoints. Rust alone currently has matching-compiler MIR/LLVM/ARM64 probe evidence; no HOF runtime timing.
- Telos M3: closure/upvalue/block lifecycle, selected invocation authority, eager-vs-lazy collection semantics, lazy adapter/source architecture, artifact boundaries, advisory target lattice, nested-block identity and source-site integration audited.
- Core target-analysis result: reuse the existing advisory Callable/Union/Unknown machinery (union cap 8, bounded solver). Block literals currently publish Unknown, but the analyzer already has a unique-range source-site resolver and existing interprocedural parameter propagation. Minimum same-package prototype = block-site fact producer + higher-order `call` consumer/admission edge.
- Core closure result: target identity and environment elimination remain separate. General HOF body specialization must initially exclude non-local-return blocks and zero/immutable captures must be staged separately; reuse T0022 checked-body infrastructure rather than invent another general body IR.
- Core fusion result: lazy `Iter` is the first semantic lane. HOF owns adapter/callback composition; T0047 owns trusted source cursors/transient Option/product removal; IASR owns state/accumulator scalarization. Try consumer-passing lowering first and retain compiler-only Yield/Skip/Done as a fallback candidate.
- First fusion source: immutable `Vector`. E006 map-map-fold and E007 filter-map-fold fixture packages have been prepared with direct indexed controls. E001/E002 callback fixtures are also prepared; their testkit dependency path was corrected during review.
- Measurements remain intentionally unexecuted: no current Archon/Telos binary with provenance matching HEAD 89fa9338f45d was found. Preserved perf executable is from older 7c6897a4d76f provenance. Do not report timings from it.
- Candidate M4 analysis/fusion documents are populated but unratified pending E001/E002/E006/E007 structural evidence and a same-package block-target prototype.
- No production source changes, ticket activation, staging, commit or push by HOF research. Existing unrelated production modifications were preserved.
- Next evidence gate: implement a research-only/safely isolated same-package block-site target-flow prototype or, if production changes are later authorized, the minimal advisory extension behind focused tests; then obtain a provenance-qualified binary and execute E001/E002/E006/E007 attribution/timing protocol.

## Implementation checkpoint — 2026-12-08

- HOF-F037–F041 implemented/recorded. Same-package block target flow and bounded higher-order call facts are live in advisory analysis and projected into compiler lowering.
- First executable lane is guarded exact literal-block invocation for fixed-arity, noncapturing, non-raising leaf bodies; ordinary call is retained as deopt fallback.
- Passed-through callbacks remain candidate-only: no open-world helper rewrite and no selector-spelling direct activation.
- Arithmetic/predicate/reducer body inlining is blocked on T0022 logical inline traceback provenance (or an equivalent source-frame-preserving specialization seam).
- No release run, commit or push performed.

- HOF-F042 closes the method-publication invalidation gap by moving sacred/HOF epoch notification into the central VM method-install seam.
