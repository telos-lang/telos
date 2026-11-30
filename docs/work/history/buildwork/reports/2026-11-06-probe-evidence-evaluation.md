# Probe Evaluation and Ratification Impact Report

**Date:** 2026-11-06  
**Commit evaluated:** `575b7e6ad` (with evidence in `docs/work/history/buildwork/probes/evidence/`)  
**Scope:** Systematic evaluation of probe evidence against the ratified buildwork specification (`docs/work/history/buildwork/ratified/`). Identifies ratified specification discrepancies, language and toolchain gaps, active bugs, and architectural risks.

---

## Executive Summary

The execution of 16 probe suites across 268 probe blocks produces empirical evidence that materially alters several core assumptions in the ratified buildwork proposals.

1. **Rest-route unsoundness refuted for simple shapes:** The central soundness threat motivating candidate rule `DSP-REST-OVERLAP` (probes RD-01 to RD-03) does not manifest as predicted. The type checker already enforces `type.override.incompatible` at descendant declarations when exact routes overlap parent rest parameters.
2. **Decidability and expansive inheritance hazard confirmed:** The Kennedy–Pierce undecidability combination is present. The compiler accepts expansive inheritance (`DC-03`: `class C<X> is N<N<C<C<X>>>>`) alongside multiple instantiation (`DC-04`: `impl Tr<Int>` and `impl Tr<String>`), while crashing on recursive structural aliases (`DC-05_1`).
3. **Core representation and abstraction breaks:**
   - `List<Int>` type specialization is erased at runtime (`SR-03`), directly refuting the assumption that generic instances retain runtime type arguments.
   - Record order is observable across equality (`RR-01`), violating `VALUE-EGAL` and `RECORD-CANONICAL-ORDER`.
   - `Tuple` and `Record` label accesses are unchecked dynamically through `Dynamic` fallbacks (`PS-03`, `PS-04`).
   - Pack methods called in ratified specifications (`count`, `startsWith`, `contains`, `filter`, `each`) do not exist on `Pack` at runtime (`II-04`).
4. **Toolchain and environment defects:** Multiple internal compiler errors (`SuppressedDependency`, non-exportable `TypeId`), inconsistent acceptance between `check` and `compile`, and universal failure of `C.new()` instantiation on user-defined classes (`exit 70`) obstruct valid language usage.

---

## 1. Specification Impacts: Ratified Decisions vs. Live Evidence

