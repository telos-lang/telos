# Core test architecture

The core crate exposes focused integration targets: `core` and
`language-corpus`.

`tests/core/` groups compiler, runtime, and semantic-responsibility tests.
The broad source-language golden corpus lives in `tests/language_corpus/` and
runs through the production compiler API with one fresh VM and output sink per
fixture. Process-boundary behavior—status codes, path errors, and diagnostic
rendering—belongs to `telos dev` and is tested by `telos-cli`'s `dev` target.

The path boundary is architectural, not a Cargo-package boundary:
`telos-semantic` asserts formal identities and match proofs; compiler tests
assert executable projection; VM tests assert runtime behavior and ownership.

Use focused commands during migration. Paths in `TELOS_CORPUS_CASE` are
relative to `tests/fixtures/language/`. A slash selects a path or a subject
with a component boundary. Bare values retain comma-separated stem matching.

```sh
# Avoid refreshing the repository's shared Universe artifact during focused runs.
export TELOS_UNIVERSE_ARTIFACT=''
# The class corpus can exceed the default test-thread stack.
export RUST_MIN_STACK=33554432

# One exact driver. Unknown paths fail.
TELOS_CORPUS_SINGLE=1 TELOS_CORPUS_CASE=tuples/access/lookup.telos \
  cargo test -p telos-core --test language-corpus corpus::run_selected_case -- --exact --nocapture

# One subject, or only tuple rejections and runtime failures
TELOS_CORPUS_CASE=tuples/access cargo test -p telos-core --test language-corpus tuples::tuple_cases_in_both_product_modes -- --exact --nocapture
TELOS_CORPUS_CASE=tuples/negative cargo test -p telos-core --test language-corpus tuples::tuple_cases_in_both_product_modes -- --exact --nocapture

# One product mode
TELOS_CORPUS_MODE=disabled cargo test -p telos-core --test language-corpus tuples::tuple_cases_in_both_product_modes -- --exact --nocapture

# Inventory and full suite
cargo test -p telos-core --test language-corpus corpus::corpus_inventory -- --exact
cargo test -p telos-core --test language-corpus -- --test-threads=1
```

A subject selector must be paired with its owning Cargo test. The exact-driver
test checks the path independently. Product modes control bytecode compilation
when the VM materializes source. Parse and semantic rejections do not reach
that stage.

To use a separately built, current Universe artifact, set
`TELOS_UNIVERSE_ARTIFACT` to its absolute path and
`TELOS_UNIVERSE_ARTIFACT_STRICT=1`. Strict mode rejects a stale artifact.

Shared helpers should stay small and domain-neutral. ADT-specific helpers belong
under the language test tree; they must not become a second semantic authority.

## VM bootstrap tiers

Choose lowest tier whose runtime contract contains behavior under test:

| Helper | Provides | Use for |
|---|---|---|
| `kernel_vm()` | Heap, object model, no native or source Universe state | Product/heap-only invariants |
| `native_vm()` | Kernel plus registered native primitives, no source-authored Universe state | Direct native and floor-runtime contracts |
| `universe_vm()` | Full shipping `VM::new()` bootstrap | Source-installed methods, ADTs, generic/runtime language behavior |

Source-language helpers such as `run_inline` and `compile_inline` remain full
Universe helpers by default. Do not lower a test whose assertion depends on
source-installed methods or semantic roots.

`language-corpus` compiles fixtures before creating their VM. Successful cases
capture `System.print` and raw system writes in a VM-owned sink; negative cases
retain structured compile/runtime errors and assert their diagnostic text
without emulating CLI exit codes.
