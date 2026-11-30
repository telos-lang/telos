# Soundness

Status: proposed 2026-11-05. This is a sketch, not a proof. It assumes the kernel
obligations ([kernel.md](kernel.md)) and the ratified subtype relation. It hasn't had
adversarial review, and that should happen before ratification.

## Claim

For proven code:

1. every send to a proto object runs an implementation accepting those arguments;
2. its result fits the type the send was given;
3. every `next` activation has a target of a fitting route;
4. every slot read returns a value of the slot's type.

Only bodies can raise at a send. Among shape-related operations, only `setParent` can
fail, and only with `ParentCycle`.

## Argument

**Facts established at creation:**

- F1. Each body is checked against some `Si`, and its route comes from `Si`.
- F2. Along a chain, self types narrow: a descendant's `S` is a subtype of each
  ancestor's (PROTO-SELF-NARROWS).
- F3. Along a chain, surfaces narrow: a descendant's `P` is a subtype of its parent's
  (PROTO-DESCENDANT-SUB).
- F4. An object's surface never changes (PROTO-SURFACE-FIXED).
- F5. A reference to an object exists only if `P <: S` held at `object()` or `build()`.

**Self-sends.** A running body received `me`, a concrete object `r`. It's typed at the
`Si` of the object holding it, which is `r` or an ancestor. By F5 and F2,
`P_r <: S_r <: Si`, so every send the body makes on `me` is in `r`'s surface at a
fitting route.

**External sends.** A reference has a supertype of `P_r`, by F4 and ordinary subtyping,
so a send finds a stub with a subtype route.

**Implementation fit.** Claim: for any object `r` and key `k` in `P_r`, the
implementation lookup finds from `r` has a route that's a subtype of `P_r`'s route for
`k`. By induction on chain length, which is finite by PROTO-NO-CYCLE:

- **Own entry.** Its route comes from a fragment that `Refine` or `FitsIn` accepted, so
  it's a subtype of `P_r`'s route. A later `redefine` is held to the same check.
- **No own entry.** Then `k` is in `PP_r`, and `P_r`'s route for `k` equals `PP_r`'s.
  `Refine` keeps inherited entries unchanged, and `clearOwn` requires equal routes. The
  actual parent `q` has `P_q <: PP_r`, either from `spawn` or from `P2 <: PP` at
  `setParent`. By the induction hypothesis, the implementation found from `q` fits
  `P_q`, hence `PP_r`, hence `P_r`.

**`next`.** An override's `U` contains its key at `S`'s route. `spawn` requires
`P <: U2`, and `redefine` requires `PP <: U2`. `setParent` preserves this because
`P2 <: PP`. So the parent's route for the key is a subtype of what the body was told,
and PROTO-NO-MISS applies from there. `extend` satisfies the same need statically
through `P2 <: U`.

**Slots.** A location's values have the slot's type:

- The initial value has it, by the `Inits` or `VarInits` field type.
- A write comes through that slot's setter. The route is exactly `(V) -> Unit`, by
  PROTO-SLOT-INVARIANT.
- A child can't narrow the getter while keeping the setter: ROW-REFINE rule 3.
- Locations are keyed by slot identity, so no other slot reads them.

**Mutation can't break a descendant.** `redefine`'s bodies need `S2`, and each
descendant's `S` is below `S`, hence below `S2`. `setParent`'s new ancestors need `S2`,
with the same result. Neither changes a surface. So no check needs to visit descendants.

## Attack cases

Each has a conformance case in [verification.md](verification.md).

