# HOF-R005 — Rust closure and iterator specialization

State: initial source and executable checkpoint. Source pinned to [af3d95584dbddcae597890340995509a7fb47a50](https://github.com/rust-lang/rust/tree/af3d95584dbddcae597890340995509a7fb47a50), matching local rustc 1.99.0-nightly (2026-07-09), host aarch64-apple-darwin, LLVM 22.1.8. Accessed 2026-12-08. Upstream dual license [MIT](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/LICENSE-MIT) / [Apache-2.0](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/LICENSE-APACHE); attribution retained. Explanatory algorithms are original pseudocode, not copied implementations.

Source cache under .artifacts/upstream-source/rust, 14 implementation/interface files, 16,591 lines. Not every line has been audited. No compiler builds or installations. Available space at start ~3.5 GiB; used small direct file downloads and rustc only.

## Mechanism

Rust's lazy Iterator combinators are concrete generic values; a Map stores its source iterator and mapper value, Filter stores source and predicate. No intermediate collection is implied. Iterator reduction methods compose callbacks inward until the original source performs the traversal. Closure identity is encoded by a unique compiler type, captures by fields, and invocation by Fn traits. Monomorphization supplies concrete instances; MIR/backend optimization may eliminate adapter objects and callbacks, while dynamic trait object calls can remain even when traversal is already fused.

| Dossier | Key mechanism |
|---|---|
| [capture inference](closure-capture-inference.md) | place-based minimum captures |
| [representation](closure-representation.md) | closure aggregate MIR and call traits |
| [monomorphization](monomorphization.md) | reachable instance graph, deduplication |
| [adapters](iterator-adapters.md) | generic composition, lazy semantics |
| [fold/try_fold](fold-and-try-fold.md) | consumer composition and short circuit |
| [specialization](iterator-specialization.md) | source-specific loops and compiler interaction |
| [code generation](optimized-code-generation.md) | matching-version MIR/LLVM/ARM64 probe |

[Experiment](../../05-experiments/HOF-E007-filter-map-fold/rust-iterator-probe.md), [fixture](../../fixtures/collections/hof_rust_iterator_probe.rs).

## Telos decision implications

Research a generalized known-callback specialization mechanism separately from legal collection fusion. Rust does not need an eager-map deforestation pass to get this result: iteration is lazy by contract, so callback interleaving and early exit are already observable semantics. Telos must first establish its own collection and block contracts, then compare a reusable consumer-passing library architecture against explicit pipeline IR. Reuse T0070, T0022 and T0047 where applicable, and IASR for accumulator/state products. Do not make generic monomorphization a requirement without evaluating artifact and incremental compilation costs.

Outstanding: precise trait selection and instance resolution, closure layout implementation, drop glue/unwind and iterator resumability details, nested zip/flat_map, collect/in-place collect, cross-crate codegen, actual Telos collection semantic audit, isolated pass attribution and runtime measurement.
