The claude-mem memory observer is down. Its credentials have been refused for about 8 days, with the error `Claude Code reported the observer as signed out`. Nothing from this session will be saved until you run `/login`, or `claude auth login` in a terminal.

I'll check only the current class tower and the declaration syntax so the examples match the language as written.

Telling the user progress: I've found that `data` covers both products and sums, so I'm reading TDR-0080's decision sections before I write the analysis.

I'm checking two more decision records, on closed classes and hierarchy stability, because they limit how the tower can be reshaped. Then I'll write the analysis.

# Class tower: identity strata, sums, and where `data class` fits

## 0. What I based this on

I kept the reading narrow, so every claim here about current Telos comes from these sources:

- **TDR-0080** (`data` is a nominal transparent immutable value product):
  - The category table: `(...)`/`#{...}` are structural products, `data` is nominal products, `enum` is closed sums of products, `class` is "nominal opaque object abstractions", and `trait` is conformance.
  - §4: data is shallowly immutable and can't be subclassed.
  - §8: data has no observable allocation identity. The implementation may copy, share, scalar-replace, flatten or box it at will.
  - §13: sum cases have "case behavior classes".
  - §14: `===` on data is structural and doesn't depend on representation.
- **`packages/universe/src/option.telos`**: sums are currently written `native data Option<T> { Some(_ value: T) None }`, with behavior in `impl<T> Option<T>`. Below, "data sum" means whatever the current spelling of TDR-0080's `enum` is.
- **`packages/universe/src/scalar/bool.telos`**: `native primitive class Bool is Object`. This is TDR-0004's encoding of a sum as a class with subclasses.
- **TDR-0035**: single inheritance, `Object` as the root, and the superclass is fixed when the class is created. TDR-0104 adds `nonInheritable`.
- **TDR-0053**: classes are closed after definition, and the runtime already tracks `sealed_classes`.
- I read only the titles of TDR-0055 (isolates), 0057 (resources as disposable handles), 0092/0093 (mutable vs persistent hash collections) and 0096 (types are runtime values).

> Side note: `CLAUDE.md` still points at `telos-core/core/core.telos` for the bootstrap library. That file no longer exists; the universe lives in `packages/universe/src/`. It's a one-line fix whenever convenient.

---

## 1. What a superclass edge should mean once traits exist

Before traits, single inheritance in Telos did three jobs at once, as it does in Smalltalk: it shared code, it shared representation (slot layout), and it provided subtyping. Traits now cover capability polymorphism, which was the main reason single inheritance felt limiting. That frees the hierarchy to take on a narrower and more precise meaning. My proposed principle is: **the class hierarchy is a hierarchy of laws, not of capabilities.** The edge `C is P` asserts that every law guaranteed for instances of `P` holds for instances of `C`. Laws only get stronger going down, and no subclass can weaken one. Capabilities ("this can be hashed, iterated, serialized") belong to traits because they are open and can be added after the fact. Properties that depend on type arguments ("`Pair<Int, Int>` is deeply immutable but `Pair<Int, Buffer>` is not") belong to neither; they are *derived*.

This gives a three-layer decision rule that I'd like to ratify before any specific node:

| Kind of fact | Decided when | Varies with type arguments? | Can be added later? | Where it lives |
|---|---|---|---|---|
| Unconditional law about every instance (identity regime, closedness, completeness of state) | At declaration, fixed forever (TDR-0035) | No | No | **Class hierarchy / declaration category** |
| Opt-in capability (Hash, Iterable, Show, Ord) | At any `impl`, possibly in another module | Possibly (conditional conformance) | Yes | **Traits** |
| Structural property of an applied type (deeply immutable / shareable across isolates, derivable `Eq`/`Hash`) | Computed from component types | Yes | Never written by hand | **Derived (auto) traits** |

The reason representation-relevant laws must sit in the first row is mechanical, not a matter of taste. The runtime decides how to represent a value when it is *constructed*: whether it may be scalar-replaced, flattened into a collection, deduplicated, or given an identity hash. A fact that can be added after the fact, as trait conformance can, cannot license a representation choice that was already made. So a law the runtime depends on must be fixed at declaration and must be impossible to retrofit. A hierarchy edge fixed by TDR-0035 has exactly those properties; an open trait does not. That is why "identity versus no identity" belongs in the tower, and "can be sent to another isolate" does not.

The test for whether a node earns its place follows from this: **a hierarchy node is justified only if it carries a law, or a protocol defined by that law, that no sibling shares.** I apply this test to every node proposed below, and it decides the product-root question in §4.3.

---

## 2. The basic distinction is identity, not mutability

### 2.1 EGAL: what `===` must mean

