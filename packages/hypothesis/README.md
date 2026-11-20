# Hypothesis for Telos

Hypothesis checks typed properties through the Telos test infrastructure.
Strategies draw values from concrete `ChoiceProvider` implementations.
Failing generated examples retain an immutable record of their choices and
structural regions for replay and shrinking.

## Run the package tests

From the repository root, using the repository toolchain:

```sh
ARCHON_TOOLCHAIN=. target/debug/archon test --manifest-path packages/hypothesis/Archon.toml
```

[The runtime entry](tests/runtime/src/main.telos) lists every active fixture
suite. `scripts/run_runtime_tests.py` only inspects quarantined compiler or runtime
probes placed under `tests/runtime/src/blocked/`; that directory is currently
empty because no blockers are open.

## Kernel

`Property.check` tries deterministic edge examples before taking fresh
examples from the supplied factory. The lower-level `SearchEngine` can run
fresh-only searches or accept explicit and edge tapes. A failing explicit
example retains its value, tape, ordinal, and failure origin.

The shrinker first tries optional-payload and list-element deletion, then
primitive simplification. It replays each edited tape through the strategy
and accepts it when the failure origin matches and the resulting example has
lower complexity. The final example undergoes two verification replays.

- [Current API](docs/public-api.md)
- [Strategies](docs/strategies.md)
- [Shrinking](docs/shrinking.md)
- [Testing verification record](../../docs/spec/next/testing/verification.md)

Prior releases and their verifiers are kept in `archive/legacy-0.1.0/`.
