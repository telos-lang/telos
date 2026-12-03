# Candidate Universe additions

This directory contains source proposals, not a second Universe or a package-local extension layer. Production Universe remains unchanged. The semantic draft intentionally calls these methods as normal standard-library APIs, per the modernization policy. Local verification requires applying the candidate members to the owning Universe declaration in an isolated verification checkout, rebuilding a compatible Universe artifact, then checking the staged semantic package. Do not add fallback Dynamic sends or duplicate helpers to the semantic package.

## U1 — List operations

Source: [list-extensions.telos](list-extensions.telos). Integrate into `packages/universe/src/collection/list.telos` (owning List module); merge members into the existing class if inherent impl qualification requires it.

| Method | Contract | Semantic consumers |
|---|---|---|
| copy | independent shallow list, same order and item references; fresh even for empty input | module_link |
| appendAll(_) | append the initial source elements in order; self-append duplicates exactly once; Unit | index, module_link, signature/constraint_semantic |
| findLast(where:) | reverse traversal, first matching item from the right; stop immediately, None on empty/missing | types/elaborate, signature/constraint_semantic |

Existing List.toList returns self, so it cannot implement copy directly; iter.toList is a separate materialization. A List-specific appendAll avoids unconditional snapshot allocation while supporting self-append by capturing source size. It assumes no concurrent or reentrant source mutation, matching current List cursor limitations. Generic iterable bulk append may be added separately with explicit aliasing semantics.

### Qualification cases

- copy of empty/nonempty list; mutate copy and original independently; shared element identity preserved.
- append distinct lists, empty lists, self-append; original source unchanged when distinct; preserve exact element order.
- findLast empty, no match, duplicates, nested generic shadowing, predicate counts and reverse invocation order; no predicate call after match.
- Evaluate type inference for nominal generic data and verify no untyped dispatch.

These are candidate source definitions, not certified library functionality. If equivalent operations already exist in a different module, use the canonical operation instead of introducing a duplicate. No new syntax required.
