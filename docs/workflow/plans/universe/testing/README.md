# Universe tests

**Plan proposed** · Implementation `NOT_STARTED` · Verification `UNVERIFIED`

Universe owns the behavior of `Option.map`. The language owns exhaustiveness
checking for `Some` and `None`. The VM owns the immediate representation of
`None`. The same source expression can exercise all three. Assign each
assertion to the layer that can explain why it must hold.

The goal is to run **the tests of the working Universe from its own manifest**.
One Archon selection should find the package's callable suites and independent
TelosDoc tests. A developer can run one case by ID, reproduce a failing
property, or measure a benchmark explicitly. An ordinary Universe image contains
the testing API. It carries no dependency on its own tests or their generators.

## Where to start

1. [Baseline](baseline.md) records the current test world, the missing import,
   the builtin package build problem and the two existing expectation paths.
2. [Execution design](execution.md) assigns discovery, compilation, observation
   and reporting to their existing owners. It defines the one-image rule.
3. [Authoring guide](authoring.md) shows the intended Telos forms, including
   how to test the assertion library itself without `Check`.
4. [Migration decisions](migration.md) map the old cases to the new suites.
   The [language corpus](corpus.csv), [Rust tests](rust.csv) and
   [current package tests](existing.csv) are reviewable inventories.
5. [Coverage by declaration](coverage.md) uses a [source index](declarations.csv)
   to identify families missing from those inventories and gives an example,
   property or boundary for each area.
6. [Implementation order](implementation.md) separates the first usable
   package target from later runner work and family migrations.
   [Verification](verification.md) gives commands, failure controls and the
   evidence required before retiring an old case.

## Proposed transfer

| Inventory | Move to Universe | Split between owners | Retain or account for separately |
|---|---:|---:|---|
| 980 core Telos sources | 231 drivers | 84 drivers | 662 core drivers, 2 pending cases and 1 helper |
| 559 Rust tests in the selected files | 82 wrappers | 48 tests | 344 core checks, 76 independent probes with public counterparts, 8 numerics clients and 1 unresolved hash law |

The existing package has 83 outer tests plus two skipped sample methods.
Replace the 427 uses of `Check.require` in place. Preserve every check on
the public API and every intentionally triggered failure. The inventory
counts source declarations. Only the compiler catalog and execution results
can establish that the runner found and exercised them.

## Ownership decisions

| If the assertion concerns | Permanent home |
|---|---|
| Public behavior of a Universe type, member, constructor, module function, exported protocol or standard implementation | `packages/universe/tests/testing/<target>/` |
| A library-specific rejection, checked result type, static value, runtime class, output or uncaught error | An independent `@!test` in that target, or a selected callable with an attached observation where supported |
| Grammar, evaluation order, lowering, dispatch, control flow, patterns or literal semantics with a builtin as the example | The language corpus in `telos-core` and the owning parser or semantic regressions |
| Proof identity, inference variables, incremental parity or diagnostic internals | `telos-semantic` or the corresponding frontend owner |
| VM storage, rooting, GC, scheduler, native ABI, bootstrap, instruction shape or source-free linkage | Focused Rust tests in `telos-core` and artifact crates |
| Target selection, replay, discovery, host protocol and process failure | Archon integration tests |
| Behavior of a separately declared package, such as Hypothesis strategies | That package's tests |

Use the specification that defines the behavior. A native implementation
does not transfer a public method's contract to Rust. A Telos spelling does
not transfer a language rule to Universe. Split mixed tests at the assertion
boundary. Keep an independent reference calculation or forced-GC check in
Rust whenever the public API cannot establish the same fact.

## First implementation result

Run the existing `assertions` target against a freshly built, isolated builtin
image. List both assertion modules, observe all 12 outer tests, and prove that
a deliberately wrong assertion fails with its structured operands. Then
exercise `Option` through a callable, a property, a standalone example, a
separately selected benchmark and a TelosDoc module. The first retirement is
one paired Option case after both paths agree. No bulk deletion follows from
the success of that pilot.

This directory is a planning workspace. It changes no language rule, package
source, runner, ticket status or test result. The linked
[specification index](../../../../spec/README.md) governs language behavior.
The [testing architecture](../../../../spec/arch/testing/README.md) describes
implemented slices. The [expectations proposal](../../tooling/expectations/spec/00-overview-and-authority.md)
and [testing proposals](../../../../spec/next/testing/README.md) supply design
input where implementation remains open. Update their owners when a contract
is accepted. The inventories here never drive test discovery.
