# Buildwork: proposal for future Telos

Buildwork is a proposal for a future Telos language and runtime. A decision
marked ratified has been accepted within this proposal; it does not change the
current language contract.

- `considering/` holds undecided proposals.
- `ratified/` holds decisions settled within the future proposal.
- `probes/` holds experiments and open hypotheses. It decides nothing.

**Current authority.** The canonical specifications under `docs/specs` continue
to define current Telos semantics. Buildwork does not override them. When a
proposal decision is adopted, it must be recorded in the specification that
owns that language area. Implementation may follow that adoption separately.

## Proposed principles

- **P1. Typing describes sends; it never adds a dispatch path.** Every typed
  feature lowers to ordinary message sends:
  - proxies are real classes;
  - proto objects delegate through real class chains;
  - `forward` emits real methods;
  - typed `perform` is a proven send;
  - dNU only ever handles a terminal miss.
- **P2. Keep the intrinsic set minimal.** An operator that can be an alias or
  a library definition in Telos should be one. The proposed intrinsic set is:
  - `Kind::SelectorRow`;
  - `Behavioral`, and the row primitives in `Protocol`;
  - `CallShape`, `Responds`, `Understands`, `Accepts`, `Applies`, `Call` and `CallKey`;
  - the descriptor `data` types;
  - the tower roots `Any`, `Value`, `Data` and `SumData`;
  - the compiler-owned members `Any#is`, `Any#===` and `Behavior#>>`;
  - the type forms `TypeForm`, `AnyForm`, `SubtypeOf`, `TestOf`, `Meta` and `Never`;
  - `Message`, `Invocation`, `Proceed`, `Proxy` and `Capability`;
  - `Family`, `UnboundFamily`, `DynamicFamily`, `MethodFamily`,
    `BoundMethodFamily` and `FamilySpec`;
  - `Method`, `DynamicMethod`, `MethodTable` and `ImplementationKind`;
  - for `proto`: `Entry`, `Routed`, `Tr::Provided`, `Live`, `Resend` and class
    synthesis.

  Each new intrinsic must justify itself against this list.
- **P3. Sound by construction.** Every route is either proven statically or
  checked exactly at the boundary. Reflection is total, except where
  authority requires otherwise (REFL-NO-UNWRAP).

## Proposal documents

| Document | Proposed layer | Proposed coverage |
|---|---|---|
| [ratified/reified-types.md](ratified/reified-types.md) | — | exact reified types, total reflection, one subtype relation, boundary consequences |
| [ratified/descriptor-canonicalization.md](ratified/descriptor-canonicalization.md) | L0/L6 support | canonical descriptors, intersection normalization, alpha-normalized binders, singleton admission, semantic fingerprints |
| [ratified/reflection.md](ratified/reflection.md) | L6 | descriptor `data` types, typed `Behavior` |
| [ratified/reflection-authority.md](ratified/reflection-authority.md) | L5/L6 support | observation authority, private structural reflection, capability provenance and delegation, cache non-authority |
| [ratified/selectors.md](ratified/selectors.md) | L1 | `Selector`, `SelectorPattern` as `data` |
| [ratified/surfaces.md](ratified/surfaces.md) | L0, L2, L3 | `Kind::SelectorRow`, `CallShape`, protocols, `T::Surface`, `Responds`/`Understands`/`Accepts`, call keys, the alias library, send typing |
| [ratified/typed-dispatch.md](ratified/typed-dispatch.md) | L4 | send kinds, override variance, send sites, `Message<A, R>`, `perform`, typed dNU, boundary checks |
| [ratified/typed-interception.md](ratified/typed-interception.md) | L4, L5 | `Invocation`, `Proceed`, `Interceptor`, `Transformer`, proxies, capabilities, `forward` |
| [ratified/families.md](ratified/families.md) | L5 | the family matrix (virtual/exact × bound/unbound), what is static, devirtualization, activation, authority |
| [ratified/methods.md](ratified/methods.md) | L6 | exact-arm `Method<H, Sel, F>` / `BoundMethod<H, Sel, F>`, `DynamicMethod`, `MethodTable`, typed attributes |
| [ratified/final-members.md](ratified/final-members.md) | — | the `final` modifier, compiler-owned `final intrinsic` members, `intrinsic native` |
| [ratified/conversions.md](ratified/conversions.md) | — | the `as` expression, `From<S>`, compiler-owned adoption, Symbol to `Selector` and `SelectorPattern` |
| [ratified/errors.md](ratified/errors.md) | L7 | `trait Error`, `AnyError`, `data` errors, catching, `Result`, core error types |
| [ratified/core-errors.md](ratified/core-errors.md) | L7 | conversion rules, the full universe error catalog, VM `RuntimeError` mapping, migration map, operator decline |
| [ratified/ellipsis.md](ratified/ellipsis.md) | — | `Ellipsis` as nullary `data`, the expression `...` |
| [ratified/reflection-metadata.md](ratified/reflection-metadata.md) | L6 | module, package and project metadata as `data`, which reflection types stay live classes, `Attribute` as a trait |
| [ratified/closure-labels.md](ratified/closure-labels.md) | — | labeled closure parameters |
| [ratified/class-tower.md](ratified/class-tower.md) | — | `Any`, `Object`, `Value`, `Data` and `SumData`, what `===` means per stratum, kernel placement |
| [ratified/sums-and-variants.md](ratified/sums-and-variants.md) | — | `Product` and `Sum` as compiler-derived traits, `SumData`, the `Variant` descriptor, variant classes and vocabulary |
| [ratified/recognized-products.md](ratified/recognized-products.md) | — | `Tuple`, `Record` and `Pack` as recognized `data`, canonical record order |
| [ratified/core-traits.md](ratified/core-traits.md) | — | naming rules, `Eq`, `Hash`, `PartialOrd`, `Ord`, `Enum`, operator traits, `Iter`, `Iterate`, keyed collection bounds, generic witnesses, reflected operator typing |
| [ratified/type-forms.md](ratified/type-forms.md) | — | type forms as `intrinsic type`, `Never`, `Meta<C>`, `TestOf`, `Narrow` |
| [ratified/route-sets.md](ratified/route-sets.md) | L3, L4 | type overloading: route sets, runtime arm selection, well-formedness, inheritance, coherence, `Applies`, arm-level methods and reflection, `From` |
| [proto/proto.md](proto/proto.md) | L8 | immutable `Proto`, live `Live`, delegation, checked mutation, authority split, runtime model |

