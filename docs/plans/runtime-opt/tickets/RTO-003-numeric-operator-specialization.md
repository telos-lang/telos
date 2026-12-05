# RTO-003 — Guard and quicken common immediate numeric operators

Priority: **P0–P1**  
State: **OPEN**  
Primary discriminator: `signedFiscalRoundingBatch`  
Existing owner: OPT-019 / PERF004 numeric runtime.

## Problem

Telos already implements immediate integer fast lanes inside native numeric primitives. The remaining overhead is higher in the stack: source arithmetic can still enter generic bilateral/operator selection before reaching those primitives.

The fiscal benchmark performs many operations per `Rate.apply`:

- multiply;
- less-than/equality comparisons;
- unary negation;
- floor division;
- remainder;
- repeated multiply by two;
- additions.

If each source operator requires general bilateral candidate setup, method lookup/activation or native boundary work, the VM spends much more than the actual integer arithmetic.

## Required first evidence

RTO-001 must count, per fiscal application:

- bilateral probes;
- exact-left and reflected-right candidates;
- ordinary sends caused by operators;
- native `Number` primitive entries;
- immediate-integer fast-lane hits;
- overflow promotions;
- Unsupported/decline fallbacks.

If these counts are low because the compiler already inlines/specializes the operators, re-scope this ticket.

## Design

Introduce adaptive or compile-authorized specialized operator execution.

Candidate forms:

```text
GuardedIntAdd
GuardedIntSub
GuardedIntMul
GuardedIntFloorDiv
GuardedIntRem
GuardedIntLt
GuardedIntLe
GuardedIntGt
GuardedIntEq
GuardedIntNeg
```

Do not necessarily add one permanent bytecode variant per operation. An inline quickening side table can be preferable if artifact wire stability or opcode footprint would otherwise suffer.

### Quickening model

A generic operator site begins with full Telos semantics.

After observing/proving an eligible built-in Int×Int case, record specialization:

```text
site state = IntMul { authority/version }
```

Subsequent execution:

1. check both operands use the immediate Int representation expected by the fast lane;
2. check the behavior/world authority that makes direct built-in semantics valid;
3. perform checked machine operation;
4. if result fits immediate representation, push it;
5. if overflow promotes, call the shared exact integer kernel / normalize BigInt;
6. if any guard fails, execute generic bilateral semantics.

## Authority question

The hardest part is not integer arithmetic; it is proving when bypassing bilateral dispatch is semantically valid.

The implementation must explicitly identify whether the language permits runtime replacement/override/interception of these core operators and what existing sacred-selector or dispatch-world authority applies.

Potential guard authorities:

- sealed/pristine core numeric behavior;
- current dispatch-world generation;
- per-class behavior epoch if/when such an epoch exists;
- compiler-emitted sacred-selector guard infrastructure.

Do not use "receiver is Int" alone if an observable method/world change can alter operator resolution.

## Preserve bilateral semantics

Fast execution must not alter:

- left/right reflected candidate preference;
- subclass preference;
- `Unsupported` fallback;
- user overrides where legal;
- interception;
- error/decline behavior;
- exact integer overflow promotion;
- integer bit limits;
- floor-division and remainder laws;
- mixed Int/Float exact comparison semantics.

A guard miss is not an error; it is a deoptimization to the generic path.

## Compiler interaction

Static analysis may prove a site more strongly than runtime observation. If existing executable semantics can prove the exact core operator and no dynamic override boundary is allowed, lowering may initialize the site specialized.

Otherwise quicken only after runtime observation.

Keep static evaluator arithmetic and runtime arithmetic on the shared exact integer kernel for overflow/fallback. Do not fork numeric laws.

## Suggested implementation stages

### Stage A — counters only

Confirm operator mix in fiscal.

### Stage B — one operation

Implement guarded immediate `Int * Int` or `Int + Int` using existing authority. Choose the operation with the highest fiscal count and simplest exact semantics.

### Stage C — comparison/remainder/division family

Add only operations whose measured frequency justifies complexity.

### Stage D — quickening policy

If several sites specialize, centralize site state and invalidation rather than encoding ad hoc flags in each opcode handler.

## Verification

Correctness matrix:

- immediate positive/negative integers;
- `i64::MAX + 1` promotion;
- `i64::MIN / -1`;
- negative floor division/remainder;
- divide by zero;
- configured bit limit;
- reflected/subclass operator;
- user override if legal;
- Unsupported;
- interception;
- mixed Int/Float comparison;
- static-eval/runtime parity.

Structural gate:

- repeated fiscal immediate sites record specialized hits;
- generic bilateral resolution count drops accordingly;
- fallback count is exact and explainable.

Performance gate:

