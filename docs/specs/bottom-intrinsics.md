# Bottom Intrinsics

**Status:** Normative

**Semantic ownership:** the reserved source calls `unimplemented()`, `unsupported()`, and `unreachable()`; their bottom typing, termination, error behavior, bilateral candidate decline, and source/native/artifact correspondence.
**Related specifications:** [Name Resolution](name-resolution.md), [Source Declarations](source-declarations.md), [Module Functions](callables/functions.md), [Dispatch](callables/dispatch.md), [Never](typing/type/type.never.md), [VM Bytecodes](vm/bytecodes.md), [VM Execution Model](vm/vm-execution-model.md), [Telosc](compiler-artifacts/telosc.md), [Universe](universe.md).

This document adopts the contract proposed in [Buildwork: Bottom-producing control intrinsics](../buildwork/ratified/bottom-intrinsics.md), with the source forms and VM control boundary fixed here. The Buildwork document remains design history. This specification controls current behavior.

## 1. Source forms and denotation

The forms are exactly:

~~~telos
unimplemented()
unsupported()
unreachable()
~~~

Each form has zero explicit arguments and no trailing closure. The parser may represent each as an ordinary call expression, but semantic analysis recognizes the exact unqualified spelling before lexical or module callable lookup.

These names denote no source binding, module function, callable value, or public route. They cannot be assigned, passed, captured as a value, imported, re-exported, or reflected as global functions. A reference such as `let f = unsupported` is invalid. A same-spelled local or module binding, parameter, import alias, or module function declaration is invalid and cannot shadow an intrinsic call.

Recognition is limited to the bare call forms above. An explicit receiver send such as `receiver.unsupported()` and an associated lookup such as `Type::unsupported` retain ordinary selector or type-member semantics. A method with one of these selector spellings is not an intrinsic and is reachable only through its ordinary explicit route.

Passing arguments, including a trailing closure, is an arity error. Resolution does not fall back to a same-named value, method, imported callable, or implicit receiver send.

The forms are not declarations. In particular, `export intrinsic unsupported() -> Never` is not the source representation of the intrinsic and must be removed. The general `intrinsic fn` declaration category remains governed by [Module Functions](callables/functions.md); these three forms do not enter that category.

`unimplemented()` and `unsupported()` require a lexical member context from which their structured error fields can be obtained. A method and a top-level module function both provide such a context. A closure lexically nested in a member retains that member context. `unreachable()` requires no member context and is valid wherever executable expressions are valid.

## 2. Static type and control flow

All three expressions have type `Never`. They produce no value and have no normal continuation. `Never` remains the ordinary bottom proper type defined by the type algebra; no new runtime inhabitant is introduced.

The semantic checker must publish the normal non-continuation fact for all three forms. That fact participates in return checking, branch joins, definite assignment, match-arm typing, reachability, flow refinement, and callable-body completion. A non-continuing branch does not contribute a fictitious value to a join.

The bottom type of a closure body is latent until the closure is called. Creating a closure containing one of these forms does not execute the form or terminate the creating expression. Calling that closure uses the form's runtime semantics.

Static evaluation does not execute these runtime intrinsics. If static evaluation reaches one, it fails as a static-evaluation operation; it does not manufacture a runtime `Error`, a decline result, or a fatal VM trap. An untaken branch remains unevaluated under the ordinary static evaluation rules.

## 3. `unimplemented()`

`unimplemented()` means that the executing member belongs to the program's declared behavior but its implementation is missing. It always raises the catchable `Unimplemented` error, including when its member is being invoked as a bilateral operator candidate. It never declines a candidate.

The error payload is:

~~~telos
data Unimplemented(
  holder: TypeDescriptor,
  selector: Selector,
)
~~~

`holder` is the exact declaring holder of the executing member, matching method reflection. It is not necessarily the receiver's runtime class. `selector` is the exact executing selector. For a module function, the holder is its canonical synthetic module behavior class.

An invocation inside a lexically nested closure uses the retained lexical member identity, even if the member's home frame has returned. This is context metadata, not a non-local return.

`Unimplemented` conforms to the ordinary `Error` protocol and is catchable by the existing typed error handling. An `unimplemented()` call inside an operator candidate therefore stops dispatch by raising `Unimplemented`; it does not allow reflected fallback.

## 4. `unsupported()`

`unsupported()` means that the executing member intentionally does not support the current receiver, operands, or execution case. The result depends on the dynamic invocation context.

### 4.1 Ordinary member invocation

When no bilateral candidate probe is dynamically active for the current call, `unsupported()` raises the catchable error:

~~~telos
Unsupported::Member(
  receiver: TypeDescriptor,
  selector: Selector,
)
~~~

`receiver` is the runtime descriptor of the lexical member receiver. A closure nested in a member retains that receiver as part of its intrinsic context. `selector` is the exact enclosing member selector. A module function uses the canonical module object as its hidden receiver, as specified by [Module Functions](callables/functions.md).

An explicit operator send is an ordinary send. Thus `left.+(right)` whose body executes `unsupported()` raises `Unsupported::Member` and does not try a reflected operation.

