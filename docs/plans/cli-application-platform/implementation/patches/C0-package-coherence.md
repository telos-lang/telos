# C0 — package coherence, executable tests, and semantic-budget stability

## Objective

Make packages/cli truthful and executable before any runtime integration: the manifest names real source, public imports resolve, check passes, runtime tests execute, and ordinary semantic-analysis budgets are sufficient.

## Current evidence

At 3f210ffd76401c35e1b8e3635461a210cabba6e1:

- Archon.toml declares tests/runtime/src;
- test files are physically under packages/cli/tests;
- decoder.telos declares overloaded decode functions;
- builder.telos imports decode2...decode8;
- remote scanner.telos still contains one large scan function.

## Files

~~~text
packages/cli/Archon.toml
packages/cli/src/.telos
packages/cli/src/decoder.telos
packages/cli/src/builder.telos
packages/cli/src/scanner.telos
packages/cli/tests/*
packages/cli/docs/status.md
packages/cli/README.md
~~~

## Step 1 — reconcile the test world

The authoritative package-model specification states that a tests development world defaults to path = "tests". Because this package's checked-in test root is already packages/cli/tests, the exact preferred repair is to remove the stale path override:

~~~toml
[tests]
namespace = "cli_tests"
~~~

Keeping an explicit path = "tests" is semantically equivalent but redundant.

Do not move the test tree to tests/runtime/src: the manifest path is the stale side of the mismatch. Verify tests/.telos and tests/main.telos still establish cli_tests.main, then let Archon resolve the development world from the default tests root.

## Step 2 — normalize the decoder API

First compile a minimal import probe if necessary to establish whether overloaded import syntax is supported exactly as the package root uses it.

Recommended public API: keep one overloaded decode family because decoder.telos already defines it and the root export already points at decode(...).

Then change builder.telos to import decode(...) and replace decode2(...), decode3(...), through decode8(...) with decode(...). Update tests and docs to match.

If compiler evidence proves the overloaded import/call surface is not viable, rename the implementations themselves to decode2...decode8 and make root exports/tests/docs consistently numbered.

Do not leave aliases/wrappers for both shapes unless there is a compatibility requirement with evidence.

## Step 3 — run package check before structural refactoring

~~~sh
target/release/archon check   --toolchain .   --manifest-path packages/cli/Archon.toml   --offline
~~~

If it passes, record it and do not split scanner solely for aesthetics.

If it fails with semantic budget exhaustion tied to scanner.scan, perform Step 4.

## Step 4 — split scanner only when budget evidence requires it

Recommended structure:

~~~text
scan
  -> scanLongOption
  -> scanShortOptions
  -> scanPositional
  -> addOption
~~~

Use explicit returned cursor/state:

~~~text
index
positionalIndex
optionsEnabled
~~~

Rules:

- one outer argv loop remains authoritative;
- helper return values make token consumption explicit;
- value options consuming the next token advance index exactly once;
- rest positional consumes all remaining tokens;
- -- only disables option recognition;
- help/version semantics remain unchanged;
- addOption remains the duplicate/value-mode gate.

Do not raise global semantic budgets as the first fix for one oversized library callable.

## Step 5 — execute the runtime target

~~~sh
target/release/archon test   --toolchain .   --manifest-path packages/cli/Archon.toml   --offline
~~~

Record selected target, pass/fail count, first failure, and whether tests truly executed rather than merely checked.

## Step 6 — update package status docs

packages/cli/docs/status.md currently describes static-only verification. Replace that statement with exact executed evidence once available.

## Required behavior coverage

Preserve or add tests for long/equals options, short/attached values, clusters, duplicate scalar options, repeated/count flags, -- termination, all positional modes, invalid values, constraints, help/version, subcommands, decoder arities, and snapshot ownership.

## Forbidden shortcuts

- Rust scanner implementation;
- global semantic-budget increase as first response;
- stale test path left because check does not touch tests;
- two undocumented decoder APIs.

## Exit criteria

~~~text
archon check packages/cli   PASS
archon test packages/cli    PASS
decoder API                  coherent
test path                    exists
semantic budget              not exhausted
status docs                  updated with evidence
~~~


## C0 revision clarification — decoder API direction

The earlier source mismatch is no longer treated as a 50/50 naming choice. `packages/cli/src/.telos` already imports and exports `decode(...)`, while `decoder.telos` defines the overloaded family. That is strong evidence that overloaded `decode` is the intended public API.

Perform this repair first:

~~~telos
// packages/cli/src/builder.telos
from .decoder import Decoder, constantDecoder, decode(...)
~~~

Replace `decode2(...)` through `decode8(...)` with `decode(...)`. Update `decoder_test.telos` and sweep README/docs for numbered helper claims. Only reverse direction if an executed compiler check proves that the existing overload import/export surface cannot resolve; preserve that diagnostic as evidence.

## Exact first-diff inventory

~~~text
packages/cli/Archon.toml
  remove stale: path = "tests/runtime/src"
  rely on the specified default tests root (or explicitly use path = "tests")

packages/cli/src/builder.telos
  decode2...decode8 imports/calls -> decode(...)

packages/cli/tests/decoder_test.telos
  numbered import/call -> overloaded decode(...)

packages/cli README/docs
  describe the API that actually compiles

packages/cli/src/scanner.telos
  edit only if semantic-budget evidence requires decomposition
~~~

Verification order is manifest repair -> `archon check` -> budget refactor only if required -> `archon test` -> final `archon check` -> update status with exact HEAD/output.
