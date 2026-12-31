#!/bin/sh
set -eu
: "${CARGO_TARGET_DIR:?use the dedicated target directory}"
W=$(dirname "$CARGO_TARGET_DIR")
Q=$(dirname "$0")
file=telos-core/src/typing/runtime_conformance.rs
cmp "$W/before.rs" "$W/source/$file"
rustfmt --edition 2024 --config skip_children=true --check "$file"
git diff --check HEAD -- "$file"
diff -u -L "a/$file" -L "b/$file" "$W/before.rs" "$file" > "$Q/implementation.patch" || [ "$?" = 1 ]
git apply --reverse --check "$Q/implementation.patch"
cp "$file" "$W/source/$file"
python3 -B "$Q/freeze.py" "$W/source" after
python3 - "$Q" "$file" <<'PY'
from pathlib import Path
import sys,csv
q=Path(sys.argv[1])
def inventory(which):
    return {x['path']:x['sha256'] for x in csv.DictReader((q/('inputs-'+which+'.csv')).open())}
a,b=inventory('before'),inventory('after')
assert a.keys()==b.keys()
change=[k for k in a if a[k]!=b[k]]
print(len(a),'inputs',len(change),'changed')
for k in change:
    print(k,a[k],b[k])
assert change==[sys.argv[2]]
PY
