# IASR-R007 — MLton whole-program representation analysis

**Status:** first implementation-level checkpoint. Source snapshot [4906345074e3d1c494c6772ca60a0acbcb31493e](https://github.com/MLton/mlton/tree/4906345074e3d1c494c6772ca60a0acbcb31493e), acquired 2026-12-08; not a numbered release. [Repository LICENSE](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/LICENSE), HPND-style source headers. The explanatory algorithms below are original reconstructions, not verbatim implementations. Telos baseline HEAD 89fa9338f45d5be29527602568db8453853e3abb, feat/const-data, worktree not assumed clean.

No mlton or sml executable was found in the local shell PATH. Pinned sources and checked-in regression inputs/expected outputs were examined; no MLton compilation, installation, performance measurements or test execution was performed.

## 1. Executive findings

MLton separates several problems that can all appear to be "unboxing": local tuple transport, whole-program interface flattening, elimination of unused semantic components, flattening into storage of an enclosing object, and physical packed layout. Each has a different legality domain. This is a valuable architecture for Telos: local IASR should not be blocked on global type/layout specialization, and physical compactness should not be mistaken for allocation elimination.

MLton's first two flattening passes are small and use monotone constraints rather than a general escape-analysis engine. LocalFlatten permits flattening a block argument when some tuple constructed in the function flows to it and its uses permit decomposition. Flatten is stricter about explicit tuple availability at all producers, but changes callable, return, exception, block and constructor interfaces together. Useless propagates demand through nested semantic values, and PackedRepresentation provides a unified representation service for the backend. DeepFlatten demonstrates arrays/ref cells containing inline constituent storage, but its own guide warns of high compiler memory usage and modest benefit in historical microbenchmarks. Do not make it a prerequisite for local IASR.

## 2. Pinned source map

| Source | Role |
|---|---|
| [local-flatten.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/local-flatten.fun) | Function-local block argument decomposition (296 lines) |
| [flatten.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/flatten.fun) | Whole-program SSA argument/return/constructor flattening (456 lines) |
| [useless.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/useless.fun) | Component demand and type-changing dead-data rewrite (1529 lines) |
| [deep-flatten.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/deep-flatten.fun) | SSA2 mutable field/sequence flattening (1158 lines) |
| [ref-flatten.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/ref-flatten.fun) | Related SSA2 reference flattening (1169 lines; inventory only) |
| [two-point-lattice.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/lib/mlton/lattice/two-point-lattice.fun) | Event-driven monotone constraint solver |
| [monomorphise.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/xml/monomorphise.fun) | XML to SXML specialization cache (435 lines) |
| [polyvariance.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/xml/polyvariance.fun) | Higher-order duplication under cost threshold (guide/source inventory) |
| [packed-representation.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/packed-representation.fun) | Backend physical layout (2839 lines) |
| [representation.sig](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/representation.sig) | Unified representation service |
| [simplify.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/simplify.fun), [simplify2.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/simplify2.fun) | Pass ordering |
| [ssa-to-ssa2.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/ssa-to-ssa2.fun), [ssa2-to-rssa.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/ssa2-to-rssa.fun) | IR boundaries; latter invokes layout computation |

Seven principal ML files in the table (five SSA passes, packed representation and monomorphise) total 7882 lines. Not all downloaded lines have been audited. Cache under ignored .artifacts/mlton-source/. Root LICENSE is present; source headers refer to MLton-LICENSE, but that exact raw path returned 404 and is absent from the inspected tree. Use the actual pinned LICENSE link instead.

## 3. Phase separation

Guide and source order establish:

```text
XML -> monomorphisation -> SXML -> later SSA
  SSA: LocalFlatten / constant propagation / Useless / RemoveUnused
       contification, inlining, loop passes, Flatten, LocalFlatten, cleanup
  SSA2: DeepFlatten, RefFlatten and other SSA2 transformations
  SSA2 -> RSSA: PackedRepresentation.compute and representation-aware lowering
  later machine code
```

[simplify.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/simplify.fun#L55-L107) explicitly schedules Useless after constant propagation because constant components can become unnecessary. LocalFlatten runs multiple times, including after whole-program Flatten. The global pass also calls shrinkFunction on each rewritten function. [simplify2.fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/simplify2.fun#L20-L32) enables deepFlatten/refFlatten. [ssa2-to-rssa](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/ssa2-to-rssa.fun#L625-L675) invokes PackedRepresentation.compute. This is a selected pass relationship, not a full pipeline reconstruction.

Do not conflate an SSA Tuple instruction with an actual heap allocation. As in Swift, the eventual physical representation is selected later. A rewrite may temporarily reconstruct a logical tuple, then simplify it away.

## 4. LocalFlatten: a minimal constraint analysis

### 4.1 Actual domain

[ArgInfo](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/local-flatten.fun#L19-L64) stores four references: fromTuple (initial false), fromForce (successors to notify), toSelect (initial true), toForce (predecessors to notify). isFlat requires fromTuple and toSelect. The variable domain is None, Arg of ArgInfo.t or Tuple.

A goto edge from argument A to B establishes two directions:
- A.fromTuple implies B.fromTuple (positive tuple-origin fact flows forward).
- not B.toSelect implies not A.toSelect (whole-value requirement flows backward).

A known tuple producer sets fromTuple; a prohibited consumer sets toSelect=false. Each Boolean only changes once. The implementation propagates via recursive notification lists immediately when the corresponding fact changes, or records the dependency until it changes.

```text
flat(arg) = has_local_tuple_origin(arg) && only_supported_uses(arg)

edge A -> B:
    if has_local_tuple_origin(A): mark_origin(B)
    else record_forward_dependency(A,B)
    if unsupported_use(B): mark_unsupported(A)
    else record_backward_dependency(B,A)
```

Important subtlety: origin is existential, not a proof that all incoming values are virtual. An unknown producer can still feed the flattened block via inserted Select instructions. LocalFlatten is willing to pay some projections to eliminate tuples on other paths. This differs from the global Flatten pass's explicit-availability requirement.

### 4.2 Use classifier and rewrite

[transform analysis](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/local-flatten.fun#L91-L156) creates ArgInfo only for tuple-typed block formals. Constructor and primitive argument uses, tuple nesting, Var aliases as represented here, call/return/raise/runtime boundaries and case target arguments force appropriate nonselect facts. Goto transfers connect constraints, direct tuple origins mark destination. Select is permitted. The conservative Var handling is an implementation policy, not a semantic claim that aliasing is inherently unsafe.

[makeTuple/makeSelects](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/local-flatten.fun#L177-L234) expand formal parameters into fresh typed components and reconstruct the old tuple at block entry; on incoming Goto, insert Select for each component and expand arguments. [final rewrite](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/local-flatten.fun#L239-L287) reconstructs blocks and runs shrinkFunction. The selects on explicitly constructed tuples and the reconstructed tuple with select-only consumers can simplify away. The rewrite does not require every original tuple producer to be known.

Original worked example:

```text
entry:
  if flag goto yes else no
yes:
  p = Tuple(x,y); goto join(p)
no:
  goto join(existing)
join(p):
  return Select(p,0)
```

A flat join can receive x,y from yes; no supplies Select(existing,0) and Select(existing,1). The reconstructed logical tuple at join entry is eliminated when only field 0 is used. Later dead-component cleanup may remove transport of field 1. This example is explanatory, not an observed compiler dump.

Derived cost: building constraints is proportional to traversed instructions, relevant block arguments and edges, plus dependency propagation. Since each flag is monotone and transitions once, notifications avoid repeated whole-CFG scans; recursion depth and list allocation remain practical concerns. No measured compiler time or formal overall complexity bound established. For Telos, a dense worklist/bitset implementation can express the same two-direction propagation without recursive callbacks.

## 5. Flatten: globally coordinated interfaces

[Rep](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/flatten.fun#L29-L55) is TwoPointLattice with optimistic bottom "flatten" and top "don't flatten". Non-tuple types are top. Each constructor, function, label and variable has property-list facts; variables additionally store optional known tuple component vectors. Function records carry argument, return and raise representations. Unknown producer values default to top; direct Tuple establishes explicit components; Var shares source facts.

[TwoPointLattice](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/lib/mlton/lattice/two-point-lattice.fun#L19-L77) stores Top or Bottom with pending callbacks, in disjoint sets. Constraint <= propagates top forward; == unifies sets and combines/executes handlers as required. Transition sets Top before notifying callbacks, preventing cycles from repeatedly re-firing the same transition. This is compact event-driven constraint solving, not repeated global scans. Actual complexity includes disjoint-set and append-list behavior, not audited here.

[analysis](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/flatten.fun#L117-L187) connects producers to constructor slots, direct call arguments and Goto destinations. Return and Raise connect to function result contracts. Non-tail return continuation and handler parameters unify with callee returns/raises; tail calls unify return/raise contracts with caller. Constructor Case flows constructor representation into target block representation. Incompatible producers propagate don't-flatten.

[flattenTypes/flattens](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/flatten.fun#L206-L241) expand selected tuple types and actual argument vectors. A selected flat actual without known tuple components is an internal error, indicating the rewrite relies on the analysis invariant. [doitArgs](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/flatten.fun#L245-L277) creates fresh components and reconstructs original tuple as an SSA statement. [doitCaseCon](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/flatten.fun#L279-L369) adds adapter block if constructor representation differs from case target expectation; generates tuple or selects as needed. [doitTransfer](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/flatten.fun#L370-L385) rewrites Call, Case, Goto, Raise and Return. Return and raise type vectors change consistently; final per-function shrink cleans up.

Telos transfer: representation agreement must cover normal and exceptional returns, callable entry and all selected call edges, not just ordinary arguments. The entire MLton program is available; Telos package artifacts and unknown indirect calls need canonical ABI fallback, summaries with proof revision, and a bounded number of specialized variants. A scoped "closed region" (function, exact inline region or proven set of call edges) can use constraints without requiring all packages to recompile. Do not silently change public constructor layout or semantic signature from local use information.

## 6. Useless: component demand, not just dead instructions

[Value](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/useless.fun#L34-L115) distinguishes Exists, Useful and Wanted monotone lattices. Useful contains two lattices: usefulness and wantedness. Its <= relation connects them and registers a handler that equates usefulness on wanted source. A value is a disjoint-set representative with original type, memoized new-type result and structural domain: Ground, Tuple, Array, Ref, Vector, Weak. A slot combines value and existence fact.

[unify/coerce](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/useless.fun#L158-L217) recursively unify compatible structures. Arrays, refs and weak references are unified across coercions, preserving representation of shared mutable/identity-bearing storage. Ground usefulness flows backward from destination to source. Tuple/vector components coerce recursively; slot existence unifies. [fromType](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/useless.fun#L282-L319) associates each nested slot with an existence variable and marks enclosing slots existing when a leaf becomes useful.

[transform](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/useless.fun#L499-L585) removes dead blocks, sets constructor/type facts, handles case filtering and recursively marks all components useful when primitives can inspect arbitrary data. [primApp](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/useless.fun#L750-L789) has specialized reference/vector/weak operations and generic handling: side-effectful primitives mark arguments deeply useful; other primitive results propagate demand under all-or-nothing type constraints. Then a generic SSA analysis driver receives transfer functions. [rewrite region](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/useless.fun#L882-L942) includes keepUseful, keepUsefulArgs, dropUseless and newOffset; subsequent code rewrites primitives, expressions, transfers, blocks and functions to new compatible types. The detailed individual primitive rewrites and getNew cases remain a depth audit.

Distinguish:
- Leaf demand: whether downstream computation needs a semantic constituent.
- Slot existence: whether surrounding structure must retain a position/shape.
- Evaluation obligation: whether producing the constituent can be dropped.
- Physical layout: which stored bytes/slots actually exist.

Telos must never remove field evaluation merely because field value is unused. Constructor validation, observable effects, failure and termination remain separate obligations. Public reflection/equality/hash/serialization and unknown call consumers may require full canonical semantic shape. Useless may change closed-program datatypes; initial Telos scope should prune compiler-private transport, not alter observable Data type layouts. Use a compact leaf-demand bitset, retain dependency closure, and publish no field-elision proof beyond its valid region.

## 7. DeepFlatten: physical embedding and storage

The [guide](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/doc/guide/src/DeepFlatten.adoc) describes flattening an immutable tuple into a mutable field or a sequence element. Example: a ref to int*int can store two words directly; an array of int pairs can store pair components contiguously instead of references to distinct pair objects. Outer container still exists.

[Value domain](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/deep-flatten.fun#L253-L280) has Ground, Object of Equatable.t and Weak. Object record stores component product, incoming coercions, object constructor, memoized final tree/types/offsets and Flat/NotFlat flag.

[unify/coerce/dontFlatten](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/deep-flatten.fun#L300-L398) handle shared layout constraints. Flat destinations may record coercedFrom dependencies and recurse structurally; if destination later becomes NotFlat, previous sources unify. Mutable fields or sequence objects require representation unification. [mayFlatten/objectFields](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/deep-flatten.fun#L399-L443) only flatten nonempty immutable tuple objects, not sum constructors, sequences themselves or objects with mutable fields; immutable fields of ordinary constructor/tuple objects are denied here because earlier passes had the opportunity to flatten them. Sequence elements may flatten. [finalTree/finalTypes](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/deep-flatten.fun#L472-L532) memoize recursive representation trees and flattened product types, propagate enclosing mutability to child fields. [driver](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/ssa/deep-flatten.fun#L754-L815) uses generic SSA2 analysis and prevents flattening the outermost function and block formal representation. This is not another callable flatten pass.

Derived Telos direction: a packed collection of transparent immutable elements (e.g. Money values) can avoid per-element product objects and pointer chasing. But element update semantics, exact type, nested managed references, collection ABI, aliasing, mutation, memory accounting and GC descriptor must be audited. This is separate from local scalar replacement and from the already implemented compact ProductStorage. Do not choose AoS versus SoA without actual workloads.

**Compile-time warning:** MLton's own guide notes excessive memory consumption for deepFlatten and applications needing -disable-pass deepFlatten. It cites historical microbenchmarks with little impact, while acknowledging other workloads may benefit. These are upstream historical observations, not reproduced measurements. A Telos deep flatten proposal requires strong workload attribution and compile-memory budgets.

## 8. PackedRepresentation: one source of physical layout truth

[representation.sig](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/representation.sig) defines compute : Ssa2.Program.t -> record of functions diagnostic, genCase, object, objectTypes, select, sequence, toRtype and update. Rather than scatter physical offsets and bit encoding through lowering, one service provides constructor emission, case discrimination, projection, sequence initialization, updates, runtime object descriptors and physical types.

[TupleRep](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/packed-representation.fun#L1021-L1097) is Direct {component, selects} or Indirect ObjptrRep. Direct can be unit, single scalar/reference component or packed word. Indirect is actual object layout. [TupleRep.make](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/packed-representation.fun#L1098-L1349) partitions fields by representation: word64, word32, subword32, object pointer; omits zero-width components. It chooses boxing if forceBox, any field is mutable, or computed component count exceeds one. Sequence padding and all-primitive FFI/endianness constraints affect layout; not all small fields are bitpacked. Layout groups 64-bit and 32-bit fields before small fields and pointer fields; greedy packing handles small nonprimitive widths. Logical original-index select table maps to direct, indirect, unpack or indirect-unpack access as appropriate.

Illustrative representation consequences (conditional on actual widths and legality):
- unit may have no storage;
- one immutable word can directly represent the entire single-constructor value;
- multiple small values may fit a single word;
- multiple independent machine words may require an indirect representation in this particular TupleRep domain even though SSA Flatten can pass components separately;
- object pointers are grouped for object descriptors/GC handling.

[TyconRep](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/packed-representation.fun#L1718-L1737) variants include One, Objptrs, Small, SmallAndBox, SmallAndObjptr, SmallAndObjptrs, Unit. [make](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/backend/packed-representation.fun#L1843-L1945) handles zero/single constructor, special Boolean encoding and partitions multiple constructor payloads by size/pointer representation. It selects small variants and boxes enough to leave sufficient tag space. Full tag-selection branches, pointer invariants, bit masks, runtime descriptor alignment and code emission remain follow-up. Do not assume low pointer bits are universally available in Telos.

Telos lesson: canonical semantic type identity and physical layout identity should be distinct but connected by validated descriptors. Use one authoritative layout service for materialization, projection, equality/hash where relevant, GC tracing, serialization/FFI adapters and verifier. A one-leaf Money-like value may have no product object in a specialized context, but type identity must be recoverable when the semantic value crosses a general boundary. Do not equate direct scalar representation to silently erasing phantom/generic type arguments. The existing ProductStorage and represented component authority are the starting point, not a new competing layout system.

## 9. Monomorphisation and specialization budgets

[Cache](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/xml/monomorphise.fun#L43-L69) maps Stype.t vectors to specialization payload via HashTable.lookupOrInsert with type hash/equality. [datatype instantiate](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/xml/monomorphise.fun#L173-L215) caches per-type constructor families; marks used constructors. [PolyVal/Fun](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/mlton/xml/monomorphise.fun#L353-L410) install per-declaration lookup functions during descent, then emit one specialized declaration per observed type-vector on unwind. Mutually recursive group shares one cache, creating fresh IDs for the entire group at a type vector and translating them together. The [guide](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/doc/guide/src/Monomorphise.adoc) explains termination for pathological recursive datatypes by finite source instances and dropping unused constructors, relying on absence of polymorphic recursion in SML.

The guide's Polyvariance pass is another cost-threshold-based higher-order duplication strategy; actual full implementation not audited. Distinguish semantic monomorphisation (instantiation at exact types) from physical representation specialization (compatible physical ABI) and body duplication. Telos must not assume SML termination properties hold for its own generic model. Use canonical semantic instantiation identities, separately intern compatible physical contracts where semantics allow, cap variants and provide generic fallback. Separate compilation needs stable versioned summaries and dependency/interface invalidation, not unrestricted package-wide cloning. MLton is whole-program; do not claim its approach has incremental-check cost parity.

## 10. Regression references and evidence

[deep-flatten.sml](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/regression/deep-flatten.sml) exercises ref pair update, projection and recursive call; [expected output](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/regression/deep-flatten.ok) is 5 6. [useless-string.sml](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/regression/useless-string.sml) tests string length selected by command-line arguments; with default no arguments it succeeds silently ([empty expected output](https://github.com/MLton/mlton/blob/4906345074e3d1c494c6772ca60a0acbcb31493e/regression/useless-string.ok)). These are functional output expectations, not IR assertions that prove a particular pass fired. No test run or native allocation measurement. See [reference audit](../05-experiments/mlton-representation-reference-audit.md).

## 11. Telos integration and qualification

| Reference mechanism | Candidate Telos transfer |
|---|---|
| LocalFlatten origin + demand flags | Cheap region-local representation constraints for CFG joins |
| Flatten two-point lattice | Propagate unsupported representation edges, unify exact interface contracts |
| Constructor/return/raise adapter | Verified fallback at representation boundary |
| Useless structural demand | Demand-aware leaf transport, preserve separate evaluation obligations |
| DeepFlatten | Future flattened collection storage, distinct from IASR |
| PackedRepresentation | Canonical representation authority, one-word direct values and layout descriptors |
| Monomorphise cache | Bounded specialization keyed by canonical instantiated identity |
| Pass composition | Simplify projections and remove unused transport before physical lowering |

First implementation priority: reuse VirtualShapePlan and ActiveVirtualProduct; keep region-local leaf demand and representation facts compact. Existing T0145, CFG product joins, alias propagation, T0025/T0026, typed scalar locals and T0019 attribution cover substantial parts. No new ticket created. Use previous R004 verified 16-byte Value and eight-leaf budget as baseline; a flattened join that adds excessive scratch reserves or leaf copying may regress.

Proposed tests: explicit tuple producer + materialized predecessor; loop with swapped/reassigned fields; dead field with effect/failure; recursive/tail/exception result transport; one-leaf product with exact generic/phantom type; nested managed leaf and forced GC; many potential leaves but one demanded; compact variant/FFI layout boundaries in later work. Measure static and dynamic constructor counts, projection and slot traffic, GC metadata/bytes, runtime, compiler time/peak memory, number of representation variants, artifact growth. Do not qualify via test output alone.

## 12. Confidence and remaining work

EXTERNAL-CONFIRMED: local/global constraint domains and rewrites, structural demand and selected primitive handling, DeepFlatten legality/memoization, packed representation interface/selected layout logic, monomorphise cache and group instantiation. DERIVED: Telos region solver, representation service extension, specialization budgets. No MLton compiler or tests executed; no new Telos measurements or full live source audit. Deeper Useless rewrite, RefFlatten, full TyconRep tag/GC layout, SSA2-to-RSSA emission, monomorphisation termination and polyvariance algorithms remain pending. Initial source retrieval of MLton-LICENSE failed; actual root LICENSE already downloaded. No production modifications or ticket activation.

Next R008: Lean4/Koka reuse and compiler-directed reference management; then comparative synthesis, current Telos lifecycle and ABI/GC audit, measured baseline and architecture selection.
