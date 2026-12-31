# COLL007.C3.P1 implementation and verification

## Scope

The integration started at `201284b75` on
`candidate/foundational-consolidation-20261216` with local changes.
The [source plan](../../../workflow/plans/universe/collections/IMPLEMENTER.md)
provided the implementations. The working Universe already had the split
iteration package and the text formatting API. The new exports extend both.
Existing literals, `List`, `Array`, `Vector<T,N>`, `MutableBag` and the
`Text` contract keep their previous behavior.

| Owner | Implementation |
| --- | --- |
| [collection](../../../../packages/universe/src/collection/.telos) | Queue, stack, deque, bounded ring, bit set, persistent vector, grouped map, partition and string prefix index with writable peers |
| [Map](../../../../packages/universe/src/collection/map.telos) and [MutMap](../../../../packages/universe/src/collection/mutable_map.telos) | Repeatable views, filters, collectors, conversions and guarded callbacks using existing key admission |
| [algorithms](../../../../packages/universe/src/collection/algorithms/.telos) | Prefix and suffix operations, mismatch, reversal, rotations, overlap-safe copy, fill, deduplication and frequencies |
| [iteration](../../../../packages/universe/src/iteration/iter.telos) | Chunks, windows, scan, intersperse, peek and unequal-length zip |
| [text](../../../../packages/universe/src/text/rope.telos) | Persistent UTF-8 edits, chunk traversal and builder snapshots |

The vector shares immutable branches. Writable replacement validates a
strict index and checks the existing item once before publishing a new root.
Slices and snapshots preserve the original initialized prefix. The new
keyed families use the existing Map operations. They introduce no separate
digest cache or lifetime rule.

## Tuple investigation

Compiling the unmodified longest-pair adapter stopped in the Universe
compiler with `missing checked Tuple construction authority` at bytes
1070..1096. Moving the tuple into a separate local reproduced the failure.
The user authorized investigation of the compiler path.

The method had no diagnostic. Its first read of `_pending` at 704..712
had unknown knowledge and a diagnostic cause. This reached the left
contribution and prevented semantic publication of the tuple. A generic
field initialized to `Option::None` reproduced the loss without any
iterator machinery. The [field lifecycle checker](../../../../telos-semantic/src/checker/field_lifecycle.rs)
had synthesized the initializer without the declared field type.
It now shares [declaration checking](../../../../telos-semantic/src/checker/declaration.rs)'s
expected type. Assignment validation and compiler consumption of the checked
tuple remain intact. The original adapter retains the pending left item
when the right cursor throws.

## Focused checks

- All 32 [field capability tests](../../../../telos-semantic/tests/semantic/capabilities/fields.rs)
  passed. The new test checks the first read, its validity and both
  contributions to the checked tuple. The invalid default still fails its
  field contract.
- Five existing dense storage and exactness tests passed in the local core
  test binary. They cover initialized slots, copy-freeze, GC and applied
  storage types. A temporary copy of the pre-integration Universe with the
  CLI storage fixture passed under release contracts, strict artifact
  selection and source-denied package compilation and execution.
- A separate artifact consumer could not access `tailOffset`
  (`member.inaccessible`). Sending `tail` produced
  `<data PersistentVector> does not understand 'tail'` at runtime.
  No callable getter or storage test hook was added to the facade.
- The [Rope owner validator](../../../workflow/plans/universe/collections/source/tests/rope_checks.telos)
  and the separate heap mechanics probe passed from source. The heap probe
  supplies a test comparison function. It does not exercise retained order.
- The installed [contract](../../../workflow/plans/universe/collections/probes/contracts/src/main.telos)
  and [longest-pair](../../../workflow/plans/universe/collections/probes/longest/src/main.telos)
  consumers passed with release contracts. Both compiled and ran separately
  with source bootstrap denied. The producer change invalidated the prior
  semantic generation. A repeat build reported `Unchanged`, 261 executable
  modules reused, zero rebuilt and zero queries recomputed. Both consumer
  compilations also reported `Unchanged`.
- All 23 [collection tests](../../../../packages/universe/tests/testing/collections/.telos)
  passed with no skipped or filtered cases. The suite includes a 512-step
  deque history, 256 prefix edits, 256 bit-set edits, a component-label
  model, ring wraparound, trie growth and collapse, colliding keys,
  throwing and reentrant callbacks, and a right-hand zip failure.

## Boundaries and diagnostics

- The ignored CLI test `dense_storage_checked_generic_retention` failed
  under debug contracts with two `type.generic.inference_conflict`
  diagnostics. A debug run with the pre-integration source copy and the
  storage fixture produced the same two errors, exit 65. Neither reached
  guest storage assertions. The release and artifact checks above used an
  explicit throw for a nonzero probe result.
- The direct Archon test of `packages/universe/Archon.toml` stops at
  `error[module.link.failed]: cyclic module initialization` in the ordinary
  library link. A copy of the pre-integration sources under a nonreserved
  package namespace reproduced the cycle through `iteration.adapters.filter`,
  `iteration.iter` and `iteration.iterate`. The consumer test imports the
  builtin image and runs the same collection test sources with their support
  module. This leaves the direct package link unresolved.
- A nested `while let` in the new BitSet model produced
  `prototype 250 instruction 144 references local slot 10 outside the live frame range 0..10`.
  The test now demands exactly the model cardinality in ascending order,
  checks each member and requires two terminal reads. The general bytecode
  lifetime defect remains open.
- The ordered overlay exits 65 with
  `native.signature_mismatch: FrozenOrder::capture() (canonical native signature is missing)`.
  The separate sort overlay exits 65 with `type.generic.inference_conflict`
  at `functional/effects.telos` 89:41 and 120:34. Public ordering requires
  retained direct and reflected dispatch across publication.
- Switching an incremental state directory from an injected storage probe
  back to the ordinary Universe left a callable contract for `storageAsAny(_)`
  without its signature. The production run uses a separate state directory.
  Keep temporary owner probes isolated from production generations.
