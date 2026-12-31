# Reproducing the semantic audit

[Findings](../README.md) · [Rust engine](../rust-relations.md) · [Package](../self-hosted.md)

Ran on 2026-12-29 UTC in the consolidation candidate worktree on
`candidate/foundational-consolidation-20261216`. HEAD was
`201284b75064508405a0c8715d63218a615f0d39`. The checkout already contained
staged, unstaged and untracked work, including semantic changes. Checking out
that commit alone will not reproduce these inputs.

[Source digests](inputs.txt) cover the indicated trees before and after the
build. Both reads agreed. Each row gives SHA-256, file count and root.
Sort the files under the root by path, taking regular files ending in
`.rs`, `.telos` or `.md`. For each one feed the relative POSIX path in
UTF-8, a zero byte and the 32 raw bytes of the file's SHA-256 into a single
SHA-256 accumulator. [Binary digests](binaries.txt) identify the actual
artifacts. These lists describe this run, with no claim of hermeticity or
bitwise reproducibility of compiler output.

## Build and Rust probes

Run from the repository root on a machine with the locked dependencies
and pinned Rust toolchain available. The run used aarch64-apple-darwin,
`nightly-2026-07-10`, rustc 1.99.0-nightly (af3d95584 2026-07-09).
The first isolated build ran out of disk space. Retrying the same command
after space became available succeeded. The Apple linker warned about
compact unwind offsets for a large `__eh_frame` section.

```sh
e=docs/workflow/plans/semantic-audit/evidence
work=$(mktemp -d /tmp/telos-semantic-audit.XXXXXXXX)
fresh="$work/fresh"
mkdir -p "$fresh"
env CARGO_TARGET_DIR="$work/target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --locked --offline -j 2 \
  -p archon --bin archon -p telos-cli --bin telos
bin="$work/target/debug"
deps="$bin/deps"
rlib=$(find "$deps" -name 'libtelos_semantic-*.rlib' -print -quit)
for stem in relations rows inference; do
  rustc --edition 2024 -C debuginfo=0 -C strip=debuginfo -L dependency="$deps" \
    --extern telos_semantic="$rlib" "$e/$stem.rs" -o "$work/$stem" &&
    "$work/$stem" > "$fresh/$stem.txt" &&
    diff -u "$e/$stem.txt" "$fresh/$stem.txt" || break
done
```

All three exited 0 and reproduced the exploratory outputs byte for byte.
These programs report answers, including wrong answers. Exit 0 means the
observation completed. Compare the decisions with the independent oracles
in the findings. Raw IDs are local to a run.

| Probe | Output | What it measures |
|---|---|---|
| [relations.rs](relations.rs) | [relations.txt](relations.txt) | Closed denotations, equality, hash, one cache hit and budget exhaustion |
| [rows.rs](rows.rs) | [rows.txt](rows.txt) | Singleton keys, lookup, checked Record compatibility and required Never |
| [inference.rs](inference.rs) | [inference.txt](inference.txt) | Constraint permutations on Rust's inference API |

## Telos programs

Keep the same working directory and shell variables. The first invocation
builds a Universe artifact from live source in the empty scratch directory.
It prints a refresh notice on stderr. The rest reuse that artifact.

```sh
run_audit_source() {
  env RUST_MIN_STACK=33554432 TELOS_UNIVERSE_SOURCE=live \
    TELOS_UNIVERSE_STATE="$fresh/state" TELOS_UNIVERSE_ARTIFACT="$fresh/universe.telosc" \
    "$bin/telos" --plain dev run "$1"
}
for stem in runtime products constant keys id reified; do
  run_audit_source "$e/$stem.telos" > "$fresh/$stem.txt" &&
    diff -u "$e/$stem.txt" "$fresh/$stem.txt" || break
done
python3 "$e/isolate.py" > "$fresh/isolated.telos"
run_audit_source "$fresh/isolated.telos" > "$fresh/isolated.txt" &&
  diff -u "$e/isolated.txt" "$fresh/isolated.txt"
python3 "$e/isolate.py" --engine > "$fresh/engine.telos"
run_audit_source "$fresh/engine.telos" > "$fresh/engine.txt" &&
  diff -u "$e/engine.txt" "$fresh/engine.txt"
```

All eight exited 0. The constant probe prints
values computed by type definitions and const declarations. The runtime
probe constructs the union and intersection with type values in the program.