### 4.2 Bilateral operator candidate

The language-level bilateral operator form, such as `left + right`, establishes a candidate probe for each direct or reflected candidate it attempts. Its candidate order and preference continue to follow the operator and dispatch rules.

Within that dynamic probe, `unsupported()` declines the active candidate. The candidate does not produce a Telos value or a catchable `Error`; bilateral dispatch proceeds to the next orientation. A missing candidate and a failed candidate admission check for the operand shape or required operand type also decline the candidate.

Other failures remain ordinary failures. An access violation, an error raised by the candidate body, or `unimplemented()` does not decline and does not trigger fallback. An explicit send is never converted into a bilateral probe.

Candidate selection remains deterministic. If normal route selection chose one arm in an orientation and that arm declines, the whole orientation is abandoned. Dispatch does not retry a less-specific arm from the same orientation.

If every eligible direct and reflected candidate is absent or declines, the bilateral expression raises:

~~~telos
Unsupported::Operands(
  operator: Selector,
  left: TypeDescriptor,
  right: TypeDescriptor,
)
~~~

`operator` is the canonical direct operator selector supplied by the operator registry; the reflected selector remains derivable from that registry. The descriptors are the runtime types of the original left and right operands.

An error raised by a candidate body remains an error even when the candidate was entered through a probe. Candidate decline is a separate control outcome, not an exception matching rule.

### 4.3 Closures, home frames, and fibers

A nested closure invoked while a candidate probe is active may execute `unsupported()`. It declines the dynamically active probe, terminating the candidate activation rather than merely returning from the closure. The decline target is the active probe identity, not the closure's lexical home-frame token.

Probe state is dynamic and fiber-local. A closure does not capture a probe identity. If an escaped closure is invoked after the original probe has ended, `unsupported()` follows ordinary member behavior and raises `Unsupported::Member`, using the closure's retained lexical member context. It does not raise `DeadFrameError`.

A probe on one fiber is invisible to another fiber. Invoking a captured closure on a different fiber cannot decline a candidate on the original fiber. A candidate that yields and later resumes keeps its probe state with that fiber's execution state.

An internal decline that reaches a return boundary without its matching active probe is converted to ordinary `Unsupported::Member` behavior. It must never escape to Telos as a value or as a catchable decline marker.

## 5. `unreachable()`

`unreachable()` asserts that execution has reached a state the program considers impossible. If reached, it deterministically causes a fatal VM fault. It is not an assertion error, `Unimplemented`, `Unsupported`, or a source-level undefined-behavior promise.

The fault is not a Telos `Error`, `PhError`, or guest transfer, and cannot be caught by typed error handling. It does not decline a bilateral candidate. Nested `run_until` calls and native re-entry propagate the same fatal fault to the zero-floor root driver without converting it to a value or guest error. The root driver stops scheduler and reactor work and returns a fatal diagnostic with the intrinsic source location and available member/stack context to the host as `VmDriveError::Fatal(FatalVmFault)`. Ordinary guest errors remain in the distinct `VmDriveError::Guest(PhError)` case. No Telos continuation, catch handler, ensure callback, scheduler driver, or other fiber continues.

The VM enters a terminal state after this fault. Later `run` or `run_until` calls fail immediately without resuming guest work or advancing the scheduler or reactor. A fresh VM is required to continue execution. The host decides whether to terminate the process.

Optimizers may use the expression's `Never` type for control-flow analysis, but reaching the intrinsic must preserve the deterministic fatal fault.

## 6. Error ownership and construction

`Unsupported` and `Unimplemented` are Universe-owned `Error` data, not Rust error enums exposed as a second language surface. The Universe declarations own their public payload shape and message behavior. Runtime code supplies only the canonical descriptors and selectors derived from the active member or operator invocation, then raises the constructed error through the existing `Error` mechanism.

`Unsupported::Member` and `Unsupported::Operands` represent different events. An explicitly invoked member that refuses an operation produces `Member`; an exhausted bilateral operator produces `Operands`. The two cases must not be collapsed into one message or one host-only error.

`unreachable()` has no error data type and is never boxed as a Telos `Error`. Its fatal VM fault remains distinguishable from catchable errors at every exception and fiber boundary.

## 7. VM control and representation contract

The decline outcome is private VM control state. It has no Telos class, type, value representation, constant-pool form, static constant, reflection entry, or import/export route.

Each active bilateral candidate is represented by a per-fiber probe activation with a unique `ControlId`. Declining transfers control to that activation. The VM may use the existing control-transfer and unwind machinery, but the decline must remain distinct from `Returned(Value)`, `Raise(PhError)`, and `NonLocalReturn { value }`; no user value may carry it.

The probe activation is pushed for all candidate entry lanes, including statically proven and generic-specialized calls as well as runtime exact probes. Optimizing away lookup must not remove probe semantics. Source `unsupported()` and native candidate refusal enter the same private decline path. A native callback may report an immediate decline to the invocation boundary, which must be translated to the active probe activation before guest execution resumes.

