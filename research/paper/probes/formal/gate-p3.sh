#!/usr/bin/env bash
# Paper 2 (typed interception) Coq gates. Compiles in a temp copy (no .vo in
# the tree), stops at the first failure, then runs the assumption audit over
# the gate's libraries.
#
# Usage: formal/gate-p3.sh [core|ext|all]   (default: all)
#   core  fixed-world central result: TI-N1/N2/N3 (order-level and
#         operational), TI-P1..P5, TI-P7, exposed-arm selection and
#         MappedArmOf provenance, ordinary arbitrary-depth same-surface
#         stacks, safe caller result.
#   ext   supplemental: transformed stacks, live-world Proceed (depends on the
#         Paper 1 behavior-world seed), capability provenance.
# Requires coqc 8.20.1 (opam switch telos-coq) and python3.
set -uo pipefail
SRC="$(cd "$(dirname "$0")" && pwd)"
MODE="${1:-all}"
CORE="FiniteDispatchCore TypedInterceptionSeed TypedInterceptionNegative TypedInterceptionCharacterization TypedInterceptionRekey TypedInterceptionMachine TypedInterceptionFiniteBridge TypedInterceptionFiniteMachineBridge TypedInterceptionFiniteExtensions TypedInterceptionExposedSelection TypedInterceptionSiteOnlyMachine TypedInterceptionResultRepresentation TypedInterceptionFiniteStack TypedInterceptionEvidenceRoles"
EXT_DEPS="ExactCallEncoding BehaviorWorldSeed"
EXT="TypedInterceptionTransformedStack TypedInterceptionLiveProceed TypedInterceptionAuthority TypedInterceptionLowerArguments TypedInterceptionGenericFamilies TypedInterceptionForwardAuthority"
case "$MODE" in
  core) BUILD="$CORE"; AUDIT="$CORE" ;;
  ext)  BUILD="$CORE $EXT_DEPS $EXT"; AUDIT="$EXT" ;;
  all)  BUILD="$CORE $EXT_DEPS $EXT"; AUDIT="$CORE $EXT" ;;
  *) echo "usage: $0 [core|ext|all]"; exit 2 ;;
esac
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
cp "$SRC"/*.v "$SRC"/audit_p3.py "$T"/; cd "$T"
coqc --version | head -1
N=0
for f in $BUILD; do
  echo "== $f"
  out=$(coqc -q -w -masking-absolute-name "$f.v" 2>&1); rc=$?
  [ -n "$out" ] && printf '%s\n' "$out" | head -60
  [ "$rc" -ne 0 ] && { echo "P3 GATE FAIL at $f (rc=$rc)"; exit 1; }
  N=$((N+1))
done
echo "P3 GATE OK ($MODE): $N/$N compile"
python3 -I audit_p3.py $AUDIT
