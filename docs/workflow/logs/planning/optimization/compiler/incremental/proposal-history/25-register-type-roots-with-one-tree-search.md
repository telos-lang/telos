> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 25 · Register each new type root with one tree search

Canonical owner [T0204](../../../../../../tasks/open/opt.artifact.type-root-entry-registration.md). The dated plan below records the original investigation. The owner tracks current implementation and remaining acceptance.

Definite duplicate work, low implementation cost. Preserve sorted root order and the exact registration error. This is independent of redesigning graph closure.

Planning only, 2026-12-12. [Debug controls and limits](../../../../../../plans/optimization/compiler/incremental/discovery-21-28.md).

## Measured work

[Package projection](../../../../../../../../telos-core/src/modules/package_artifact.rs#L195) registers roots before closing the type graph. [TypeExportContext::register_root](../../../../../../../../telos-semantic/src/types/artifact.rs#L151) checks lineage and closure, calls `sorted_roots.get(&key)`, then searches the same tree again to insert every absent key. It has exclusive access to the map. A vacancy found by the first traversal is valid through insertion.

| Cold `extra` | Vacancies | Failed lookup ms | Insert ms | Entire registration stage ms |
|---|---:|---:|---:|---:|
| Testkit | 26,599 | 59.63 | 63.21 | 143.41 |
| Hypothesis | 70,427 | 183.31 | 194.56 | 423.58 |
| Measure | 36,241 | 79.11 | 84.80 | 192.72 |
| Total | 133,267 | 322.06 | 342.56 | 759.71 |

The miss counter equaled the final root count for each graph. The timed miss branch excludes occupied hits. The two columns are consecutive timers inside registration. One traversal per vacancy can go away. 322 ms is a scale estimate for the redundant lookup, subject to timer overhead and entry implementation cost. Insertion, node splits, key production and graph closure remain. The two columns cannot both be claimed as savings.

## Minimal patch

1. Keep `verify_lineage` and `GraphAlreadyClosed` in that order. Use `BTreeMap::entry(key)` at the existing lookup site. Insert the root only through a vacant entry. On equality return success without replacement.
2. A conflicting root must report `DuplicateRootKey` carrying the incoming key. The [key](../../../../../../../../telos-compiler-artifact/src/semantic/type_store.rs#L167) derives order and equality over the same fields. Confirm the nested owner obeys that contract, then clone the occupied key only on conflict. If a distinction exists, preserve the incoming key for the error. Preserve the original stored key and value.
3. Keep [from_roots](../../../../../../../../telos-semantic/src/types/artifact.rs#L418) and its binder-selection fixed point unchanged. Additional reachable roots can affect canonical walk order and wire IDs. This evidence only justifies removing the second map traversal.

## Differential gate

Compare the old and entry paths on ordered streams with new, equal, conflicting, foreign-lineage and already-closed roots. Combine failures to check precedence. Compare exact error payloads and the map after every call, then exported IDs, bytes, limits and import results at and one below the graph budget. Include [binder selection and retirement](../../../../../../../../telos-semantic/src/types/artifact.rs#L5567) and [cross-process package bytes](../../../../../../../../telos-core/tests/core/modules/package_acceptance.rs#L246).

Require one descent per new key and unchanged root counts. Remove the per-lookup timers for the final comparison. Measure total registration and projection time on matched packages, including repeated keys and any extra cloning. Reassess only on paths that still publish type roots.
