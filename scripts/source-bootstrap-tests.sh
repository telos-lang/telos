#!/usr/bin/env bash
# Tests that deliberately build the canonical Universe or reuse a process-wide
# canonical image. They run through Cargo's in-process harness so one binary
# shares OnceLock caches instead of rebuilding them once per nextest process.
#
# Core tests outside this lane bootstrap Universe from the committed artifacts/universe.telosc
# (see phalcom-core/src/modules/universe_artifact_store.rs), so it is cheap to
# run one test per process under nextest. These tests exercise the source build
# itself, which costs minutes per process; they run in a separate lane through
# libtest, which pays that build once per test binary.
#
# Source this file. It defines:
#   SOURCE_BOOTSTRAP_NEXTEST_EXCLUDE  nextest filterset excluding the lane
#   run_source_bootstrap_tests        runs the lane with `cargo test`
#
# Keep the lists below in sync when adding a test that calls
# `canonical_universe_program()` or `VM::new_from_source()`.

# phalcom-core library unit tests (libtest name filters).
SOURCE_BOOTSTRAP_LIB_FILTERS=(
  "modules::canonical_universe::tests::"
  "modules::canonical_artifact::temporary_loaded_publication_allocation_census::"
  "modules::compile::tests::canonical_range_lower_option_closes_number_at_is_none_call_edge"
  "native::install::tests::installed_native_methods_preserve_descriptor_signatures"
  "vm::bootstrap::tests::canonical_linked_prefix_matches_runtime_materialization"
  "vm::bootstrap::tests::repeated_full_vms_reuse_global_compiler_work"
)

# phalcom-core `core` integration binary (libtest name filters).
SOURCE_BOOTSTRAP_CORE_FILTERS=(
  "modules_canonical_artifact::"
  "modules_executable_serialization::"
  "modules_package_acceptance::"
  "modules_package_chain::"
  "modules_plan_parity::"
  "modules_universe_artifact_store::"
)

# Whole phalcom-core integration binaries that exercise the source build.
SOURCE_BOOTSTRAP_BINARIES=(
  "canonical-bootstrap-stack"
  "artifact-allocation"
)

_source_bootstrap_nextest_expr() {
  local terms=() filter binary
  for filter in "${SOURCE_BOOTSTRAP_LIB_FILTERS[@]}"; do
    terms+=("(package(phalcom-core) & kind(lib) & test(~${filter}))")
  done
  for filter in "${SOURCE_BOOTSTRAP_CORE_FILTERS[@]}"; do
    terms+=("(package(phalcom-core) & binary(core) & test(~${filter}))")
  done
  for binary in "${SOURCE_BOOTSTRAP_BINARIES[@]}"; do
    terms+=("(package(phalcom-core) & binary(${binary}))")
  done
  # Semantic unit tests repeatedly consume canonical_universe_formal_image();
  # nextest's one-process-per-test model rebuilds it for every test.
  terms+=("(package(phalcom-semantic) & kind(lib))")
  local IFS='|'
  printf 'not (%s)' "${terms[*]}"
}

SOURCE_BOOTSTRAP_NEXTEST_EXCLUDE="$(_source_bootstrap_nextest_expr)"

run_source_bootstrap_tests() {
  # These tests inspect process-global bootstrap counters and allocation
  # ledgers. Parallel libtest workers can observe each other's work and make
  # those assertions nondeterministic; source build cost is already shared by
  # this single test process, so run each binary serially.
  RUST_TEST_THREADS=1 cargo test -p phalcom-core --lib -- "${SOURCE_BOOTSTRAP_LIB_FILTERS[@]}" || return 1
  cargo test -p phalcom-semantic --lib || return 1
  RUST_TEST_THREADS=1 cargo test -p phalcom-core --test core -- "${SOURCE_BOOTSTRAP_CORE_FILTERS[@]}" || return 1
  local binary
  for binary in "${SOURCE_BOOTSTRAP_BINARIES[@]}"; do
    RUST_TEST_THREADS=1 cargo test -p phalcom-core --test "$binary" || return 1
  done
}
