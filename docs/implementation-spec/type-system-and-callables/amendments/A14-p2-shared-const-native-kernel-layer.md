# A14 — P2: Put Deterministic `const native` Kernels Below `telos-semantic`

**Status:** Temporary implementation amendment  
**Disposition:** Apply the changes below to P2 and workspace architecture, then delete this amendment file.  
**Primary target:** `docs/implementation-spec/type-system-and-callables/plans/P2-static-data-and-const.md` §5.8 / T10  
**Secondary target:** `docs/implementation-spec/type-system-and-callables/README.md` architecture notes  
**Primary implementation areas:** `telos-semantic`, `telos-core`, workspace crates, primitive native implementations  
**Normative language semantics changed:** none; this preserves `SE-CONST-AGREEMENT` and `SE-NO-HOST-NATIVES`

## 1. Purpose

Keep **authorization and callable identity** in `telos-semantic`, but move the pure
deterministic primitive implementations used by both static evaluation and runtime
execution into a dependency layer below both semantic execution and the VM.

The current P2 plan proposes:

```text
telos-semantic/src/const_native/kernel.rs
```

and then requires `telos-core` runtime primitives to call those kernels.

That makes the semantic crate the implementation owner of runtime primitive arithmetic,
string, symbol, and bytes behavior. `telos-core` already depends on `telos-semantic`, so
this does not create an immediate Cargo cycle, but it is the wrong architectural
direction: the shared deterministic operation is lower-level than either the compiler's
static evaluator or the VM adapter.

Required layering:

```text
canonical callable declarations / CallableId
              │
              ▼
telos-semantic ConstNativeRegistry
  authorization: CallableId -> operation
              │
              ├─────────────┐
              ▼             ▼
static evaluator        runtime primitive adapter
              │             │
              └──────┬──────┘
                     ▼
           shared pure kernel layer
```

---

## 2. Keep the registry in `telos-semantic`

P2's registry concept remains correct:

```rust
pub struct ConstNativeRegistry {
    by_callable: BTreeMap<CallableId, ConstNativeOperation>,
}
```

It owns:

- exact callable authorization;
- validation that the source declaration is `const native`;
- canonical Universe callable identity;
- mapping a Telos callable to the operation that implements it;
- static-evaluator dispatch.

This is semantic/compiler policy and belongs in `telos-semantic`.

Do not move `CallableId` or canonical declaration lookup into the lower kernel crate.

---

## 3. Preferred new lower crate

Create a small workspace crate:

```text
telos-const-kernel
```

unless an implementation audit finds an existing lower-level crate with a clearly better
semantic home.

Preferred dependency direction:

```text
telos-const-kernel
    depends on: std, num-bigint, minimal numeric support only

telos-semantic
    depends on: telos-const-kernel

telos-core
    depends on: telos-const-kernel
    (and may continue to depend on telos-semantic for its existing broader architecture)
```

`telos-const-kernel` must **not** depend on:

```text
telos-semantic
telos-core
telos-ast
telos-modules
artifact/session/query infrastructure
runtime Value/ObjRef
StaticValueRef/TypeId
CallableId
```

The crate name is implementation-level and may be changed if the repository has a more
appropriate naming convention. The layering requirement is mandatory.

---

## 4. What belongs in the lower kernel

Move the pure deterministic primitive operations there.

Representative modules:

```text
telos-const-kernel/
  src/
    lib.rs
    integer.rs
    float.rs
    boolean.rs
    string.rs
    symbol.rs
    bytes.rs
```

The lower layer may define neutral adapter types such as:

```rust
pub enum IntRef<'a> {
    Small(i64),
    Big(&'a BigInt),
}

pub enum IntValue {
    Small(i64),
    Big(BigInt),
}
```

and pure functions such as:

```rust
pub fn int_add(a: IntRef<'_>, b: IntRef<'_>) -> IntValue;
pub fn int_floor_div(a: IntRef<'_>, b: IntRef<'_>) -> Result<IntValue, ArithmeticError>;

pub fn float_add(a: f64, b: f64) -> f64;
pub fn float_sqrt(a: f64) -> f64;

pub fn string_concat(a: &[u8], b: &[u8]) -> Vec<u8>;
pub fn string_compare(a: &[u8], b: &[u8]) -> Ordering;
```