| # | Attack | Defense |
|---|---|---|
| A1 | Child narrows a getter of an inherited `vars`, then writes through the setter | ROW-REFINE rule 3 rejects it |
| A2 | Child widens or changes a route | ROW-REFINE rule 2 rejects it |
| A3 | `S2` narrows a getter while no own entry provides it | `P <: S2` fails, so no `object()` |
| A4 | Reparent to a parent with a narrower `lets` getter and a method setter, leaving a wide own copy | PROTO-SLOT-IDENTITY: the new getter reads only its own slot |
| A5 | Upcast a handle to hide `x: Int`, then add `x: String` | PROTO-LIVE-INVARIANT, and no operation adds keys |
| A6 | Upcast a fragment to hide a key or need | PROTO-PROTO-INVARIANT |
| A7 | Alias a handle, mutate through one alias | PROTO-NO-STALE |
| A8 | Skip `where` clauses via `Message#sendTo` or `DynamicMethod#invoke` | PROTO-REIFIED-GUARD |
| A9 | Keep a `next`, then reparent or redefine | PROTO-NEXT-LATE |
| A10 | `redefine` with a body needing more than `S` | `S <: S2` fails |
| A11 | `redefine` with a key outside `P` | `FitsIn` fails |
| A12 | Override with no parent having the key | `P <: U2` or `protocol {} <: U` fails |
| A13 | Two threads reparent to form a cycle | KRN-LINK-SERIAL |
| A14 | Two objects alias one mutable initial | PROTO-THUNK-INIT, unless a thunk returns a captured object, which is visible |
| A15 | Thunk raises partway through creation or `redefine` | PROTO-ATOMIC |
| A16 | Reach a handle or node through reflection | PROTO-HANDLE-SEPARATE, REFL-NO-UNWRAP |
| A17 | Clone splits a `shared` slot | PROTO-CLONE-DECLARES defines it |
| A18 | Use an `object` declaration as a parent | no `Live` exists for it (PROTO-OBJECT-ENDPOINT) |
| A19 | Abstract object leaks as `me` | PROTO-ABSTRACT: bodies only ever see concrete receivers |
| A20 | Reified proto row tested against `Exact` | PROTO-OPEN-TYPE |

## Weak points

- **SREC-BOUND-EXPECTED** has no semantics review, and it's a general inference rule.
- **PROTO-REIFIED-GUARD** must evaluate row operators at runtime. If a stuck or
  ill-formed `Refine` can't be expressed through descriptors, Dynamic entry to `spawn`
  loses its check. Probe P7 covers this.
- **The kernel is trusted.** A wrong `dispatch` is unsound, and no type catches it.
- **Stacks through `extend`** rely on `Refine` over fragments obeying the same rules as
  over objects. This was only argued informally.
- **Concurrent sends** are argued per selector. A racing send may see a multi-key
  `redefine` partly applied. That's type-sound, but a body pair that assumes each other
  could misbehave (KRN-INSTALL-ATOMIC).

## Invariant registry

