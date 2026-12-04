# Ecom runtime provenance consultation

The current worktree is `feat/const-data` at
`868e44498cd5284e758fae2224f20c0676c9a60e`. The supplied runtime diagnosis
defines the task. The immutable case-call result profile is not implemented.

## Decision

An anchored consumer read does not establish which semantic binding was
initialized: the existing correlated call-result fact carries the case origin
and producer expression, while `SetLocal` carries no binding identity. Add an
initialization anchor to the local's `SetLocal`, linked to a portable semantic
row naming the binding, checked producer, and case subject.

Admission must prove that the slot was freshly reserved on every incoming path,
the stack value came from the exact checked producer, and the matching case
witness remains live. Track the origin, producer, and binding in that slot;
require an anchored consumer read to match the same identities. Reject
overwrites, mismatched bindings or producers, forged anchors, unsupported
closure crossings, and joins that do not preserve the fact. Preserve the
existing witness and origin invalidation rules. An unknown slot does not prove
fresh reservation; track the reservation in the dataflow state or prove the
adjacent reservation and exclude control-flow entry into the initialization.

The ordinary named local currently compiles to the checked call, a scratch
slot reservation, `SetLocal`, and `Pop`. The existing case trait instruction
remains the dispatch operation.

The new semantic relation requires a versioned portable row and an updated
case-certificate dependency closure. The current semantic-world schema is V51;
the executable schema is V31. Add V52 and V32 respectively, including
version-gated decoding and rejection of unsupported old-schema encoding. The
new anchor does not itself require a bytecode ABI change.

This refines the supplied diagnosis section 5.7, which anticipates a new
serialized anchor if needed. Apply the same admission proof to package and
formal-image routes. Cover slot reuse, branches entering initialization,
duplicate anchors, forged identities, overwrites, joins, and witness release.
Positive executable fixtures must use checked caller parameters for noncarrier
arguments, as the current admission profile requires. Keep the separate callee
return-integrity check. Multiple reads may share producer and initialization
authority while retaining their own expression identities.

## Evidence

The isolated `typedSortUsesFieldSpecificOrderingEvidence` test passed with its
two `read` calls temporarily inlined into the comparison: one selected and
one passed out of 87 catalog entries. `query.telos` was restored byte-for-byte.
The local-binding form remains the required application source.

The semantic `case_call_result` filter selected three new tests. The mutable
overwrite rejection passed. The one-binding test failed with `ExistentialEscape`
and `branch-local type κ0 escapes into inferred result`; the two-binding test
failed because the comparison had no case-local ordering authority.

The `case_provenance` core suite completed with 12 passes and one failure. The
formal-image admission matrix failed before its admission assertions because
canonical export rejected an internal semantic incident. A focused run with
temporary diagnostic output identified `universe.collection.bytes` callable
`BufferedWriter.drainFrom(_,_)`: `RelationInvariantViolation`, message
`receiver and callable specialization disagree on an owner binding`. The
instrumented export file was restored byte-for-byte. The relation of this
failure to the existing task edits has not been established.

A second isolated run temporarily replaced only `checker/expression.rs` with
its `HEAD` version and retained the other task edits. It failed at the same
canonical-export gate with the same incident message, but named
`universe.collection.bytes::BytesWriter.write(_)`, not `BufferedWriter.drainFrom`.
Both temporary files were restored byte-for-byte. This shows that the
classifier edit is not necessary to observe this class of failure in that
configuration; it does not establish a clean-predecessor result or prove both
incidents have the same cause.

The adviser classified the incident as unclear and independent of the
provenance design. If investigation becomes active, capture the owning and
target callables, call range, owner parameter, and both conflicting static
arguments at `finalize_owner_call_specialization`. Do not discard either
binding or suppress the incident to pass admission.

## Next work

1. Certify the checked call at an immutable, single-name initializer and
   publish its exact binding-to-producer relation. Keep the case subject and
   same-callable, same-arm, and closure boundaries intact.
2. Carry the relation through semantic export and import, project the
   producer independently of its consumer, and attach and validate the new
   initialization anchor. Implement the schema changes and hostile cases above.
3. Run the semantic `case_call_result` filter, the case-provenance suite, and
   positive and hostile package/formal-image admission checks.
4. Run the three named Ecom sorting tests with the original application source.
   Run the selected debug catalog only after those pass; matched-release
   certification follows a successful debug catalog.

The existing four task files remain modified. No implementation of the new
binding profile, schema versions, or initializer anchor has been made.

```sh
RUSTFLAGS='' cargo test -p telos-semantic --test semantic case_call_result -- --nocapture
```
