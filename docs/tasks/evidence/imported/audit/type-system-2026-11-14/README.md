# Type-system probes, 2026-11-14

Atomic probes of the current Telos type system, written against `0f2815933`
on `next`. Each file in `probes/` is one package with one question; its header
states the hypothesis and expected outcome. This README and `expected.tsv`
record the observed outcomes from the latest run.

These probes test the **current** language. `docs/work/history/buildwork/ratified` is a
future proposal and is not their oracle.

## Run

```bash
cargo build -p telos-cli --bin telos -j 2
```

```bash
docs/tasks/evidence/imported/audit/type-system-2026-11-14/run.sh
```

- Runs `check`, then `compile`, then `run` per probe and prints one TSV row:
  `id, check exit, compile exit, run exit, note`. `-` means the phase was not
  reached.
- Compares with `expected.tsv` and prints `DRIFT` rows. Exit 1 on drift.
- `run.sh ID [ID..]` runs named probes. `run.sh --accept` rewrites
  `expected.tsv` from the current run; do that only after reading the drift.
- Scratch goes to `target/type-probes`. The first run after a compiler rebuild
  rebuilds the Universe artifact there (about two minutes); `check` is then
  about 3 to 5 seconds per probe.
- CLI exit codes observed: 0 success, 3 check rejection, 4 compile/artifact
  validation failure, 5 runtime error, 6 run artifact-I/O error, 70 internal
  error. The runner itself uses 1 for drift and 2 for setup failure.
- Do not use `artifacts/universe.telosc` directly: it was stale against the
  binary on 2026-11-14 (`native catalog fingerprint mismatch`).

`expected.tsv` records what the compiler **does**, not what is correct. A probe
whose observed outcome is a defect stays in `expected.tsv` until it is fixed, so
that a fix shows up as drift.

## Observed on 2026-11-14

The binary was rebuilt from the `next` worktree at `f38fb328` with the
uncommitted source changes present. `cargo build -p telos-cli --bin telos -j 2`
and `telos universe ensure` both exited 0. The build took 2m26s; Universe
ensure took 1m19s.

The probe run used `run.sh --accept`, exited 0, and rewrote `expected.tsv`.
Because `--accept` records the observations instead of comparing them, that
exit status is not a no-drift result. The check/compile/run columns below are
the exact phase exits. A dash means that the runner did not reach that phase.

| Probe | check / compile / run | Reading |
|---|---|---|
| `ctl-reject` | 3 / – / – | Rejected with `type.return.mismatch`; negative control works. |
| `ctl-run` | 0 / 0 / 0 | Non-class pipeline works; stdout is `3`. |
| `ctl-class-run` | 0 / 4 / – | Static check accepts it; artifact validation blocks compile. |
| `sub-member-of-union`, `sub-never-bottom`, `sub-param-bound` | 0 / 4 / – | Static check accepts each probe; compile is blocked before runtime evidence. |
| `sub-param-union-bound`, `sub-param-union-bound-wider` | 0 / 4 / – | Static check accepts both; compile is blocked before runtime evidence. This does not establish the subtype law. |
| `unit-to-empty-tuple`, `empty-tuple-to-unit` | 0 / 4 / – | Static check accepts both directions; compile is blocked before runtime evidence. |
| `empty-tuple-to-open-tuple`, `unit-to-open-tuple` | 3 / – / – | Both rejected with `type.return.mismatch`; spec-versus-checker question remains open. |
| `intersection-annotation` | 3 / – / – | Syntax error `syntax.unrecognized_token`; no `&` type syntax was exercised. T0500–T0515 remain marked Normative. |
| `expansive-inheritance` | 0 / 4 / – | Static check accepts it; runtime evidence and derivation trace remain open. |
| `recursive-structural-alias` | 70 / – / – | Internal compiler error `compiler.program_compile.failed`; source log reports `SuppressedDependency`. |
| `product-label-wrong-type` | 0 / 0 / 5 | Accepted through compile; runtime says `Tuple does not understand x`. |
| `product-label-unknown` | 0 / 0 / 5 | Accepted through compile; runtime says `Tuple does not understand nope`. |
| `product-label-wrong-type-in-method`, `product-label-unknown-in-method` | 0 / 4 / – | Static check accepts each; artifact validation blocks compile, so method behavior remains unobserved. |
| `override-narrows-dynamic` | 0 / 4 / – | Static check accepts it; artifact validation blocks compile, so override behavior remains unobserved. |

All 12 probes that reach compile and contain a user class fail with
`artifact.executable.invalid`: the class recipe has an invalid runtime field
layout because the canonical inheritance policy is missing for superclass
`Object` from the built-in Universe. This is a compile/artifact validation
failure, not evidence about their runtime behavior. Direct attempts named
`cls`, `ps04r`, `ps06r`, and `wc08c` report the same compile error (exit 4).
Their separately invoked `run` commands exit 6 with `artifact.io` because the
failed compile produced no artifact; those exits are not runtime probe results.

## Changes and validation in this worktree

1. `telos-semantic/src/checker/declaration_signature.rs`: a unit test passed
   `Box::new([])` to `TraitRef::new`, preventing the semantic library test
   target from compiling (E0277). It now uses `Vec::new()`. The focused
   `cargo test -p telos-semantic --lib types::relation::` run passed all 22
   selected tests.
2. `telos-core/src/modules/package_executable.rs`, `freeze_full_package`:
   validation previously lacked the artifact identity scope needed to resolve
   package-owned stable identities. The scope change replaced the prior
   `stable project requires an exact StableOwnerCatalog binding` failure on
   these class probes with the current `artifact.executable.invalid` failure
   above. Class compilation is still blocked. The CLI driver test named below
   has not been verified by these results:
   `cargo test -p telos-cli --test driver compile_check_inspect_verify_and_run_from_explicit_inputs`.

## Next steps

- Keep `expected.tsv` as the recorded behavior, not as a correctness oracle.
- Trace the common class artifact validation failure before relying on
  class-based probes for runtime conclusions.
- Trace the `<:` derivation for `expansive-inheritance` in
  `telos-semantic/src/types/relation.rs` (`check_subtype_impl`).
- Decide spec versus checker for the open-tuple pair, and whether the
  intersection spec is implemented or demoted.
- Find why product label access is accepted statically.
- `docs/spec/lang/typing/tools/validate_registry.py` crashes on a missing
  `docs/spec/lang/callables/arguments.md`; the callable specs live under
  `docs/spec/lang/callables`.