- dedicated arithmetic microbench;
- `signedFiscalRoundingBatch`;
- pricing, to detect regressions from extra guards;
- normal release and instrumentation-disabled release.

## Reject conditions

Drop or defer a specialization if:

- guard cost erases the benefit;
- the site is not hot in Ecom/VM benchmarks;
- invalidation complexity is disproportionate;
- the operation already reaches an equivalent sacred fast path.


## Bilateral semantics must be mapped before coding

The implementation should first write down the exact generic operator decision tree for one chosen operator.

A useful template:

```text
source operator
 -> left candidate identity
 -> right/reflected candidate identity
 -> subclass/specificity preference
 -> arm candidate probe
 -> possible decline / Unsupported
 -> selected primitive/user method
 -> activation
 -> exact numeric kernel
```

Then mark which nodes can be skipped under the proposed fast-path authority.

This prevents the common mistake of optimizing the arithmetic primitive while leaving the expensive selection machinery untouched.

## Select the first operator from evidence

The first specialization should satisfy all of:

- high count in fiscal;
- immediate Int operands dominate;
- semantics are already centralized in shared integer kernel;
- authority/invalidation is simple;
- overflow/error behavior is well tested.

Likely candidates are add or multiply, but the counter result decides.

Floor division/remainder should come later because signed floor semantics, divide-by-zero, and `i64::MIN / -1` require more careful fallback.

## Site-state representation

Three broad options:

### A. Mutable bytecode replacement

Replace generic opcode with specialized opcode in the chunk.

Advantages:

- very cheap dispatch;
- no parallel state lookup.

Risks:

- mutating shared `Rc<Callable>`/Chunk may be incompatible with current ownership;
- source spans/cache metadata must remain aligned;
- thread/fiber safety and artifact immutability assumptions.

### B. Parallel quickening table

Keep bytecode immutable; each eligible site has a small `Cell<QuickeningState>`.

Advantages:

- compatible with immutable code;
- disposable state;
- easy invalidation.

Risks:

- extra side-table load/branch.

### C. Compiler-emitted guarded opcode

Use static proof to emit a specialized opcode from the start.

Advantages:

- no warmup.

Risks:

- only applies when proof authority is strong;
- more artifact schema surface.

The recommended first implementation is B unless current Chunk ownership already makes A safe and simple. Static initialization can later seed the same state.

## Fast arithmetic helpers

Do not route the specialized path through the full native primitive ABI if that ABI is what the ticket is trying to avoid.

Extract or reuse a small internal helper whose contract is the numeric law, e.g.:

```rust
fn fast_int_add(a: i64, b: i64, vm: &mut VM) -> PhResult<Value>
```

Implementation:

```text
checked_add
 -> immediate Value::int
overflow
 -> shared int_kernel::add(BigInt, BigInt, limit)
 -> normalize_bigint
```

The helper must preserve numeric limit and error mapping.

For comparisons, return the exact Telos Bool representation directly only after authority guard succeeds.

## Invalidation implementation choices

### Global dispatch generation

Simplest if any relevant method publication bumps a generation already available cheaply.

Cost: unrelated publications invalidate all specialized numeric sites.

### Per-core-class epoch

More selective but adds state/maintenance complexity.

### Sealed sacred-selector authority

Cheapest if the language/runtime already guarantees exact core behavior for the site.

The ticket should explicitly record why one is chosen.

## Guard ordering

For binary Int fast path:

```text
left immediate Int?
 -> right immediate Int?
 -> numeric behavior authority valid?
 -> arithmetic
```

If Value tags already guarantee exact core Int semantics, authority guard may be folded/omitted only with explicit proof.

Avoid world-generation reads before operand tag checks when non-Int values are common.

## Fallback behavior

On guard failure, do not partially execute arithmetic and then dispatch.

The original operands must remain available in the exact stack shape expected by the generic bilateral path.

This strongly influences whether specialization lives directly in the opcode handler or in a helper that can return:

```rust
enum FastOp {
    Completed(Value),
    Fallback,
}
```

A `Fallback` result must be side-effect free.

## Interaction with overflow

Overflow is not necessarily a generic-dispatch miss. For exact core Int behavior, overflow can usually remain inside the numeric fast path by promoting through the shared BigInt kernel.

That avoids turning large integers into repeated method-dispatch misses.

However if either operand is already heap LargeInt, the first implementation may deliberately fall back to generic/native handling until borrowed-BigInt optimization is addressed.

## Test expansion

In addition to semantic tests, add transition tests:

- site starts generic, quickens after threshold/first hit;
- quickened site sees non-Int and falls back;
- later Int values can still use specialization if policy allows;
- world invalidation resets or bypasses quickened state;
- overflow does not corrupt quickening state;
- exception/divide-by-zero leaves stack/control state identical to generic path.

