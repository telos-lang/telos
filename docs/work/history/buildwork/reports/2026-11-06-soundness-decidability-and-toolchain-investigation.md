# Deep-Dive Technical Investigation: Type Soundness, Decidability, and Toolchain Realities

**Date:** 2026-11-06  
**Companion to:** `2026-11-06-probe-evidence-evaluation.md`  
**Focus:** Detailed mechanistic analysis of the probe findings, concrete code-level root causes in `telos-semantic` and `telos-core`, and precise revision guidance for `docs/work/history/buildwork/ratified/`.

---

## 1. Deep Dive: Override Variance & Rest Route Soundness (RD-01 to RD-07)

### 1.1 The Theoretical Hole vs. The Real Checker
The ratified text in `typed-dispatch.md` and probe `07-rest-dispatch.md` claimed that Telos is unsound today because:
1. Dispatch resolves exact source selectors across the class hierarchy before checking rest methods (`telos-core/src/vm/dispatch.rs`).
2. `DSP-OVERRIDE-VARIANCE` allegedly only compared identical selectors (`selectors.md`), leaving an exact method in a child class unconstrained by an ancestor's rest method of the same base name.

However, probe `RD-01` (`Child.f(_ a: Int, _ b: Int)` over `Parent.f(*xs: Int)`) was **statically rejected** with `type.override.incompatible`.

### 1.2 The Implementation Reality in `telos-semantic`
Inspection of `telos-semantic/src/checker/declaration.rs` (lines 36–163) reveals the actual mechanism:
- When checking method overrides, `validate_class_member_overrides` walks ancestor dispatch surfaces (`dispatch_owners`).
- For each method, it retrieves candidate and ancestor signatures.
- Lines 97–102 enforce shape matching:
  ```rust
  && candidate.parameters.len() == inherited.parameters.len()
  && candidate.parameters.iter().zip(&inherited.parameters)
      .all(|(cand, inh)| cand.external_label == inh.external_label && cand.rest == inh.rest)
  ```
- Because `Parent.f(*xs)` has 1 rest parameter and `Child.f(_ a, _ b)` has 2 fixed parameters, `shape_matches` evaluates to `false`.
- Consequently, `parameters_match` fails, and lines 150–161 unconditionally emit:
  `DiagnosticCode::IncompatibleOverride: override 'f(_,_)' is incompatible with the inherited contract from 'Parent'`.

### 1.3 The Latent Soundness Risk
While simple overrides are blocked, the underlying structural risk remains partially unaddressed:
1. **Rest-over-Rest with Parameter Divergence:** If both parent and child declare rest parameters, lines 122–136 evaluate `rest_contract_accepts`. If label configurations diverge between multi-lane packs, the checker may allow overrides that runtime dispatch handles differently.
2. **Checker/Compiler Lowering Disconnect (`RD-07`):**
   In `RD-07`, declaring two rest families under one base compiles through `telos check` cleanly, but lowering aborts in `telos compile` with `class.duplicate_rest_family`. The semantic checker is unaware of the VM table layout restriction that allows only one rest family per base symbol.

---

## 2. Decidability, Coinduction, and Recursive Structural Types

### 2.1 The Kennedy–Pierce Undecidability Vulnerability (`DC-03`, `DC-04`)
In Kennedy & Pierce (2007), undecidability in nominal generic subtyping requires three ingredients:
1. Contravariant type parameters.
2. Expansive inheritance (type arguments grow in depth down an inheritance chain).
3. Multiple instantiation inheritance of the same generic interface.

Evidence confirms that **Telos currently admits all three ingredients**:
- Contravariant parameters: `class N<-Z> {}`.
- Expansive inheritance: `class C<X> is N<N<C<C<X>>>> {}` (`DC-03`). The query `a(_ x: C<Int>) -> N<C<Int>>` compiles with exit code 0.
- Multiple instantiation: `impl Tr<Int> for C` and `impl Tr<String> for C` (`DC-04`) is accepted without error.

**Consequence:** Without an explicit expansion depth guard or non-expansive inheritance restriction (`CLASS-NON-EXPANSIVE`), the Telos subtype checker can be driven into infinite expansion loops.

### 2.2 Salsa Dependency Suppression Panic (`DC-05_1`, `PC-13`)
When declaring a recursive record alias:
```telos
type L = { next?: L }
type M = { next?: M }
```
The compiler crashes with exit code 70: `compiler.program_compile.failed: semantic update blocked: SuppressedDependency`.

**Root Cause:**
In `telos-semantic/src/types/annotation.rs` (lines 930–978), recursive resolution of static domain cases and type forms returns `TypeFormResolution::Blocked(BlockReason::SuppressedDependency)` instead of cycle-breaking or constructing a cyclic coinductive knot. The salsa database catches this blocked dependency and halts query execution as an unhandled compiler panic.

---

## 3. Product Representation & Surface Incoherence

### 3.1 Unchecked Dynamic Reads on Products (`PS-03`, `PS-04`)
In `PS-03`:
```telos
class P { Self.a() -> Int { (x: "s").x } }
```
`dev check` exits 0. The expression `(x: "s").x` (a `String`) successfully satisfies an `Int` return signature without a type mismatch diagnostic.

