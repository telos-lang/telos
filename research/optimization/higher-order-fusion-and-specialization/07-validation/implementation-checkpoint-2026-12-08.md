# HOF implementation checkpoint — 2026-12-08

## Implemented

1. Snapshot-local block target facts: `BlockSite(SourceSiteId)`.
2. Existing advisory interprocedural propagation reused unchanged for callback values.
3. Higher-order call-site advisory product with deterministic bounded joins.
4. Compiler lowering projection of block target candidates.
5. Conservative block specialization profile: fixed parameters, one expression, no rest, and executable frame-elision admission only for non-raising literal/parameter leaves.
6. Guarded exact literal-block call fast path with caller-scope argument staging and ordinary-call deopt fallback.
7. Function/Closure `call(...)` installation invalidates the Block guard epoch.

## Fresh verification recorded during implementation

- `advisory_block_literal_publishes_local_target_shape`: pass.
- higher-order advisory call tests: exact target, two-target union and >8 widening: pass.
- `cargo test -p telos-semantic --lib`: 797 passed, 0 failed.
- HOF lowering projection + captured-block negative control: 2 passed, 0 failed.
- exact literal block compiler tests: fast path, caller-scope arguments, forced fallback: 3 passed, 0 failed.
- Function#call guard invalidation: pass.

The wider semantic integration suite remains non-green for unrelated dirty-tree baseline failures and an existing stack-overflow regression; do not claim full repository green.

## Deliberate non-implementation

No generic higher-order helper body was rewritten from advisory target facts. The helper may have open-world callers, so exact observed callers do not form execution authority. No new portable bytecode was added: a new guarded frame-entering opcode would require portable-instruction/artifact changes. No arithmetic/predicate/reducer callback body is frame-elided until inline traceback provenance is available.

## Next implementation gate

The next high-value safe slice is a guarded passed-through Block/Closure activation that retains the real callback frame while avoiding generic Function-call dispatch. It needs a dispatch-authority contract that covers live overrides/world changes and a source-free artifact representation. If that seam is not justified, proceed through T0022 inline provenance/body infrastructure before widening body specialization.

## Subsequent soundness qualification

- Added an explicit negative control proving `|x| { x + 1 }` remains an HOF target candidate but is not admitted to frame elimination until inline traceback provenance exists.
- Centralized `note_method_installed` at `VM::install_method_binding`; a RED test first proved the prior gap, then both the central-install and kernel-install invalidation tests passed.
- Broad `cargo test -p telos-core --lib` baseline: **689 passed, 15 failed, 3 ignored**. The failures are outside the HOF implementation surface: persistent-hash object-size sentinel; canonical Range/Option lowering; package test-attribute publication/import; physical-type attribute fixtures; incremental Universe QUERY_IMAGE parity; ADT PartialOrd witness; repeated-VM compiler-cache count; and allocation census. Treat the repository as non-green independently of HOF.
