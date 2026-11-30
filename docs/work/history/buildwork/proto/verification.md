# Verification

Status: proposed 2026-11-05. None of these probes or tests exist yet. Numbers here are
this set's own, and are separate from the existing probes `05`, `07`, `11`, `12` and
`CS-06`.

## Probes before implementation

Each needs a verdict at M0. The "If it fails" column says what reopens.

| # | Question | If it fails |
|---|---|---|
| P1 | Can the checker use a type parameter's bound as an argument's expected type, and push it into closures inside a record literal (SREC-BOUND-EXPECTED)? | Most ergonomic gain is lost. Fall back to annotating `me` per closure, or pass `B` explicitly. Reconsider builder form. |
| P2 | Does `{ #key: value }` parse beside existing record and block literals, for every selector form (`#a`, `#a()`, `#a(_, b)`, `#a=(_)`, `#[_]`)? | Choose a marked literal form. |
| P3 | Can `SelectorRecord` share `RowData<K>` without new row laws? | Selector records need their own implementation. |
| P4 | Do `Add`, `Refine`, `PickKeys`, `PickSlots`, `FitsIn` and the row maps reduce on ground rows and stay stuck correctly otherwise? | Redesign the failing operator. |
| P5 | How does a protocol declare a setter entry? This set writes `radius=(_ value: Float) -> Unit`. | Spelling change only. |
| P6 | Can `Proxy.implementing` reuse stub synthesis with no target? | Kernel needs its own stub path. |
| P7 | Can every `where` clause in `Proto` and `Live` be evaluated at runtime from descriptors, including `Refine` well-formedness (PROTO-REIFIED-GUARD)? | Dynamic entry into `Live` must be forbidden or restricted. |
| P8 | What does the concurrency model guarantee about field and stack visibility across threads or fibers? | Tighten KRN-INSTALL-ATOMIC and PROTO-WRITE-ORDER. |
| P9 | Do Dynamic sends, `Message#sendTo` and `DynamicMethod#invoke` enforce `where` clauses at entry? The ratified text covers parameter types and bounds, but not multi-parameter clauses such as `S2 <: S`. | If they do, PROTO-REIFIED-GUARD can shrink. If not, it's required as written. |
| P10 | Do type-level records and rows stay fast enough on a realistic section size? | Cap section size, or cache row reductions. |

## Prior work to read

| Item | Why |
|---|---|
| Probe `05`, `SURF-SUB-MONOTONE` | May be required for `Refine` chains |
| Probe `07` | Rest-capable entries, deferred here |
| Probe `11` | Generic routes through traits, deferred here |
| Probe `12` | Non-public entries, deferred here |
| Probe `CS-06` | `***A` binders. Internal use only here, so it may no longer block. |
| Record specification | `FieldKey`, literal grammar, optional fields |
| `docs/spec/lang/callables/arguments.md` | Argument rules for `next` and stubs |

## Conformance suite

Add a language-corpus label `proto`. Rows marked "reject" expect a compile error, and
each should assert the error names the key or clause at fault.

### M1: selector records

| Case | Expect |
|---|---|
| Literal with each selector form | type has those keys |
| Duplicate key | reject |
| Extra key against a closed target | reject |
| Covariant field subtype | accept |
| `{}` with no expected selector record | stays what it means today |
| `TypeDescriptor.of` on a selector record | `SelectorRecord(…)` case |

### M2: row operators

| Case | Expect |
|---|---|
| `Add` sharing a key at equal routes | reject |
| `Refine` with narrower method result | accept |
| `Refine` with wider method result | reject |
| `Refine` narrowing a getter whose setter is in `P` | reject |
| `Refine` narrowing a getter with no setter | accept |
| `Refine` replacing a final entry | reject |
| `Refine<P, Own> <: P` on generated rows | always holds |
| Row map on a generic or rest entry | entry omitted |

### M3 and M4: stubs and kernel

| Case | Expect |
|---|---|
| Hand-written `Receiver` answers each route kind | works |
| Stub receives its own receiver as `me` | identity holds |
| `Proxy.implementing` with a final entry in `P` | reject |
| Reflection on a stub | surface only (REFL-NO-UNWRAP) |
| Two objects with one surface | share a stub class |
| Dynamic send to a selector outside `P` | `MessageNotUnderstood` |
| Dynamic send with wrong argument type | `TypeError` |

