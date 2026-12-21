# G4 W3.5 — symbolic complete-pack forwarding

Worktree feat/const-data, HEAD 2419e4ca6. Prior uncommitted changes preserved; no staging or commits.

## Implementation

- In checker/inference.rs, TupleFromPacks vs TupleFromPacks now recognizes both canonical lane pairs via W3.4 complete_pack_projection_subject. If both are pairs of the same respective subject, unify the complete-pack subjects directly. Apply the same product reconstruction to equivalence and subtype inference. Otherwise retain the original per-lane constraints. Neither lane becomes individually injective.
- In foundations/inference.rs, stable_tuple_g4_symbolic_complete_pack_forwarding verifies both relations infer the callee parameter as the caller-owned rigid complete-pack parameter and reconstruct the original Tuple type.
- In package_chain.rs, stable_tuple_g4_variadic_package adds implicit and explicit symbolic forwarding through class callables (20 exact runtime Option carrier assertions total).
- In package_chain.rs, stable_tuple_g4_forwarded_module_package_chain publishes a provider with exported firstOf and lastOf, verifies 2 RequiredSymbolic wire rows, deletes the provider source before compiling the consumer, then deletes all package sources before loading and executing the artifact chain. Consumer uses selected import firstOf(_) and qualified lookup.lastOf<***Fs>(t); verifies 6 exact carrier assertions (empty, positional, labeled, mixed and two open-bound payloads). No new runtime machinery or executable/semantic schema required. Existing declaration-owned module callable and detached installation authority already handle this profile.

## Fixture corrections

Initial cross-package test used bare name imports rather than callable selectors and failed linking (MissingRoute firstOf). Corrected to firstOf(_). Bare explicit generic module invocation lastOf<***Fs>(t) was interpreted as a type construction (type.annotation.unresolved lastOf); qualified module invocation lookup.lastOf<***Fs>(t) works. This is a fixture correction to existing syntax, not a parser or import feature implementation.

## Qualification

- Symbolic solver test 1/1.
- Inference foundation suite 68/68.
- Focused semantic G3–G5 suite 23/23.
- Class variadic package 1/1, 20 exact carrier assertions.
- Source-denied provider/consumer package chain 1/1, 6 exact carrier assertions.
- Source mandatory precise result regression 1/1; refreshed artifacts/universe.telosc.
- Full artifact-backed focused G3–G5 core suite 13/13 (38.90s), including earlier hostile mutation tests.
- cargo check -p telos-core -p telos-semantic -p telos-compiler-artifact --all-targets passes.
- git diff --check passes. Full workspace check not repeated; previous unrelated E0463 failures remain unresolved.

Logs /tmp/telos-g4w35/{forward,solver,solver-suite,sem-suite,module-chain,module-chain2,module-chain3,source,core-suite,check}.

## Remaining

W3.5 direct complete-pack forwarding is focused-qualified. Next: concatenated receiver templates with exact lane provenance, fixed-prefix/suffix substitution and open-bound representability; do not infer arbitrary pack partitions or admit arbitrary projections. Dependent static integer key producer authority, typed Symbol get, raising lookup, Range slicing, dependent getters and general control-flow/GC/release qualification remain outstanding. Dedicated variadic/cross-package hostile mutations still needed. Whole G4 not certified.