| Probe | Output | Boundary |
|---|---|---|
| [runtime.telos](runtime.telos) | [runtime.txt](runtime.txt) | Equality, hashing and subtype reflection |
| [products.telos](products.telos) | [products.txt](products.txt) | Required Record, optional Record and Tuple |
| [constant.telos](constant.telos) | [constant.txt](constant.txt) | Static meet projections, equality and hashes |
| [keys.telos](keys.telos) | [keys.txt](keys.txt) | Key lookup and replacement in IndexedDict |
| [id.telos](id.telos) | [id.txt](id.txt) | Passing integers to parameters with closed type applications |
| [reified.telos](reified.telos) | [reified.txt](reified.txt) | Equality and inclusion for reified type applications |
| [isolate.py](isolate.py) | [isolated.txt](isolated.txt) | Package solver, type store and overload resolver in one module |
| [Engine extension](engine.telos) | [engine.txt](engine.txt) | Real relation evaluator, proof sharing, invalidation and lexical reuse |

The isolated probe extracts declarations by textual boundaries and reuses
the driver in [package.telos](package.telos). It replaces the session and
unneeded supporting types. The session proves identity, bottom and top,
refutes `Any <: Never` and `Any <: Atom`, blocks the rest and throws on
conformance. No other relation is assumed. This run cannot qualify imports,
declaration indexing, session caches, proof construction or real dispatch.

With `--engine`, the extractor brings in the relation authority and evaluator,
relation proof store, query runtime, constraint data and assumption lookup,
plus the actual cache key and two environment-aware session methods.
The surrounding session is a fixture. It supplies an empty declaration
index, no hierarchy, a 512-step budget and no tracing. It throws on
conformance. The [extra statements](engine.telos) follow the solver driver.
Only the generated file is runnable. The first 19 lines match the smaller
run. Neither probe changes the package tree.

### Diagnostics from standalone programs

The following four invocations each exited 65. Run independently of the
success cases. The saved diagnostics omit the scratch path before each
filename. Compare the error code, operands and source range.

```sh
for stem in reduce normalize project id_wrong; do
  cp "$e/$stem.telos" "$fresh/"
  run_audit_source "$fresh/$stem.telos" > "$fresh/$stem.log" 2>&1
  echo "$stem exit=$?"
done
```

| Probe | Diagnostics | Purpose |
|---|---|---|
| [reduce.telos](reduce.telos) | [reduce.txt](reduce.txt) | Minimal identity return rejection |
| [normalize.telos](normalize.telos) | [normalize.txt](normalize.txt) | Compare identity, projection, meet and an ordinary parameter |
| [project.telos](project.telos) | [project.txt](project.txt) | Named meet application at the return and argument boundary |
| [id_wrong.telos](id_wrong.telos) | [id_wrong.txt](id_wrong.txt) | Negative control with four String arguments |

## Full library and consumer

The two commands below use ordinary package sources and manifests outside
the checkout. They share the fresh Universe. No solver, parser or session
definition is replaced. Run the commands independently so a nonzero exit
from the first does not skip the second.

```sh
for p in telos-parser telos-semantic; do
  mkdir -p "$fresh/$p"
  cp "packages/$p/Archon.toml" "$fresh/$p/"
  cp -R "packages/$p/src" "$fresh/$p/"
done
sed 's@artifacts/universe.telosc@universe.telosc@' toolchain.toml > "$fresh/toolchain.toml"
mkdir -p "$fresh/probe/src"
touch "$fresh/probe/src/.telos"
cp "$e/consumer.toml" "$fresh/probe/Archon.toml"
cp "$e/package.telos" "$fresh/probe/src/main.telos"
env RUST_MIN_STACK=33554432 "$bin/archon" run --plain --offline --toolchain "$fresh" \
  --target-dir "$fresh/build" --manifest-path "$fresh/probe/Archon.toml"
env RUST_MIN_STACK=33554432 "$bin/archon" check --plain --offline --toolchain "$fresh" \
  --target-dir "$fresh/check" --manifest-path "$fresh/telos-semantic/Archon.toml"
```

The consumer run and the direct library check both exited 65 during semantic
analysis of the library. The two diagnostic streams compared byte for byte
equal. The [shared receipt](package.txt) omits only the scratch directory
prefix in source paths.
The [manifest](consumer.toml) and driver remain available for a future run
that reaches the consumer. The driver itself has yet to pass package checking.