| Ratified Spec / Decision | Ratified Text / Assumption | Live Empirical Evidence | Impact on Ratified Specification |
|---|---|---|---|
| **typed-dispatch.md**<br>`DSP-OVERRIDE-VARIANCE`<br>(BW-013, BW-062) | Predicted that exact methods in child classes quietly override parent rest routes unsoundly without declaration errors (RD-01..03). | `dev check` rejects exact child over rest parent with `type.override.incompatible` (exit 3). | **Specification must be corrected:** An existing check protects simple overrides. The proposed `DSP-REST-OVERLAP` is still needed for multi-lane rest-over-rest arities, but the claim that the language is unsound today for simple shapes is refuted. |
| **reified-types.md**<br>`REIFY-EXACT`<br>`REIFY-CONSTRUCTION`<br>(BW-020) | Every runtime value has an exact reified type, preserving type arguments on instances (`List<Int>` vs `List<String>`). | `SR-03` produces `type-test.erased-specialization`: runtime specialization is erased for collection classes. `SR-04_2` fails because `TypeDescriptor` is completely unresolved. | **Major Ratification Gap:** Implementation Step 3 (reified types) is far larger than anticipated. Generics are erased in the current VM and toolchain. `REIFY-EXACT` is currently unimplemented and cannot be assumed by downstream specs. |
| **recognized-products.md**<br>`RECORD-CANONICAL-ORDER`<br>`VALUE-EGAL`<br>(BW-089, BW-098) | Record order is unobservable at runtime. Equal records are structurally indistinguishable under `===` and index access. | `RR-01` demonstrates `{x: 1, y: 2} == {y: 2, x: 1}` is `true`, but `keyAt(0)` outputs `#x` vs `#y`, `labelAt(0)` differs, and `Map.from()` displays insertion order. | **Specification Defect:** `RECORD-CANONICAL-ORDER` is not enforced in runtime primitives (`rawKeyAt`, `rawLabelAt`). Primitives in `telos-core` must be updated to sort by `FieldKey` canonically. |
| **surfaces.md**<br>`CallShape.Arguments`<br>(BW-021, BW-062) | `Arguments: CompletePack<Type>` uses static pack values for route shapes (e.g. `Pack<*: Int>`, `Pack<String>`). | `PL-01` and `PL-05` show `CompletePack` cannot be resolved in user code; `Pack(*: Int)` fails to parse; `CS-05` fails because `project_complete` cannot project abstract operands. | **Level Incoherence:** The ratified spec conflates proper types and static pack values. L1 (`where A <: Pack<***: ...>`) is required for open remainders, but compiler symbolic projection is blocked. |
| **surfaces.md**<br>`PACK-SUB`<br>(BW-062) | Covariant pack subtyping rule only permits identical slots plus top `Pack<***: Any>`. | `LS-01` row 3 accepts `Pack<*: Int> <: Pack<***: Any>`, but row 9 rejects `Pack<***: ...> <: Pack<***: Any>`. `PACK-SUB` is narrower than the actual lane subtyping engine in `relation.rs`. | **Specification Amendment:** Replace `PACK-SUB` with the general tuple lane subtyping rules. Fix row 9 discrepancy where `...` does not subtype `Any`. |
| **type-forms.md**<br>`Never` & `Unit`<br>(BW-118, T0668, T0720) | T0668 / T0720 state `(A, Never) == Never` and `{x: Never} == Never`. Ratified spec also claims `Unit <: (*: Int)` and `Unit <: (...)`. | `NV-01` refutes collapse: `(Int, Never)` does not collapse to `Never` (fails return as String). `NV-04_04` & `NV-04_06` show `Unit <: (*: Int)` and `Unit <: (...)` are **both rejected**. | **Spec Invalidation:** T0668 and T0720 must be replaced with an `uninhabited(T)` property predicate. The claim that `Unit` subtypes open tuples must be retracted from ratified notes. |
| **surfaces.md** & **typed-dispatch.md**<br>`DSP-UNPROVEN-REJECTED`<br>(BW-021, BW-030) | Access to unknown or wrongly typed labels on products must be rejected at compile time. | `PS-03` allows `(x: "s").x` in `-> Int` context without error. `PS-04` checks cleanly on `(x: 1).y` and fails only at runtime (`Tuple does not understand #y`). | **Soundness Hole:** Product label accesses currently bypass static checking and dispatch dynamically through unvetted runtime message sends. |
| **selectors.md**<br>`PositionalPack` collection API<br>(BW-052, BW-101) | Ratified specs call `.count`, `.contains`, `.startsWith`, `.filter`, and `.each` directly on `Pack` instances. | `II-04` confirms `.size` and `.isEmpty` exist, but `.count`, `.contains`, `.startsWith`, `.filter`, and `.each` trigger runtime `does not understand` errors. | **Ratification Defect:** The ratified surface of `PositionalPack` assumes collection traits that `packages/universe/src/collections/pack.telos` does not implement. |
| **callables / arguments.md**<br>`ARG-PACK` Spread Model | Spread operations (`*`, `**`, `***`) only accept `Pack` instances as sources. | `TP-01` proves `*` accepts tuples and arrays, `**` accepts records and maps, but `*Pack(1, 2)` fails at runtime with `NonIterableStarOperand`. | **Spec Invalidation:** The ratified spread contract does not match the runtime engine. Tuple/array/record spreads are functional, while Pack spread is partially broken. |

---

## 2. Identified Gaps

### 2.1 Specification Gaps
1. **Level Distinction Between Types and Pack Values:**
   The ratified specifications (`surfaces.md`, `typed-dispatch.md`) use `CompletePack<Type>` as a classifier for associated types while assigning it proper types like `Pack<String>` or open remainders like `Pack<*: Int>`. This creates an irreconcilable level paradox: static pack values cannot carry open remainders (`PL-05`), while proper types cannot be treated as static argument packs.
2. **Missing Product Surfaces (`T::Surface`):**
   Product types (`Tuple`, `Record`, `Pack`) lack formal surface definitions. When methods or labels collide (e.g. `t.size` on `(size: "custom")`), the behavior is ad-hoc (`PS-01`). Furthermore, `Record` has no `doesNotUnderstand` handler, causing unknown field access to raise runtime errors rather than compile-time diagnostics (`PS-02`, `PS-04`).
