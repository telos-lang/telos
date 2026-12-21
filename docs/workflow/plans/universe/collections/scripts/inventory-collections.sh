#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../../../../.." && pwd)"
cd "$ROOT"
echo "[collection-files]"
find packages/universe/src/collection -maxdepth 1 -type f -name '*.telos' -print | sort
echo
echo "[key-public-declarations]"
rg -n '^(export )?(native )?class (Map|MutMap|Set|MutSet|RangeMap|OrderedSet|Buffer|Vector|Array|List)|^export native class (Map|MutMap)|^export class RangeMap' packages/universe/src/collection
echo
echo "[storage-native-surfaces]"
rg -n 'internal native|native Self|rawLength|rawCapacity|rawAt|rawSet|rawPush|freeze|mutationVersion' packages/universe/src/collection/{buffer,vector,array,list,map,mutable_map}.telos
echo
echo "[ordering-contract]"
rg -n 'trait PartialOrd|trait Ord|<=>|ORD-' docs/spec/lang/traits/ordering.md
echo
echo "[source-balanced-tree]"
rg -n 'rotateLeft|rotateRight|rebalance|splitByLower|joinWithPivot|export class RangeMap' packages/universe/src/collection/range_map.telos