Exact APIs should be optimized around existing representations.

---

## 5. What must remain out of the lower kernel

The kernel crate does not know:

- whether an operation is exposed as `const native`;
- which Telos callable names/selectors expose it;
- visibility;
- Universe declaration ownership;
- `CallableId`;
- static-evaluation budgets;
- runtime VM frames;
- Telos `Value`;
- static-value stores;
- artifact IDs;
- diagnostics/source ranges.

These are adapter/policy concerns.

---

## 6. Operation enum ownership

P2 currently places:

```rust
ConstNativeOperation
```

inside `telos-semantic`.

Keep it there by default.

Rationale:

- it is the semantic registry's dispatch key;
- P4 will append type-value operations that delegate to the shared type algebra rather
  than the primitive kernel crate;
- not every `ConstNativeOperation` is necessarily implemented by one primitive kernel
  module.

The registry may therefore dispatch:

```text
IntAdd
    -> telos_const_kernel::integer::add

TypeUnion
    -> telos_type_meta::algebra::union
```

This preserves one semantic authorization registry while allowing multiple lower shared
implementation substrates.

---

## 7. Amend P2 §5.8

Replace:

```text
const_native/kernel.rs holds one pure function per operation
```

with:

```markdown
`telos-semantic/src/const_native/` owns the canonical `ConstNativeRegistry`,
`ConstNativeOperation`, source-declaration validation, and the static-evaluator adapter.

Primitive deterministic implementations live in a lower shared crate
(`telos-const-kernel`, unless an equivalent lower-level owner is selected during
implementation). Both the semantic adapter and the runtime native adapters invoke that
same lower function.

Type-value operations added by P4 continue to delegate to the shared type-algebra owner
rather than being duplicated in the primitive kernel crate.
```

---

## 8. Runtime adapter rule

Runtime primitives in:

```text
telos-core/src/primitive/int.rs
number.rs
float.rs
boolean.rs
string.rs
symbol.rs
bytes.rs
```

perform only runtime representation conversion plus runtime error/materialization work.

Conceptually:

```text
Telos runtime Value(s)
    -> neutral kernel inputs
    -> shared pure kernel
    -> neutral kernel result
    -> Telos runtime Value
```

Example:

```rust
fn runtime_int_add(vm: &mut VM, lhs: Value, rhs: Value) -> RuntimeResult<Value> {
    let lhs = runtime_int_ref(vm, lhs)?;
    let rhs = runtime_int_ref(vm, rhs)?;
    let result = telos_const_kernel::integer::add(lhs, rhs);
    Ok(materialize_runtime_int(vm, result))
}
```

Do not reimplement arithmetic in the adapter after the shared kernel exists.

---

## 9. Static evaluator adapter rule

The static evaluator performs:

```text
StaticValue
    -> neutral kernel inputs
    -> same shared pure kernel
    -> neutral kernel result
    -> StaticValue
```

It additionally charges deterministic static-evaluation cost/memory according to P2's
budget rules.

Budget charging is **not** part of the pure kernel.

This is important because:

```text
same semantic operation
same bits/result
different execution-accounting environment
```

---

## 10. Float agreement

Keep P2's bit-exact policy, but move its implementation into the lower shared owner.

Required semantics include the existing P2 decisions:

- ordinary IEEE binary64 `+`, `-`, `*`, `/`;
- required comparisons;
- specified `sqrt`;
- no host-dependent transcendental functions;
- no FMA contraction where that would change required results;
- canonical treatment of NaN according to the language/runtime agreement rule.

The lower function is the authority used by both execution environments.

Do not maintain:

```text
semantic float implementation
runtime float implementation
```

and compare them only in tests.

Tests verify the one implementation; they do not substitute for it.

---

## 11. Errors and exceptional outcomes

Kernel errors should be neutral operation errors, not compiler/runtime diagnostics.

Example:

```rust
pub enum IntegerKernelError {
    DivisionByZero,
    InvalidShift,
}
```

Adapters translate them:

```text
static evaluator
    -> static raise/invalid outcome according to Telos semantics

runtime
    -> ordinary runtime exception/error according to Telos semantics
```

The two adapters must map one kernel outcome to semantically equivalent Telos outcomes.

---

## 12. P4 type-value operations

