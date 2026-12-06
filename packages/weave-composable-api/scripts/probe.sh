#!/bin/sh
# Inherited diagnostic probes, run against the weave-composable-api package copy.
#
#   packages/weave-composable-api/scripts/probe.sh tools             rebuild archon and telos, refresh the Universe artifact
#   packages/weave-composable-api/scripts/probe.sh check [target]    check the package copy and tally errors by cause
#   packages/weave-composable-api/scripts/probe.sh probe <name>      run probes/<name>.telos in a scratch copy
#   packages/weave-composable-api/scripts/probe.sh attribute-negative  assert declaration-attribute rejection diagnostics
#   packages/weave-composable-api/scripts/probe.sh list              list probes
#
# Targets for `check`: lib, inferred @test targets, @example targets, @bench targets, or `all`. Default: all.
#
# Probe flags (after the probe name):
#   --run                   `archon run` the probe instead of only checking it.
#   --strict                propagate `archon run` failure instead of diagnostic best-effort mode.
#   --legacy-proxy-shadow   historical-only: replace current `Proxy(of:via:)` calls with the old
#                           `Proxy.of(...)` spelling used to investigate the superseded
#                           UnportableProxyCreation blocker.
#   --keep-proxy            compatibility no-op; real proxy syntax is now the default.
#
# Environment: ARCHON, TELOS (default target/debug/*), ARCHON_TOOLCHAIN (default .),
# WEAVE_COMPOSABLE_API_PROBE_DIR (scratch copy; default $TMPDIR/weave-composable-api-probe).
# Cargo runs with -j 2.
set -eu

root=$(git rev-parse --show-toplevel)
cd "$root"
archon="${ARCHON:-target/debug/archon}"
telos="${TELOS:-target/debug/telos}"
toolchain="${ARCHON_TOOLCHAIN:-.}"
pkg=packages/weave-composable-api
work="${WEAVE_COMPOSABLE_API_PROBE_DIR:-${TMPDIR:-/tmp}/weave-composable-api-probe}"
here="$pkg/scripts"

# archon check on one manifest, extra args select the target. Output goes to $out.
archon_check() {
  manifest="$1"; shift
  "$archon" check --toolchain "$toolchain" --manifest-path "$manifest" --plain \
    --diagnostic-detail compact "$@" 2>&1 || true
}

tally() { python3 -I "$here/probe_tally.py"; }

cmd_tools() {
  cargo build -j 2 -p archon -p telos-cli
  "$telos" universe ensure --state packages/universe/.telos --output artifacts/universe.telosc
}

