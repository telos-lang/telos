# Executable implementation-specification reference

This is a standalone Rust reference for the pure geometry/shape algorithms
in implementation specifications 01–03 and 06. It is not linked into Telos
and not an alternate production type checker. It deliberately has no
TypeStore, inference variables, compiler queries, VM objects, ABI, GC or
artifact authority. Those integration sketches are in the numbered Markdown
documents. Production code must consume the existing canonical authority
and budget/diagnostic infrastructure.

## Files

- shape_kernels.rs: normalized inhabited shape model with opaque payload IDs,
  candidate origins/presence/common slot, integer and Symbol lookup, union
  aggregation, ordered label-prefix admission, prefix-safe bound accumulation,
  checked u32 root/view ranges, and a bounded integral range policy reference.
- bigint_range.rs: exact num_bigint::BigInt index classification and integral
  bounds/affine range policy, including arbitrary-precision endpoints.
- lib.rs, Cargo.toml, Cargo.lock: isolated optional reference crate, not a
  member of the Telos Cargo workspace. Direct num-bigint dependency 0.4.8
  matches Telos's inspected Cargo.lock. The reference has its own transitive
  dependency lock; no production Cargo files changed.

## Run the standard-library-only kernel

From impl-spec/:

~~~bash
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
rustc --edition 2024 --test code/shape_kernels.rs -o "$d/shape-kernels"
"$d/shape-kernels"
~~~

## Run exact BigInt extension and all kernel tests

From impl-spec/ (Bash; cached crates required for offline execution):

~~~bash
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
CARGO_TARGET_DIR="$d" RUSTC_WRAPPER= CARGO_INCREMENTAL=0 \
  cargo test --offline --locked --manifest-path code/Cargo.toml
~~~

Temporary target directories avoid filling or disturbing production targets.
No production compiler or VM is built. The independent Python algebra
oracle remains scripts/verify_tuple_shape_calculus.py relative to the plan
root; neither reference implementation replaces it.

## Verification

Seven std-only Rust test functions and nine complete Rust test functions
(including the BigInt extension) passed again at the targeted reconciliation.
The integer test covers 1,152 shape/key cases, comparing candidate origins,
presence and slot against concrete length witnesses. The integral range
test covers 7,200 shape/range inputs, compares deterministic policy against
independently enumerated small cardinalities and checks concrete selected
origins. The BigInt grid repeats those 7,200 inputs to check parity with
the bounded arithmetic reference; these are not independent additional
semantic cases. It also checks +/- 10^100 and i64 minimum without narrowing.
The nested view matrix checks all two-level slices of roots with positional
and labeled lengths 0–4, comparing ultimate-root indices with direct
contiguous slices. Additional tests cover equal payload/different origin,
union common slot, unit alternatives, symbol lookup and ordered prefix
admission, capacity overflow and prefix widening.

The full Rust reference assumes normalized inhabited input and abstract
unbounded nonempty-capable tails. It does not prove generic nominal
subtyping, Symbol encoding, finite machine cardinality semantics, Float
conversion, runtime Option ABI, actual compiler typing, query budgets,
effects, reflection, source-free authority or allocation performance.
The std-only Range uses i64 endpoints/i128 arithmetic; the BigInt extension
covers exact integral endpoints, still not arbitrary Telos Number values.
No benchmark conclusion follows from these tests.