3. **Callable Remainder Syntax and Semantics:**
   There is no legal spelling for a callable with a rest parameter in type position (`CS-06`). `(*Int) -> Int` fails type projection, `(*: Int) -> Int` is rejected by the parser as an illegal structural remainder in a parameter list, and only generic binder packs (`<*Ts>(*Ts) -> Int`) parse.
4. **Viewer-Relative Subtyping Incompleteness:**
   Probes `WC-02` through `WC-05` illustrate that subtyping `<:` currently lacks any concept of module or viewer context (`TypeDescriptor.isSubtype(of,viewedFrom)`), allowing internal or private members to leak or alter structural subtype satisfaction across boundaries.
5. **Inconsistent Override Variance Between `Dynamic` and Bounds:**
   Overriding `f(_ x: Dynamic) -> Dynamic` with `f(_ x: Int) -> Int` is accepted without error (`WC-08`), whereas widening a generic bound (`where T <: Number` over `where T <: Int`) is rejected (`DC-01`). The role of `Dynamic` as an escape hatch in method signatures undermines monotonic override contracts.

### 2.2 Standard Library and Prelude Gaps
1. **Unexported Universe Aliases:**
   `CompletePack`, `PositionalPack`, and `LabeledPack` are declared in `packages/universe/src/collections/pack.telos`, but user packages cannot resolve them (`type.annotation.unresolved`), blocking standard type annotations across client code.
2. **Missing `Proto` Framework:**
   All core prototype mechanisms (`Proto`, `Live`, `Protos`, `Knot`, `Late`) in `docs/work/history/buildwork/proto/proto.md` are completely absent from the Universe prelude (`PC-01`..`04`), leaving the entire prototype stratum untested and unusable.
3. **Missing Collection Operations on `Pack`:**
   `Pack` lacks sequence and iterable traits (`count`, `filter`, `contains`, `startsWith`, `each`). As a result, standard library fixtures (e.g., `rest/rest_coexistence.telos`) and ratified helper specifications fail.
4. **Unimplemented Reflection Primitives:**
   `TypeDescriptor` and its associated reflection intrinsics are completely missing from the prelude (`SR-04_2`), rendering ratified reflection specifications (`reflection.md`, `reified-types.md`) purely theoretical at this stage.

---

## 3. Bugs to Resolve

### Priority 1: Soundness and Decidability Bugs

- **BUG-01: Expansive Inheritance Accepted Without Termination Guards (`DC-03`, `DC-04`)**
  - *Symptom:* The checker accepts expansive inheritance patterns (`class C<X> is N<N<C<C<X>>>>`) and multiple instantiation of traits (`impl Tr<Int>` and `impl Tr<String>`) without triggering cycle limits or budget errors.
  - *Root Cause:* Absence of Kennedy–Pierce expansion guards and cycle termination checks in `telos-semantic/src/types/relation.rs`.
  - *Risk:* Subtyping query non-termination and compiler infinite loops.

- **BUG-02: Structural Product Property Access Bypasses Static Typing (`PS-03`, `PS-04`, `PS-05`)**
  - *Symptom:* `(x: "s").x` satisfies an `-> Int` return signature; `(x: 1).y` compiles cleanly and crashes only at runtime with `Tuple does not understand #y`.
  - *Root Cause:* Product label reads are treated as dynamic dispatch calls (`Dynamic`) in semantic analysis rather than statically checked against the product's component types.
  - *Risk:* Undermines the primary invariant that "a proven send performs no runtime checks".

- **BUG-03: Inconsistent Compile Pipeline Gates (`RD-07`)**
  - *Symptom:* Defining two rest families under one base passes `telos check` (exit 0) but fails during bytecode lowering in `telos compile` with `class.duplicate_rest_family` (exit 3).
  - *Root Cause:* The semantic checker does not validate rest family multiplicity invariants that the bytecode compiler enforces.
  - *Risk:* Toolchain divergence where checked programs cannot be executed.

### Priority 2: Compiler Crashes and Internal Failures

- **BUG-04: Internal Panic on Recursive Structural Aliases (`DC-05_1`, `PC-13`)**
  - *Symptom:* Code with recursive records (`type L = { next?: L }`) crashes the compiler with exit code 70: `compiler.program_compile.failed: semantic update blocked: SuppressedDependency`.
  - *Root Cause:* The salsa-based incremental semantic database enters a dependency suppression state when resolving mutually recursive structural definitions without a terminal cycle breaker.