| ID | Statement | Defined in |
|---|---|---|
| SREC-KIND | selector records are their own kind on the shared row implementation | [language-additions.md](language-additions.md) |
| SREC-LITERAL-KEYS | keys are exact selector literals, unique | [language-additions.md](language-additions.md) |
| SREC-CLOSED | record types are closed by default | [language-additions.md](language-additions.md) |
| SREC-SUB | selector records subtype like records, covariant per field | [language-additions.md](language-additions.md) |
| SREC-EMPTY | `{}` is a selector record only where one is expected | [language-additions.md](language-additions.md) |
| SREC-BOUND-EXPECTED | a type parameter's bound gives the argument's expected type | [language-additions.md](language-additions.md) |
| ROW-ADD | union where any shared key is an error | [language-additions.md](language-additions.md) |
| ROW-REFINE | checked override, with slot pairs kept equal | [language-additions.md](language-additions.md) |
| ROW-PICK-SLOTS | picks keys and their setters | [language-additions.md](language-additions.md) |
| ROW-SUBTYPE-TOTAL | operators decide on ground rows, stay stuck otherwise | [language-additions.md](language-additions.md) |
| ROW-MAP-SKIPS | row maps omit generic, rest, final and sacred entries | [language-additions.md](language-additions.md) |
| ROW-MAP-SLOT-ORDER | self and `next` come first, positionally | [language-additions.md](language-additions.md) |
| PROTO-EXPORTS | the package exports only `Proto`, `Live`, `ParentCycle` | [package-layout.md](package-layout.md) |
| PROTO-S-PROVIDABLE | `S` holds only entries a v1 body can implement | [authoring.md](authoring.md) |
| PROTO-PROTO-INVARIANT | `Proto` is invariant in all parameters | [authoring.md](authoring.md) |
| PROTO-KEY-ONCE | a key appears once in one `Proto` | [authoring.md](authoring.md) |
| PROTO-SLOT-INVARIANT | a writable slot has one exact type | [authoring.md](authoring.md) |
| PROTO-THUNK-INIT | slot initializers are thunks | [authoring.md](authoring.md) |
| PROTO-AUTHORING-TOTAL | a proven authoring call can't fail at runtime | [authoring.md](authoring.md) |
| PROTO-CAPTURE-VISIBLE | closure captures are shared and visible | [authoring.md](authoring.md) |
| PROTO-SHADOW-LINT | a method shadowing at `spawn` is linted | [authoring.md](authoring.md) |
| PROTO-EXTEND-LAYERS | `extend` stacks entries | [authoring.md](authoring.md) |
| PROTO-EXTEND-SLOT-KEPT | a slot survives if either entry survives | [authoring.md](authoring.md) |
| PROTO-LIVE-INVARIANT | `Live` is invariant, and `PP` is a lower bound | [live-handle.md](live-handle.md) |
| PROTO-SURFACE-FIXED | an object's surface never changes | [live-handle.md](live-handle.md) |
| PROTO-DESCENDANT-SUB | a child's surface is a subtype of its parent's | [live-handle.md](live-handle.md) |
| PROTO-SELF-NARROWS | self types narrow along a chain | [live-handle.md](live-handle.md) |
| PROTO-NO-STALE | aliased handles never disagree | [live-handle.md](live-handle.md) |
| PROTO-ABSTRACT | abstract objects have no outside reference | [live-handle.md](live-handle.md) |
| PROTO-IDENTITY | `object()` always returns the same object | [live-handle.md](live-handle.md) |
| PROTO-REDEFINE-FORM | `redefine` takes any section, with keys already in `P` | [live-handle.md](live-handle.md) |
| PROTO-CLEAR-PAIR | `clearOwn` handles slot pairs together | [live-handle.md](live-handle.md) |
| PROTO-REIFIED-GUARD | `where` clauses are re-evaluated from reified types | [live-handle.md](live-handle.md) |
| PROTO-ATOMIC | operations commit fully or change nothing | [live-handle.md](live-handle.md) |
| PROTO-V1-NOT-PROMISED | a failing test staying false and `setParent`'s single error aren't forward promises | [live-handle.md](live-handle.md) |
| PROTO-LOOKUP | own entries, then the parent chain | [object-semantics.md](object-semantics.md) |
| PROTO-LATE-SELF | `me` is the receiver | [object-semantics.md](object-semantics.md) |
| PROTO-NO-MISS | surface selectors always resolve, without dNU | [object-semantics.md](object-semantics.md) |
| PROTO-SLOT-IDENTITY | locations are keyed by slot identity | [object-semantics.md](object-semantics.md) |
| PROTO-WRITE-LOCAL | only `shared` writes reach an ancestor | [object-semantics.md](object-semantics.md) |
| PROTO-ENTRY-BEFORE-LOCATION | entries decide, locations store | [object-semantics.md](object-semantics.md) |
| PROTO-DEAD-WRITE-LINT | a computed getter over an inherited setter is linted | [object-semantics.md](object-semantics.md) |
| PROTO-WRITE-NO-SHAPE | a slot write changes only a location | [object-semantics.md](object-semantics.md) |
| PROTO-ORPHAN-SLOT | copies of off-chain slots are invisible until the slot returns | [object-semantics.md](object-semantics.md) |
| PROTO-NEXT-TYPE | `next` has the entry's route as its type | [object-semantics.md](object-semantics.md) |
| PROTO-NEXT-TARGET | `next` goes down the stack, then to the parent | [object-semantics.md](object-semantics.md) |
| PROTO-NEXT-LATE | parent lookup happens at activation | [object-semantics.md](object-semantics.md) |
| PROTO-NEXT-SINGLE | `next` reaches only the overridden selector | [object-semantics.md](object-semantics.md) |
| PROTO-CREATE | creation runs declared slots' thunks in canonical order | [object-semantics.md](object-semantics.md) |
| PROTO-CLONE | clone copies locations, shares bodies, keeps the parent | [object-semantics.md](object-semantics.md) |
| PROTO-CLONE-DECLARES | a clone redeclares the slots its original declared | [object-semantics.md](object-semantics.md) |
| PROTO-REDEFINE-OWN | `redefine` replaces own stacks, and descendants see it | [object-semantics.md](object-semantics.md) |
| PROTO-REDEFINE-SLOT | a redefining slot section starts a new slot | [object-semantics.md](object-semantics.md) |
| PROTO-REPARENT | `setParent` keeps own entries and locations | [object-semantics.md](object-semantics.md) |
| PROTO-REPARENT-DESCENDANTS | descendants follow without being visited | [object-semantics.md](object-semantics.md) |
| PROTO-NO-CYCLE | chains have no cycles | [object-semantics.md](object-semantics.md) |
| PROTO-SEND-ANY-INTERLEAVING | a racing send sees old or new, both sound | [object-semantics.md](object-semantics.md) |
| PROTO-WRITE-ORDER | slot ordering follows the language's memory rules | [object-semantics.md](object-semantics.md) |
| PROTO-HANDLE-SEPARATE | no path leads from an object to its handle | [authority-and-reflection.md](authority-and-reflection.md) |
| PROTO-NO-ASCEND | a handle gives no access to its parent's handle | [authority-and-reflection.md](authority-and-reflection.md) |
| PROTO-PROTO-NO-AUTHORITY | a `Proto` references no object it created | [authority-and-reflection.md](authority-and-reflection.md) |
| PROTO-BODY-AUTHORITY | bodies have their module's authority, and no handle | [authority-and-reflection.md](authority-and-reflection.md) |
| PROTO-PUBLIC | all v1 entries are public | [authority-and-reflection.md](authority-and-reflection.md) |
| PROTO-OBJECT-ENDPOINT | an `object` declaration can't be a parent | [authority-and-reflection.md](authority-and-reflection.md) |
| PROTO-OPEN-TYPE | reified proto rows stay open | [authority-and-reflection.md](authority-and-reflection.md) |
| PROTO-IS-STABLE | in v1, type tests never change answer | [authority-and-reflection.md](authority-and-reflection.md) |
| PROTO-NO-CHAIN-LEAK | an object reveals nothing about its chain | [authority-and-reflection.md](authority-and-reflection.md) |
| PROTO-NO-CLASS-MOVE | a proto object's class never changes | [authority-and-reflection.md](authority-and-reflection.md) |
| KRN-STUB-PARAMETRIC | a Telos handler can't invent a result | [kernel.md](kernel.md) |
| KRN-STUB-PUBLIC | `Proxy.implementing` is public | [kernel.md](kernel.md) |
| KRN-STUB-FINAL | a surface with final entries is rejected | [kernel.md](kernel.md) |
| KRN-INTERNAL | kernel types are unreachable from outside | [kernel.md](kernel.md) |
| KRN-INSTALL-TYPED | installed entries come from checked `Proto`s | [kernel.md](kernel.md) |
| KRN-NO-MISS | `dispatch` always finds an implementation | [kernel.md](kernel.md) |
| KRN-NO-CHECK | proven dispatch does no type check | [kernel.md](kernel.md) |
| KRN-NEXT-FRESH | the kernel builds `next` as a typed callable | [kernel.md](kernel.md) |
| KRN-LOCATION | locations follow the slot rules | [kernel.md](kernel.md) |
| KRN-INSTALL-ATOMIC | each selector's stack swaps atomically | [kernel.md](kernel.md) |
| KRN-LINK-SERIAL | `link` calls serialize, and sends take no lock | [kernel.md](kernel.md) |
| KRN-NO-CHILD-LINKS | nodes reference only parents | [kernel.md](kernel.md) |