## Profiling expectation

After one operator specialization, rerun fiscal and inspect whether time shifts into:

- next operator family;
- method activation;
- component reads;
- interpreter dispatch.

Do not add all operators mechanically. The point is to follow the moving bottleneck.


## Current implementation reality: bilateral dispatch already exists

This ticket must be implemented against the actual current bilateral lowering, not against a hypothetical generic-send-only model.

Current `compiler/lib/expr.rs` already emits a structured bilateral state machine using:

- semantic `bilateral_plans`;
- `BilateralPreferReflected`;
- `ArmBilateralCandidate`;
- `TryInvokeExact`;
- `DisarmBilateralCandidate`;
- `JumpIfUnsupported`;
- `RaiseUnsupported`;
- `ValidateOrdering`.

The compiler can also eliminate one orientation when semantic lowering proves it non-executable.

That means the remaining optimization problem is narrower:

```text
source numeric operator
 -> compiler bilateral plan
 -> emitted preference/candidate bytecodes
 -> exact lookup / selected Invoke
 -> method/native activation
 -> Number immediate arithmetic
```

RTO-003 should determine which of those layers dominates.

## Revised optimization target

### Case 1 — semantic plan proves one exact core numeric candidate

This is the strongest opportunity.

Instead of:

```text
GetLocal operands
TryInvokeExact core numeric selector
method activation
native primitive
```

lower to a guarded exact numeric execution form when semantic/runtime authority permits.

The compiler already knows the other candidate is impossible. Do not pay candidate machinery that cannot affect behavior.

### Case 2 — both bilateral orientations remain semantically possible

Keep the current bilateral state machine.

A quickened numeric path may still be possible after runtime observations, but only if its guard proves that the reflected/override candidate cannot become preferred under the current authority.

Do not replace bilateral semantics globally.

### Case 3 — candidate requires call environment/evidence

The current compiler may emit ordinary `Invoke` instead of `TryInvokeExact` because the selected operator member needs runtime type/conformance evidence.

RTO-003 must not bypass that evidence. If such sites are hot, coordinate with RTO-004 so the exact selected target can retain the required environment recipe while avoiding generic lookup.

## Instrument emitted bytecodes, not only source operators

RTO-001 should report counts for:

```text
BilateralPreferReflected
ArmBilateralCandidate
TryInvokeExact
DisarmBilateralCandidate
JumpIfUnsupported
RaiseUnsupported
ValidateOrdering
```

plus the ordinary `Invoke` calls used by proven candidates requiring environments.

This tells us whether fiscal is paying:

- four-way candidate-state dispatch;
- exact method lookup;
- frame activation;
- native boundary;
- interpreter dispatch count.

## First specialization candidate selection

Choose the first operator by **emitted execution shape**, not source frequency alone.

For example, if multiplication occurs frequently but semantic analysis already produces a one-candidate exact plan while addition retains both orientations, multiplication may be the simpler and higher-confidence first specialization even if counts are similar.

The evidence report should show:

| Operator | Source count | Bilateral preference ops | Exact probes | Proven selected invokes | Native immediate hits |
|---|---:|---:|---:|---:|---:|
| + | ... | ... | ... | ... | ... |
| * | ... | ... | ... | ... | ... |
| ~/ | ... | ... | ... | ... | ... |
| % | ... | ... | ... | ... | ... |

## Possible implementation shape: selected numeric execution

If semantic lowering proves the exact core Number/Int target, a specialized executable operation can carry:

```text
operator kind
selected callable identity / sacred numeric authority
call-site source range
fallback target if guard invalidates
```

Execution:

```text
operands immediate Int?
 -> authority still valid?
 -> exact integer helper
else
 -> existing selected/bilateral path
```

This should reuse the same exact numeric kernel as the native primitive.

## Bytecode count matters

The current bilateral lowering can execute several VM instructions even when the common outcome is simple arithmetic.

A successful specialization may win from two effects:

1. avoiding lookup/activation;
2. collapsing multiple bytecodes into one semantic operation.

RTO-001 should therefore record both operator count and bytecodes/operator.

After each specialization, report:

```text
bytecodes per fiscal application
bilateral bytecodes per operator
frames/native activations per operator
```

not just wall time.

## Do not duplicate LANG003 semantics

LANG003 remains authoritative for:

- direct/reflected selector identity;
- strict-subclass preference;
- Unsupported decline;
- comparison reversal;
- candidate error propagation.

RTO-003 only changes execution when the same outcome is guaranteed by stronger authority.

A fallback must re-enter the existing LANG003 state machine rather than reimplement it.