cmd_check() {
  target="${1:-all}"
  case "$target" in
    lib|test|example|bench|all) ;;
    *) echo "unknown check target $target (expected lib, test, example, bench, or all)" >&2; exit 2 ;;
  esac
  case "$target" in
    lib|all) echo "== lib"; archon_check "$pkg/Archon.toml" | tally ;;
  esac
  case "$target" in
    test|all)
      for file in "$pkg"/tests/*_test.telos; do
        [ -f "$file" ] || continue
        name=$(basename "$file" .telos)
        echo "== test $name"
        archon_check "$pkg/Archon.toml" --test "$name" | tally
      done ;;
  esac
  case "$target" in
    example|all)
      for file in "$pkg"/tests/example_*.telos; do
        [ -f "$file" ] || continue
        name=$(basename "$file" .telos)
        echo "== registered example target $name"
        archon_check "$pkg/Archon.toml" --test "$name" | tally
      done ;;
  esac
  case "$target" in
    bench|all)
      for file in "$pkg"/tests/bench_*.telos; do
        [ -f "$file" ] || continue
        name=$(basename "$file" .telos)
        echo "== registered bench target $name"
        archon_check "$pkg/Archon.toml" --test "$name" | tally
      done ;;
  esac
}

# sed -i is not portable; rewrite through a temp file.
edit() { # edit <file> <sed-expression>
  sed "$2" "$1" > "$1.tmp" && mv "$1.tmp" "$1"
}

prepare_copy() { # prepare_copy <keep-proxy 0|1>
  rm -rf "$work"; mkdir -p "$work"
  cp -R "$pkg/." "$work/"
  rm -rf "$work/.telos"                       # build state belongs to the real package
  edit "$work/Archon.toml" "s#path = \"../testkit\"#path = \"$root/packages/testkit\"#"
  mkdir -p "$work/examples"
  printf 'expose .probe\n' > "$work/examples/.telos"
  cat >> "$work/Archon.toml" <<EOF

[examples]
namespace = "weave_composable_api_probe_examples"

[[example]]
name = "probe"
entry = "weave_composable_api_probe_examples.probe"
EOF
  if [ "$1" = 0 ]; then
    edit "$work/src/intercept/gate.telos" 's/Proxy<T::Surface>(of: target, via: Gate(revoker))/Proxy.of(target, via: Gate(revoker))/'
    edit "$work/src/intercept/weaver.telos" 's/Proxy<P::Surface>(of: _value, via: interceptor)/Proxy.of(_value, via: interceptor)/'
  fi
}

cmd_probe() {
  name="${1:?usage: probe.sh probe <name> [--run] [--strict] [--keep-proxy]}"; shift
  run=0; keep=1; strict=0
  for flag in "$@"; do
    case "$flag" in
      --run) run=1 ;;
      --strict) strict=1 ;;
      --keep-proxy) keep=1 ;;
      --legacy-proxy-shadow) keep=0 ;;
      *) echo "unknown flag $flag" >&2; exit 2 ;;
    esac
  done
  src="$pkg/probes/$name.telos"
  [ -f "$src" ] || { echo "no probe $name; see: probe.sh list" >&2; exit 2; }
  prepare_copy "$keep"
  cp "$src" "$work/examples/probe.telos"
  echo "probe $name (scratch copy: $work, keep-proxy=$keep)"
  if [ "$run" = 1 ]; then
    if [ "$strict" = 1 ]; then
      "$archon" run --toolchain "$toolchain" --manifest-path "$work/Archon.toml" --plain \
        --diagnostic-detail compact --example probe 2>&1
    else
      "$archon" run --toolchain "$toolchain" --manifest-path "$work/Archon.toml" --plain \
        --diagnostic-detail compact --example probe 2>&1 || true
    fi
  else
    archon_check "$work/Archon.toml" --example probe | tally
  fi
}

# Asserts one compile-negative declaration-attribute probe. A negative gate
# must prove both facts: compilation actually failed, and the failure contains
# the attribute-owned diagnostic expected by the fixture. The current Proxy
# lowering remains intact so this also rejects an unrelated false-green caused
# by swallowing Archon's exit status.
negative_probe() { # negative_probe <name> <expected-substring>
  name="$1"; expected="$2"
  src="$pkg/probes/$name.telos"
  [ -f "$src" ] || { echo "missing negative probe $name" >&2; return 1; }
  cp "$src" "$work/examples/probe.telos"
  if out=$("$archon" check --toolchain "$toolchain" --manifest-path "$work/Archon.toml" --plain \
      --diagnostic-detail compact --example probe 2>&1); then
    echo "FAIL $name: compile unexpectedly succeeded; expected diagnostic substring: $expected" >&2
    printf '%s\n' "$out" >&2
    return 1
  fi
  if printf '%s\n' "$out" | grep -F "$expected" >/dev/null 2>&1; then
    echo "PASS $name"
  else
    echo "FAIL $name: compile failed for the wrong reason; expected diagnostic substring: $expected" >&2
    printf '%s\n' "$out" >&2
    return 1
  fi
}

cmd_attribute_negative() {
  # Prepare one isolated package copy, then replace only the negative example.
  # Keeping the scratch build state between fixtures makes this diagnostic
  # matrix incremental without sharing state with the real package.
  prepare_copy 1
  negative_probe lru_zero_capacity "@lru capacity must be greater than zero; got 0"
  negative_probe lru_negative_capacity "@lru capacity must be greater than zero; got -1"
  negative_probe lru_on_setter "@lru cannot be applied to setter declarations; cache hits would skip mutation"
  negative_probe cached_on_method 'attribute `@cached`'
  negative_probe retry_zero_attempts "@retry attempts must be at least 1; got 0"
  negative_probe retry_negative_attempts "@retry attempts must be at least 1; got -1"
  negative_probe metered_zero_limit "@metered limit must be greater than zero; got 0"
  negative_probe metered_negative_limit "@metered limit must be greater than zero; got -1"
  negative_probe quota_zero_limit "@quota limit must be greater than zero; got 0"
  negative_probe quota_negative_limit "@quota limit must be greater than zero; got -1"
  negative_probe circuit_zero_threshold "@circuitBreaker threshold must be at least 1; got 0"
  negative_probe circuit_negative_threshold "@circuitBreaker threshold must be at least 1; got -1"
  negative_probe circuit_negative_cooldown "@circuitBreaker cooldownMs must not be negative; got -1"
  negative_probe rate_limit_zero_capacity "@rateLimit capacity must be greater than zero; got 0"
  negative_probe rate_limit_negative_capacity "@rateLimit capacity must be greater than zero; got -1"
  negative_probe rate_limit_zero_rate "@rateLimit perSecond must be greater than zero; got 0"
  negative_probe rate_limit_negative_rate "@rateLimit perSecond must be greater than zero; got -1"
  negative_probe circuit_snake_zero_threshold "@circuit_breaker threshold must be at least 1; got 0"
  negative_probe circuit_snake_negative_cooldown "@circuit_breaker cooldownMs must not be negative; got -1"
  negative_probe rate_limit_snake_zero_capacity "@rate_limit capacity must be greater than zero; got 0"
  negative_probe rate_limit_snake_zero_rate "@rate_limit perSecond must be greater than zero; got 0"
}

cmd_list() {
  for f in "$pkg"/probes/*.telos; do
    printf '%s\t%s\n' "$(basename "$f" .telos)" "$(sed -n 's/^\/\/ Question: //p' "$f" | head -1)"
  done
}

cmd="${1:-}"; [ $# -gt 0 ] && shift
case "$cmd" in
  tools) cmd_tools ;;
  check) cmd_check "$@" ;;
  probe) cmd_probe "$@" ;;
  attribute-negative) cmd_attribute_negative ;;
  list) cmd_list ;;
  *) sed -n '2,19p' "$0"; exit 2 ;;
esac