- **BUG-05: Bytecode Lowering Failure on Labeled Tuple Iteration (`II-01`)**
  - *Symptom:* Checking a labeled tuple in a `for` loop passes cleanly, but compilation aborts with exit code 4: `artifact.metadata.invalid: complete type pack node has wrong entry kind`.
  - *Root Cause:* The compiler's AST-to-bytecode lowerer assumes all elements of an iterated type pack are positional, panicking when encountering labeled entries.

- **BUG-06: Canonical Publication Incomplete on Generic Expression Instantiations (`PC-16_1`)**
  - *Symptom:* Passing generic type parameters within expression contexts passes check but fails artifact emission with exit code 4: `canonical publication is incomplete: non-exportable internal form: TypeId(547)`.
  - *Root Cause:* Leaking internal inference type variables into public exported module artifacts.

- **BUG-07: Inconsistent Spread Duplicate Collision Handling (`RR-07` vs `PC-12`)**
  - *Symptom:* Explicit spread collisions like `{a: 1, **{a: 2}}` are caught at compile time (`type.record.duplicate_field`), while spread collisions after width subtyping pass check and trigger a runtime crash `DuplicateProductLabel`.
  - *Root Cause:* Width subtyping strips field uniqueness metadata required by the record merger at compile time.

### Priority 3: Runtime and Standard Library Discrepancies

- **BUG-08: Universal User Class Instantiation Failure via `.new()`**
  - *Symptom:* Calling `C.new()` on user classes fails in both `dev run` and artifact execution with exit code 5/70: `<class C> does not understand 'new()'`. Only `C()` works.
  - *Root Cause:* Missing default constructor inheritance or metaclass initialization link in the user class instantiation pipeline in `telos-core`.

- **BUG-09: Observable Record Order Violates `VALUE-EGAL` (`RR-01`)**
  - *Symptom:* Two records with identical field contents in different declaration order have identical hashes and are equal under `==`, but return different keys under `keyAt(0)` and format differently in `Map.from()`.
  - *Root Cause:* The VM primitives `rawKeyAt` and `rawLabelAt` in `telos-core/src/universe/primitives.rs` read physical slot indices rather than canonical sorted `FieldKey` order.

- **BUG-10: Broken `*Pack(...)` Spread Execution (`TP-01_04`)**
  - *Symptom:* Applying the positional spread operator `*` to an actual `Pack` instance (`*Pack(1, 2)`) crashes at runtime with `NonIterableStarOperand { found: "object" }`.
  - *Root Cause:* The VM unpack opcode expects an iterable collection or tuple, but does not recognize the native `Pack` memory representation.

- **BUG-11: Negative Indexing Silently Accepted on Type Projection (`II-03_3`)**
  - *Symptom:* `(Int, x: String)::At<-1>` type projection checks cleanly without error (exit code 0).
  - *Root Cause:* Missing range validation check in `telos-semantic/src/types/projection.rs`.

---

## 4. Architectural Next Steps & Recommendations

1. **Adopt Level 1 (L1) Proper Types for Message and Surface Signatures:**
   Abandon L2 static pack values for route arguments. Update `surfaces.md` and `typed-dispatch.md` to specify:
   ```telos
   data Message<A, R> where A <: Pack<***: ...>
   ```
   Amend `telos-semantic` to support symbolic complete pack projections so `project_complete` does not fail on abstract bounds (`CS-05`).
2. **Implement Canonical Order in Record VM Primitives:**
   Modify `telos-core` primitives (`rawKeyAt`, `rawLabelAt`, `rawValueAt`) to map indices through canonical `FieldKey` order. This restores `VALUE-EGAL` and eliminates observation divergence between equal records.
3. **Formalize `uninhabited(T)` Instead of `Never` Collapse:**
   Formally rescind laws T0668 and T0720 in the specification. Products containing `Never` retain their distinct structural type identity and arity, while contributing to exhaustiveness analysis via an `uninhabited` predicate.
4. **Implement Missing Kennedy–Pierce Expansion Bounds in `relation.rs`:**
   Add a strict expansion depth check during subtype derivations involving non-contractive generic inheritance to restore decidability guarantees.
5. **Enforce Static Verification on Product Member Access:**
   Update the type checker to resolve label access on `Tuple` and `Record` types directly against their structural schema, rejecting unknown labels and enforcing element return types.
