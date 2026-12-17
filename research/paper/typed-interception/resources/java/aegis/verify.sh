#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
javac_bin="${JAVA_HOME:+$JAVA_HOME/bin/}javac"
java_bin="${JAVA_HOME:+$JAVA_HOME/bin/}java"
find src/main/java -name '*.java' -print > "$work/sources"
"$javac_bin" --release 17 -Xlint:all -Werror -d "$work/classes" @"$work/sources"
"$java_bin" -cp "$work/classes" aegis.Main
for fixture in negative/*.java; do
    if "$javac_bin" --release 17 -XDrawDiagnostics -cp "$work/classes" -d "$work/classes" "$fixture" > "$work/diagnostic" 2>&1; then
        echo "UNEXPECTED ACCEPT: $fixture"; exit 1
    fi
    case "$fixture" in
        *BroadOverload*) pattern='compiler.err.cant.apply.symbols' ;;
        *) pattern='compiler.err.prob.found.req' ;;
    esac
    if ! grep -q "$pattern" "$work/diagnostic"; then
        cat "$work/diagnostic"; echo "Unexpected diagnostic: $fixture"; exit 1
    fi
    echo "EXPECTED REJECT: $fixture"
    cat "$work/diagnostic"
done
