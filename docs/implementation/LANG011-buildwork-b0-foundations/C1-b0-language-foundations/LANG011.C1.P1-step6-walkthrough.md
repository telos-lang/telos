# LANG011.C1.P1 Step 6 Walkthrough — `any Tr` Runtime Representation & Execution

> **Program:** LANG011  
> **Checkpoint:** LANG011.C1  
> **Plan:** LANG011.C1.P1  
> **Subsystem:** `telos-core`, `telos-compiler-artifact`, `telos-semantic`  
> **Scope:** `any Tr` Existential Runtime Representation, Bytecode, Lowering, Execution, Artifact Serialization, and Integration Verification  
> **Status:** COMPLETED & VERIFIED (13/13 integration tests passing, 15/15 acceptance cases covered)  
> **Date:** 2026-11-08  

---

## 1. Context & Architectural Directive (`INC-4`)

During B0.4 implementation, an architectural escalation (`INC-4`) resolved the runtime model of dispatchable existential values (`any Tr`). The approved design establishes:

1. **VM-Private Carrier Value**:
   $$\text{ExistentialValue} = \langle \text{underlying\_value}: \text{Value},\, \text{evidence}: \text{RuntimeExistentialEvidenceId} \rangle$$
   The existential wrapper is a runtime carrier mechanism, not an observable object identity. It acquires no user-visible class, prototype, or allocation identity.
2. **Distinct Semantic Conformance Concept**:
   Existential conformance evidence is interned in `RuntimeExistentialEvidenceRegistry` and keyed semantically by exact trait application and requirement `(TraitRef, TraitRequirementId)`, rather than reusing call-frame positional `RuntimeConformanceEnvironmentId`.
3. **Complete Evidence Bundle & Zero-Cost Upcasts**:
   When packing into `any Child`, lowering precomputes all transitive supertrait views. As a result, existential upcasts (`any Child -> any Parent`) are **representation-free zero-bytecode no-ops**. No wrapper allocation, re-packing, or runtime trait solver search occurs at upcast sites.
4. **Dedicated Bytecode Instructions**:
   Opcodes `PackExistential` (131) and `InvokeExistentialRequirement` (132) cleanly decouple existential packing and dispatch from frame-bound generic trait requirement invocations.
5. **Hard Runtime Transparency**:
   - `runtimeClass(p) = runtimeClass(v)`: Asking an existential for its `.class` delegates directly to the underlying value.
   - `p === q`: Sameness unwraps both operands before comparing. Two independent carrier allocations wrapping the same underlying value compare identical.
   - Ordinary dynamic sends (`Invoke`) unwrap the receiver on the VM stack before executing inherent or universal methods.

---

## 2. Implemented Components

### 2.1 VM Carrier & Value Representation (`telos-core`)
- **`telos-core/src/value/repr.rs`**:
  - Assigned `ValueTag::Existential = 14`.
  - Added `Value::existential(carrier: ObjRef)`, `Value::is_existential()`, `Value::as_existential()`.
- **`telos-core/src/heap/object.rs` & `telos-core/src/heap/mod.rs`**:
  - Added `ExistentialCarrierObject { pub underlying: Value, pub evidence: RuntimeExistentialEvidenceId }`.
  - Added `Object::Existential(Box<ExistentialCarrierObject>)`.
- **`telos-core/src/heap/trace.rs`**:
  - Traces `carrier.underlying` during garbage collection marking.
- **`telos-core/src/typing/conformance_environment.rs`**:
  - Defined `RuntimeExistentialEvidenceId`, `RuntimeExistentialView`, `RuntimeExistentialEvidence`, and `RuntimeExistentialEvidenceRegistry`.
- **`telos-core/src/vm/mod.rs`**:
  - Added `runtime_existential_evidence: RuntimeExistentialEvidenceRegistry` to `VM`.
  - Implemented `VM::unwrap_existential`, `VM::existential_carrier`, and `VM::semantic_value`.
  - In `VM::semantic_same`, unwraps operands via `unwrap_existential` before identity comparison.
  - In `VM::class()`, unwraps the receiver so `.class` returns the underlying class.
- **`telos-core/src/value/mod.rs` & `telos-core/src/value/render.rs`**:
  - Delegated `class()`, `to_string()`, `to_display_string()`, `to_debug()`, and `to_context()` directly to `carrier.underlying`.
- **`telos-core/src/vm/gc.rs`**:
  - Traces handles held in `runtime_existential_evidence` during GC sweep cycles.

