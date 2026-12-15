# Stable Tuples continuation — 2026-12-15

**Disposition: Phase 5 incomplete; G8 blocked.** Diagnostic evidence, not an acceptance manifest.

Worktree: const-data; branch: feat/stable-tuples-closure; HEAD: 50f88bba8e49f0de6a3c2b875eaa6145cbc5a576. Dirty source state; no new commit made. Existing unrelated edits retained.

## Implemented and exercised

- Retain canonical storage identity of direct module initializer constants in final semantic analysis; admit authenticated reduced negative/exact keys without requiring redundant established ordinary type evidence.
- Preserve the isolated type store for expectation results; resolve associated members through the snapshot's published surface and declaration products.
- Enable runtime type expectations using independent metadata and a detached registry for canonical equality, rather than skipping them.
- Reify immediate Unit as the canonical Unit special form.
- Sweep all fixtures, collecting failures without suppressing purported baseline failures.
- Align release validator with the normative JSON Schema; validate digests, references, mandatory obligations and prerequisite envelopes. Eleven synthetic validator tests pass. No production release manifest issued.
- Replace nonexistent physical test filter in CI with named existing focused G7 tests and nonzero-test checks. CI coverage remains partial, not a completed P01–P13 matrix.

## Qualification

Command (debug, configured cache, serial cargo):
```sh
env -u CARGO_INCREMENTAL RUSTFLAGS='' TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1 RUST_MIN_STACK=33554432 cargo test -p telos-core --test stable-tuples-corpus -- --nocapture
```

Final: two inventory tests passed; functional corpus failed (exit 101). Across 38 fixtures, 14 negative semantic compilations and 48 runtime-mode executions yielded 40 passes and 22 failures. All 11 failing positive fixtures fail in both modes. See corpus-results.txt and 07-final-corpus.log. Earlier runs are retained; their differing observation coverage must not be confused with a matched comparison.

The extreme-coordinate fixture now passes both modes. Unit and type-reflection fixtures pass with runtime observations enabled. The type-member/generic fixture advances past semantic expectation verification but fails at firstOf/value.at runtime binding merge.

Migration --check: 38 fixtures, 509 directives, zero drift. Typing registry: 408 laws, zero dangling references. TDR links: pass. Release validator: 11/11 synthetic tests pass. git diff --check: pass.

## Remaining blockers

1. Investigate runtime binding merge conflicts in tuple-escape-and-forwarding, tuple-value-identity and tuple-type-members-and-generics. Do not silently ignore or assert baseline provenance without independent comparison.
2. Key-authority: static Range expression, callable-reference erasure compatibility and explicit static generic call resolution.
3. Lookup: dynamic indexing Element normalization. Option-results and union receivers: return-type mismatches. Rest-capture: Dynamic expression result. Static-evaluation: cross-package const eligibility of positionals/labeled. Variadic-lanes: unresolved lane references and inference conflict.
4. Widened value exact runtime identity: expected (Int, ready: Bool), actual payload type True; reconcile with canonical Boolean case identity, not by weakening the oracle.
5. Complete observer contract (typed error classification, attempt/occurrence accounting, remaining namespaces and non-vacuity controls), full differential-oracle execution, artifact and broad suites. The existing inventory tests do not establish differential qualification.
6. Finish Phase 6: AST boxing/Miri, complete physical witness matrix and controls, performance/complexity/GC benchmarks, four-lane CI, normative reconciliation, refreshed Universe and final quality gates, G0–G8 evidence. No signed G8 manifest exists.
7. Disk capacity is critically exhausted (under 200 MiB at final run); no further builds started. No cache or worktree cleanup performed.

These logs record observations on a dirty source state and do not provide the full snapshot/provenance envelope required by spec 43.
