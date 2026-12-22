#!/usr/bin/env bash
# Focused test entry point for the consolidated Cargo targets.
#
# Usage:
#   scripts/test.sh ast [cargo test args...]
#   scripts/test.sh core [cargo test args...]
#   scripts/test.sh core-integration [cargo test args...]
#   scripts/test.sh dispatch [cargo test args...]
#   scripts/test.sh dispatch-cert [cargo test args...]
#   scripts/test.sh lang [label] [-- cargo test args...]
#   scripts/test.sh invariants [cargo test args...]
#   scripts/test.sh lsp [cargo test args...]
#   scripts/test.sh repl [cargo test args...]
#   scripts/test.sh workspace
#   scripts/test.sh full

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

usage() {
  cat <<'USAGE'
Usage: scripts/test.sh <lane> [args...]

Focused lanes:
  ast               AST lexer/parser integration target
  core              all telos-core tests
  core-integration  telos-core integration target (--test core)
  dispatch          fast typed-route semantic differential + runtime gates
  dispatch-cert     dispatch plus interception/proxy/authority/family/bilateral certification
  dispatch-bilateral semantic + runtime bilateral-operator certification
  lang [label]      language acceptance corpus (--test language-corpus), optionally one label
  invariants        object-model invariant target (--test core invariants)
  dev               `telos dev` process-boundary target (telos-cli --test dev)
  lsp               all LSP integration stages
  repl              REPL integration target

Gates:
  workspace         ./scripts/verify.sh
  full              ./scripts/verify.sh --full

Arguments after the lane are passed to Cargo. For test-harness arguments,
use `--`, for example: scripts/test.sh lang concurrency -- --nocapture
USAGE
}

lane="${1:-}"
if [[ -z "$lane" || "$lane" == "-h" || "$lane" == "--help" ]]; then
  usage
  [[ -n "$lane" ]] && exit 0
  exit 2
fi
shift

preflight_universe() {
  cargo run -q -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc
}

run_bilateral_runtime_tests() {
  local tests=(
    native_direct_candidate_declines_to_reflected_source_candidate
    explicit_send_selected_body_refusal_raises_unsupported_member
    typed_route_admission_miss_declines_to_reflected_candidate
    typed_route_admission_miss_on_explicit_send_does_not_reflect
    selected_typed_arm_decline_does_not_retry_a_less_specific_arm
    native_refusal_without_reflected_candidate_exhausts_operator
    no_unsupported_sentinel_is_exported_or_rooted
    ordinary_helper_cannot_decline_its_callers_candidate
    nested_lexical_closure_declines_its_member_candidate
    escaped_closure_does_not_decline_a_later_candidate
    cross_fiber_closure_cannot_decline_its_live_parent_candidate
    cleanup_error_supersedes_decline_without_fallback
    ordinary_candidate_error_propagates_without_fallback
    unimplemented_candidate_raises_structured_error_without_fallback
    unreachable_candidate_is_fatal_and_terminal_without_cleanup_or_siblings
  )
  local test
  for test in "${tests[@]}"; do
    cargo test -p telos-core --test core "language::native_decline::${test}" "$@"
  done
}

case "$lane" in
  ast)
    cargo test -p telos-ast --test integration "$@"
    ;;
  core)
    preflight_universe
    cargo test -p telos-core "$@"
    ;;
  core-integration)
    preflight_universe
    cargo test -p telos-core --test core "$@"
    ;;
  dispatch)
    preflight_universe
    cargo test -p telos-semantic --lib route_kernel:: "$@"
    cargo test -p telos-semantic --test semantic semantic::dispatch "$@"
    cargo test -p telos-core --lib message_send_to_matches_direct_typed_route_selection "$@"
    cargo test -p telos-core --test core typed_dispatch "$@"
    TELOS_CORPUS_GROUP=dispatch.typed_routes cargo test -p telos-core --test language-corpus corpus::dispatch "$@"
    ;;
  dispatch-bilateral)
    preflight_universe
    cargo test -p telos-semantic --lib bilateral::tests "$@"
    cargo test -p telos-semantic --test semantic semantic::capabilities::bilateral_plans "$@"
    run_bilateral_runtime_tests "$@"
    TELOS_CORPUS_CASE=arithmetic_bilateral_custom cargo test -p telos-core --test language-corpus arithmetic "$@"
    ;;
  dispatch-cert)
    preflight_universe
    cargo test -p telos-semantic --lib route_kernel:: "$@"
    cargo test -p telos-semantic --test semantic semantic::dispatch "$@"
    cargo test -p telos-semantic --test semantic semantic::capabilities::typed_routes "$@"
    cargo test -p telos-semantic --test semantic semantic::capabilities::authority::argument_refutation_does_not_erase_independently_known_call_return_type "$@"
    cargo test -p telos-semantic --test semantic semantic::capabilities::authority::exact_dispatch_does_not_upgrade_assumed_source_return "$@"
    cargo test -p telos-semantic --test semantic semantic::capabilities::authority::refuted_return_contract_is_not_upgraded_by_caller_callsite "$@"
    cargo test -p telos-core --lib message_send_to_matches_direct_typed_route_selection "$@"
    cargo test -p telos-core --test core typed_dispatch "$@"
    cargo test -p telos-core --test core language::typed_interception "$@"
    cargo test -p telos-core --test core execution_family_runtime::method_family_bind_captures_receiver_without_live_selection "$@"
    cargo test -p telos-core --test core execution_family_runtime::method_family_reflection_exposes_snapshot_routes_without_allocation_access "$@"
    cargo test -p telos-core --test core execution_family_runtime::method_family_and_bound_receiver_are_gc_edges "$@"
    cargo test -p telos-core --lib dispatch_world_ "$@"
    cargo test -p telos-semantic --lib bilateral::tests "$@"
    cargo test -p telos-semantic --test semantic semantic::capabilities::bilateral_plans "$@"
    cargo test -p telos-core --test core language::native_decline "$@"
    TELOS_CORPUS_CASE=arithmetic_bilateral_custom cargo test -p telos-core --test language-corpus arithmetic "$@"
    TELOS_CORPUS_GROUP=dispatch.typed_routes cargo test -p telos-core --test language-corpus corpus::dispatch "$@"
    ;;
  lang)
    preflight_universe
    label="${1:-}"; [[ -n "$label" ]] && shift
    if [[ -n "$label" ]]; then
      cargo test -p telos-core --test language-corpus "corpus::$label" "$@"
    else
      cargo test -p telos-core --test language-corpus "$@"
    fi
    ;;
  invariants)
    preflight_universe
    cargo test -p telos-core --test core invariants "$@"
    ;;
  dev)
    preflight_universe
    cargo test -p telos-cli --test dev "$@"
    ;;
  lsp)
    preflight_universe
    cargo test -p telos-lsp "$@"
    ;;
  repl)
    preflight_universe
    cargo test -p telos-repl --test repl_phase_b "$@"
    ;;
  workspace)
    ./scripts/verify.sh
    ;;
  full)
    ./scripts/verify.sh --full
    ;;
  *)
    printf 'unknown test lane: %s\n\n' "$lane" >&2
    usage >&2
    exit 2
    ;;
esac