Your instinct to split on identity regime rather than on mutability is right, and there's a classical result behind it. Henry Baker's *Equal Rights for Functional Objects* (1993) defines **EGAL**: two references are the same exactly when no operation in the language can tell them apart. That works out to:

```text
x === y  ⟺  stratum(x) = stratum(y) ∧
            ┌ Object stratum:  alloc(x) = alloc(y)
            └ Value stratum:   exactType(x) = exactType(y) ∧ ∀i. comp_i(x) === comp_i(y)
                               (kernel opaque values: equality of canonical representation)
x === y  ⟹  false   whenever the strata differ
```

TDR-0080 §14 has already ruled the Value half of this definition for data. The split just makes the *dispatch* of `===` follow the hierarchy and not a side table of declaration categories. EGAL is also why `===` must stay non-overridable (a sacred selector, in TDR-0016 terms), while `==` stays semantic and overridable. For example, `0.0 == -0.0` may be true while `0.0 === -0.0` is false.

### 2.2 Three different "mutabilities"

| Mutability | Example | What changes | Visible through aliases? | Needs identity? |
|---|---|---|---|---|
| Binding | `var p = …; p = q` | Which value a name refers to | No | No |
| Place over a value | `p.x = 3` where `p: Point` | A place is rebound to an updated value | No | No |
| Object state | `account.balance = 3` | The object's state | **Yes** | **Yes** |

Only the third one requires identity. The second is sugar over the first (§6).

### 2.3 Mutation forces identity

**Claim.** If a declaration allows in-place mutation that other references can observe, its instances must have allocation identity.

**Sketch.** Take a value `a` and let `b = a`. TDR-0080 §8 lets the implementation either share one backing box between `a` and `b` or keep two copies, and it may choose differently from one run to the next (scalar replacement in one compiled frame, boxing in another). If `set(a)` mutated in place, then `b` after the mutation would depend on that choice, which means representation would be observable. That breaks §8 and §14. So either in-place mutation is forbidden, or the implementation loses its freedom to copy and share, and the instance then *has* allocation identity. ∎

The reverse doesn't hold. Identity doesn't require mutability: an immutable class with only `let` fields is perfectly coherent, for example AST nodes that are compared by identity so side tables can be keyed on them. So the root split has to be on **identity**, with mutability allowed only on the identity side. If you split on mutability, immutable-but-identified objects would have nowhere to go.

### 2.4 Values are well-founded, so recursion over them terminates

