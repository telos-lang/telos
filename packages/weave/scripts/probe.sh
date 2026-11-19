#!/bin/sh
# Diagnostic probes for the weave build blockers. Run from anywhere inside the repository.
#
#   packages/weave/scripts/probe.sh tools             rebuild archon and telos, refresh the Universe artifact
#   packages/weave/scripts/probe.sh check [target]    check the real package and tally errors by cause
#   packages/weave/scripts/probe.sh probe <name>      run probes/<name>.telos in a scratch copy
#   packages/weave/scripts/probe.sh list              list probes
#
# Targets for `check`: lib, test, example, bench (all four), or any of `all`. Default: all.
#
# Probe flags (after the probe name):
#   --run          `archon run` the probe instead of only checking it (needs the scratch lib to build)
#   --keep-proxy   keep `Proxy(of:via:)` in the scratch library. By default the scratch copy swaps it
#                  for the old `Proxy.of(...)` spelling, which does not create a proxy, so the
#                  library lowers and the tests, example and probe are type-checked past the
#                  `UnportableProxyCreation` blocker. See probes/README.md.
#
# Environment: ARCHON, TELOS (default target/debug/*), ARCHON_TOOLCHAIN (default .),
# WEAVE_PROBE_DIR (scratch copy; default $TMPDIR/weave-probe). Cargo runs with -j 2.
set -eu

root=$(git rev-parse --show-toplevel)
cd "$root"
archon="${ARCHON:-target/debug/archon}"
telos="${TELOS:-target/debug/telos}"
toolchain="${ARCHON_TOOLCHAIN:-.}"
pkg=packages/weave
work="${WEAVE_PROBE_DIR:-${TMPDIR:-/tmp}/weave-probe}"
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
    lib|all) echo "== lib"; archon_check "$pkg/Archon.toml" | tally ;;
  esac
  case "$target" in
    test|all) echo "== test runtime"; archon_check "$pkg/Archon.toml" --test runtime | tally ;;
  esac
  case "$target" in
    example|all) echo "== example service_stack"; archon_check "$pkg/Archon.toml" --example service_stack | tally ;;
  esac
  case "$target" in
    bench|all)
      for b in intercept_overhead dispatch_paths reflection_cost memory_churn; do
        echo "== bench $b"; archon_check "$pkg/Archon.toml" --bench "$b" | tally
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
  if [ "$1" = 0 ]; then
    edit "$work/src/intercept/gate.telos" 's/Proxy(of: target, via: Gate(revoker))/Proxy.of(target, via: Gate(revoker))/'
    edit "$work/src/intercept/weaver.telos" 's/Proxy(of: _value, via: interceptor)/Proxy.of(_value, via: interceptor)/'
  fi
}

cmd_probe() {
  name="${1:?usage: probe.sh probe <name> [--run] [--keep-proxy]}"; shift
  run=0; keep=0
  for flag in "$@"; do
    case "$flag" in --run) run=1 ;; --keep-proxy) keep=1 ;; *) echo "unknown flag $flag" >&2; exit 2 ;; esac
  done
  src="$pkg/probes/$name.telos"
  [ -f "$src" ] || { echo "no probe $name; see: probe.sh list" >&2; exit 2; }
  prepare_copy "$keep"
  cp "$src" "$work/examples/service_stack.telos"   # the probe replaces the example in the copy only
  echo "probe $name (scratch copy: $work, keep-proxy=$keep)"
  if [ "$run" = 1 ]; then
    "$archon" run --toolchain "$toolchain" --manifest-path "$work/Archon.toml" --plain \
      --diagnostic-detail compact --example service_stack 2>&1 || true
  else
    archon_check "$work/Archon.toml" --example service_stack | tally
  fi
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
  list) cmd_list ;;
  *) sed -n '2,19p' "$0"; exit 2 ;;
esac