## Proposed implementation order

1. **Errors:** `final`, `trait Error`, `Result::Err`, and the first `data`
   errors. This is also the first real use of supertraits, `any` and
   `impl A + B`.
2. **Class tower:** the roots `Any`, `Value`, `Data` and `SumData`, re-parenting,
   variant metaclasses and recognized products. Gate on `scripts/bench.sh vm`
   and the Wren comparison benchmarks, because lookup chains change.
3. **Reified types and descriptors.** Before descriptor interning is frozen,
   implement descriptor canonicalization: intersection normalization,
   alpha-normalized binders, canonical descriptor fingerprints, and
   singleton-static-value admission. Gate on `scripts/bench.sh vm` and the Wren
   comparison benchmarks, because object layout and inline-cache keys change.
   `TypeDescriptor::Variant` is keyed on the selector from the start, using the
   interned selector symbol until step 4.
4. **Selectors as data.**
5. **Variants:** `Variant`, `SumData#variant` and viewer-filtered `Sum.variants`,
   which need steps 3 and 4. Public structural `Product`/`Sum` reflection is not
   complete until reflection-authority privacy is implemented.
6. **Surfaces:** `Accepts`, call keys and protocols.
7. **Typed dispatch:** override variance, `Message<A, R>`, boundary checks,
   typed `perform`, then route sets, including reflective fixed-G/Dynamic
   resolution and ROUTE-DIAG diagnostics. `From` does not land until route
   selection agreement and its effect/termination contract are enforceable
   ([route-sets.md](ratified/route-sets.md#implementation)).
8. **Families:** typed references and activation, then snapshots with captured
   authority provenance and explicit delegation auditing.
9. **Interception:** `Invocation`, proxies, `forward` and capabilities.
10. **`proto`:** closure labels, class synthesis, `Proto`, then `Live`. Gate
    `Live` on benchmarks for megamorphic sites and mutation cost.

The proposed core-trait work is staged across this order: mechanical renames
before step 1, and the rest with steps 2, 6 and 7. See
[core-traits.md](ratified/core-traits.md#implementation).

## Proposal decision log

These decisions record agreement within the future proposal. They do not amend
the current specifications until adopted by their owners.

| ID | Date | Decision |
|---|---|---|
| BW-001 | before 2026-11-04 | Supertraits are written `trait A \|= B`. |
| BW-002 | before 2026-11-04 | Dispatchable existentials are written `any Tr`. |
| BW-003 | before 2026-11-04 | Combined conformance blocks are written `impl A + B for C`. |
| BW-004 | 2026-11-04 | Errors are `data` values conforming to `trait Error`. Hierarchies use supertraits; closed families use `data` sums. |
| BW-005 | 2026-11-04 | Add the `final` modifier. `Error.raise()` is `final`. |
| BW-006 | 2026-11-04 | A component getter satisfies a requirement only on an exact type match. |
| BW-007 | 2026-11-04 | `MessageNotUnderstood.receiver: Any`. `suggestions` is derived. |
| BW-008 | 2026-11-04 | `TypeError` carries `expected`, `actual` and `site`, but no value. |
| BW-009 | 2026-11-04 | `IoError` is a product with an `IoErrorKind`. Stream errors form a separate sum. |
| BW-010 | 2026-11-04 | `TextPosition` stores a UTF-8 byte offset (0-based) plus a 1-based line and a code-point column. |
| BW-011 | 2026-11-04 | The universe ships `ParseFailure`, `TextPosition` and a fallback `ParseError`. |
| BW-012 | 2026-11-04 | Typed traffic uses `Invocation`. `Message` is erased but keeps the sender's types. |
| BW-013 | 2026-11-04 | Strict override variance: contravariant parameters, covariant results. |
| BW-014 | 2026-11-04 | Dynamic entry and result checks are always on. |
| BW-015 | 2026-11-04 | A dNU override's result is checked against the caller's `expects`. |
| BW-016 | 2026-11-04 | Final members are excluded from interception. |
| BW-017 | 2026-11-04 | `Message` pattern sugar is deferred; `decode` ships now. |
| BW-018 | 2026-11-04 | `Transformer<S, T>` ships together with `Interceptor<S>`. |
| BW-019 | 2026-11-04 | `Result`'s error case is named `Err`. |
| BW-020 | 2026-11-04 | The future proposal uses reified generics and total reflection in place of the erased generics currently described in `docs/specs`. |
| BW-021 | 2026-11-04 | The surface layer from proposal 4 §3–§5 is ratified, with the changes below. |
| BW-022 | 2026-11-04 | Generic routes are instantiated through `Accepts<Sel, G>`. |
| BW-023 | 2026-11-04 | An optional entry in an open supertype must be present in the subtype (SURF-OPTIONAL-SOUND). |
| BW-024 | 2026-11-04 | Surfaces of applied types include exactly the conditional members that hold, from impls visible to the viewer. |
| BW-025 | 2026-11-04 | Dynamic sends fix `G` by exact matching, otherwise by bounds. Unions are never synthesized. |
| BW-026 | 2026-11-04 | `Object#class=(_)` is tooling-only and guarded by subtyping. `superclass=(_)` is tooling-only. |
| BW-027 | 2026-11-04 | The call-site type is named `SendSignature`, so it isn't confused with `CallableSignature`. |
| BW-028 | 2026-11-04 | Call keys (`Call<S>`, `CallKey`, `Rekey`): interceptors, transformers and typed `perform` take one key parameter `C`. |
| BW-029 | 2026-11-04 | REFL-NO-UNWRAP: reflection never reaches a proxy's target, interceptor or continuation captures. |
| BW-030 | 2026-11-04 | DNU-LINT: dNU overrides outside `Dynamic`-interop modules are linted. |
| BW-031 | 2026-11-04 | Descriptors are interned `intrinsic data`. `Behavior` is typed (G3). |
| BW-032 | 2026-11-04 | Principles P1 to P3 and the implementation order govern buildwork. |
| BW-033 | 2026-11-04 | Families are typed by fragment: `Family<P>`, covariant in `P`. Dynamic receivers give a `DynamicFamily` with a checked `typed<P>()` conversion. |
| BW-034 | 2026-11-04 | An exact reference to an absent selector is a compile error. An empty pattern family is linted. |
| BW-035 | 2026-11-04 | FAM-AUTHORITY-CAPTURED: the proposed family model carries its creator's authority, changing the current caller-authority rule if adopted. |
| BW-036 | 2026-11-04 | FAM-NO-NAME-ALIAS: the `f.value` and `f.value = v` aliases are removed in favour of `get()` and `set(_)`. |
| BW-037 | 2026-11-04 | FAM-NO-RECEIVER: a family exposes no receiver. |
| BW-038 | 2026-11-04 | Typed snapshots: `MethodFamily<T, P>` and `BoundMethodFamily<P>`. `Behavior#methodFamily<P>(matching)` replaces `>>`. |
| BW-039 | 2026-11-04 | `Behavioral` gains `Associated`, the `::` callable surface. |
| BW-040 | 2026-11-04 | Families form a matrix: virtual or exact, bound or unbound, plus checked `Dynamic*` forms. |
| BW-041 | 2026-11-04 | FAM-VIRTUAL replaces FAM-BOUND-LOOKUP-LIVE: activating a family *is* the send. Families never search at runtime (FAM-NO-SEARCH). |
| BW-042 | 2026-11-04 | FAM-DEVIRT and FAM-STATIC: exact receivers, final entries and constant families bind directly. Const routes const-evaluate. |
| BW-043 | 2026-11-04 | New unbound reference form `&S#sel`, giving `UnboundFamily<S, P>`. A single-entry form is a function that takes the receiver first. |
| BW-044 | 2026-11-04 | `>>` is typed on `Meta<C>` and const-evaluable. Snapshots capture effective implementations. Binding checks receiver <: owner. |
| BW-045 | 2026-11-04 | Typed `Method<H, Sel>` with a holder check, `ImplementationKind`, typed attributes, `DynamicMethod` and `MethodTable` (G7). |
| BW-046 | 2026-11-04 | FAM-ESCAPE-LINT was originally described as guarding FAM-AUTHORITY-CAPTURED; BW-142 amends that safety interpretation. BW-035 and BW-036 stand. |
| BW-047 | 2026-11-04 | G5: every universe error becomes `data`, following the conversion rules in core-errors.md. VM variants are mapped. |
| BW-048 | 2026-11-04 | ERR-FATAL-NOT-ERROR: internal VM faults are not catchable `Error`s. |
| BW-049 | 2026-11-04 | ERR-NO-SINGLETONS: `Unimplemented` and `Unsupported` carry holder or receiver and selector. The `unsupported` constant is removed. |
| BW-050 | 2026-11-04 | `IntParseError`, `FloatParseError` and `BoolParseError` merge into `ValueParseError(target:…)`. The contract errors merge into `ContractViolation(kind:…)`. |
| BW-051 | 2026-11-04 | New grouping traits `ArgumentFailure` and `NumericFailure`. New `MatchError`, `ResourceExhausted`, `FiberError`, `SelectorSyntaxError` and `SelectorFormationError`. |
| BW-052 | 2026-11-04 | `>>` always returns a `MethodFamily`; an exact selector gives a one-entry family (FAM-SPEC-UNIFORM). A single `Method` comes from `method(_)` or `methodFor(_)` (MTH-ACQUISITION). Exact selector literals lift to patterns (SEL-LITERAL-LIFT). |
| BW-053 | 2026-11-04 | SURF-PICK-EXACT-CLOSED: `Pick` with an exact pattern over a known entry is a closed one-entry fragment. |
| BW-054 | 2026-11-04 | FAM-VARIANCE, FAM-OWNER-BOUND and MTH-HOLDER-BOUND. Owner and holder checks move from `bind`/`invokeOn` to construction. `>>` and `method(_)` take static classes only. Runtime classes use `methodFamily<S, P>` and `boundMethodFamily<P>(on)`. Supersedes the reflective API in BW-038 and BW-044. |
| BW-055 | 2026-11-05 | The second proxy constructor is `Proxy.transforming`, since one selector has one signature. |
| BW-056 | 2026-11-05 | The erased `perform(_ message:)` is removed because it shadowed typed `perform`. `Message#sendTo(_)` is the only erased send. |
| BW-057 | 2026-11-05 | Final entries are flagged in the row (SURF-ENTRY-FINAL). Surface maps skip final and sacred entries (SURF-MAP-SKIPS). New `Intercepted<S>` bounds handlers to interceptable keys. |
| BW-058 | 2026-11-05 | SURF-MAP-REKEY: for `Intercepted` keys, a mapped surface's route reduces to `F` applied to the original. |
| BW-059 | 2026-11-05 | `Message.of` is the checked construction path outside the VM. |
| BW-060 | 2026-11-05 | Unbound families are activated through `bind`, or directly when single-entry. The `on:` activation forms are removed. |
| BW-061 | 2026-11-05 | Patterns match base names exactly (SEL-BASE-EXACT). Members are discovered by attribute. |
| BW-062 | 2026-11-05 | `Message<A, R>` is indexed by the caller's types, with `AnyMessage` as its top. dNU is generic and returns `R` (DNU-RESULT-TYPED). `SendSignature` is removed as a Telos type and becomes a VM send-site constant. A setter's value lives in the pack. Adds PACK-SUB. Supersedes BW-012, BW-015 and BW-027, and the signature part of BW-059. |
| BW-063 | 2026-11-05 | Closures gain labeled parameters. |
| BW-064 | 2026-11-05 | Labeled closure parameters use the two-word `label name: T` form, since `\|x: T\|` is already positional. |
| BW-065 | 2026-11-05 | `proto` is layered: immutable `Proto` for authoring, live `Live` for delegation, with Self's mirror split. |
| BW-066 | 2026-11-05 | Live objects grow monotonically. Mutations are atomic and checked against actual rows; failures raise `ShapeConflict`, and sends can't fail. |
| BW-067 | 2026-11-05 | `mutable` slots shadow on write, and `shared` slots write through. Both `clone` and `spawn` create instances. |
| BW-068 | 2026-11-05 | No general deletion. `clearOwn` needs equal routes. |
| BW-069 | 2026-11-05 | One parent plus trait mixins in this version. Multiple parents are deferred. |
| BW-070 | 2026-11-05 | Delegation is class inheritance over synthesized classes, keyed by parent object, own shape and body code. |
| BW-071 | 2026-11-05 | `object` declarations can't be delegation parents. The `object: T { … }` expression form is withdrawn. |
| BW-072 | 2026-11-05 | `Proto` has a third row `U`, what bodies need from the parent, so `Resend` is checked statically at `spawn` and `extend`. |
| BW-073 | 2026-11-05 | `Live.of` is the one constructor, replacing `Live.abstract`. An object becomes concrete at its first `object()` or `build()`. |
| BW-074 | 2026-11-05 | PROTO-NO-ASCEND: a handle gives no access to its parent's handle. PROTO-NO-CYCLE: `setParent` rejects cycles. |
| BW-075 | 2026-11-05 | PROTO-OPEN-TYPE: proto surfaces and reified rows are always open, so `is Exact<…>` is false. New `Routed<D>` filters forwarded entries. |
| BW-076 | 2026-11-05 | OP-DECLINE-NEVER, OP-DECLINE-INTERNAL: `unsupported()` is `Never`. It declines in a bilateral probe frame and raises elsewhere. The decline marker is VM-internal and `SemanticRoots.unsupported` is removed. Completes BW-049. |
| BW-077 | 2026-11-05 | Within the proposal, `Unsupported` becomes a sum, `Member(receiver, selector)` and `Operands(operator, left, right)`. `UnsupportedOperation` maps to `Operands` (OP-DECLINE-EXHAUSTED). Amends the proposal's core-errors.md. |
| BW-078 | 2026-11-05 | UNIMPL-HOLDER: `Unimplemented.holder` is the declaring type. UNIMPL-SEPARATE: it stays a separate type from `Unsupported`. |
| BW-079 | 2026-11-05 | ELL-NULLARY-DATA, ELL-NO-ROOT: `Ellipsis` is nullary `data`. The `ellipsis` global, `Ellipsis.instance` and `SemanticRoots.ellipsis` are removed. |
| BW-080 | 2026-11-05 | ELL-VALUE-ONLY: only the expression `...` evaluates to `Ellipsis()`. Pattern and type-level ellipses are not reified as it. |
| BW-081 | 2026-11-05 | REFL-CLASS-TEST: a reflection type is a class only if it is a live handle. `Module`, `Package` and `Project` stay classes. Everything else is `data`. |
| BW-082 | 2026-11-05 | REFL-VALUE-DATA: module, package and project metadata is `native data`. `Uri` is one canonical text component. New `UriSyntaxError`. |
| BW-083 | 2026-11-05 | REFL-IDENTITY-OPAQUE: `ModuleIdentity`, `PackageIdentity` and `ProjectIdentity` are `data` with an `internal` constructor and no public components. `ProjectIdentity` exposes `isStable`. |
| BW-084 | 2026-11-05 | REFL-EXPORT-SPLIT: `Export` is a descriptor without a value. `Module#export(_)` reads the live value. `ExportTable` and `ChildModuleTable` become `Map`s. |
| BW-085 | 2026-11-05 | REFL-DEP-ENUMS: `DependencyPhase` and `DependencyReason` replace the hardcoded `#runtime` and `#selectiveValueImport` symbols. |
| BW-086 | 2026-11-05 | REFL-ATTRIBUTE-TRAIT: `Attribute` is a marker trait, so `data` types can be attributes. |
| BW-087 | 2026-11-05 | REFL-NO-INTERNAL-RESULT: typing result sums drop the internal-failure cases. The rest of `typing/` is deferred behind probe 06. |
| BW-088 | 2026-11-05 | TOWER-ROOT, TOWER-STRATA: `Any` is the root class, with kernel strata `Object` and `Value`. TOWER-NO-CROSS: superclass edges never cross strata. |
| BW-089 | 2026-11-05 | VALUE-EGAL: `===` is allocation identity on `Object` and structural on `Value`. VALUE-NO-MUTATION, VALUE-NO-COPY: values have no in-place mutation, `copy` or `clone`. |
| BW-090 | 2026-11-05 | DATA-MEMBERSHIP: `Data` holds every `data` declaration whose declared components are its complete state. DATA-DERIVED: the compiler derives metadata, and `==`, `hash` and `toString` are inherited natives. DATA-NO-CLASS: `data class` is not a category. |
| BW-091 | 2026-11-05 | SUM-SEALED, SUM-DISJOINT: `Product` and `Sum` are both sealed traits and never overlap. SUM-ROOT-CLASS: `Enum` is the base class of every sum root. |
| BW-092 | 2026-11-05 | VARIANT-WORD: `variant` replaces `case` on the surface and in specs. |
| BW-093 | 2026-11-05 | ENUM-ENTRY, VARIANT-NO-GEN: `Enum#variant` and `Enum.variants` are the only runtime entry points. Metadata lives on `Variant`, and nothing reflective is generated per sum or variant. |
| BW-094 | 2026-11-05 | Within the proposal, VARIANT-ID makes a `Variant` `(owner, selector)`; VARIANT-INDEX makes `index` the declaration position, not a discriminant. `TypeDescriptor::Case` becomes `TypeDescriptor::Variant(sum, selector)`. Amends the proposal's reified-types.md. |
| BW-095 | 2026-11-05 | VARIANT-METACLASS: variant classes get ordinary metaclasses, so the parallel rule has no exception. |
| BW-096 | 2026-11-05 | RECOG-DATA, RECOG-OWNER: `Tuple`, `Record` and `Pack` are `data` under `Data`, recognized by owner identity. "Anonymous" is not a category. RECOG-NO-COLLECTION removes `Tuple`'s `Collection` edge. |
| BW-097 | 2026-11-05 | RECOG-CONFORMANCE: closed and generic applications of recognized products are ordinary conformance targets. Open forms aren't. |
| BW-098 | 2026-11-05 | RECORD-CANONICAL-ORDER: records observe canonical `FieldKey` order at runtime, which keeps VALUE-EGAL sound. |
| BW-099 | 2026-11-05 | The class tower is implemented before reified types. `Variant` follows selectors as data. |
| BW-100 | 2026-11-06 | NAME-NO-ABLE, NAME-CAPABILITY, NAME-NO-INTO, NAME-NO-LAW-CLAIM: core names drop capability suffixes. `Addable` becomes `Add`, and likewise across the rename table. |
| BW-101 | 2026-11-06 | `Iterable` becomes `Iterate` and `Iterator` becomes `Iter`. The selector `iter` replaces `iterator`. `-Iterator` types become `-Iter`. |
| BW-102 | 2026-11-06 | ITER-CURSOR-TYPE: `Iterate`'s associated traversal type is `Cursor`. |
| BW-103 | 2026-11-06 | OP-CLOSED: core operator traits are closed over `Self`, with no `Add<R>`. New `FloorDiv`, `Mod`, `Num` and `Frac`. Mixed-type generic code uses `Accepts`. |
| BW-104 | 2026-11-06 | EQ-LAW: `Eq` adds a law to `Any#==`. There is no `PartialEq`. |
| BW-105 | 2026-11-06 | `PartialOrd` and `Ord`. ORD-NOT-UNIVERSAL moves `<`, `<=`, `>` and `>=` off `Any`. ORD-TOTAL-LAW: `Ord` excludes `Unordered` by law, not by result type. |
| BW-106 | 2026-11-06 | KEY-HASH, KEY-NO-DYNAMIC: keyed collections require `Hash`, and `Dynamic` doesn't discharge the bound. `any Hash` is the explicit heterogeneous key type (ANY-HASH-SELF, ANY-KEY-RELATION, GEN-INFER-ANY). |
| BW-107 | 2026-11-06 | WIT-INSTANCE, WIT-ERASED, WIT-SURFACE, WIT-ERASED-NO-SITE: an `erased` generic witness may satisfy a monomorphic requirement. Native `universe` methods only in this version. Amends BW-013. |
| BW-108 | 2026-11-06 | `Number` operators become generic routes, removing the `Self` result that was wrong for `Int + Float`. FAM-ERASED-INSTANTIATE. |
| BW-109 | 2026-11-06 | HASH-NOT-UNIVERSAL: `hash` leaves `Any` once surfaces land. HASH-AGREE, HASH-NO-EQ-SUPER, HASH-NO-MUTABLE, HASH-KERNEL, HASH-DATA, HASH-OBJECT. ERR-EXISTENTIAL-EQ no longer covers hashing. |
| BW-110 | 2026-11-06 | DERIVE-EQ, DERIVE-HASH, DERIVE-OVERRIDE-EXPLICIT, DERIVE-NO-ORD: `data` derives `Eq` and `Hash` from its components. Ordering is always explicit. |
| BW-111 | 2026-11-06 | OP-TRAIT-DIRECT, OP-REFLECTED-SUB, OP-REFLECTED-CHECKED, OP-PROBE-ENTRY, OP-STATIC-BOUND, ORD-COMPARE-DIRECT: typing rules for reflected operators. |
| BW-112 | 2026-11-06 | Supporting traits `Bounded`, `Step`, `Default`, `Clone`, `Size`, `Index`, `IndexMut` and `Collect`. `Seq` is reserved. `From`, `Into` and `Show` are not adopted. |
| BW-113 | 2026-11-06 | HASH-NO-BLANKET: no blanket `Hash` on `Value`, `Data` or `Object`. DERIVE-IDENTITY: a class with identity `==` derives `Eq` and `Hash`, replacing the explicit witness in HASH-OBJECT from BW-109. HASH-OVERRIDE-PAIR: a subclass overriding `==` must override `hash`. Amends VALUE-WELL-FOUNDED and DATA-NO-CLASS. |
| BW-114 | 2026-11-06 | FIN-INTRINSIC, FIN-INTRINSIC-ABSENT, FIN-INTRINSIC-NO-SEND, FIN-INTRINSIC-TYPING: `is` moves from `Object` to `Any` as a `final intrinsic` facade with no runtime method or surface entry. Amends FIN-HAS-BODY, FIN-SURFACE and FIN-ORDER. |
| BW-115 | 2026-11-06 | `===` becomes a second `final intrinsic` facade on `Any`. FIN-INTRINSIC-RESERVED reserves both selectors in every declaration form, reversing the user `is(_)` method that `docs/specs/typing/type-tests.md` allows. |
| BW-116 | 2026-11-06 | ORD-SELECTOR, ORD-REFLECTED-REVERSE: `<=>(_)` replaces `compare(_)` with no alias and stays an ordinary, overridable send. Replaces ORD-COMPARE-DIRECT from BW-111. |
| BW-117 | 2026-11-06 | FORM-INTRINSIC-TYPE, FORM-NOT-DATA, FORM-NOT-TOWER, FORM-TYPE-ALIAS, FORM-DATA-STAYS: type forms are `intrinsic type`, not `data`. Amends DATA-MEMBERSHIP. |
| BW-118 | 2026-11-06 | NEVER-INTRINSIC, NEVER-NOT-ALIAS, NEVER-NO-IMPL, NEVER-TYPE-VALUE: `Never` stays `intrinsic type Never` and isn't an alias of `TypeDescriptor::Bottom`. REIFY-TOP and REIFY-BOTTOM state the link as laws. |
| BW-119 | 2026-11-06 | META-REFINEMENT, META-BEHAVIOR: `Meta<C>` is a refinement over class objects, with `Meta<C> <: Behavior`. |
| BW-120 | 2026-11-06 | `Testable<B>` becomes `TestOf<B>`, `TypeTest<B>` becomes `Narrow<B>`, and `.testable` becomes `.asTest` (TESTOF-SELECTOR). NARROW-EXISTENTIAL, NARROW-LAW, NARROW-TYPE-VALUE, NARROW-NOT-AUTHORITY: `any Narrow<B>` is first-class, while `is`, type patterns and handlers stay on the membership kernel. |
| BW-121 | 2026-11-06 | `e as T` with a user-defined `From<S>` (AS-CHECK, AS-ORDER, AS-NO-DOWNCAST, AS-DYNAMIC, AS-ONE-STEP, FROM-TOTAL, FROM-EXACT-WITNESS). `Into` stays out (FROM-NO-INTO). CONV-NO-USER-IMPLICIT: user impls run only through `as`. Amends BW-112. |
| BW-122 | 2026-11-06 | SYM-LITERAL-ADOPT, SYM-CONST-AS, SYM-RUNTIME-EXPLICIT: the compiler converts literal and `const` Symbols to `Selector` and `SelectorPattern`. Runtime Symbols go through `parse`. |
| BW-123 | 2026-11-06 | SEL-GETTER-LITERAL: `#move` is the getter, and `#move...` stays the whole family. SEL-ACCESSOR-LITERAL: `#name=` is getter plus setter. SEL-SETTER-FORMS removes `#name=...`. |
| BW-124 | 2026-11-06 | FIN-INTRINSIC-NATIVE, FIN-INTRINSIC-AGREE, FIN-INTRINSIC-OWNER: `intrinsic` owns the operator form and `native` supplies a runtime route, so they may combine on `final` `universe` members. `is` and `===` stay bodyless, and `is` becomes `const`. Amends BW-114 and BW-115. |
| BW-125 | 2026-11-06 | `Behavior#>>` is `final const intrinsic native` (BEH-SHIFT-REFINE, BEH-SHIFT-AGREE, BEH-SHIFT-PATTERN-ONLY, BEH-SHIFT-ABSENT, BEH-SHIFT-DYNAMIC, BEH-SHIFT-AUTHORITY). Runtime classes and patterns get an inspectable snapshot, and typed results stay with `methodFamily`. Amends the `>>` parts of BW-044 and BW-054. |
| BW-126 | 2026-11-06 | ROUTE-ENTRY, ROUTE-CONCEPTUAL, ROUTE-RECEIVER-FIRST, ROUTE-RUNTIME-SELECT, ROUTE-HEAD-LOWERING: a selector has one entry holding a route set. The receiver's class fixes the set, reified argument types choose the arm, and selection lowers to one real method. |
| BW-127 | 2026-11-06 | ROUTE-UNAMBIGUOUS, ROUTE-MONOTONE, ROUTE-TESTABLE, ROUTE-APPLIED-MEET, ROUTE-GENERIC-UNIFORM, ROUTE-RIGID, ROUTE-INSTANTIATE-FIRST: arm well-formedness. Covariant applied types overlap and need a meet arm. |
| BW-128 | 2026-11-06 | ROUTE-COVER, ROUTE-RESULT, ROUTE-INFER-SYNTH, ROUTE-MISS-TYPEERROR, ROUTE-SUB: static typing of route sets, without backtracking. An arm miss is a `TypeError`, never dNU. |
| BW-129 | 2026-11-06 | ROUTE-OVERLOAD-MARK, ROUTE-SHADOW-RESOLVED, ROUTE-ORPHAN, ROUTE-LINK-CHECK, ROUTE-GLOBAL-ARMS, ROUTE-ACCESS-UNIFORM, ROUTE-FINAL-UNIFORM: inheritance, coherence and modifiers. |
| BW-130 | 2026-11-06 | `Applies<Sel, G, A>` is a new intrinsic. `CallKey` gains `A`. `Method` is one arm. New `RouteDescriptor`, `TypeDescriptor::Routes` and `Intersection`. ROUTE-MAP constrains surface maps. |
| BW-131 | 2026-11-06 | `Number` operators become route sets. ROUTE-NUMBER-NO-ERASED withdraws `erased` and the WIT rules. Supersedes BW-107 and the routes in BW-108. OP-ROUTE-DECLINE and OP-ROUTE-NO-FALLTHROUGH adapt bilateral dispatch. OP-CLOSED stands. |
| BW-132 | 2026-11-06 | CONV-AS-EXACT, CONV-SEND, CONV-ORPHAN: `From` applications contribute arms of `Self.from(_)`. `as` stays an exact bind (FROM-EXACT-WITNESS), and `X.from(a)` is an ordinary multi-arm send. Resolves two open items in conversions.md. |
| BW-133 | 2026-11-06 | DESC-INTERN-REPRESENTATION and DESC-EQUIVALENCE-SEMANTIC: `TypeId` identifies an interned canonical representation; semantic equivalence remains the canonical type relation. |
| BW-134 | 2026-11-06 | DESC-INTERSECTION-* use canonical type-algebra laws; flatten, deduplicate, eliminate `Any`, collapse `Never`, remove known redundant supertypes, collapse zero/one-member forms, and never require distributive expansion. |
| BW-135 | 2026-11-06 | DESC-BINDER-SEMANTIC, DESC-ALPHA and DESC-BOUND-NORMAL: generic identity uses canonical binder scope/index, not source names; bounds are normalized and canonically ordered where source order is nonsemantic. |
| BW-136 | 2026-11-06 | DESC-SINGLETON-* admit only canonical static semantic values; runtime values are not promoted, and arbitrary runtime heap graphs cannot enter descriptor interning. |
| BW-137 | 2026-11-06 | ROUTE-CANONICAL-NO-SOURCE: canonical route ordering uses normalized semantic descriptor fingerprints, not rendered or source text. |
| BW-138 | 2026-11-06 | MTH-RESOLVE-FIXED-G, MTH-RESOLVE-DYNAMIC and MTH-RESOLUTION-CARRIES-G: reflective resolution separates fixed instantiation from Dynamic inference and uses the dispatch kernel. |
| BW-139 | 2026-11-06 | ROUTE-DIAG-* define the first-failing-slot frontier and normalized expected union; runtime lowering remains `TypeError`. |
| BW-140 | 2026-11-06 | AUTH-IDENTITY-INDEPENDENT, AUTH-OBSERVATION-RELATIVE, AUTH-DESCRIPTOR-PROJECTION and AUTH-CACHE-NOT-AUTHORITY: authority restricts observation/capability, never semantic identity; cached privileged data is not permission. |
| BW-141 | 2026-11-06 | AUTH-STRUCTURAL-* keep `Product`/`Sum` conformance global while making opaque product, sum and variant shape authority-sensitive. |
| BW-142 | 2026-11-06 | FAM-AUTHORITY-PROVENANCE, FAM-AUTHORITY-NO-ESCALATE and FAM-DELEGATION-CAPABILITY: families carry creator authority; delegation is allowed and auditable; amends BW-035 and BW-046. |
| BW-143 | 2026-11-06 | CONV-AS-STATIC-ADMISSION, CONV-AS-SEND and CONV-AS-AGREE: `From<S>` proves coverage, while `as` and direct `T.from(e)` use the same route selection. Supersedes FROM-EXACT-WITNESS in BW-121 and CONV-AS-EXACT in BW-132. |
| BW-144 | 2026-11-06 | FROM-TERMINATES, FROM-NO-RAISE, FROM-PURE and FROM-UNKNOWN-REJECTED: `From` requires compiler-recognized termination, no-raise and permitted-effect evidence. |
| BW-145 | 2026-11-06 | FROM-RESOURCE-ORTHOGONAL: ambient resource exhaustion and fatal VM failure are outside the conversion-domain guarantee. |
| BW-146 | 2026-11-06 | PROJECT-ID-* scope ephemeral `ProjectIdentity` equality by session; session-local identities are nonportable, while stable identities may cross sessions. Amends BW-083. |
| BW-147 | 2026-11-06 | SURF-MULTIARM-TYPING: multi-arm sends use `Applies`/`RouteFor`/`ResultFor`; `RouteAt` is used only for one arm. |
| BW-148 | 2026-11-06 | REIFY-CANONICAL-CONSTRUCTION: every composite descriptor is constructed through one canonical descriptor/type-algebra authority before interning. |
| BW-149 | 2026-11-07 | WORLD-* define immutable dispatch worlds, atomic validated publication, one world per live send, world-guarded caches, and frozen versus live callable behavior within the future proposal. |
| BW-150 | 2026-11-07 | DYN-G-* fix one Dynamic generic argument pack from observations across the conditionally applicable route set, before selection; arm traversal order is nonsemantic. Amends BW-127. |
| BW-151 | 2026-11-07 | COND-* separate certified viewer surfaces from exact-receiver effective behavior; a static conditional contract must hold uniformly over admissible exact receiver subtypes. Amends BW-024 and BW-126. |
| BW-152 | 2026-11-07 | KEY-* make key equivalence and compatible hashing compositional `Hash` evidence, including numeric SameValueZero, derived Data and `any Hash`. Amends BW-106, BW-109 and BW-110. |
| BW-153 | 2026-11-07 | FIN-* use exact target effective finality through all views; transformers preserve target-final routes and world publication maintains that obligation. |
| BW-154 | 2026-11-07 | PROXY-* preserve the static surface while reifying the exact opaque generated proxy type and preventing target unwrap. Amends BW-029. |
| BW-155 | 2026-11-07 | MTH-BIND-EXACT separates a single captured Method from a bound family; its complete route retains the selected argument pack. |
| BW-156 | 2026-11-07 | INT-SITE-ARM and ROUTE-CALLER-KEY-PRESERVED: interception retains caller Site and exact selected Arm separately; Invocation is an opaque VM capability and Message remains caller-typed. |
| BW-157 | 2026-11-07 | PROT-ANY-BASE and ANY-UNIVERSAL-SURFACE: routed universal Any behavior is the implicit base of every protocol surface; exactness closes only the extension tail. |
| BW-158 | 2026-11-07 | REIFY-ID-*, REIFY-RELATION-* and REIFY-NO-UNIVERSAL-WORD: exact type recovery is semantic, while TypeId ownership, descriptor wrappers, interning and relation caches have bounded representation/lifetime freedom. |
| BW-159 | 2026-11-07 | FAM-AUTHORITY-STATE: authority-bearing families are identity capability objects; UnboundFamily is not structural data with hidden provenance. |
| BW-160 | 2026-11-07 | ROUTE-OVERLOAD-MARK is classified once against the complete inherited entry, so a declaration may legally shadow some arms while coexisting with others. |
| BW-161 | 2026-11-07 | TOWER-BOOL-SUM and TOWER-PRIVATE-SENTINEL: Bool is an Enum/Data value sum; the private Nil/uninitialized sentinel is outside the semantic tower and has no trait conformance. |
| BW-162 | 2026-11-07 | NEVER-BOTTOM-FIRST and NEVER-VACUOUS-TRAIT: Never has no surface/members, while witness-free trait conformance may be compiler-derived vacuously. |
| BW-163 | 2026-11-07 | RESOURCE-MEMORY-BUDGET distinguishes catchable managed memory exhaustion from fatal host OOM; degraded raising avoids recursive allocation. |
| BW-164 | 2026-11-07 | SEL-SYMBOL-CANONICAL, SEL-BASE-NAME and SYM-LITERAL-INFER complete selector reflection and allow selector literals to solve bounded static selector parameters. |
| BW-165 | 2026-11-07 | General Result unwrap/expect raise structured UnwrapError, while Error-typed get directly propagates; legacy ErrorObject subclasses require explicit Error conformance during migration. |
| BW-166 | 2026-11-07 | ROUTE-RELATION-BUDGET and ROUTE-ADMISSION-LIMIT: executable route sets are admitted under fixed semantic limits (10,000 steps, 1,000 relation pairs/query, 100 SCC iterations, depth 128); exhaustion rejects declaration/link publication rather than guessing a relation. |
| BW-167 | 2026-11-07 | ROUTE-G-NO-RESULT-INFER: multi-arm G is fixed from explicit type arguments or argument-side constraints/bounds; expected result types may check the completed call but never influence G or arm selection. |
| BW-168 | 2026-11-07 | MSG-G-STATE: Message.typeArguments carries an already-fixed route G when one exists; Message#sendTo preserves carried G and invokes shared Dynamic inference only when no G is fixed. MSG-ARGUMENT-TYPE-VECTOR keeps labels in the selector rather than duplicating them in argumentTypes. |
| BW-169 | 2026-11-07 | REIFY-ROUTES-ADMITTED / ROUTE-DESC-ADMITTED: executable and runtime-reflected route-set descriptors are published only after route admission, so relation-budget exhaustion happens before a ground descriptor becomes observable and REFL-TOTAL remains Boolean/plain-value. |
| BW-170 | 2026-11-07 | ANY-NAME-DEFERRED: value-level `name` is not part of the implicit Any/protocol base while its placement/collision semantics remain open; Behavior#name and x.class.name are unaffected. |
| BW-171 | 2026-11-07 | SUMDATA-ROOT, SUMDATA-ENTRY, SUMDATA-NOT-SUM: the sum tower base is renamed from `Enum` to `SumData`. Every sum root is compiler-parented directly under `SumData`; exact variants remain subclasses of their root. `SumData#variant` is the universal instance-side sum operation, and `SumData` itself does not conform to `Sum`. Amends BW-091, BW-093 and the tower-root portion of BW-161. |
| BW-172 | 2026-11-07 | SUM-VARIANTS, SUM-CONFORMANCE-EXACT: `Sum` remains sealed and compiler-derived for sum roots only and provides viewer-relative class-side `variants(viewedFrom:)`. Trait conformance does not follow nominal inheritance, so exact variants remain `Product` but not `Sum`. `variants` is conformance-provided behavior, not inherited `SumData` behavior. Supersedes the `Enum.variants` portion of BW-093. |
| BW-173 | 2026-11-07 | ENUM-VALUE, ENUM-ROUNDTRIP, ENUM-CONTIGUOUS, ENUM-TOTAL, ENUM-ORTHOGONAL: `Enum` is the ordinary discrete-value capability previously approximated by `Step`. It uses integer ordinals with total checked conversion/successor/predecessor behavior and is independent of `Sum`, `Product`, `Ord` and `Bounded`. `Step` is withdrawn. Amends BW-112. |
| BW-174 | 2026-11-07 | ENUM-EXPLICIT-DERIVE, ENUM-DERIVE-NULLARY, ENUM-DERIVE-APPLICABLE, ENUM-DERIVE-AUTHORITY: sum structure alone never implies `Enum`; an eligible nullary sum opts in with trailing `deriving Enum`. Every declared variant must be nullary. Exact applications densely enumerate applicable variants in source order; `Variant.index` stays distinct source-definition metadata. The explicit derivation exports value-enumeration capability without exposing private variant metadata. |
| BW-175 | 2026-11-11 | ORD-REFLECTED-FROM replaces ORD-REFLECTED-REVERSE: the reflected `<=>` candidate is `<=>(from:)` with an unreversed result, like every other reflected operator. ORD-SELECTOR is unchanged: `compare(_)` stays removed with no alias. |


### Supersession and amendments

- **BW-091/BW-093.** BW-171/BW-172 replace the `Enum` tower class with
  `SumData`, retain disjoint compiler-derived `Sum`/`Product`
  classification, place instance `variant` on `SumData`, and place family
  `variants(viewedFrom:)` on `Sum`.
- **BW-112.** BW-173 withdraws `Step`; the name `Enum` is no longer occupied
  by the sum tower and now denotes the discrete-value capability.
- **BW-161.** Bool remains a two-variant Data value sum, now under `SumData`.
  Sum membership does not by itself establish `Enum` conformance.
- **BW-174.** `Enum` derivation is explicit: an eligible nullary sum writes
  `deriving Enum`. Applied sums densely enumerate applicable variants in source
  order; `Variant.index` remains separate source-definition metadata.

- **BW-024/BW-126.** BW-151 requires uniform static conditional contracts and exact-receiver runtime selection; a nominal class alone does not determine conditional behavior.
- **BW-106/BW-109/BW-110.** BW-152 replaces the `==`-except-numbers shortcut with complete compositional key witnesses.
- **BW-029.** BW-154 retains no-unwrap while exposing an opaque generated proxy identity, rather than equating exact type with the static surface.
- **BW-127.** BW-150 replaces per-arm Dynamic generic inference with one set-level inference. BW-167 additionally forbids expected-result constraints from fixing `G` for a multi-arm send.
- **BW-128/BW-147.** BW-167 clarifies that multi-arm static coverage/result typing happens only after argument-side `G` fixation; contextual result typing cannot select a route.
- **BW-028.** BW-156 refines one ambiguous interception key into caller Site plus selected Arm without changing the public CallKey primitive.
- **BW-035/BW-046.** BW-159 makes the hidden-provenance requirement representation-safe: authority-bearing family values are identity capabilities.
- **TDR-0004 direction.** BW-161 resolves the proposal-side Bool/Nil placement: Bool is a value sum and private Nil is not a language value.

- **BW-121.** FROM-TOTAL is replaced by FROM-TERMINATES, FROM-NO-RAISE and
  FROM-PURE. FROM-EXACT-WITNESS is superseded by CONV-AS-STATIC-ADMISSION and
  CONV-AS-SEND. AS-CHECK, AS-ORDER, AS-NO-DOWNCAST, AS-DYNAMIC, AS-ONE-STEP,
  and the exclusion of `Into` remain.
- **BW-130.** `RouteDescriptor`, `TypeDescriptor::Routes` and
  `TypeDescriptor::Intersection` follow BW-133 through BW-137 canonicalization.
- **BW-132.** Withdraw CONV-AS-EXACT; retain CONV-SEND and CONV-ORPHAN, and
  add CONV-AS-SEND so direct and cast conversion syntax agree.
- **BW-035/BW-046.** Captured family authority remains, with BW-142 defining
  provenance, no escalation, and delegation auditing. FAM-ESCAPE-LINT is not
  the safety boundary.
- **BW-083.** Opaque identity and `isStable` remain; BW-146 scopes ephemeral
  equality by session.
- **BW-094.** Replace stale `Case` descriptor text with
  `TypeDescriptor::Variant(sum, selector)` wherever it remains active.

## Open proposal questions

- **`typing/` reflection types.** Blocked on probe 06: `Type` versus
  `TypeDescriptor`, the missing `Dynamic`, type-lambda and `Self` cases,
  and pack-kind/callable-rest reflection. In particular the current
  `ParameterDescriptor::Rest(element)` cannot round-trip already-supported
  named-method `**rest`, `***rest`, or lane-contract forms such as
  `*xs: *P`; resolving that requires the pack/static-kind descriptor
  ontology rather than inventing a lossy rest case.
  See [reflection-metadata.md](ratified/reflection-metadata.md#deferred) and
  [probe 02](probes/02-call-shapes.md).
- **`Proto.of<T>()` interface-first mode.** It would remove `self` annotations
  and allow self-returning methods, if a protocol mentioning itself doesn't
  threaten `<:` decidability.
- **Multiple parents** (BW-069).
- **Rebuilding `Proxy` on the class synthesis primitive.**
- **Thread safety of live mutation.** Only fiber atomicity is assumed.
- **Closure `**rest` and `***rest`**, which typed function decorators need
  (probe US-1).
- **Class tower.** Immutable collection classes, value-level `name` placement,
  functional update and default inheritability.
  See [class-tower.md](ratified/class-tower.md#open).
- **Core traits.** Inferred `Dynamic` keys, `RangeMap`'s bound, key types for
  `Map.from` and `Module#metadata`, and a streaming `Hasher`.
  See [core-traits.md](ratified/core-traits.md#open).
- **`final intrinsic`.** Removing `ImplementationKind::Intrinsic`, enumerating the
  sacred selector set, and `>>` through attenuating proxies.
  See [final-members.md](ratified/final-members.md#open).
- **Conversions.** Open-world algebraic realization remains open. Direct
  `X.from(a)` uses ordinary route-set selection under BW-143; package-level
  ownership coherence is already ROUTE-ORPHAN/CONV-ORPHAN.
  See [conversions.md](ratified/conversions.md#open).
- **Type forms.** Variance on trait parameters.
  See [type-forms.md](ratified/type-forms.md#open).
- **Variants.** The type of `owner` and record-shaped variant selectors. Public
  structural shape is authority-sensitive under BW-141. See
  [sums-and-variants.md](ratified/sums-and-variants.md#open).
- **Reflection and capabilities.** The exact source spelling for deliberate
  family delegation; the stable payload source for `ProjectIdentity`; whether
  public structural shape uses a named capability trait, descriptor reflection,
  or both; and whether `From` adopts existing effect/termination syntax or
  introduces new surface syntax.