In `PS-04`:
```telos
System.print((x: 1).y)
```
`dev check` exits 0. Execution crashes at runtime: `Tuple does not understand #y`.

**Mechanism:**
The compiler treats member access (`.x`, `.y`) on tuples as an unproven selector dispatch rather than projecting the static product component. Because `Tuple` does not have an open protocol surface, the send is lowered as a dynamic send (`Dynamic`), completely bypassing static typing and turning static type safety into runtime crashes.

### 3.2 Canonical vs. Insertion Order in Records (`RR-01`)
`recognized-products.md` ratifies `RECORD-CANONICAL-ORDER`, specifying that records must observe sorted `FieldKey` order at runtime to maintain `VALUE-EGAL` (`===`).

However, `RR-01` demonstrates:
- `a = {x: 1, y: 2}`, `b = {y: 2, x: 1}`.
- `a == b` is `true`.
- `a.hash == b.hash` is `true`.
- But `a.keyAt(0)` yields `#x`, while `b.keyAt(0)` yields `#y`.
- `Map.from(a)` prints `{#x: 1, #y: 2}`, while `Map.from(b)` prints `{#y: 2, #x: 1}`.

**Mechanism:**
`telos-core/src/universe/primitives.rs` implements `rawKeyAt` and `rawLabelAt` by directly indexing the underlying VM record array by physical offset rather than sorting keys by interned `Symbol` or field name. This directly breaks `VALUE-EGAL` because two objects that are structurally identical can be distinguished by observing their index projections.

---

## 4. Spread Operations: Spec vs VM Implementation (`TP-01`)

The ratified buildwork texts, following `arguments.md`, state that argument pack expansion (`*`, `**`, `***`) is strictly an operation on `Pack`.

Live testing across the 12-cell matrix (`TP-01`) completely refutes this:

| Marker | Operand Tested | Check Exit | Run Exit | Runtime Result / Diagnostic |
|---|---|---|---|---|
| `*` | `(1, 2)` (Tuple) | 0 | 0 | **Accepted** (length 2) |
| `*` | `()` (Unit) | 0 | 0 | **Accepted** (length 0) |
| `*` | `[1, 2]` (Array) | 0 | 0 | **Accepted** (length 2) |
| `*` | `Pack(1, 2)` | 0 | 5 | **Runtime Error**: `NonIterableStarOperand` |
| `**` | `(x: 1)` (Tuple) | 0 | 0 | **Accepted** (length 1) |
| `**` | `{x: 1}` (Record) | 0 | 0 | **Accepted** (length 1) |
| `**` | `Map { x: 1 }` | 0 | 0 | **Accepted** (length 1) |
| `**` | `Pack(x: 1)` | 0 | 0 | **Accepted** (length 1) |
| `***` | `(1, x: 2)` (Tuple) | 0 | 0 | **Accepted** (length 2) |
| `***` | `()` (Unit) | 0 | 0 | **Accepted** (length 0) |
| `***` | `Pack(1, x: 2)` | 0 | 0 | **Accepted** (length 2) |
| `***` | `[1]` (Array) | 0 | 5 | **Runtime Error**: `InvalidStarStarStarOperand` |

### Architectural Implication:
1. `*` (positional spread) is implemented as an iterable unpack in the VM bytecode, accepting tuples and arrays, but fails on native `Pack` objects because `Pack` does not implement `Iterate`.
2. `**` (labeled spread) is implemented to accept records, maps, and tuples.
3. The specification text in `arguments.md` and `recognized-products.md` asserting that spread is exclusively a `Pack` operation is inverted relative to the live engine.

---

## 5. Comprehensive Action Items for Ratified Specifications

1. **`docs/work/history/buildwork/ratified/typed-dispatch.md`:**
   - Remove the assertion that exact-over-rest overrides are accepted and unsound today.
   - Clarify that `type.override.incompatible` blocks direct exact-over-rest declarations.
   - Refocus `DSP-REST-OVERLAP` strictly on multi-lane rest-over-rest inheritance and arity-widening intersections.
2. **`docs/spec/lang/reflection/runtime-typing.md`:**
   - Add an explicit implementation status note: `REIFY-EXACT` is currently unimplemented in the compiler and VM; generic collection type arguments are erased at runtime.
   - Redesign migration milestones: reification cannot be treated as a lightweight prerequisite; it requires object header restructuring across `telos-core`.
3. **`docs/spec/lang/reflection/structural.md`:**
   - Reiterate `RECORD-CANONICAL-ORDER` as an active bug in `telos-core/src/universe/primitives.rs`.
   - Update spread syntax specifications to align with verified runtime support (allowing tuples and records as first-class spread operands).
4. **`docs/work/history/buildwork/ratified/surfaces.md`:**
   - Migrate `CallShape.Arguments` from static pack values to L1 proper type bounds (`where A <: Pack<***: ...>`).
   - Define exact surface models for `Tuple` and `Record` so that unknown label accesses produce static diagnostics instead of deferred `Dynamic` dispatches.
5. **`docs/spec/lang/typing/type-values.md`:**
   - Formally retract `(A, Never) == Never` (T0668) and `{x: Never} == Never` (T0720).
   - Adopt the `uninhabited(T)` property predicate for match exhaustiveness analysis.