There's a second property that matters for boundedness. Values that are immutable and have no identity can only be built bottom-up, so **the graph of value-to-value edges has no cycles** (ignoring laziness, which Telos doesn't expose here). Structural `===` and structural `hash` therefore always terminate without cycle detection, because recursion stops at any component in the Object stratum (EGAL compares those by identity and doesn't descend into them). A value → object → value cycle is harmless for the same reason. Recursion depth is still unbounded for deep structures such as long cons lists, so the runtime implementation should be iterative to respect TDR-0059. But no visited-set or cycle-detection memory is ever needed. Objects, by contrast, can form cycles, which is one more reason their default `===` (and default `==`) is identity.

---

## 3. Design options for the tower

| Option | Shape | Precedent |
|---|---|---|
| **A. Flat (status quo)** | Everything under `Object`; data vs class is known only to the compiler | Smalltalk (SmallInteger as the only exception) |
| **B. Symmetric strata** | `Any` → { `Object`, `Value` }, sealed | Scala (`Any` → `AnyVal` / `AnyRef`; `eq` exists only on `AnyRef`) |
| **C. Asymmetric** | `Object` → `ValueType` → …; identity classes sit directly under `Object` | .NET (`Object` → `ValueType` → `Enum`) |
| **D. Markers, no hierarchy** | Categories, plus sealed marker traits / modifiers for bounds | Swift (`Any`, `AnyObject` as a protocol, structs/enums with no root); Java Valhalla's final shape (`value class` modifier) |
| **E. Reference capabilities** | Mutability and sharing are qualifiers on *references*, not on types | Pony (`iso`, `val`, `ref`, `box`, `tag`) |

**A (flat)** costs nothing to migrate, but the hierarchy keeps no meaning. Generic code has no nominal way to say "identity required" (`WeakRef<T: ???>`, `IdentityMap<K: ???>`). Any identity-specific method on `Object` would have to be *refused* by data values, which is a Liskov violation built in at the root. Every runtime check of identity regime goes through a side table, not the class chain.

**C (asymmetric, .NET-style)** fixes half of that. `x is ValueType` works, but nothing names the identity side. `T: Object` silently admits values, `Object \ Value` can't be written, so type narrowing has no complement, and identity-only protocol still can't live on `Object` without being refused by values. .NET is also the cautionary tale for §6: its value types allow in-place mutation, which led to the well-known "mutable structs are evil" guidance (lost updates through copies, surprising behavior when values are boxed).

**D (markers)** is the serious runner-up. Valhalla is the reference point. Early drafts added `IdentityObject`/`ValueObject` marker interfaces, and the project later moved to class modifiers. As I understand it, the main reason was Java-specific: `Object` had to stay concrete and identity-bearing (`new Object()`), and the interfaces didn't buy enough as types. Telos doesn't have that constraint: `Object` is a native kernel class whose meaning can be redefined before 1.0. Sealed intrinsic markers would give the same bounds as hierarchy nodes, but they lose two things that matter in a Smalltalk-style system. They can't provide *inherited instance-side protocol*, such as identity-only methods on the identity root. And they can't provide *inherited class-side protocol* through the parallel metaclass tower (TDR-0002), such as `cases` reflection on every sum's class.

**E (Pony capabilities)** is the most expressive and the heaviest. It requires capability annotations on every reference type and a viewpoint-adaptation calculus. That's far outside Telos's ergonomic budget, and it conflicts with the uniform message-send model. I'm rejecting it, but I'm noting it because it's the reference design for *deep* immutability, which comes back in §8.

| Criterion | A | **B** | C | D | E |
|---|---|---|---|---|---|
| Laws only get stronger down the hierarchy (no refused bequest) | ✗ | ✓ | ✗ | ✓ (no hierarchy) | ✓ |
| Nominal bound for identity-only APIs (`K: Object`) | ✗ | ✓ | ✗ | ✓ | ✓ |
| Complete type narrowing (`Any = Object ⊎ Value`) | ✗ | ✓ | ✗ | partial | ✓ |
| Inherited class-side meta-protocol per stratum | ✗ | ✓ | partial | ✗ | ✗ |
| Runtime cost of a stratum test | side table | 1 bit | 1 bit | 1 bit | static |
| Migration churn | none | moderate | low | low | very high |
| Fits Smalltalk "every receiver has a class chain" | ✓ | ✓ | ✓ | weaker | weak |
| Ergonomic load on users | none | none (implicit roots) | none | low | high |

**Recommendation: B.** It's the only option where every root carries laws that its whole subtree keeps. It turns the type identity `Any = Object ⊎ Value` into a nominal, sealed fact. And it gives both strata a home for instance-side and class-side protocol. One summary line captures the philosophy: **one dispatch model, two identity models.** Every receiver is still reached by message send through a class chain, which is Smalltalk's heritage. What differs between the strata is what sameness means, which is the ML/Haskell value heritage that `data` brought in.

---

## 4. The recommended tower

### 4.1 Shape

```text
Any                                  sealed; exactly two kernel children; no user subclasses
├── Object                           identity = allocation
│   ├── Behavior
│   │   ├── Class
│   │   └── Metaclass
│   ├── «mutable kernel types»       List, mutable hash collections (TDR-0092), Bytes, Cell …
│   ├── «runtime entities»           Fiber, Future, resource handles, module classes, `object` singletons
│   └── «user classes»               implicit superclass of every `class` declaration
└── Value                            identity = structure (EGAL); components immutable; state closed
    ├── «kernel opaque values»       Int, Float, String, Symbol, persistent collections (TDR-0093), reified types
    ├── Tuple                        structural products   (…)
    ├── Record                       structural products   #{…}
    ├── «nominal data products»      data Point(x: Int, y: Int)      leaves, cannot be subclassed
    └── Sum                          abstract, kernel: the root of every data sum
        ├── Bool                     abstract, closed
        │   ├── Bool::True           nullary case → one value
        │   └── Bool::False
        └── Option<T>                abstract, closed
            ├── Option::Some         case class, leaf, product payload
            └── Option::None         nullary case → one value per exact applied type (TDR-0080 §7)
```

Declarations never write these roots. `class Account { … }` implicitly sits under `Object`, `data Point(…)` implicitly under `Value`, and `data Shape { … }` implicitly under `Sum`. An explicit `is` on a `class` must name a class in the Object stratum, and `data` never accepts `is` at all.

```telos
// Value stratum (roots are implicit and fixed by the kernel)
data Point(x: Int, y: Int)                  // Point.superclass == Value
data Shape {                                // Shape.superclass == Sum   (abstract, closed)
  Circle(radius: Float)                     // Shape::Circle.superclass == Shape
  Rect(width: Float, height: Float)
}

// Object stratum
class Account {                             // Account.superclass == Object
  var balance: Int                          // (field syntax illustrative)
}
class Savings is Account {                  // layout extends Account's; identity inherited
  var rate: Float
}
```

### 4.2 Laws per node

| Node | Laws (all inherited downward) | Protocol that lives here | What the compiler and runtime gain |
|---|---|---|---|
| `Any` | Answers the universal protocol; `===` exists, and its meaning comes from the stratum | `==`, `hash`, `toString`, `class`, `is`, `respondsTo` | `Any = Object ⊎ Value` for narrowing |
| `Object` | `===` is allocation identity; may own mutable slots; slot layout extends the superclass's (TDR-0010); open unless `nonInheritable`/sealed | `identityHash`; eligible for weak references and identity collections | Inline caches keyed on ClassId; layout-prefix field offsets |
| `Value` | `===` is EGAL-structural and independent of representation; no identity hash, weak references, finalizers or dynamic attributes; components immutable; state fully determined by declaration plus type arguments | `with(…)`-style update entry points (§6) | Copy/share/scalar-replace/flatten/deduplicate freely; CSE and hoisting of constructors; candidate domain for `const`/static evaluation (§8) |
| `Sum` | Closed finite set of cases fixed at declaration; every value is exactly one case; cases are leaves | Class side: `cases`; instance side: `caseName`, `ordinal`, discriminant access | Exhaustiveness, jump tables, niche/discriminant packing |
| Data sum (e.g. `Option`) | Abstract; can't be instantiated except through its cases | User `impl` behavior shared by all cases | Per-case dispatch through the case classes' chains |
| Case class | Leaf; exactly one constructor; fixed component list | Inherits the sum's behavior; per-variant behavior (TDR-0080 §13) | Nullary cases with zero allocation |

### 4.3 The product-root question: why `Product` should be a trait, not a node

You asked for a root for immutable product values. I tried that layout first, and it hits a diamond that single inheritance can't resolve. Consider the law of a product: *the instance has exactly one constructor and a fixed, ordered list of components, and its cardinality is the product of its component cardinalities.* `Point` satisfies it, and so do `Tuple` and `Record`. But **every case class satisfies it too**: `Option::Some` has exactly one constructor and one component. A case class, however, must sit under its sum so that `Some(1) is Option` holds and `impl Option` methods dispatch to it. If `Product` were a tree node, then either cases would sit outside `Product` and the node would no longer contain everything that satisfies its law, or cases would sit inside `Product` and lose their family edge. The product law cuts across the family tree, so it can't *be* a node of that tree.

"Being a case of a closed family" behaves the opposite way: every case has exactly one parent sum, and the relation is tree-shaped. So by the principle from §1:

- **`Sum` is a hierarchy node.** It carries the closedness law and the family relation, which is a tree.
- **`Product` is an intrinsic, compiler-derived, sealed trait.** It carries the shape protocol (`arity`, component access by index and label, the update entry point), and it is implemented automatically by `Tuple`, `Record`, every nominal data product, and every case class. Users can't implement it by hand, so the shape law can't be faked. TDR-0089 already gives you the `intrinsic` vocabulary for this.

This mirrors Scala, where both case classes and enum cases implement the `Product` trait, while family membership is expressed by `extends`.

I'd also leave out an intermediate `Data` node ("all nominal transparent values"), because by the §1 test it carries no law. Nominality is a property of *type* identity, which the type system already tracks; it isn't a law about instances. If you want `x is Data` for something like "derive JSON for any data", that's a capability, so it's a trait.

### 4.4 The class side comes for free through the parallel metaclass rule

With TDR-0002's parallel rule, each stratum gets its own class-side protocol at no extra cost:

```text
Option class → Sum class → Value class → Any class → Class → Behavior → Object → Any
Account class →            Object class → Any class → Class → Behavior → Object → Any
```

`Sum class >> cases` is defined once and inherited by `Bool class`, `Option class`, and every user sum's class. The chain also reflects a clean fact: classes are identity objects, since class identity is ClassId (TDR-0053 keys it per module), so the metaclass chain reaches `Object` before `Any`. That suggests a slogan for docs and TDRs: **a type is a value; a class is an object.** Reified types (`Pair<Int, String>`) must be EGAL-equal no matter how many times they are reified (TDR-0096), so they belong in the Value stratum. The *behavior holder* `Pair` is a ClassId-identified object. TDR-0080 §10 already separates semantic type identity from behavior identity, and the tower now expresses that separation.

### 4.5 Bounded depth

User declarations in the Value stratum are at most four edges below `Any` (`Any → Value → Sum → Option → Some`), and the kernel fixes that depth. So subtype tests within values use a fixed-size display. Most of them reduce to a single stratum bit or a single parent comparison.

### 4.6 Proposed placement of kernel types

| Kernel type | Stratum | Notes |
|---|---|---|
| `Int`, `Float` | Value (opaque) | Immediates. `===` compares the canonical representation, so `+0.0 !== -0.0` and NaN is `===` to itself bitwise |
| `Bool` | Value → `Sum` | `True`/`False` become nullary cases, replacing TDR-0004's class-and-subclass encoding (open question Q9) |
| `Option`, `Result` | Value → `Sum` | Already `data` (Result presumably follows Option's pattern) |
| `String`, `Symbol`, `Path` | Value (opaque) | Assumes strings are immutable at the surface; please verify against the TDR-0050 raw-write primitives |
| Persistent map/set (TDR-0093) | Value (opaque) | Structural sharing is the canonical example of an opaque value |
| `Tuple`, `Record` | Value | Structural products |
| Reified types, `Kind`, `Parameter` | Value | Already `intrinsic data` per TDR-0101 |
| `List`, mutable hash collections (TDR-0092), `Bytes`, `Cell` | Object | Shared mutation |
| `Behavior`, `Class`, `Metaclass`, module classes (TDR-0099), `object` singletons (TDR-0104) | Object | Identity defines what they are |
| `Fiber`, `Future`, resource handles (TDR-0057) | Object | Lifecycle and identity |
| Closures / `Function` | Object (my lean) | Open question Q6 |
| Errors | Open | Open question Q7 |

There's a nice symmetry for singletons. An `object` declaration (TDR-0104) is cardinality-one in the Object stratum, meaning one *allocation*. A nullary data case (TDR-0080 §7) is cardinality-one in the Value stratum, meaning one *value*. Same cardinality, different identity regime.

---

## 5. Aside 1: should value classes be able to subclass any class?

### 5.1 Values under identity classes break Liskov substitution

A class written in the Object stratum is written *against the Object laws*. Its methods may assume that `self` has identity and that its fields can be mutated in place. A value subclass breaks both assumptions in ways that are observable.

```telos
class Counter {
  var count: Int
  bump() { count = count + 1 }               // assumes in-place mutation of self
}

// hypothetical, and unsound:
data Tally(label: String) is Counter

let a = Tally("x")
let b = a               // TDR-0080 §8: the implementation may share OR copy
a.bump()
b.count                 // 1 if shared, 0 if copied: the result depends on representation
```

```telos
class Node {
  attach(_ graph: Graph) { graph.vertices.add(self) }   // vertices: IdentitySet<Node>
}
// A value subclass of Node would turn every inherited `attach` into an operation
// whose membership semantics silently change from identity to structure.
```

Inheriting mutable fields gives either a contradiction (a mutable value) or lost updates (the .NET boxed-struct bug). Inheriting identity-dependent methods silently changes their meaning. A sound value-under-class edge is possible only when the superclass is **(i)** stateless, **(ii)** free of mutating methods, and **(iii)** *identity-agnostic*: it never compares, hashes, registers or weakly references `self` by identity. Condition (iii) can't be decided modularly, because a method can pass `self` to arbitrary code. So it would have to be *declared* and checked conservatively, which is exactly what Valhalla did with value-capable abstract classes.

That declared, stateless, identity-agnostic thing is a **trait**. The key asymmetry: **traits are polymorphic over strata by default, while classes commit to one.** A trait default method that calls `registry.add(self)` isn't assuming identity; it adds whatever `self` is. A class method written under the Object laws *is* assuming identity. Telos doesn't need Valhalla's workaround, because unlike Java it has traits.

### 5.2 Identity classes under values are also unsound

- Under a **sum**, `class Weird is Option` would break exhaustiveness for every `match` on `Option`.
- Under a **product**, it would break TDR-0080 §3/§4: complete state and cardinality determined by the declaration.
- Under **`Value`** in general, it would break the stratum's `===` law for every holder of a `T: Value`.

### 5.3 Conclusion

**Superclass edges never cross strata:** `stratum(C) = stratum(superclass(C))` for every non-root `C`. This is a rule about the graph, not a style rule, and the compiler can check it in O(1) per declaration. Sharing behavior across strata goes through traits. Inside the Value stratum there is one possible later extension, user `abstract data` nodes: stateless and with an *open* family, the Valhalla model. That would sit between a trait (open, can be added later) and a sum (closed). I recommend **deferring** it. Traits cover open value families, sums cover closed ones, and leaving it out keeps the value hierarchy at fixed depth and keeps closed-world reasoning intact.

---

## 6. Aside 2: should `data` have mutable fields?

| Option | Meaning | Keeps TDR-0080 §8/§14? | Cost |
|---|---|---|---|
| **M1. Strictly immutable** (status quo) | Updates are explicit `with(…)` copies | ✓ | Verbose nested updates |
| **M2. Mutable value semantics (place update)** | `p.x = v` on a *mutable place* holding a value means `p = p.with(x: v)` | ✓ | Desugaring; optional in-place optimization |
| **M3. In-place mutable components** | Aliases see the mutation | ✗ (§2.3: this is identity) | Data collapses into `class` |
| **M4. Explicit interior cells** | `data Counter(count: Cell<Int>)`: the value holds an identity object | ✓ (shallow immutability, §4) | Identity is explicit in the type |

**M3 is ruled out by the claim in §2.3.** Data with in-place mutable fields *is* a class with extra syntax, and that's exactly the collapse you noticed.

**M2 is the mutable-value-semantics design** from Swift (`var` structs, with exclusivity enforcement) and Hylo/Val (Racordon et al.). It gives users mutation syntax without identity, because a value is never mutated; a *place* is rebound:

```telos
var p = Point(x: 1, y: 2)
let q = p
p.x = 10                     // ≡ p = p.with(x: 10)
q.x                          // 1: no alias was affected, so no identity was involved

var line = Line(start: Point(x: 0, y: 0), end: Point(x: 5, y: 5))
line.start.x = 3             // ≡ line = line.with(start: line.start.with(x: 3))
```

Two notes on implementation practicality:

1. **No copy-on-write without reference counts.** Swift makes M2 cheap with copy-on-write keyed on a reference count. Telos uses a non-moving mark-sweep collector (TDR-0047), so the runtime can't ask "am I uniquely referenced?" M2 therefore costs an O(arity) copy per update, unless static escape and uniqueness analysis proves the old value is dead. For small products (a handful of components) that copy is cheaper than any barrier would be. Large aggregates should be persistent collections anyway, which already have O(log n) functional updates.
2. **One desugaring for both strata.** Because TDR-0049 made `[]=` a real selector, place updates can be lowered the same way regardless of stratum:

```text
place[k] = v    ⟶   place = place.updating(k, v)
  Object receiver: mutates in place, returns self   → the store-back is a no-op
  Value receiver:  returns a new value              → the store-back rebinds the place
```

This makes `m[k] = v` mean the right thing for a mutable `List` and for a persistent map without the compiler having to know the stratum statically. The only constraint: if the receiver *may* be a value, the receiver expression must be an assignable place. `f()[k] = v` on a statically known value is a compile error, because the update would be silently lost.

**Recommendation: M1 now, M2 as sugar when ergonomics demand it, and M4 explicitly endorsed as the way to get shared mutation inside a value.** M4 also keeps the derived "deeply immutable" property (§8) honest: `Counter` is correctly reported as not shareable across isolates.

---

## 7. Where `data class` fits

### 7.1 The 2×2 that `data class` must fit into

| | **Transparent** (components are the interface) | **Opaque** (representation hidden) |
|---|---|---|
| **Structural identity** | `data` ✓ | Kernel only today: `Int`, `String`, persistent collections, `Rational`-like types. **There is a gap for user-declared types here** |
| **Allocation identity** | Legacy `@data class`, Kotlin `data class`, Python `@dataclass` | `class` ✓ |

Whatever `data class` turns out to be, it has to pick a cell. There are two cells it could reasonably mean, and they lead to very different rulings.

### 7.2 Options

**DC1: Kotlin reading (bottom-left).** An identity object with a derived constructor, `toString`, destructuring, copy-update, and structural `==`/`hash` over its declared components. It lives in the Object stratum and could subclass classes. The semantic hazard is the classic one:

```telos
data class Key(var name: String)       // hypothetical
let k = Key("a")
set.add(k)
k.name = "b"
set.contains(k)                         // false: the bucket was chosen with the old hash
```

The mitigations are all soft rules (components must be `let`, or derive `==` but withhold `Hash` when any component is `var`). Worse, the keyword says the wrong thing: everywhere else in Telos, `data` means *no identity* (TDR-0080's whole ruling), and a DC1 `data class` *has* identity. A keyword that contradicts the category it borrows its name from is a lasting ergonomic cost.

**DC2: Valhalla reading (top-right).** An *opaque value*: no identity, immutable, but with hidden components, a canonicalizing constructor, and invariants. Example: `Rational`, whose constructor reduces to lowest terms. This fills a real gap. But it brings Cook's ADT problem with it (*On Understanding Data Abstraction, Revisited*, 2009). Structural `===` sees the hidden components, so if two non-canonical representations of the same abstract value can exist, `===` *reveals representation*. That is sound only if the constructor guarantees a canonical representation. Linguistically, `data` (value semantics) plus `class` (encapsulation) does describe this quadrant well.

**DC3: drop it.** Bottom-left becomes `class` plus *derivation*: an identity class opts into derived `init`, `toString`, destructuring and `==` over a named component list. That's a mechanism, not a new category, and it works with the class-decorator canon in TDR-0072 or a `derives` clause. Top-right becomes **ADT-style opacity on plain `data` through visibility**: components and the primary constructor are exported or not via the TDR-0082 access domains, and a public factory canonicalizes:

```telos
data Rational(internal num: Int, internal den: Int)    // transparent inside the module, opaque outside

impl Rational {
  static of(_ n: Int, _ d: Int) -> Rational { … reduce to lowest terms … }
}
```

This is the ML/Haskell route: abstraction by *type* (an abstract type with a hidden constructor), not by *object* (encapsulation per instance). Cook's distinction maps exactly onto the two strata. The Value stratum is the ADT world (binary operations can inspect both operands' representations; structural equality), and the Object stratum is the object world (each instance knows only itself; identity).

**DC4: "frozen after construction" identity objects.** Identity, but immutable. Plain `class` with only `let` fields already expresses this, so no keyword is needed.

### 7.3 Recommendation

**DC3.** There are two categories, value and object, and opacity is a visibility setting that applies to both. Derivation is a mechanism, not a category. Legacy `@data class` migrates by asking whether the type really needs identity or mutation: if not, it becomes `data`; if so, it becomes `class` plus derivation. The keyword `data` keeps exactly one meaning.

One caveat to check against the ratified text. TDR-0080 describes data as "transparent", and TDR-0101 mentions that a withdrawn TDR-0080 exception "leaves every data constructor transparent". If "transparent" there means *every component is part of the semantic state, with no hidden storage*, then visibility-based opacity is compatible: all state is still declared components; some just aren't exported. If it means *components must be public*, DC3's opacity half needs an amendment, and DC2 (a distinct `data class` that is a value) becomes the alternative. That's Q2 below.

---

## 8. Consequences for implementation

| Concern | Consequence of strata B |
|---|---|
| **Stratum test** | One bit per class descriptor. Immediates in the tagged value representation (TDR-0009) are Values by tag. `x is Value` costs a tag check or one load and one bit test |
| **Lowering `===`** | If the static type determines the stratum, emit a single path (pointer compare, or a structural compare unrolled over a known arity). For `Any`-typed operands: check the stratum bit, then branch. Structural compare is iterative and stops at Object components (§2.4) |
| **Memory** | The big win isn't a smaller header (with a non-moving collector, an address-based identity hash is already free). It's the *freedom not to allocate*: scalar replacement, and flattening `List<Point>` into contiguous components (TDR-0080 §8's "inline the value in a future collection representation"). Flattening is only legal in the Value stratum, which is Valhalla's whole reason for existing |
| **Typed identity APIs** | `WeakRef<T: Object>`, `IdentityMap<K: Object, V>`, `identityHash` on `Object` only. Valhalla had to bolt the equivalent constraints onto `WeakHashMap` after the fact; here they're well-typed from the start |
| **Static evaluation** | A natural rule, if it isn't already de facto: *the domain of `const` and static values is the Value stratum* (plus classes and types as static entities). An identity object allocated at compile time has no coherent identity at runtime, while a value does. This would give TDR-0098/0100 a nominal criterion |
| **Isolates (TDR-0055)** | Sharing across isolates needs Value (per declaration) **and** a derived deep property (per applied type): call it `Shareable`, holding exactly when all components are `Shareable`. The hierarchy alone can't decide this, because `Value` is only *shallowly* immutable (TDR-0080 §4). This is the layer-three case from §1, the same idea as E/Monte's `DeepFrozen` and Pony's `val` |
| **Compiled artifacts** | Values serialize structurally; objects need graph serialization that preserves identity. The stratum tells the artifact writer which one it's dealing with |
| **Compile and build speed** | O(1) per declaration (assign the stratum, check edges); the `Product` trait conformance is derived lazily. Negligible |
| **Migration** | Insert `Any` above `Object` (its superclass is `None`, `Object`'s becomes `Any`, and `Any class`'s superclass becomes `Class`). Re-parent `Bool`, `Int`, `Float`, `String`, `Option`, `Result`, tuples, records and type values. Rewrite type annotations that use `Object` to mean "anything" as `Any` (a mechanical fix-it). Reject explicit `class X is Object` only if the name `Object` changes meaning (Q1). Regenerate `artifacts/universe.telosc` |

One consequence needs an explicit ruling: **`==` and `hash` for mutable identity objects whose equality is structural**, such as `List`. If `List.hash` is structural, then `data Pair(xs: List<Int>, …)` has a hash that changes under mutation, and §7's hazard returns through a value. The principled fix is Python's rule, expressed as conditional conformance: mutable collections may define structural `==`, but **they don't conform to `Hash`**. A derived `Hash` for `Pair<A, B>` then requires `A: Hash, B: Hash`, so `Pair<Int, List<Int>>` simply isn't hashable. That decision belongs to the derived-behavior program, but the split forces it (Q4).

---

## 9. Draft rulings, ready for a TDR

- **R1.** `Any` is the sealed top of the class hierarchy, with exactly two kernel strata: `Object` (allocation identity) and `Value` (structural identity). As types, `Any = Object ⊎ Value` and `Object ⊓ Value = Never`.
- **R2.** A declaration's stratum is fixed when it is declared. Superclass edges never cross strata. `class` declarations live in `Object`; every `data` declaration, tuple, record, and kernel opaque value lives in `Value`.
- **R3.** `===` is EGAL. It is allocation identity on `Object` and structural on `Value`, independent of representation, and false across strata. It can't be overridden. Identity-revealing operations (`identityHash`, weak references, identity collections) are defined only on `Object` and are typed `T: Object`.
- **R4.** Value-stratum types allow no observable in-place mutation. Any future mutation syntax on value places is a functional update plus a rebind of the place.
- **R5.** The only kernel node inside `Value` is `Sum`, abstract and the root of all data sums. Data sums are abstract and closed, and their cases are leaf classes under them. Nominal products, tuples, records, and kernel opaque values are direct children of `Value`.
- **R6.** Product shape is an intrinsic, compiler-derived, sealed trait implemented by every product-shaped value class (tuples, records, nominal products, cases). It is not a hierarchy node.
- **R7.** Users can't declare abstract nodes in the Value stratum (deferred, not rejected).
- **R8.** Class inheritance in the Object stratum means extending state and layout under identity. Capability polymorphism belongs to traits.
- **R9.** Properties of applied types (deeply immutable/`Shareable`, derivable `Eq`/`Hash`) are derived traits, never hierarchy.
- **R10.** `data class` is not introduced as a category. Legacy `@data class` migrates to `data` or to `class` plus derivation.

---

## 10. Open questions

| # | Question | My lean |
|---|---|---|
| **Q1** | Names for the roots: `Any`/`Object`/`Value` (Scala/Swift/Kotlin, and TDR-0080's own vocabulary, where classes are "object abstractions"), or `Object`/`Entity`/`Value` (keeps Smalltalk's "everything is an Object", so `3 is Object` stays true)? | `Any`/`Object`/`Value`. Your own ratified vocabulary already uses "object" for identity-bearing class instances, and the migration is a mechanical fix-it. The cost is the slogan: it becomes "everything is a receiver" |
| **Q2** | Opaque user values: visibility-based opacity on `data` (DC3), a distinct value-stratum `data class` (DC2), or kernel-only? | DC3, if "transparent" in TDR-0080/0101 means *no hidden storage* and not *all components public*. Which reading was intended? |
| **Q3** | Mutable value semantics (M2): now, later, or never? Should it cover index updates on persistent collections through the single `updating` desugaring? | Later, but rule the semantics now (R4) so no future syntax can drift toward M3 |
| **Q4** | Mutable collections with structural `==`: keep structural `==` and withhold `Hash` (Python's rule), or make `==` identity-based and add a separate `contentEquals`? | Structural `==`, no `Hash`, with conditional derived `Hash` for data |
| **Q5** | Is `Any` sealed to *two* strata permanently, or sealed to *kernel-declared* strata, so a third (affine/unique resource handles, TDR-0057) could be added by amendment? | Sealed to kernel-declared strata. Identity may not be binary forever (identity plus uniqueness is a real third regime) |
| **Q6** | Closures: Object (identity equality) or Value (equality of code plus captured environment)? Captured `var`s are cells, so copying a closure is unobservable, which makes Value *possible*, but extensional function equality is undecidable and structural equality would surprise people | Object |
| **Q7** | Errors: Object (origin and stack data, TDR-0062) or Value (they travel inside `Result` and across isolates)? | Leaning Value with an opaque origin, but this depends on whether error origins must be identity-stable |
| **Q8** | User `abstract data` nodes (stateless, open value families, Valhalla-style): defer, or rule them out? | Defer. Traits and sums cover the use cases |
| **Q9** | Moving `Bool` from `class Bool is Object` with True/False subclasses to a `Sum` with nullary cases: is anything blocking this in the sacred-selector inliner (TDR-0016) or the primitive floor? | Should be representation-neutral (TDR-0080 §10–13), but it needs a check against the inliner's guards |
| **Q10** | With traits now carrying capability polymorphism, should `class` default to non-inheritable with an explicit `open` (Kotlin), or stay open by default (Smalltalk)? | Undecided. Philosophically this is the most consequential remaining question about the Object stratum's meaning, and it deserves its own round |

Once we converge on Q1, Q2 and Q5, the rulings in §9 can go into `docs/decisions/proposed/` as a single TDR.