Decline passes through intervening ordinary error handlers without matching them. An `ensure` cleanup runs while the decline unwinds; a new catchable error raised by cleanup supersedes the pending decline under the ordinary cleanup rule. The matching probe activation alone consumes the decline and resumes bilateral dispatch.

The probe activation and decline transfer contain no heap value and add no GC root. Operand values remain rooted in the ordinary stack/local locations used by operator lowering. Error construction must keep its receiver, operands, and partially constructed error values rooted across allocation. A closure that needs an otherwise-unused lexical receiver solely to implement `unsupported()` or `unimplemented()` must retain and trace that hidden intrinsic context.

`unreachable()` is a fatal VM-drive outcome outside ordinary transfer routing. The runtime must not convert it to an `Error`, `PhError`, or `Value` at a native, nested-drive, fiber, or top-level boundary. The root driver owns terminalization and host reporting as specified by [VM Execution Model](vm/vm-execution-model.md).

## 8. Compiler, artifacts, and intrinsic authority

Semantic analysis represents each recognized call with a closed intrinsic kind, its `Never` judgment, and its termination/effect facts. It does not invent a `CallableId` or ordinary binding for the call.

The compiler lowers the semantic intrinsic kind to a versioned executable instruction or equivalent explicit executable metadata. Bilateral operator lowering establishes the probe activation across every candidate lane. `JumpIfUnsupported` tests the private candidate outcome and never compares or pops a Telos `Value` marker. Final bilateral exhaustion constructs and raises `Unsupported::Operands`.

Portable executable artifacts may encode the intrinsic operation and the instructions or metadata that establish its probe boundary. They must not encode a live `ControlId`, a decline marker, a fake runtime singleton, or a source-dependent reconstruction recipe. A source-free loader must execute the same intrinsic behavior using the receiving VM's canonical intrinsic authority. The portable instruction tag and compatibility version are owned by [Telosc](compiler-artifacts/telosc.md) and [VM Bytecodes](vm/bytecodes.md).

These call forms are compiler-owned entries in an exhaustive `BottomIntrinsic` registry. The registry is the implementation authority for their spelling, zero-argument contract, type, and runtime behavior. A declaration modifier is not that authority.

The forms are not bodyless module functions, so their registry entries do not create `ModuleBehaviorSurface` routes, `PublicExport` rows, callable identities, runtime module methods, or artifact imports. The old Universe declaration must be removed rather than marked complete.

For ordinary bodyless `intrinsic fn` declarations, existing implementation-kind rules remain in force. Such a declaration is complete only when its owning specification grants executable semantics to its exact canonical callable and signature. The `intrinsic` modifier alone never completes an unknown bodyless declaration. This work introduces no new bodyless `intrinsic fn` exception.

## 9. Reconciliation and acceptance proof

The following repository behaviors are transitional and conflict with this specification:

| Current behavior | Required behavior |
|---|---|
| `export intrinsic unsupported() -> Never` enters module-function analysis | Remove the declaration; recognize the reserved call form before ordinary lookup |
| `SemanticRoots.unsupported` roots a surface singleton | Remove the root and all decline comparisons against it |
| Native numeric primitives return the singleton to decline | Return the same private candidate outcome as source `unsupported()` |
| `JumpIfUnsupported` compares a returned `Value` | Branch on the private probe outcome without a Telos value |
| `RaiseUnsupported` raises Rust `UnsupportedOperation` | Raise the Universe-owned `Unsupported::Operands` error |
| The old `diagnostic.unsupported` singleton is importable | Remove that route and migrate its users to the reserved call or structured error type |
| Bodyless `intrinsic` status can be mistaken for authority | Keep unknown intrinsic declarations incomplete without exact registered authority |

The minimum discriminating proof for implementation must cover all rows below:

| Proof | Required observation |
|---|---|
| Reserved name and bottom typing | Each exact zero-argument call resolves as an intrinsic before bindings, has type `Never`, has no normal successor, and has no callable identity; value use, shadowing, imports, and wrong arity fail |
| Catchable errors versus fatal fault | Ordinary `unsupported()` raises catchable `Unsupported::Member`; `unimplemented()` raises catchable `Unimplemented`; `unreachable()` crosses nested native drives as a fatal outcome, stops root scheduling/reactor work, reports to the host, and terminalizes the VM |
| Bilateral fallback | A declining direct candidate allows the reflected candidate; explicit operator send does not; a selected arm does not fall back to a less-specific arm; exhaustion raises `Unsupported::Operands` |
| Nested and escaped closure | A nested closure declines the active probe; an escaped closure after the probe/home frame ends raises `Unsupported::Member` and never raises `DeadFrameError` |
| Native and fiber isolation | Native refusal uses the same private channel; a child fiber cannot decline its parent's probe; no surface sentinel is returned |
| Collection and artifact boundary | Allocation/GC during error construction is safe; source-free executable behavior matches source; ABI V2/V3 images fail closed for execution under V4; no decline value, root, constant, or module route is serialized |
| Completeness authority | The reserved forms are recognized from the closed intrinsic registry; an unrelated bodyless `intrinsic fn` remains incomplete without exact callable authority |
