# Structural type probes

Status: specified 2026-11-05 against commit `603cf3bd1`. **No probe has been run.**

These files specify experiments on Tuple, Record, Pack, Unit, rows and row
kinds, and on how they relate to `CallShape`, `Message<A, R>`, `data` and
reflection. Each file records the insight behind its probes, the reasoning, what
each probe tests, what the specs predict, and what each outcome would decide.

**No authority.** These probes do not change the current specifications in
`docs/specs` or settle decisions within the future proposal. A *candidate
resolution* is a proposal awaiting a decision.

## Working assessment

This answers the handoff's question from reading alone. Probes may overturn it.

- **The base algebra looks coherent.** Tuple and Pack share one lane relation in
  the code. Row and protocol rules for optional entries agree. Packs as static
  values classified by proper types are consistent with `DOM-NO-SUBKIND`.
- **The layer built on it is not yet sound or coherent as written.** Ratified
  signatures mix pack types with pack values, typed sends through rest entries
  have an unsound path, surfaces are undefined for products, and descriptors
  can't distinguish types that the subtype relation must distinguish.
- **Several claims are stronger than their support**, including total decidable
  `<:` and parametric handlers.

## Files

Ranked by consequence. Rank 1 to 6 block the "nothing unchecked" goal.

| Rank | File | Question | Seeds |
|---|---|---|---|
| 1 | [07-rest-dispatch.md](07-rest-dispatch.md) | Can a proven send reach a rest-related route of the wrong type? | new |
| 2 | [01-pack-levels.md](01-pack-levels.md) | Is a pack a type, a kind, or a value, and do the signatures agree? | 1, 2 |
| 3 | [05-product-surfaces.md](05-product-surfaces.md) | What is `T::Surface` for Tuple, Record and Pack? | new |
| 4 | [06-reification-and-descriptors.md](06-reification-and-descriptors.md) | What is `of(v)` for a product, and are descriptors faithful? | 4, 5 |
| 5 | [11-decidability.md](11-decidability.md) | Is `<:` total and decidable? | 10 |
| 6 | [02-call-shapes.md](02-call-shapes.md) | What do rest annotations mean, and does a signature round-trip? | 6, 8 |
| 7 | [03-tuple-and-pack.md](03-tuple-and-pack.md) | What is the value-level relation between Tuple and Pack? | 3 |
| 8 | [04-lane-subtyping.md](04-lane-subtyping.md) | Is `PACK-SUB` right, and what is `...` versus `Any`? | 7 |
| 9 | [12-wider-coherence.md](12-wider-coherence.md) | Parametricity, viewers, undetermined instantiation | 9, 11, 12 |
| 10 | [08-never-and-unit.md](08-never-and-unit.md) | Do the `Never` and `Unit` laws survive substitution? | new |
| 11 | [09-records-and-rows.md](09-records-and-rows.md) | Is Record order observable? What does a `**` binder classify? | new |
| 12 | [10-iteration-and-indexing.md](10-iteration-and-indexing.md) | Do static and runtime views of the lanes agree? | new |
| 13 | [13-usage-sketches.md](13-usage-sketches.md) | Do nontrivial programs hold together? | all |

## Seed findings: desk verdicts

From the handoff's seed list. Each verdict comes from reading sources, not from
running anything.

| Seed | Verdict | Where |
|---|---|---|
| 1. Pack as bound and as value type | Not a defect in itself. The real defect is mixing levels. | 01 |
| 2. `()` versus `Pack<>` | Confirmed. Three empties exist and `()` is the wrong one for `G`. | 01 |
| 3. Tuple passed as Pack, `.0` | Confirmed, and it recurs in `selectors.md`. | 03 |
| 4. No `Pack` descriptor | Confirmed, and wider: Tuple labels and tails, Record tails and intersections are also lost. | 06 |
| 5. `argumentTypes` drops labels | Confirmed. | 06 |
| 6. `Assigned` versus last positional | Confirmed. BW-062 already chose the pack. | 02 |
| 7. `PACK-SUB` unchecked | Confirmed. It is narrower than the implemented lane rule. | 04 |
| 8. Rest does not round-trip | Confirmed. | 02 |
| 9. `INT-PARAMETRIC` overclaims | Confirmed. | 12 |
| 10. `<:` decidability | Confirmed, and the bound rule is the undecidable form. | 11 |
| 11. Viewer-relative surfaces | Confirmed, and `<:` itself has no viewer. | 12 |
| 12. Undetermined instantiation | Open. A candidate rule is proposed. | 12 |

## Gates

Every probe names one gate.

| Gate | Meaning |
|---|---|
| **C** | Current language. Needs only a compiling branch. |
| **B(feature)** | Needs a buildwork feature: `reify`, `descriptors`, `selectors`, `surfaces`, `dispatch` or `interception`. Source uses ratified syntax and won't compile before then. |
| **P** | Paper. Hand-checked against spec text with no compiler. A desk result is recorded. |

## Running

```bash
cargo build -p telos-cli --bin telos -j 2
```

```bash
target/debug/telos dev check <file>
```

```bash
target/debug/telos dev run <file>
```

- Rebuild first. A stale binary refuses source with "binary built before the
  Universe edit? rebuild with cargo".
- Run both `dev check` and `dev run` where a probe says so. `dev run` may not
  enforce what `dev check` rejects, and that gap is itself a result.
- Property probes are Rust tests. Use `RUST_TEST_THREADS=2`.
- Don't run `cargo fmt`.

## Conventions

- Each fenced `telos` block is one file. A compile error stops a whole file, so
  variants are kept apart.
- Subtype questions use one template. No diagnostic means `S <: T`:

  ```telos
  class Probe { Self.check(_ s: S) -> T { s } }
  ```

- Source follows fixtures at `603cf3bd1`, but the branch is moving. If a probe
  fails to parse on syntax it isn't about, fix the spelling and keep the question.
- To record a result, replace `Result: not run` with the observed output and the
  commit it ran on.

## Citations

- A bare `name.md:line` refers to `docs/work/history/buildwork/ratified/`.
- Other paths are repo-relative.
- Line numbers are as of `603cf3bd1`, read from the worktree. Some `telos-semantic`
  files had uncommitted edits from another session at the time.

## Observed so far

Only one result exists, from a stale binary built 2026-11-04. Re-run it.

- `t.0` on a tuple fails to parse: `expected ")" before the unexpected token`,
  found `.0`. See TP-06 in [03-tuple-and-pack.md](03-tuple-and-pack.md).

## Side finding

`telos-semantic/tests/semantic/capabilities/rest_contracts.rs` lost method bodies
in `9bb74b723`. For example, `Self.test_elem(*xs: Int) { const local_xs = xs }`
became `Self.test_elem(*xs: Int) -> Unit {` with no body or closing brace. These
tests assert things the probes cite, so the probes cite them for intent only and
re-establish the behavior themselves.

A rough brace-balance scan of embedded sources in `telos-semantic/tests` and
`telos-core/tests` flags 37 sources in 9 files, 8 of them in `rest_contracts.rs`.
The scan is a heuristic. Only `rest_contracts.rs` was traced to that commit.
