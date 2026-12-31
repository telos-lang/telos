# Frozen ordered-key evidence implementation spec

## Required source abstraction

The [implemented wrapper](../../source/universe/collection/btree_order.telos)
provides `Self.capture() -> FrozenOrder<K> where K |= Ord` and
`compare(_ left: K, _ right: K) -> Ordering`. Both operations are internal.
The [bilateral prototype](frozen-bilateral.md) holds the checked executable
recipe. Only the VM can acquire its immutable world and witness environments.

## Semantic payload

A runtime FrozenOrder must be able to activate the same total-order recipe repeatedly after its capture world.

Conceptually retained data includes:

- exact K type/evidence identity;
- comparison selector identity `<=>`;
- effective candidate inventory/route evidence necessary for bilateral dispatch;
- generic fixing/substitution;
- capture world or frozen capability identities;
- proof that the retained relation satisfies the admitted Ord contract.

## Activation

`compare(left,right)`:

1. validates/adopts the retained K receiver/argument relation as required by ordinary evidence;
2. activates the captured bilateral recipe, not latest-world ordinary lookup;
3. returns Ordering;
4. treats `Ordering::Unordered` as an Ord invariant violation, not an ordinary BTree lookup miss.

## No callback caching

FrozenOrder freezes behavior identity, not comparison results.

The map must not memoize `(a,b) -> Ordering` across calls unless the language separately proves comparison purity and value identity requirements.

## Subclass/dynamic receiver issue

If K admits subclasses whose bilateral behavior is selected from runtime receiver class, the frozen capability must define whether:

- the candidate inventory is frozen but runtime class dispatch within it remains possible;
- admissible subclass implementations are frozen at capture;
- later subclass publication is incompatible with the evidence.

C01 must choose this explicitly.

## Artifact behavior

Persistent values containing FrozenOrder may cross artifact/runtime boundaries only if the evidence has a stable serializable representation or can be reconstructed from an equivalent frozen semantic descriptor.

Do not serialize raw VM method/object pointers.

## Compiler specialization

When the compiler can prove a specific FrozenOrder capability:

- it may emit existing exact/specialized invocation machinery;
- any guard must protect the same retained evidence identity;
- deoptimization/fallback must call FrozenOrder.compare, not latest-world ordinary `<=>`.

## Equality/identity of maps

Open semantic question:

Two maps with same extensional entries but different FrozenOrder evidence may partition the key domain differently.

Therefore BTreeMap `Eq` cannot be specified safely until the relation between evidence identities and extensional map identity is decided.

Do not add `Eq` merely by comparing iteration output.