### M5: `Proto` and `build`

| Case | Expect |
|---|---|
| Each row in the "Compile errors" table of [authoring.md](authoring.md) | reject |
| Unannotated closures take types from `S` | accept (P1) |
| Narrower `me` annotation | accept |
| Labeled route `#render(_, debug)` | body binds its label |
| Callable field from `&T#m` | accept |
| Two objects from one `Proto` with `vars` of a `List()` | distinct lists |
| Thunk that raises | `build` raises, and no object exists |
| Authoring runs no thunks | counter stays zero |

### M6: `Live` creation and delegation

| Case | Expect |
|---|---|
| The radius walkthrough in [object-semantics.md](object-semantics.md) | exact values |
| `me` in an inherited body | receiver identity |
| `object()` on an abstract object | reject |
| `object()` twice | identical |
| `shared` written through a descendant | declarer changes |
| Grandchild reads through child's copy | nearest location |
| `clone` then write | original unchanged |
| `clone` of a `shared` declarer | new location |
| `clone` runs no thunks | counter unchanged |
| Children aren't cloned | child still reads original |

### M7: `overrides` and `extend`

| Case | Expect |
|---|---|
| `next()` on a method, getter and setter | parent's implementation, `me` kept |
| Labeled `next(doc, debug: flag)` | labels preserved |
| Override chain over three levels | runs in order |
| `extend` with child override | `next` reaches parent fragment |
| `extend` with computed getter over a `vars` | setter still has storage |
| Override with no parent entry | reject |
| `next` escaping its call, then activated | runs correctly |

### M8: mutation

| Case | Expect |
|---|---|
| `redefine` seen by descendant without own entry | new body at next send |
| Descendant with own entry | unaffected |
| Override's `next` after parent `redefine` | new parent body |
| `redefine` key outside `P` | reject |
| `redefine` needing more than `S` | reject |
| `redefine` with a raising thunk | nothing changes |
| `clearOwn` at equal routes | inherited runs |
| `clearOwn` at differing routes | reject |
| `clearOwn` with no own entry | no change |
| `clearOwn` on a `vars` getter | setter cleared too |
| `setParent` to wider parent | reject |
| `setParent` state pattern | new behavior, own state kept |
| `setParent` to a descendant or itself | `ParentCycle`, no change |
| `setParent` and back | own copy visible again (PROTO-ORPHAN-SLOT) |
| Aliased handles after mutation | agree |

### Attack cases

Every row A1 to A20 in [soundness.md](soundness.md) gets a named test,
`proto_attack_a1` onward. A static defense expects a compile error. A runtime defense
expects its stated outcome. A13 needs a stress test, and its form depends on P8.

### M9: authority and reflection

One test per rule in [authority-and-reflection.md](authority-and-reflection.md). These
at least:

| Case | Expect |
|---|---|
| Every reflective query on an object | no node, handler or handle reached |
| `TypeDescriptor.of` before and after mutation | identical |
| `is Closed<…>` | false |
| `Capability.attenuate` on a proto object | only attenuated routes |
| `Proxy.of` over a proto object | interceptor runs |
| Parent-only entry, Dynamic send through child | `MessageNotUnderstood` |
| Importing a kernel type from outside | reject |

## Benchmarks (M10)

Add a `proto` group to the existing VM benchmarks. Record results, with no pass or fail
threshold until first numbers exist.

| Benchmark | Compare against |
|---|---|
| Proven send, chain depth 1, 4, 16 | class method send, `Proxy.of` send |
| Slot read, depth 1, 4, 16 | class field read |
| Slot write, own and first-copy | class field write |
| `spawn` and `object()` | class instance creation |
| Memory per object | class instance |
| `redefine`, `setParent` with 1, 1000 descendants | should stay constant |
| Call site with many prototypes on one surface | same site with many classes |

The owner decides at M10 whether the stub runtime stays
([kernel.md](kernel.md), "Runtime exit").

## Review gates

1. Adversarial review of [soundness.md](soundness.md) before ratification.
2. Spec amendments in [ratified-impact.md](ratified-impact.md) accepted before M1.
3. Rustdoc and `#![warn(missing_docs)]` rules apply to any Rust kernel code, per
   `docs/rust-documentation-guidelines.md`.
