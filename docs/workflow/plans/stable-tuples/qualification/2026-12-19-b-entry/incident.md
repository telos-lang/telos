# A6 and Stable Tuples entry decision

Candidate `368d0875da0575ab48264097381c6fe72d48b0fc` contains the A3/A4 Rust changes at
`5b2b0b695` plus the two approved WIP commits. The WIP commits cover only
`examples/telos-typing` and `packages/telos-semantic`. The generated spec target
moved to the archive recorded in the A0 receipt.

## Decision required under plan §7

[Recognized products §4](../../../../../spec/lang/product/recognized-products.md#4-unit)
keeps Pack distinct from Unit. [Draft 34](../../spec/34-proper-pack-identity-retirement.md)
requires a single ordered product identity. Draft 43 reserves supersession for
ratification. The choice affects static classifiers, equality and membership.
A representation change alone cannot settle those rules.

The membership test constructs equal labeled values through two helpers.
In `telos-core/src/typing/membership.rs`, `make_pack` calls
`product::finish_pack`, which delegates directly to `finish_tuple`.
The test groups the matching Pack with the swapped and renamed negatives.
The current producer therefore cannot supply the distinct identity this test expects.
No implementation or assertion was changed during diagnosis.

Decide whether the candidate should adopt the draft Tuple identity for the
classifiers and membership tests, preserving the lane, order, label and proof
checks, or keep distinct Pack semantics and revise the cutover plan.

## Strict source-denied matrix

The repository runner selected one test per witness on a clean checkout.
All ten Tuple and Range witnesses passed. The A4 Universe retained SHA-256
`18c9a77a61961048be6155ad12220e0b2a850637234430e3ae8cf045d7c17a9d`
before and after the run. See [results](matrix.txt).

[Invocation](invocation.txt)
failed during package analysis. The fixture supplies one explicit argument to
`Proxy<S>` and `ForwardProxy.wrap<ComputeSurface>`. Their declarations have
three and four fixed parameters. The checker requires every fixed slot,
including explicit inference holes, in `resolve_explicit_callable_generic_bindings`.
The failure precedes VM execution and witness forwarding. Assign fixture
migration to C. The behavior after filling the holes remains unverified.

## Focused reproduction

`cargo test -p telos-core --lib labeled_tuple_static_value_membership_checks_order_and_both_lanes`
selected [one failing test](membership.txt). At membership.rs:4778 the actual
result was `Member` and the expected result was `NotMember`. The assertion
covers three inputs in a loop. The identical construction path explains why
the matching Pack cannot pass that negative assertion.

## Semantic baseline

The [debug check](check.txt) passed for telos-semantic and telos-core.
The [semantic selection](semantic.txt) started on `5b2b0b695` before the
two WIP commits. It passed 146 of 150 tests. Overlapping passing filters
include 65 `stable_tuple_`, 17 `stable_tuple_g4`, 9 `tuple_projection` and
70 `derived_conformance` matches. Run with the shared debug target, strict
Universe and the A4 artifact.

```sh
CARGO_INCREMENTAL=0 cargo test -p telos-semantic --test semantic -- --test-threads=1 conditional_selected_call_capability pack_value_classifier stable_tuple_ tuple_projection derived_conformance inherent_impl
```

Both classifier tests report unresolved Pack. The conditional capture test
reports a missing receiver owner binding in the specialization path at
`telos-semantic/src/checker/call.rs:6238`. The three failures also appear in
the [earlier baseline](../../../../integration/qualification/foundational-20261216/header-publication-generic-baseline.log).
A6 still owns the binding failure. The duplicate inherent impl test reports
`symbolic static constant has no stable project identity` at queries.rs:2553.
Its matched comparison remains open. This selection does not cover the full
inherent impl suite or complete A2 recursive witness qualification.

## Candidate decision and focused results

The user authorized the Stable Tuples cutover on this candidate, including
test migration with lane and proof assertions preserved. This resolves the
earlier identity question for implementation. Language-wide ratification
remains open.

| Change | Evidence |
| --- | --- |
| `3b6fb9f16` recognizes a single remainder in a Tuple classifier. The tests retain both static argument identities and lane domains. | [4 parser controls](parser2.txt) and [2 classifier tests](owner.txt) passed. |
| `ca7308127` checks membership through both builders and rejects reversed positionals, swapped labels and renamed labels. | [1 membership test](member2.txt) passed. |
| `c2b550c76` projects the captured conditional receiver onto the selected owner without repeating dispatch. | [3 conditional capability tests](owner.txt) passed. |
| `47dc1dea3` registers the synthetic project required for static key fingerprints and preserves the dependency assertions. | [1 computed-key test](duplicate.txt) passed. |

The [semantic unit selection](sem-lib.txt) passed all 15 tests, including
five publication tests, the Tuple native projection, eight cost controls
and header layout. The focused reruns covered all four earlier failures.
The 150-test selection was not repeated in full.

[Recursive witness composition](recursive-witness.md) remains a separate
A2-08 decision. The rejection guards remain in force.
