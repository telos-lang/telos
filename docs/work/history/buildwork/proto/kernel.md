# Runtime kernel

Status: proposed 2026-11-05. Modules: `kernel`, `handler`.

Native code here is the package's trust boundary. It erases types, so every obligation
below is one the checker can't verify. Keep this file small.

## Stubs: an extension to `typed-interception.md`

`Proxy.of` needs a target, and `Invocation` carries no receiver. A prototype has no
target, and late-bound `self` needs the receiver. So the primitive needs one new form.

```telos
/// Implements surface P directly. Each stub passes its own receiver.
trait Receiver<P> {
  receive<C>(_ me: P, _ arguments: C::Arguments) -> C::Result
    where C |= Intercepted<P>
}

native class Proxy {
  …
  /// A target-less stub object. The handler isn't reachable from it (REFL-NO-UNWRAP).
  native Self.implementing<P, H>(via handler: H) -> P
    where P |= Protocol, H |= Receiver<P>
}
```

This reuses INT-STUB-PER-ROUTE, INT-RESULT-IS-SURFACE, REFL-NO-UNWRAP and the sacred
selector rules. Stub classes are cached per (`TypeId` of `P`, viewing module).

- **KRN-STUB-PARAMETRIC.** As with INT-PARAMETRIC, a handler written in Telos can
  produce `C::Result` only through a refined match arm, by raising, or through a
  primitive. `ObjectHandler` uses the third.
- **KRN-STUB-PUBLIC.** The form is public: it grants nothing beyond implementing a
  surface yourself, and it's useful for test doubles. Restricting it to this package
  remains possible if the owner prefers.
- **KRN-STUB-FINAL.** If `P` has a final entry there is no implementation to send it
  to, so `Proxy.implementing` rejects such a `P`.

## Handler

Plain Telos, one per object:

```telos
internal class ObjectHandler<P> {
  private let node: Node
}

impl<P> Receiver<P> for ObjectHandler<P> {
  receive<C>(_ me: P, _ arguments: C::Arguments) -> C::Result
    where C |= Intercepted<P> {
    node.dispatch<P, C>(me, arguments)
  }
}
```

## Native declarations

`internal` here means not exported from the package (PROTO-EXPORTS). The spelling isn't
confirmed.

```telos
/// One entry's implementation. Bodies are erased here.
internal data Implementation {
  Method(_ body: Any)
  Override(_ body: Any)
  SlotGet(_ slot: Slot)
  SlotSet(_ slot: Slot)
}

/// Implementations of one selector, top first.
internal data InstalledEntry(selector: Selector, stack: PositionalPack<Implementation>)

/// One slot's identity and storage kind.
internal native primitive class Slot {
  native Self.create(kind: SlotKind, initial: Any, declarer: Node) -> Slot
}
internal data SlotKind { Let, Var, Shared }

/// One object's runtime state.
internal native primitive class Node {
  native Self.create(parent: Option<Node>) -> Node
  native parent -> Option<Node>
  /// Commits all entries together.
  native install(_ entries: PositionalPack<InstalledEntry>) -> Unit
  native clearOwn(_ selector: Selector) -> Unit
  /// New node: same parent, shared stacks, own locations copied, own slots redeclared.
  native cloneOwn() -> Node
  /// Links to a new parent. False, with no change, if parent's chain contains this node.
  native link(_ parent: Node) -> Bool
  native ownSelectors -> PositionalPack<Selector>
  /// Runs the implementation of C::Sel with `me`. Performs no type checks.
  native dispatch<P, C>(_ me: P, _ arguments: C::Arguments) -> C::Result
    where C |= Intercepted<P>
}
```

Everything else is Telos: laying out sections, running thunks, guards, creating objects,
raising `ParentCycle`, and building descriptors from `Proto`'s reified rows and
`ownSelectors`.

## Obligations

These must hold for the type argument of soundness to apply
([soundness.md](soundness.md)).

- **KRN-INTERNAL.** No kernel type is exported or reachable through reflection
  (PROTO-EXPORTS, REFL-NO-UNWRAP).
- **KRN-INSTALL-TYPED.** The kernel receives only entries that `assemble` produced from
  a checked `Proto`. Each body has the type its row promises.
- **KRN-NO-MISS.** For a stub at `P`, `dispatch` always finds an implementation. A miss
  is a kernel bug, and aborts with an internal error. It never reaches dNU.
- **KRN-NO-CHECK.** On a proven path, `dispatch` does no runtime type check.
- **KRN-NEXT-FRESH.** The kernel builds each `next` per PROTO-NEXT-TARGET and
  PROTO-NEXT-LATE. It carries the route as its reified type (REIFY-CALLABLE), and its
  captures aren't reflectable. It builds a callable because Closures cannot take
  `***rest` ([closure-labels.md](../../../../spec/lang/callables/closure-labels.md)). It may allocate lazily, or not at all when the body
  doesn't let `next` escape.
- **KRN-LOCATION.** Slot reads and writes follow PROTO-SLOT-IDENTITY and the table in
  [object-semantics.md](object-semantics.md).
- **KRN-INSTALL-ATOMIC.** Each selector's stack swaps atomically, which is all type
  soundness needs. Whether concurrent observers can see a multi-key `install` partly
  applied depends on the concurrency model, which this set didn't review (probe P8).
  PROTO-ATOMIC is about failure: a failed operation changes nothing.
- **KRN-LINK-SERIAL.** `link` serializes against other `link` calls, so two racing
  reparents can't jointly form a cycle. Sends take no lock.
- **KRN-NO-CHILD-LINKS.** Nodes reference parents only. Children are collected normally,
  and a parent never keeps a child alive.

## Why dispatch is native

Written in Telos, chain lookup would need a typed answer to "is `C::Sel` on this node?".
The miss branch would need `Override<U, Own>::Lookup<Sel>` to reduce to
`U::Lookup<Sel>`, which needs a negative row fact the checker doesn't have. It would
also need a law tying `Bodies<S, P>` fields to call keys, and applying a body to a pack.
All three are possible future additions. If they land, `dispatch` can move into Telos,
leaving stubs and slots as the only natives.

## Cost model

Unmeasured. Nothing here is a promise.

| Operation | Cost |
|---|---|
| Proven send | inline cache to stub, handler call, `dispatch` |
| `dispatch` | chain walk, linear in depth, unless cached |
| `vars` read | chain walk from receiver to declarer, unless cached |
| Slot write | one location store |
| `redefine`, `clearOwn`, `setParent` | constant in descendants |
| Object | stub, handler and node, plus own entries and locations |

Stub classes are shared per surface. A call site stays monomorphic across prototypes
with one surface, and the variation moves into `dispatch`. This is a real difference
from class-chain designs, where a site sees one class per parent.

Permitted optimization: a per-node resolved-entry cache validated by a global mutation
epoch. It's invisible to semantics.

**Runtime exit.** [verification.md](verification.md) records the benchmarks at M10. If
they're unacceptable, the kernel can be replaced with synthesized classes behind the
same `Proto` and `Live` API.