### 2.2 Bytecode & Portable Executable Codec (`telos-compiler-artifact` & `telos-core`)
- **`telos-core/src/bytecode.rs`**:
  - Added `Bytecode::PackExistential(u16)` (opcode 131) and `Bytecode::InvokeExistentialRequirement { spec: u16, arity: u8 }` (opcode 132).
  - Updated `VARIANTS = 133` and mnemonic tables.
- **`telos-compiler-artifact/src/executable/instruction.rs`**:
  - Added `OperandDomainV1::ExistentialPack` and `OperandDomainV1::ExistentialRequirementInvocation`.
  - Added portable encoding and decoding mappings for both opcodes.
- **`telos-compiler-artifact/src/executable/semantic.rs`**:
  - Added wire structures:
    - `PortableExistentialRequirementInvocationSpecV1`
    - `PortableExistentialPackSpecV1`
    - `PortableExistentialPackRecipeV1`
    - `PortableExistentialEvidenceRecipeV1`
    - `PortableExistentialViewRecipeV1`
    - `PortableRuntimeDiscriminatorV1`
- **`telos-core/src/artifact/semantic.rs` & `semantic_materialize.rs`**:
  - Full bidirectional materialization between portable container records and in-memory chunk pools.
- **`telos-core/src/artifact/validate.rs`**:
  - Verified stack shape transitions: `linear(1, 1)` for `PackExistential`; `linear(operands, 1)` for `InvokeExistentialRequirement`.
  - Fail-closed validation for unadmitted conformance owners and out-of-bounds type recipe references.

### 2.3 Semantic Lowering & Compiler Emission (`telos-core`)
- **`telos-core/src/modules/semantic_lowering.rs`**:
  - Added `LoweringSiteKind::ExistentialRequirementInvoke` and `LoweringSiteKind::ExistentialPack`.
  - Implemented `project_existential_pack` to project pack recipes (`Exact`, `Assumed`, `Derived`, and `Union` with runtime class/any discriminators).
  - Lowered `ExistentialCoercionKind::Upcast` as a zero-bytecode no-op.
  - Implemented `substitute_supertrait_ref`: instantiates type arguments in `target_surface.transitive_supertraits` so generic parent views match specialized instances (e.g. `Parent<Int>` rather than uninstantiated `Parent<T>`).
  - Added nested conformance environment synthesis for `RequirementSelectionTemplate::TraitDefault`: computes `trait_default_body_evidence_layout` and populates `nested_slots` at both `callee_generic_evidence_len + raw_slot` and `layout.slot_for(&slot_key)`.
- **`telos-core/src/compiler/lib/scope.rs` & `expr.rs`**:
  - Added `emit_existential_pack_if_present` to `compile_expr_want`.
  - Added `emit_existential_requirement_if_present` to both `Expr::Call` and `Expr::MethodCall`.

### 2.4 VM Execution & Dispatch Engine (`telos-core`)
- **`telos-core/src/vm/dispatch.rs`**:
  - Implemented `pack_existential`:
    1. Pops the underlying value.
    2. Matches candidate recipe (using runtime class/any discriminator for union types).
    3. Materializes conformance slot recipes and views.
    4. Interns `RuntimeExistentialEvidence` in `VM::runtime_existential_evidence`.
    5. Allocates `ExistentialCarrierObject` and pushes `Value::existential(carrier)`.
  - Implemented `invoke_existential_requirement`:
    1. Validates receiver is an existential carrier.
    2. Unwraps receiver on stack.
    3. Retrieves matching view from `RuntimeExistentialEvidence`.
    4. Looks up witness method slot.
    5. Dispatches via `call_method_with_selector_as_and_environments`.
    6. If requirement returns `Self`, marks call frame with `erases_self_result_with_evidence` so returning repacks the result into the same existential evidence.
  - In `execute_invoke_with_environment` (ordinary `Invoke`): unwraps receiver on the operand stack before method lookup, ensuring transparent behavior for inherent and universal methods.

---

## 3. Verification Evidence