P2 currently reserves registry rows such as:

```text
TypeKind
TypeShape
TypeEq
TypeHash
TypeIsSubtype
TypeUnion
TypeIntersection
TypeTestable
Admits
Narrow
Apply
Constructor
```

Do not implement these in `telos-const-kernel`.

Their shared semantic substrate belongs to P4's type algebra / runtime type-value
architecture:

```text
telos-type-meta::algebra
```

or the final lower type-algebra owner selected by P4.

The `ConstNativeRegistry` can still authorize them by exact `CallableId`.

---

## 13. Workspace/Cargo requirements

If `telos-const-kernel` is introduced:

1. add it to workspace members/default-members as appropriate;
2. add `num-bigint` from workspace dependencies;
3. add direct dependencies from `telos-semantic` and `telos-core`;
4. keep the crate dependency graph acyclic;
5. enable strict rustdoc for its public API;
6. do not pull compiler-heavy dependencies into it.

Recommended crate policy:

```rust
#![deny(missing_docs)]
```

with module-level documentation describing `CONST-AGREEMENT`.

---

## 14. Amend P2 T10

Replace:

```text
Replace telos-semantic/src/static_intrinsic.rs with
const_native/{mod.rs,kernel.rs}
```

with:

```text
1. replace `static_intrinsic.rs` with semantic registry/adapter code under
   `telos-semantic/src/const_native/`;
2. introduce the lower deterministic kernel owner;
3. migrate semantic static execution to the lower kernels;
4. migrate the corresponding telos-core runtime primitives to the same kernels;
5. validate canonical Universe `const native` declaration <-> registry agreement.
```

Suggested files:

```text
telos-semantic/src/const_native/mod.rs
telos-semantic/src/const_native/eval.rs
telos-const-kernel/src/*
telos-core/src/primitive/*
```

Exact organization may differ.

---

## 15. Build validation remains semantic

Keep P2's Universe validation:

```text
every canonical `const native` declaration must have a registry entry
every registry entry must refer to a `const native` declaration
```

This validation belongs above the kernel layer because it requires:

```text
CallableId
canonical Universe declarations
source implementation kind
const modifier
```

A kernel function existing in Rust does not authorize a Telos callable for static
execution.

---

## 16. Agreement tests

Preserve P2 T15 and strengthen it.

For each admitted operation:

```text
canonical Telos const-native callable
    -> semantic registry operation
    -> static adapter
    -> shared kernel

same Telos runtime callable
    -> runtime primitive adapter
    -> same shared kernel
```

Test:

```text
static result ≡ runtime result
```

for the existing large deterministic corpus.

Add architecture-level tests where practical:

```text
semantic_int_add_delegates_to_shared_kernel
runtime_int_add_delegates_to_shared_kernel
registry_authorizes_by_callable_identity_not_kernel_presence
non_const_native_with_same_runtime_primitive_is_not_static_callable
```

---

## 17. Performance gates

Keep P2 G9:

```text
bench-vm arith_send bare_send
median ≤ 2% above baseline
```

Add/retain zero-extra-allocation expectations for small integer and simple boolean paths.

The lower crate boundary should inline away in optimized builds.

Use:

```rust
#[inline]
```

only where measurement/current conventions justify it; do not rely on LTO as the sole
correctness mechanism.

---

## 18. Non-goals

This amendment does not:

- move canonical callable authorization out of `telos-semantic`;
- make arbitrary host natives statically executable;
- add transcendental const-native operations;
- put type algebra into the primitive kernel crate;
- require the runtime to execute the static evaluator;
- require the static evaluator to execute VM natives;
- broaden native declarations beyond their current language rules.

---

## 19. Completion checklist

- [ ] P2 no longer places shared primitive implementation kernels inside `telos-semantic`.
- [ ] `ConstNativeRegistry` remains keyed by exact canonical `CallableId`.
- [ ] primitive deterministic kernels live below both semantic and VM adapters.
- [ ] the lower kernel has no dependency on `telos-semantic` or `telos-core`.
- [ ] runtime primitives and static evaluation call the same lower functions.
- [ ] type-value operations remain delegated to P4's shared type algebra.
- [ ] build validation still checks declaration/registry bijection.
- [ ] agreement tests and hot-path benchmark gates remain.