The dedicated integration test suite lives in:
[`telos-core/tests/core/execution/existential_runtime.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/tests/core/execution/existential_runtime.rs)

### Test Execution Command
```bash
RUSTFLAGS='' cargo test -p telos-core --test core execution_existential_runtime
```

### Result
```text
running 13 tests
test execution_existential_runtime::test_08_class_through_existential_equals_underlying_class ... ok
test execution_existential_runtime::test_09_and_10_sameness_ignores_carrier_allocation ... ok
test execution_existential_runtime::test_07_exact_generic_supertrait_application ... ok
test execution_existential_runtime::test_03_derived_conditional_conformance_pack ... ok
test execution_existential_runtime::test_02_generic_forwarded_evidence_pack_and_invocation ... ok
test execution_existential_runtime::test_04_union_pack_with_runtime_discriminator ... ok
test execution_existential_runtime::test_05_and_06_upcast_and_inherited_requirement_invocation ... ok
test execution_existential_runtime::test_01_concrete_pack_and_requirement_invocation ... ok
test execution_existential_runtime::test_12_carrier_survives_gc_and_traces_underlying_value ... ok
test execution_existential_runtime::test_11_ordinary_send_through_existential_delegates_to_underlying_value ... ok
test execution_existential_runtime::test_13_default_method_calling_requirement_through_existential ... ok
test execution_existential_runtime::test_15_malformed_artifact_existential_metadata_fails_closed ... ok
test execution_existential_runtime::test_14_source_built_vs_artifact_loaded_round_trip ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 1067 filtered out; finished in 64.53s
```

### Acceptance Matrix Coverage Mapping

| Matrix Case | Test Function | Verified Invariant |
|---|---|---|
| **1. Concrete `T -> any Tr` pack & invoke** | `test_01_concrete_pack_and_requirement_invocation` | Concrete type packs into `any Greeter`; requirement `greet` dispatches to witness method. |
| **2. Generic `T where T |= Tr -> any Tr`** | `test_02_generic_forwarded_evidence_pack_and_invocation` | Generic function forwards caller-supplied generic evidence into existential pack and invokes requirement. |
| **3. Derived conditional conformance pack** | `test_03_derived_conditional_conformance_pack` | `Pair<T> -> any Tr` evaluates nested conditional bindings at runtime and packs correctly. |
| **4. Union pack with runtime discriminator** | `test_04_union_pack_with_runtime_discriminator` | `(Dog \| Cat) -> any Speaker` uses runtime class discriminator to select witness at pack time. |
| **5. Upcast `any Child -> any Parent` no-op** | `test_05_and_06_upcast_and_inherited_requirement_invocation` | Verified via bytecode disassembly that upcast emits zero bytecode instructions (pure representation no-op). |
| **6. Inherited requirement invocation** | `test_05_and_06_upcast_and_inherited_requirement_invocation` | Invoking supertrait requirement `name` through upcast existential resolves via precomputed view 1. |
| **7. Exact generic supertrait application** | `test_07_exact_generic_supertrait_application` | `Child<Int>` instantiated supertrait references resolve to `Parent<Int>` and dispatch correctly. |
| **8. Transparent `.class` lookup** | `test_08_class_through_existential_equals_underlying_class` | `g.class === Person` evaluates to `true`; carrier does not shadow underlying class. |
| **9. Sameness (`===`) unwraps operands** | `test_09_and_10_sameness_ignores_carrier_allocation` | `g === p` and `p === g` evaluate to `true` by unwrapping operands before identity test. |
| **10. Carrier allocation independence** | `test_09_and_10_sameness_ignores_carrier_allocation` | Two distinct pack expressions `g1` and `g2` of the same instance compare equal under `===`. |
| **11. Ordinary dynamic send unwrapping** | `test_11_ordinary_send_through_existential_delegates_to_underlying_value` | Inherent method `secret` called on existential receiver unwraps on stack and dispatches to class method. |
| **12. GC trace & carrier survival** | `test_12_carrier_survives_gc_and_traces_underlying_value` | VM GC cycles with carrier in root set survive, trace underlying object, and retain integrity. |
| **13. Trait default method invocation** | `test_13_default_method_calling_requirement_through_existential` | Trait default method invoking requirement `self.tag` executes with synthesized nested conformance environment. |
| **14. Artifact round-trip & source-free execution** | `test_14_source_built_vs_artifact_loaded_round_trip` | Package built into `.telosc`, source directory deleted, container parsed and loaded; executes standalone. |
| **15. Malformed artifact metadata fails closed** | `test_15_malformed_artifact_existential_metadata_fails_closed` | Tampered executable image (unadmitted conformance owner, out-of-bounds type recipe) rejected on load. |

---

## 4. Invariants Established

1. **Carrier Transparency**: Existentials cannot be distinguished from underlying values by `.class`, `===`, or inherent method sends.
2. **Representation-Free Upcasting**: Upcasting between existentials is zero-cost in bytecode, memory, and CPU time.
3. **Fail-Closed Container Security**: Executable container verification rejects unadmitted conformances and out-of-bounds type references before VM installation.
4. **Deterministic Pinned Artifacts**: Tracked `artifacts/universe.telosc` remains unmodified (verified SHA-256 `39ee2876...`).
