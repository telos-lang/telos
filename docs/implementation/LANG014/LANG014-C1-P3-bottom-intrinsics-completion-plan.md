# LANG014.C1.P3 — Bottom Intrinsics and Semantic Bilateral Dispatch
## Detailed Completion Implementation Plan

- **Repository:** `telos-lang/telos`
- **Worktree:** `/Users/altunhasanli/telos-lang/.worktrees/next`
- **Branch:** `next`
- **Audited remote base:** `63b3bb82ffece361e876fd95e715e17118ad0653` (`lang014: add unsupported intrinsic groundwork`)
- **Remote state at audit:** `next` == `63b3bb82f`
- **Primary slice:** `unsupported()`, `unimplemented()`, `unreachable()`, semantic bilateral dispatch planning, private operator decline, structured errors, fatal drive semantics, portable executable support
**Plan style:** architecture- and guidance-bearing; the implementer is expected to autonomously inspect local details, select exact helper boundaries, and keep the implementation coherent across semantic analysis, compiler lowering, VM control, native primitives, Universe, and executable artifacts.

---

# 1. Mission

Complete LANG014.C1.P3 as one coherent semantic/runtime feature. The implementation must not merely make `unsupported()` executable. It must finish the architecture in which:

1. `unimplemented()`, `unsupported()`, and `unreachable()` are compiler/runtime intrinsics with static type `Never`, not ordinary global functions.
2. `unsupported()` has two runtime meanings:
   - ordinary member execution → raise `Unsupported::Member`;
   - execution inside the *owning bilateral candidate probe* → privately decline that candidate.
3. Candidate decline is VM-private control state, never a Telos `Value`, never `Never`, never a catchable `Error`, and never a serialized sentinel.
4. Bilateral operator dispatch is **semantically planned**:
   - semantic analysis owns candidate existence/admission/refutation, direct/reflected ordering policy, result contracts, and residual runtime requirements;
   - lowering consumes the published plan and does not rediscover operator semantics from AST/type heuristics;
   - the VM performs only the runtime choices left unresolved by the semantic plan.
5. `unimplemented()` always raises catchable structured `Unimplemented`, even if reached inside an operator candidate.
6. `unreachable()` is a non-catchable fatal VM fault. It never declines, never raises a surface `Error`, and terminalizes guest execution according to the P3 fatal policy.
7. source execution and source-free V4 executable artifact execution are behaviorally equivalent.

This slice is not complete until semantic ownership, runtime control, native participation, error construction, fatal propagation, artifact encoding/validation, and focused regressions are all integrated.

---

# 2. Non-negotiable semantic invariants

Treat the following as implementation invariants. If the live code suggests an easier implementation that violates one of these, stop and change the implementation, not the invariant.

## 2.1 Bottom intrinsic identity

- `unimplemented()`, `unsupported()`, and `unreachable()` are compiler-owned intrinsic call forms.
- Their exact bare names are reserved.
- They are not ordinary callables and produce no ordinary `CallableId`, binding identity, route identity, or function value.
- Explicit sends such as `x.unsupported()` are ordinary sends.
- All three have static type `Never` and terminate the current source-level continuation.
- `unimplemented()` and `unsupported()` require sufficient lexical member context for structured diagnostics.
- `unreachable()` requires no member context.

## 2.2 Distinct abnormal outcomes

Never collapse these:

```text
normal return(Value)

candidate decline
    VM-private control
    consumed only by the matching bilateral probe

guest Error
    catchable through ordinary Telos error handling

fatal VM fault
    not a Telos Error
    not catchable
    terminalizes guest execution
```

`Never` is only the static type of the source expression. It is not the runtime decline representation.

## 2.3 Bilateral dispatch ownership

The semantic layer is authoritative for:

- the operator identity;
- the direct and reflected orientation definitions;
- whether an orientation is statically refuted;
- whether it is statically admitted or retains runtime admission;
- the candidate ordering/preference policy;
- the result contract for each orientation;
- whether runtime result checking remains necessary;
- whether private decline remains possible;
- the semantic dependencies under which the plan is valid.

The compiler may choose an efficient instruction sequence for a published plan. It may not independently reconstruct candidate semantics from operator strings, ad hoc type comparisons, AST rediscovery, or runtime-only preference logic.

## 2.4 Decline belongs to an orientation

When ordinary route selection selects one arm inside the direct or reflected orientation, and that arm executes `unsupported()`, the entire orientation declines.

Do **not** retry a less-specific overload in the same orientation.

## 2.5 Entry failure versus candidate body decline

A bilateral candidate can fail before body execution because runtime admission/entry checking rejects the actual operand. That is a candidate refusal.

A candidate can also successfully enter and later execute `unsupported()`. That is a body decline.

These are semantically related but mechanically distinct. Probe-erasure reasoning must account for both.

## 2.6 Explicit send is not bilateral

```telos
left + right
```

is a bilateral operator site.

```telos
left.+(right)
right.+(from: left)
```

are ordinary sends. An `unsupported()` in those explicit sends raises `Unsupported::Member`; it must not trigger reflected fallback.

## 2.7 Observable effects are preserved

Static knowledge that a candidate will eventually decline does **not** permit skipping an entered candidate.

For example:

```telos
+(_ other: Number) -> Number {
  audit(other)
  unsupported()
}
```

must still execute `audit(other)` before trying the reflected orientation.

Static refutation may eliminate a candidate only when semantic analysis proves the candidate is not an executable possibility for the site.

---

# 3. Audited implementation baseline

The following is established at commit `63b3bb82f`. Re-check the local worktree before editing because the handoff reports concurrent P2/P11/P13 edits and untracked P3 documents.

## 3.1 Implemented semantic groundwork

### `telos-semantic/src/bottom_intrinsic.rs`

A closed compiler-owned registry exists:

```rust
pub enum BottomIntrinsic {
    Unimplemented,
    Unsupported,
    Unreachable,
}
```

It provides exact-name resolution and zero-arity checking. Preserve this as the single spelling registry.

### `telos-semantic/src/checker/expression.rs` around the audited `synthesize_unqualified_call`

Only `unsupported()` is currently special-cased. The implementation:

- recognizes the exact bare spelling;
- rejects nonzero ordinary argument packs;
- terminates normal flow;
- publishes `Never`;
- sets `TypedExpression.bottom_intrinsic = Some(BottomIntrinsic::Unsupported)`;
- does so before ordinary local callable lookup.

The path is incomplete for the other two intrinsics and incomplete as a language-wide reservation mechanism.

### `telos-semantic/src/checker/context.rs`

`publish_expression_analysis` copies `typed.bottom_intrinsic` into the published `ExpressionAnalysis`.

### `telos-core/src/modules/semantic_lowering.rs`

`ModuleLoweringSemantics` contains:

```rust
pub bottom_intrinsics:
    BTreeMap<SourceRange, telos_semantic::bottom_intrinsic::BottomIntrinsic>,
```

This is the current semantic-to-lowering projection seam.

### `telos-core/src/compiler/lib/expr.rs` around the audited bottom-intrinsic branch

Executable lowering deliberately fails closed:

```rust
if self.lowering()
    .and_then(|lowering| lowering.bottom_intrinsics.get(&call.range))
    .is_some()
{
    return Err(CompilerError::Message(
        "bottom intrinsic executable lowering is not yet available".into()
    ));
}
```

Do not remove this until the executable semantics it guards are present.

## 3.2 Existing bilateral compiler behavior

### `telos-semantic/src/checker/expression.rs` around the audited binary synthesis

The checker currently:

- resolves a direct candidate;
- optionally resolves a reflected candidate;
- calls `should_use_reflected_binary_target(...)`;
- can immediately type-check one reflected target;
- otherwise type-checks the direct target.

It publishes no complete bilateral execution plan.

### `telos-core/src/compiler/lib/expr.rs` around `compile_bilateral_binary`

The compiler currently owns substantial bilateral semantics itself:

- `bilateral_operator_spec(op)`;
- construction of direct and reflected selector strings;
- `BilateralPreferReflected`;
- direct-first and reflected-first branches;
- `TryInvokeExact`;
- `JumpIfUnsupported`;
- fallback sequencing;
- final `RaiseUnsupported`.

This is the central architecture that must change. Do not simply add intrinsic execution to this existing compiler-owned planner.

## 3.3 Existing bytecode and artifact ABI

### `telos-core/src/bytecode.rs`

The old bilateral instructions are still defined as value/sentinel-oriented operations:

- `BilateralPreferReflected`
- `TryInvokeExact`
- `JumpIfUnsupported`
- `ValidateOrdering`
- `RaiseUnsupported`

`JumpIfUnsupported` is documented as inspecting the canonical unsupported singleton.

### `telos-core/src/vm/dispatch.rs`

The implementation still does:

```rust
let value = self.pop()?;
let unsupported = self.require_semantic_roots()?.unsupported;
if value.same_as(&unsupported) {
    self.apply_jump_offset(offset);
} else {
    self.stack.push(value);
}
```

This must disappear from executable semantics.

### `telos-compiler-artifact/src/executable/instruction.rs`

Portable opcode tags at the audited commit include:

```text
73 BilateralPreferReflected
74 TryInvokeExact
75 JumpIfUnsupported
76 ValidateOrdering
77 Same
78 RaiseUnsupported
```

These are V3-era semantics. The V4 design must make their meaning unambiguous. Do not silently give an existing V3 instruction a new private-control meaning while continuing to load V3 executable images.

### `telos-compiler-artifact/src/executable/mod.rs`

The current highest versions are:

```rust
EXECUTABLE_SCHEMA_V3
PORTABLE_BYTECODE_ABI_V3
```

### `telos-compiler-artifact/src/executable/image.rs`

The compatibility validator explicitly recognizes only V1/V2/V3 combinations. V4 requires an explicit compatibility addition.

## 3.4 Existing control scaffolding

### `telos-core/src/vm/control.rs`

The runtime now contains:

```rust
Transfer::OperatorDecline { target: ControlId }
```

and:

```rust
ControlPhase::BilateralProbe { decline_ip: usize }
```

The transfer traces no heap values.

This is a good foundation, but ownership and execution are not wired.

### Existing frame identity

The live VM already uses generation-safe frame identity. `heap/trace.rs` documents that `home_frame_token` is an index plus a generation counter and is not a GC edge.

Use the existing frame-token model for invocation lifetime safety. Do not invent a raw frame-index identity.

## 3.5 Existing closure intrinsic context

### `telos-core/src/heap/closure.rs`

Closures now contain:

```rust
pub(crate) needs_intrinsic_context: bool,
pub(crate) intrinsic_context: Option<(Value, Symbol)>,
```

The intent is lexical retention of receiver and selector for nested intrinsic execution.

### `telos-core/src/heap/trace.rs`

Closure tracing retains the receiver stored in `intrinsic_context`.

This is useful but insufficient by itself for probe ownership. The implementation still needs a generation-safe link to the lexical member invocation when a closure is allowed to non-locally decline that member's active candidate.

Do **not** store `ControlId` in the closure.

## 3.6 Structured error groundwork

### `telos-core/src/vm/adt.rs`

`unsupported_member_error(...)` exists. It:

- resolves canonical `Unsupported::Member` by semantic variant identity;
- reifies the receiver runtime type;
- constructs a selector value;
- constructs the structured variant;
- builds a `RuntimeError::Raise`.

`unsupported_variant(member: bool)` resolves `Member` or `Operands` through canonical `VariantId`.

The helper is not yet connected to intrinsic execution and should be audited for GC safety and guest re-entry during message rendering.

## 3.7 Old singleton model still exists

### `packages/universe/src/unsupported.telos`

The new structured `Unsupported` sum exists, but the same module still exports:

```telos
export intrinsic unsupported() -> Never
```

### `packages/universe/src/diagnostic/unsupported.telos`

The old singleton class and exported global still exist.

### `packages/universe/src/diagnostic/unimplemented.telos`

`Unimplemented` is still a singleton-style class.

### `telos-core/src/vm/mod.rs`

`SemanticRoots` still contains:

```rust
pub unsupported: Value,
pub ellipsis: Value,
pub ordering_class: ClassId,
```

### `telos-core/src/vm/bootstrap.rs`

Bootstrap still looks up `diagnostic.unsupported.unsupported` and installs it as `SemanticRoots.unsupported`.

### `telos-core/src/vm/gc.rs`

GC still roots `semantic_roots.unsupported`.

### Native primitives

`telos-core/src/primitive/int.rs` and `telos-core/src/primitive/number.rs` still return:

```rust
Ok(vm.require_semantic_roots()?.unsupported)
```

for candidate refusal in several native operator primitives.

All of these old-sentinel paths must be migrated together.

## 3.8 Current VM drive API

### `telos-core/src/vm/dispatch.rs`

Current signatures are:

```rust
pub fn run(&mut self) -> PhResult<Value>
pub(crate) fn run_until(&mut self, base_frames: usize) -> PhResult<Value>
```

The top-level and re-entrant driver currently have no distinct fatal channel.

The handoff reports eight `run_until` call sites. Recount them in the live tree before changing the API.

---

# 4. Architectural decisions to record before implementation

Record these in the P3 checkpoint/spec/plan before wiring runtime behavior. If local documents already contain conflicting text, reconcile them explicitly.

## D1 — Probe authority: candidate-frame-owned

**Decision:** accept candidate-frame-owned probe authority.

An `unsupported()` may privately decline a candidate only when the executing intrinsic site belongs to the member invocation that owns the live bilateral probe, or to a lexically nested closure that still refers to that exact live member invocation.

A pure "current fiber has an active probe" rule is forbidden.

### Required consequences

- ordinary helper calls made from a candidate do **not** inherit decline authority;
- nested lexical closures may decline their owning member candidate while its invocation is live;
- escaped closures do not retain decline authority after the home invocation ends;
- a closure running on another fiber never sees the original fiber's probe;
- nested probes target the correct owning candidate, not simply the topmost probe;
- frame-token generation protects against frame-slot reuse/ABA.

## D2 — Probe erasure: architect for proof, implement conservatively first

**Decision:** semantic metadata supports `ProvenNever` versus `MayDecline`, but the first correct runtime slice may conservatively establish a probe for every entered bilateral candidate.

Allow later lowering to erase the probe only when semantic evidence proves:

1. candidate admission does not need probe-specific entry-decline behavior; and
2. the selected candidate cannot privately decline.

Unknown evidence is `MayDecline`.

Do not use simple syntactic absence of `unsupported()` as a sound `ProvenNever` proof.

## D3 — Semantic bilateral planning remains inside P3

Do not split the semantic planner into an optional later feature. It is required to satisfy the architecture.

Treat it as a separately reviewable work package inside P3.

## D4 — Plan validity is part of correctness

A semantic bilateral plan must be invalidated when any semantic dependency that justified candidate admission/refutation/order/result changes.

At minimum consider dependencies on:

- operand semantic types;
- subtype/disjointness facts;
- receiver dispatch surface;
- route-set arms;
- inheritance/override closure assumptions;
- conditional route evidence;
- generic constraints;
- native semantic metadata;
- operator registry semantics;
- result-contract evidence;
- decline-effect evidence if used for probe erasure.

A stale proof that eliminates a candidate is a correctness bug, not a cache miss.

## D5 — Decline is an independent control effect

Do not infer private decline from `Never`.

A candidate can be `Never` because it:

- declines;
- raises `Unimplemented`;
- raises another guest error;
- fatally executes `unreachable()`;
- diverges.

Track private-decline capability separately from result type and ordinary raise behavior.

## D6 — Native refusal is value-free

Native operator primitives that refuse an operand pair return a private native outcome such as `Declined`, not a Telos `Value`.

The VM invocation boundary converts that native outcome into the matching active candidate decline.

A native decline outside a valid candidate context must surface as ordinary `Unsupported::Member` using canonical context; it must not leak as a private marker.

## D7 — Fatal `unreachable()` terminalizes guest execution

For this P3 slice:

- `unreachable()` is not a Telos `Error`;
- guest `on(_)` handlers do not catch it;
- guest `ensure` cleanup does not run in response to it;
- reflected fallback does not occur;
- scheduler/reactor guest work stops;
- the VM enters a terminal fatal state;
- subsequent public and re-entrant guest drives reject execution immediately.

Host-owned destruction/diagnostic cleanup is outside guest semantics and may still occur.

## D8 — V4 is the first executable ABI for private decline

Add `EXECUTABLE_SCHEMA_V4` and `PORTABLE_BYTECODE_ABI_V4`.

V2/V3 executable loading must fail closed for the new semantics. Legacy decode may remain for inspection, but do not translate old sentinel-based bilateral execution into V4 at load time.

## D9 — Static refutation may erase; eventual decline may not

If semantics proves an orientation cannot be entered, lowering may omit it.

If semantics merely proves that an entered candidate eventually declines, lowering must still execute it unless a separate effects proof establishes that eliminating it is observationally valid. P3 should not add such an optimization.

## D10 — `<=>` uses `from:` without result reversal

Resolved by the user on 2026-11-11 and ratified as BW-175: direct comparison
sends `<=>` to the left operand; the reflected candidate sends `<=> (from:)` to
the right operand with the left operand as `from`. Both candidates answer for
the whole site, so the result is not reversed. `compare(_)` has no alias.

The semantic registry already follows this rule. WP8 must migrate the remaining
compiler, VM, primitive, and Universe comparison paths from their historical
`compare(_)` behavior. Do not retain `ReverseOrdering` for this operator.

---

# 5. Recommended semantic bilateral-plan model

Do not copy this structure mechanically if existing semantic product conventions suggest a better local shape. Preserve the distinctions.

## 5.1 Core product

Conceptually:

```rust
pub struct BilateralDispatchPlan {
    pub site: ExpressionId,
    pub operator: BilateralOperatorIdentity,

    pub left_type: TypeId,
    pub right_type: TypeId,
    pub result: BilateralResultContract,

    pub preference: CandidatePreference,

    pub direct: OrientationPlan,
    pub reflected: OrientationPlan,

    pub exhaustion: ExhaustionPlan,
    pub validity: PlanValidity,
}
```

The key property is that one semantic product contains the entire operator-site execution contract.

## 5.2 Orientation state

Prefer three semantic states:

```rust
pub enum OrientationPlan {
    Refuted {
        proof: RefutationEvidence,
    },

    Admitted {
        candidate: CandidateBinding,
        entry: EntryEvidence,
        result: ResultEvidence,
        decline: DeclineEvidence,
    },

    Residual {
        selector: Selector,
        admission: RuntimeAdmissionReason,
        binding: CandidateBinding,
        result: ResultEvidence,
        decline: DeclineEvidence,
    },
}
```

### `Refuted`

Means semantic analysis proves this orientation cannot be a legal executable candidate for any runtime value admitted by the site's static contract.

Only this state permits unconditional candidate elimination.

### `Admitted`

Means semantic analysis proves the candidate domain admits the site, but runtime implementation selection may still be virtual/late-bound if the receiver class is not exact.

Do not equate "admitted" with "exact implementation bound".

### `Residual`

Means runtime information is required for admission or route selection.

Do not convert "not proven" into `Refuted`.

## 5.3 Candidate binding

Keep admission separate from binding:

```rust
pub enum CandidateBinding {
    Exact(CallableId),

    Virtual {
        dispatch_recipe: ...,
    },

    Runtime {
        selector: Selector,
        reason: RuntimeLookupReason,
    },
}
```

Use existing dispatch/call-environment recipe machinery where possible instead of creating a parallel dispatch engine.

## 5.4 Entry evidence

Conceptually:

```rust
pub enum EntryEvidence {
    Proven,
    RuntimeGuard(...),
}
```

A runtime entry failure at a bilateral candidate boundary declines the orientation instead of producing an ordinary argument/type failure solely to participate in bilateral dispatch.

Access errors are not entry decline.

## 5.5 Result evidence

Conceptually:

```rust
pub enum ResultEvidence {
    StaticallyProven(TypeId),

    RuntimeChecked {
        expected: TypeId,
        site: ExpressionId,
    },

    Diverges,
}
```

A reflected candidate reached through dynamic/residual dispatch must not bypass the site's checked result type.

## 5.6 Decline evidence

At minimum:

```rust
pub enum DeclineEvidence {
    ProvenNever,
    MayDecline,
}
```

Internally, keep enough reason information during analysis/testing to distinguish:

- possible entry decline;
- possible body decline.

Unknown native/source behavior is `MayDecline`.

## 5.7 Candidate preference

Do not assume every site can be reduced to a compile-time boolean:

```rust
pub enum CandidatePreference {
    DirectFirst,
    ReflectedFirst,
    Runtime(...),
}
```

Use the operator registry or canonical semantic operator metadata as the authority. Lowering must not hard-code selector-name heuristics.

## 5.8 Result transformation

Current reflected operators answer for the whole binary site and preserve the
candidate result. The plan uses `Identity`; do not add a reversal for `<=>`:

```rust
pub enum BilateralResultTransform {
    Identity,
}
```

## 5.9 Refutation evidence

Do not require the compiler to understand proof details, but semantic analysis should know why a candidate is impossible.

Sound categories can include:

- exact/closed receiver has no applicable route;
- a closed route domain is disjoint from actual operand type;
- sealed hierarchy exhaustively refuted;
- canonical subtype/disjointness proof;
- generic/constraint contradiction;
- closed primitive surface proof.

Do not refute from:
- missing lookup on an open hierarchy;
- an unresolved type parameter beyond its proven bound;
- `Dynamic`;
- absence of a currently materialized subclass method where subclass extension remains legal;
- heuristic string/type-name comparisons.

---

# 6. Work package execution plan

The packages below are ordered to minimize semantic rework. An advanced implementer may overlap mechanically independent work, but do not cross a dependency boundary in a way that forces downstream code to encode an unresolved semantic decision.

---

# WP0 — Reconcile live state and ratify decisions

## Goal

Establish the exact local baseline and make the P3 contract authoritative before further implementation.

## Actions

1. In `/Users/altunhasanli/telos-lang/.worktrees/next`, inspect:
   - `git status --short`;
   - `git diff --stat`;
   - `git diff` for shared P2/P11/P13 files;
   - untracked P3 spec/plan files;
   - `git rev-parse HEAD`;
   - `git rev-parse origin/next`.

2. Confirm whether local HEAD is still `63b3bb82f`. If not:
   - do not reset;
   - audit intervening commits;
   - update source anchors in the plan/checkpoint.

3. Read:
   - the original architecture attachment;
   - `docs/spec/lang/intrinsics/README.md`;
   - the P3 implementation plan;
   - `docs/implementation/LANG014/CHECKPOINT.md`;
   - current dispatch, operator, error, artifact, and VM execution specs referenced by the P3 docs.

4. Record D1–D10 above in the checkpoint/spec as applicable.

5. Amend the P3 implementation record so semantic bilateral planning is an explicit required task.

6. Preserve concurrent changes. Stage only owned paths; do not use broad `git add .`, `git reset`, stash, or formatter sweeps.

## Exit condition

No unresolved architectural ambiguity remains that would affect:
- probe ownership;
- semantic-plan ownership;
- fatal propagation;
- V4 compatibility;
- `<=>` semantics for this slice.

---

# WP1 — Complete intrinsic recognition, reservation, typing, and flow

## Primary files

- `telos-semantic/src/bottom_intrinsic.rs`
- `telos-semantic/src/checker/expression.rs`
- `telos-semantic/src/checker/context.rs`
- `telos-semantic/src/checker/analysis.rs`
- `telos-semantic/src/checker/typed_expr.rs`
- declaration/binding/import checking files discovered from live name-resolution paths
- static evaluation code, including `telos-semantic/src/static_eval/machine.rs` or the live equivalent

## Required behavior

### 1. Generalize the existing `unsupported()` branch

Use the `BottomIntrinsic` registry for all three exact bare calls.

Do not duplicate spelling switches across checker paths.

### 2. Enforce canonical zero-argument forms

Reject:
- positional args;
- labeled args;
- pack expansions;
- trailing closure arguments;
- other call-shape extensions.

Analyze invalid argument expressions for diagnostics/recovery as appropriate, but do not produce valid executable intrinsic evidence from an invalid call.

### 3. Reserve the names

Reject attempts to introduce bindings/callables/import aliases that shadow or redefine:

```text
unimplemented
unsupported
unreachable
```

Audit:
- local `let`;
- parameters;
- member/function declarations;
- module functions;
- imported names/aliases;
- callable family/value references.

Do not accidentally reserve member selectors. `receiver.unsupported()` remains ordinary.

### 4. Reject first-class use

Examples that must fail:

```telos
let f = unsupported
let f = &unsupported
```

and any equivalent ordinary callable-reference form.

### 5. Publish no ordinary identity

For a valid intrinsic call:
- `bottom_intrinsic = Some(...)`;
- type knowledge = `Never`;
- no callable identity;
- no route identity;
- no ordinary binding identity representing a global function.

Add debug assertions if needed to protect publication coherence.

### 6. Model control-flow termination precisely

All three terminate the normal continuation and participate in:
- definite return;
- branch joins;
- assignment flow;
- match typing;
- reachability;
- body completion.

Do not overstate a precise ordinary "throw" effect for `unsupported()`/`unreachable()` if `record_throw_exit_and_terminate()` currently means more than abnormal no-successor flow.

If the checker effect infrastructure cannot represent the distinction yet, introduce the narrowest bottom-intrinsic-specific control classification needed to prevent semantic conflation.

### 7. Member-context rules

- `unimplemented()` requires lexical member context.
- ordinary `unsupported()` requires lexical member context.
- nested closures inherit lexical context.
- `unreachable()` does not require member context.

Be explicit about top-level/module-function behavior. Do not invent a fake receiver solely to make `Unsupported::Member` constructible.

### 8. Static evaluation

If static execution reaches one of the intrinsics:
- terminate static evaluation with a structured static-eval diagnostic;
- do not run VM effects or construct runtime error objects;
- do not reject merely because an intrinsic exists in an unreachable branch.

## Focused semantic tests

Create/extend a dedicated bottom-intrinsics test module covering:

- all three valid bare zero-arg calls;
- `Never` typing;
- no-successor flow;
- branch/join typing;
- wrong arity;
- trailing closure;
- first-class use;
- local shadowing;
- parameter shadowing;
- module/import alias shadowing;
- explicit send remains ordinary;
- legal nested closure context;
- illegal context without member metadata;
- static evaluator reaches intrinsic;
- static evaluator does not reach dead intrinsic branch;
- absence of callable/binding/route identities.

## Gate

```bash
RUSTFLAGS='' cargo test -p telos-semantic --test semantic \
  capabilities::bottom_intrinsics
```

Verify the filter selects at least one test.

---

# WP2 — Migrate Universe error identities and retire sentinel declarations

## Primary files

- `packages/universe/src/unsupported.telos`
- `packages/universe/src/diagnostic/unimplemented.telos`
- `packages/universe/src/diagnostic/unsupported.telos`
- diagnostic module export/expose file discovered in the live tree
- all Universe importers of the old singleton paths
- core-surface identity metadata if required

## Target source model

Keep structured `Unsupported`:

```telos
data Unsupported {
  Member(
    receiver: TypeDescriptor,
    selector: Selector,
  )

  Operands(
    operator: Selector,
    left: TypeDescriptor,
    right: TypeDescriptor,
  )
}

impl Error for Unsupported { ... }
```

Replace singleton `Unimplemented` with:

```telos
data Unimplemented(
  holder: TypeDescriptor,
  selector: Selector,
)

impl Error for Unimplemented {
  message -> String {
    "\(holder).\(selector) is not implemented"
  }
}
```

## Required migration

1. Remove `export intrinsic unsupported() -> Never` from Universe source. The compiler owns the intrinsic.
2. Remove the old diagnostic `Unsupported` singleton module and exported `unsupported` global.
3. Remove old singleton-style `Unimplemented.call()/instance` behavior.
4. Update importers.
5. Preserve unrelated bodyless intrinsic completeness rules.
6. Ensure canonical declaration/variant identities remain available through the existing semantic/runtime metadata path.

## Important sequencing rule

Do not delete `SemanticRoots.unsupported` from Rust until every native/VM sentinel consumer has been migrated in WP5.

It is acceptable for WP2 source declarations and WP5 runtime-root removal to land in one cohesive commit if the Universe cannot bootstrap in an intermediate state.

## Tests

- no public `unsupported` singleton/global route;
- no first-class Universe callable backing the intrinsic;
- structured `Unimplemented` declaration identity;
- structured `Unsupported::Member` and `Unsupported::Operands`;
- unrelated intrinsic declarations remain governed by ordinary completeness rules.

---

# WP3 — Implement authoritative semantic bilateral planning

## Goal

Move semantic ownership of bilateral dispatch out of `compile_bilateral_binary`.

This is the architecture-critical package.

## Primary files

Likely:
- `telos-semantic/src/checker/expression.rs`
- a new focused semantic module for bilateral/operator planning rather than allowing `expression.rs` to absorb the entire feature
- dispatch/route-set analysis modules
- operator registry/canonical operator metadata
- `telos-semantic/src/checker/analysis.rs`
- `telos-semantic/src/checker/typed_expr.rs`
- semantic snapshot/product publication
- `telos-semantic/src/db/fingerprint.rs`
- semantic artifact/export projection
- `telos-core/src/modules/semantic_lowering.rs`

Use existing product/publication conventions instead of creating an isolated side database.

## Step 1 — Identify the canonical operator registry

Audit the current definitions used by:
- checker reflected selector selection;
- compiler `bilateral_operator_spec`;
- runtime comparison reversal;
- semantic route resolution.

Consolidate semantic operator facts so one authority supplies:
- direct selector;
- reflected selector or same-selector rule;
- preference semantics;
- result transformation;
- whether the operator is bilateral.

Do not leave lowering with selector-name string rules.

## Step 2 — Build a complete plan per bilateral expression

For every bilateral AST expression:
- evaluate/synthesize left and right exactly once at semantic level;
- obtain static type knowledge;
- analyze direct orientation;
- analyze reflected orientation;
- classify each as `Refuted`, `Admitted`, or `Residual`;
- establish preference;
- establish result contract;
- establish required runtime admission/result checks;
- attach conservative decline evidence;
- publish the entire plan.

## Step 3 — Refutation must be proof-bearing

Never treat "lookup did not produce a static target" as equivalent to `Refuted`.

Create or reuse semantic evidence sufficient to justify:
- exact closed receiver miss;
- closed route-domain disjointness;
- sealed hierarchy exhaustion;
- bound/constraint contradiction;
- closed primitive surface refutation.

Open-hierarchy and `Dynamic` cases remain residual unless another proof closes them.

## Step 4 — Preserve virtual binding

A statically admitted candidate may still dispatch to a subclass override.

Do not freeze an exact `CallableId` merely because the site is type-correct.

Use existing call/dispatch environment recipes when the runtime is supposed to retain normal virtual selection.

## Step 5 — Result contracts

The expression has one checked static result type.

For each executable orientation, record either:
- result statically proven compatible;
- runtime result check required;
- no normal result.

A dynamically reached reflected candidate must retain result validation.

## Step 6 — Decline summaries

Initially be conservative.

Rules:
- any unresolved source/native candidate: `MayDecline`;
- any native candidate with no canonical no-decline metadata: `MayDecline`;
- any runtime admission guard can cause candidate refusal;
- nested lexical closure paths must be considered;
- `unimplemented()` and `unreachable()` are not decline;
- an ordinary helper that raises `Unsupported::Member` is not candidate decline.

Do not delay correctness waiting for an advanced interprocedural effect system.

## Step 7 — Publication and lowering projection

Publish the semantic plan in the canonical expression product/snapshot.

Project it to `ModuleLoweringSemantics` using a stable site key consistent with other compiler-consumed semantic products.

The lowering projection should contain enough data that `compile_bilateral_binary` no longer needs to:
- form semantic selectors from operator strings;
- rediscover candidate viability;
- repeat type/subtype selection logic;
- decide reflected/direct preference from scratch.

## Step 8 — Fingerprint/invalidation

Include all semantic dependencies that can invalidate a proof.

Coordinate with P2/P13 edits in:
- `db/*`;
- artifact/export code;
- semantic shard products.

Do not enable static candidate elimination until invalidation is complete.

## Semantic tests

At minimum create fixtures for:

### Reflected-only proof

A fixture equivalent to:

```telos
5 * vector
```

where the fixture explicitly guarantees:
- direct orientation is provably impossible;
- reflected orientation is admitted.

Assert the plan, not merely the final expression type.

### Dynamic residual

```telos
a: Dynamic
b: Dynamic
a + b
```

Both orientations remain residual/runtime.

### Open hierarchy

A root class lacking an operator must not be marked `Refuted` if subclasses may legally supply it.

### Exact closed miss

An exact/closed type with no eligible route may be `Refuted`.

### Explicit send

```telos
a.+(b)
```

produces no bilateral plan.

### Ordering

Direct-first, reflected-first, and runtime-preference cases preserve registry rules.

### Decline

A source candidate with reachable lexical `unsupported()` is `MayDecline`.

### Result contract

A residual reflected candidate records a runtime result check where required.

## Exit condition

A compiler test harness can obtain one complete semantic bilateral plan for every bilateral site without independently reconstructing semantic candidate rules.

---

# WP4 — Implement candidate-owned probe authority and decline unwinding

## Goal

Make private decline a correct VM control transfer before using it in general compiler lowering.

## Primary files

- `telos-core/src/vm/control.rs`
- `telos-core/src/vm/dispatch.rs`
- frame/block/non-local-return helpers
- `telos-core/src/heap/closure.rs`
- closure construction/materialization code
- fiber control stack code
- `telos-core/src/heap/trace.rs`

## Core design

A bilateral probe must identify:
- its own `ControlId`;
- the exact candidate invocation (`FrameToken` or native activation identity);
- owning fiber;
- decline continuation/destination;
- stack/control bases needed for unwind.

The closure must **not** retain `ControlId`.

Instead, a nested closure retains enough lexical member context to identify its home member invocation. Use the existing generation-safe frame-token mechanism.

## Source member invocation

When a candidate is entered:
1. establish the candidate invocation frame;
2. establish a bilateral probe owned by that exact frame token;
3. run entry/body under the probe;
4. normalize candidate completion.

When `unsupported()` executes:
1. locate lexical intrinsic member context;
2. determine the exact live home invocation;
3. find a live probe in the current fiber owned by that invocation;
4. if found, create `Transfer::OperatorDecline { target }`;
5. otherwise construct/raise ordinary `Unsupported::Member`.

Do not use "topmost active probe" as authority.

## Nested lexical closures

A closure created in a member that needs intrinsic context must retain:
- receiver;
- selector;
- exact home invocation identity needed to validate liveness.

Audit whether the current `intrinsic_context: Option<(Value, Symbol)>` needs to become a richer struct.

If so, keep runtime-only invocation identity out of portable constants/template capture. A closure instantiated at runtime may receive a frame token even though a portable closure template cannot serialize it.

## Escaped closure

If the home invocation no longer exists:
- do not create a private decline transfer;
- raise `Unsupported::Member` using retained lexical receiver/selector.

## Cross-fiber closure

If the closure executes on another fiber:
- its home probe is not valid in that fiber;
- surface as ordinary refusal;
- do not mutate another fiber's control stack.

## Nested probes

Use exact ownership matching. A decline from an outer lexical member after an inner operator completes must target the outer candidate, not a stale or nearest unrelated probe.

## `ensure`/cleanup behavior

Route `OperatorDecline` through the same shared unwind reducer as other non-local control where possible.

Required precedence:

```text
pending decline + cleanup returns normally
    => continue decline

pending decline + cleanup raises guest Error
    => guest Error replaces decline

pending decline + cleanup fatal
    => fatal replaces everything
```

Ordinary `on(_)` handlers pass decline without matching it.

Only the matching probe consumes it.

## Entry-check decline

Runtime admission failure inside a bilateral candidate attempt is a refusal of the orientation.

Do not construct an ordinary `TypeError` merely to participate in bilateral fallback.

However:
- access denial is not a refusal;
- selected-candidate ordinary errors are not refusal;
- route ambiguity is not automatically refusal unless the language spec explicitly classifies it as such.

## Orphan protection

A private decline must never escape into:
- a Telos stack slot;
- a native primitive return `Value`;
- a scheduler result;
- a public VM API.

If a decline cannot reach its valid target, convert it to ordinary `Unsupported::Member` using the original lexical context.

## Focused reducer tests before compiler integration

Test the control machinery directly:

1. matching probe consumes decline;
2. unrelated probe does not;
3. ordinary error handler passes decline;
4. `ensure` executes;
5. cleanup error supersedes decline;
6. nested probes target correctly;
7. nested lexical closure declines owner;
8. ordinary helper under active probe raises `Unsupported::Member`;
9. escaped closure cannot decline;
10. frame-slot reuse cannot resurrect authority;
11. cross-fiber execution cannot decline foreign probe.

## Exit condition

The VM control reducer can implement all required decline lifecycle behavior independent of the existing bilateral bytecode.

---

# WP5 — Replace native sentinel refusal and retire `SemanticRoots.unsupported`

## Goal

Make native and source candidate refusal use the same private control channel.

## Primary files

- native primitive ABI/type definitions
- `telos-core/src/primitive/int.rs`
- `telos-core/src/primitive/number.rs`
- any other sentinel-return sites found by live `rg`
- native invocation path in `vm/dispatch.rs` / method call helpers
- `telos-core/src/vm/mod.rs`
- `telos-core/src/vm/bootstrap.rs`
- `telos-core/src/vm/gc.rs`

## Native ABI

Introduce a value-free native outcome using existing ABI conventions.

Conceptually:

```rust
enum NativeCallOutcome {
    Returned(Value),
    Declined,
}
```

If changing every primitive signature is too disruptive, identify the narrowest canonical primitive-return abstraction that can represent this without smuggling a Telos `Value`.

Do not create a new global sentinel.

## Invocation-boundary normalization

The native primitive itself does not choose a `ControlId`.

The VM invocation boundary knows whether the native method is executing as the candidate owned by a bilateral probe.

Normalize:

```text
Returned(v)
    => ordinary candidate result

Declined + valid owning probe
    => OperatorDecline(target)

Declined + no valid owning probe
    => Unsupported::Member
```

## Migrate every sentinel site

Run a live search such as:

```bash
rg "require_semantic_roots\(\)\?\.unsupported|SemanticRoots.*unsupported|same_as\(.*unsupported" \
  telos-core telos-semantic packages
```

Migrate all results, including:
- integer bit operations;
- number arithmetic/cooperative promotion;
- old VM `JumpIfUnsupported` path;
- bootstrap;
- GC.

The handoff reported 11 primitive sentinel sites. Recount; do not rely on the stale count.

## Remove root

When all consumers are gone:
- remove `SemanticRoots.unsupported`;
- remove bootstrap lookup;
- remove GC tracing;
- remove Universe requirement for the singleton export.

Keep `ellipsis` and `ordering_class` unchanged unless another owned change says otherwise.

## Native effect metadata

If probe erasure will eventually depend on native no-decline evidence, extend the canonical native metadata path. Do not maintain a hand-written per-primitive allowlist.

For the first correctness slice, conservative `MayDecline` is acceptable.

## Tests

- native direct candidate declines to reflected source candidate;
- source direct candidate declines to reflected native candidate;
- native explicit send refusal raises `Unsupported::Member`;
- no unsupported sentinel is observable or rooted;
- no old sentinel comparison remains.

---

# WP6 — Structured ordinary errors and GC-safe construction

## Goal

Connect bottom intrinsics and bilateral exhaustion to canonical structured errors.

## Primary files

- `telos-core/src/vm/adt.rs`
- runtime type reification helpers
- intrinsic execution code
- final bilateral exhaustion path

## `Unsupported::Member`

Use the existing canonical variant lookup.

Required payload:
- `receiver`: runtime type descriptor of the lexical executing member receiver;
- `selector`: executing member selector.

For a nested closure, use retained lexical member context, not the closure's own call selector.

## `Unimplemented`

Add a canonical constructor helper.

Required payload:
- `holder`: the declaring holder of the executing implementation;
- `selector`: executing member selector.

Do not use runtime receiver class when the declaring holder is different.

## `Unsupported::Operands`

Construct only after bilateral exhaustion.

Payload:
- direct operator selector;
- runtime descriptor of original left operand;
- runtime descriptor of original right operand.

Preserve the original operands until error construction completes.

Do not substitute the receiver/argument orientation of the last attempted candidate.

## GC safety

Explicitly root across every allocation:
- receiver;
- original operands;
- intermediate descriptors;
- selector values;
- partially constructed error values;
- cleanup values if relevant.

Use existing stack/root conventions.

## Avoid authoritative dependence on guest rendering

The current `unsupported_member_error` helper sends `message` to render a string while constructing the raise envelope.

Audit whether that can re-enter guest code.

Prefer:
1. construct the canonical error payload;
2. make payload identity authoritative;
3. render lazily or through the existing raise/diagnostic path.

Do not make successful error construction depend on a user-overridable `message` send completing normally.

## Tests

- `Unsupported::Member` exact variant and fields;
- `Unsupported::Operands` exact variant and original operand descriptors;
- `Unimplemented` exact holder and selector;
- forced-GC tests around each construction path;
- nested closure uses lexical member context.

---

# WP7 — Implement fatal `unreachable()` drive semantics

## Goal

Add a distinct fatal control plane through every VM drive boundary.

## Primary files

- `telos-core/src/vm/dispatch.rs`
- `telos-core/src/vm/api.rs`
- VM lifecycle state in `telos-core/src/vm/mod.rs`
- block/native re-entry sites
- scheduler/fiber drive code
- host-facing run APIs
- fatal diagnostics

## Host-level outcome

Introduce a distinction such as:

```rust
pub enum VmDriveError {
    Guest(PhError),
    Fatal(FatalVmFault),
}
```

Reuse existing error/fault abstractions if present, but preserve this semantic split.

`FatalVmFault` should carry enough VM-owned information for diagnostics without executing guest code:
- fault kind;
- source location;
- executing member where available;
- bounded trace/origin.

## VM lifecycle

Add explicit terminal state, conceptually:

```rust
enum VmLifecycle {
    Ready,
    Running,
    Terminal(...),
}
```

Once a fatal fault is observed:
- mark terminal immediately;
- no further guest bytecode may run;
- no other fiber may be scheduled;
- no guest cleanup/handler may intercept it;
- nested re-entry must propagate `Fatal` unchanged.

## Migrate drive sites

The handoff reports eight `run_until` sites. Recount.

Migrate:
- `VM::run`;
- `run_until`;
- `run_cell` if present;
- block application/re-entry;
- `send_dynamic`;
- method-object invocation;
- native callbacks that drive the VM synchronously;
- scheduler/root-await loops.

Do not add a convenience adapter that converts `Fatal` back to `PhError`.

A native callback returning ordinary `PhResult` is acceptable only where it cannot re-enter guest execution and therefore cannot observe a fatal drive.

## `unreachable()` execution

When reached:
- create no Telos object;
- create no `Raised`;
- do not call guest `message`/`toString`;
- record source/member diagnostics from VM metadata;
- propagate fatal.

## Tests

1. top-level unreachable → fatal;
2. guest `on(_)` cannot catch;
3. guest `ensure` does not run due to fatal policy;
4. unreachable inside direct candidate → fatal, no reflected fallback;
5. nested native → guest re-entry → unreachable propagates fatal;
6. sibling runnable fiber never executes after fatal;
7. second `run()` after fatal rejects without guest execution;
8. second nested drive after terminal state rejects;
9. fatal diagnostic contains source/member context where available.

## Exit condition

There is no path that can convert `unreachable()` into a catchable guest error or continue guest scheduling after it.

---

# WP8 — Rewrite compiler bilateral lowering to consume semantic plans

## Goal

Make compiler lowering a consumer of semantic decisions.

## Primary files

- `telos-core/src/compiler/lib/expr.rs`
- `telos-core/src/compiler/lib/mod.rs`
- `telos-core/src/modules/semantic_lowering.rs`
- bytecode definitions as needed
- executable semantic side tables if the plan needs portable runtime recipes

## Step 1 — Add intrinsic executable lowering

Use the published `BottomIntrinsic` kind.

Do not rediscover from the call name.

Lower:
- `Unimplemented` to the runtime intrinsic operation;
- `Unsupported` to runtime context-sensitive decline/member-error operation;
- `Unreachable` to fatal intrinsic operation.

The exact instruction design may be:
- distinct opcodes;
- one `BottomIntrinsic` opcode with a compact tag;
- an existing control instruction family.

Choose the form that produces the clearest artifact validation and source-free semantics.

Only then remove the current "bottom intrinsic executable lowering is not yet available" guard.

## Step 2 — Replace compiler semantic rediscovery

Refactor `compile_bilateral_binary` so it begins from the published plan.

It must not independently:
- call a semantic `bilateral_operator_spec` to decide selectors/order;
- redo reflected-target preference;
- infer static impossibility;
- decide result type.

It may still use operator metadata already embedded in the semantic plan to encode constants.

## Step 3 — Preserve operand evaluation exactly once

The current scratch-local strategy evaluates left then right once. Preserve equivalent semantics.

All lowering classes must use the original operand values for:
- candidate receivers/arguments;
- exhaustion diagnostics.

## Step 4 — Lower plan classes

At minimum support:

### Refuted direct + admitted reflected
Emit only reflected candidate execution.

### Admitted direct + refuted reflected
Emit only direct candidate execution.

### Both admitted with fixed preference
Emit preferred candidate, then fallback if private decline remains possible.

### Runtime preference
Emit the semantic plan's preference recipe, not compiler-invented logic.

### Residual admission
Emit required runtime candidate lookup/entry guard.

### Exhaustion
Raise `Unsupported::Operands`.

## Step 5 — Conservative probes first

For the first integrated implementation, establish a probe for every entered bilateral candidate even if the semantic plan says `ProvenNever`, unless the probe infrastructure is already demonstrably zero-risk to erase.

Once all correctness tests pass, add a lowering optimization:
- proven admission + proven no private decline → omit probe.

Do not make correctness depend on that optimization.

## Step 6 — Result checks

Preserve runtime result checking for residual reflected candidates.

If the semantic plan proves the result contract, omit redundant validation only when the proof is already authoritative and invalidation-safe.

## Step 7 — Remove old singleton semantics

`JumpIfUnsupported` must no longer pop a value and compare it with `SemanticRoots.unsupported`.

Choose one of two designs:

### Option A — retain name, change only V4 semantics
`JumpIfUnsupported` branches on a private candidate outcome/control state.

If doing this, V3 executable loading must be rejected for execution so the same opcode tag cannot be ambiguously interpreted.

### Option B — introduce new V4 probe/decline instructions
Prefer this if it makes control-flow validation significantly clearer.

For example:
- `BeginBilateralProbe`;
- candidate invocation;
- private decline continuation encoded in control metadata;
- `EndBilateralProbe`.

Do not expose a decline `Value`.

## Tests

Compiler/VM tests should assert both result and emitted instruction class for:
- direct-only;
- reflected-only;
- direct-first fallback;
- reflected-first fallback;
- runtime preference;
- entry decline;
- body decline;
- ordinary candidate error;
- unimplemented candidate;
- fatal candidate;
- exhaustion;
- result validation.

Where probe erasure is implemented, assert absence only for genuinely proof-qualified cases.

---

# WP9 — Portable executable V4

## Goal

Make the new semantics portable and source-free.

## Primary files

- `telos-compiler-artifact/src/executable/mod.rs`
- `telos-compiler-artifact/src/executable/compatibility.rs`
- `telos-compiler-artifact/src/executable/image.rs`
- `telos-compiler-artifact/src/executable/instruction.rs`
- `telos-core/src/artifact/instruction.rs`
- `telos-core/src/artifact/validate.rs`
- `telos-core/src/artifact/capture.rs`
- `telos-core/src/artifact/materialize.rs`
- `.telosc` artifact specs/docs

## Versioning

Add:

```rust
EXECUTABLE_SCHEMA_V4
PORTABLE_BYTECODE_ABI_V4
```

Provide a compatibility constructor for V4.

Do not silently upgrade `current_with_existentials()` unless every producer that calls it is meant to emit V4. Prefer an explicit current/schema-selection policy that makes artifact intent visible.

## Portable instruction manifest

Add/modify opcodes with:
- explicit fixed tags;
- operand domains;
- control-flow class;
- relocation requirements;
- validator requirements.

If a probe instruction introduces a control region rather than an ordinary relative branch, extend the validator model instead of pretending it is a simple fallthrough.

## V4 structural validation

Validate:
- branch targets;
- stack shape;
- candidate/probe control shape;
- operand/reference domains;
- no control entry into invalid probe state;
- no probe end without matching begin if explicit pairs are used;
- no private decline marker encoded as constant;
- no `ControlId`, frame token, heap handle, or source reconstruction recipe.

## Old executable schemas

For execution:
- V2/V3 fail closed;
- do not reinterpret V3 `JumpIfUnsupported`;
- do not translate old singleton constants into private control.

If CLI inspection still decodes old images, keep that path non-executable and explicit.

## Capture

`artifact/capture.rs` already snapshots unsupported constant object kinds and portable semantic pools.

Audit it for:
- old unsupported singleton constants;
- new bilateral semantic plan products;
- portable identity requirements.

Do not persist process-local semantic IDs. Use stable identities/recipes consistent with the existing artifact architecture.

## Materialization

Source-free materialization must resolve:
- canonical structured error types/variants from the receiving VM;
- portable plan/runtime recipes;
- no build-VM object identity.

Do not require source text to rediscover operator selectors or plan logic.

## Source-free equivalence tests

Compile/run source, then capture/load V4 in a fresh VM and compare:
- selected orientation;
- observable candidate effects;
- decline/fallback;
- structured error variant/payload;
- fatal behavior;
- result checking.

## Negative tests

Reject V4 images containing:
- invalid intrinsic tag;
- malformed probe control;
- sentinel constant used as decline;
- invalid semantic-plan reference;
- unknown opcode tag;
- process-local-style identity where stable recipe is required.

Reject executable V2/V3 images.

---

# WP10 — Cross-layer correctness and adversarial regression suite

Treat the following as release-blocking.

## A. Ordinary helper under active probe

```telos
+(_ other: Number) -> Number {
  validate(other)
  ...
}

validate(_ x: Number) -> Unit {
  unsupported()
}
```

Expected:
- `validate` raises `Unsupported::Member`;
- reflected operator is not attempted.

This proves probe authority is not dynamically inherited by descendant calls.

## B. Nested lexical closure

```telos
+(_ other: Number) -> Number {
  let check = {
    if reject(other) {
      unsupported()
    }
  }
  check()
  compute(other)
}
```

Expected:
- closure declines the owning candidate;
- reflected orientation may run.

## C. Escaped closure with frame reuse

Create a closure inside a candidate, let the home invocation return, create enough later calls to reuse frame storage, then invoke the closure.

Expected:
- ordinary `Unsupported::Member`;
- never targets a later probe.

This proves generation-safe ownership.

## D. Cross-fiber closure while original probe is active

Execute the closure on another fiber before the original probe finishes.

Expected:
- foreign fiber cannot decline original candidate.

## E. Cleanup supersedes decline

```telos
{
  unsupported()
}.ensure {
  failCleanup()
}
```

Expected:
- cleanup runs;
- cleanup error wins;
- reflected fallback does not occur.

## F. Candidate ordinary error

Selected direct candidate raises an ordinary catchable error.

Expected:
- propagate/catch ordinary error;
- no reflected fallback.

## G. `unimplemented()` in candidate

Expected:
- `Unimplemented(holder, selector)`;
- no fallback.

## H. `unreachable()` in candidate

Expected:
- fatal;
- no cleanup under P3 fatal policy;
- no fallback;
- VM terminal;
- no sibling scheduling.

## I. Open hierarchy refutation negative

Ensure semantic plan does not mark a candidate impossible merely because a non-exact root lacks a route.

## J. Source/V4 equivalence

Run the same bilateral program through:
1. source compile/run;
2. source-free V4 artifact in a fresh VM.

Expected:
- same semantic outcome and observable effects.

---

# 7. Verification gates

Use focused gates while implementing. Do not use a broad workspace test failure as evidence that the feature itself is wrong unless the failure is causally connected.

## G1 — Semantic intrinsics

```bash
RUSTFLAGS='' cargo test -p telos-semantic --test semantic \
  capabilities::bottom_intrinsics
```

Record selected test count.

## G2 — Core language behavior

```bash
RUSTFLAGS='' cargo test -p telos-core --test core \
  language::bottom_intrinsics
```

Must cover ordinary errors, private decline, closures, cleanup, fibers, and fatal behavior.

## G3 — Artifact behavior

```bash
RUSTFLAGS='' cargo test -p telos-core --test core \
  modules::bottom_intrinsics
```

Must include source-free V4 execution and old-schema rejection.

## G4 — Compile checks

```bash
RUSTFLAGS='' cargo check -p telos-semantic -p telos-core
```

Add `telos-compiler-artifact` explicitly if it is not already transitively checked by the selected packages after V4 work.

## G5 — Sentinel retirement search

Run live repository searches and expect no semantic unsupported root/sentinel path:

```bash
rg "SemanticRoots|require_semantic_roots\(\)\?\.unsupported|same_as\(.*unsupported|diagnostic\.unsupported|UnsupportedOperation" \
  telos-core telos-semantic packages
```

Classify any intentional remaining text/document references rather than blindly deleting matches.

## G6 — Artifact ABI evidence

Add focused tests proving:
- V4 accepted;
- V3 executable rejected;
- unknown tags fail closed;
- malformed probe control fails validation.

## G7 — VM performance smoke

Once correctness is stable, run the project-prescribed VM/Wren comparison benchmarks for operator/native dispatch changes.

Do not block early semantic work on benchmark noise. Use performance gating after the reference semantics are correct.

---

# 8. Commit and integration strategy

The local tree is shared. Keep the implementation recoverable and reviewable.

Recommended commit boundaries:

1. **P3 docs/decision reconciliation**
2. **complete bottom-intrinsic checker**
3. **Universe structured error declarations**
4. **semantic bilateral plan**
5. **probe/control reducer**
6. **native decline + singleton root retirement**
7. **structured error execution**
8. **fatal drive semantics**
9. **compiler lowering**
10. **artifact V4**
11. **focused tests and completion records**

If shared-file conflicts make these exact boundaries impractical, preserve the conceptual boundaries in commit messages and walkthrough records.

Never stage unrelated P2/P11/P13 changes.

Do not run global formatting over shared dirty files.

---

# 9. Source-specific guidance and likely seams

This section is intentionally guidance-bearing rather than patch-grade. Inspect local definitions before choosing exact signatures.

## 9.1 `checker/expression.rs`

The file already owns too many concerns. Avoid adding the full bilateral planner inline if a focused module can own:
- orientation analysis;
- candidate proof classification;
- result contract;
- preference.

Leave `expression.rs` responsible for:
- analyzing operands;
- invoking the bilateral planner;
- publishing/returning the resulting typed expression.

## 9.2 `semantic_lowering.rs`

The existing `bottom_intrinsics` map demonstrates the intended semantic-to-compiler projection pattern.

Add bilateral plan projection near other call/dispatch recipes, but avoid serializing full checker-only proof objects. Lowering needs the *authorized execution contract*, not diagnostic derivation history.

## 9.3 `compiler/lib/expr.rs`

`compile_bilateral_binary` is the main replacement target.

Do not try to preserve its current control-flow layout at all costs. First define a clean plan-consumption lowering, then reuse helper pieces that still fit.

`emit_bilateral_candidate` should be audited for:
- whether lookup miss and entry rejection are conflated;
- whether it activates all candidate lanes consistently;
- how native and source methods enter;
- stack shape on candidate refusal.

## 9.4 `vm/control.rs`

Prefer one shared transfer reducer.

Do not add a second decline-specific unwind implementation beside the existing `ensure`/non-local-return mechanism.

A candidate probe should be a control activation with an exact owner, not a magic global flag.

## 9.5 closure context

Current closure context is `(Value, Symbol)`.

The likely final shape needs:
- receiver;
- selector;
- declaring holder if needed for `unimplemented()`;
- exact live home invocation token for non-local candidate decline.

Be careful to distinguish:
- portable closure template metadata;
- runtime instantiated closure context.

A live `FrameToken` must not enter portable artifact constants.

## 9.6 `vm/adt.rs`

Reuse canonical semantic variant lookup.

Consider splitting:
- payload construction;
- raise-envelope construction;
- optional human-readable rendering.

This will simplify GC stress testing and reduce guest re-entry during an already abnormal path.

## 9.7 VM drive API

Perform the `VmDriveError` migration as a compile-driven mechanical sweep.

Do not mix it with unrelated cleanup of the entire `RuntimeError` taxonomy.

Every conversion point should answer:
- can this call re-enter guest execution?
- if yes, can it observe `Fatal`?
- if yes, does its type preserve the distinction?

## 9.8 artifact instruction manifest

The generated manifest is already the authority for:
- opcode tag;
- operand width/domain;
- control-flow class;
- validation requirements.

Use it. Do not add a parallel ad hoc V4 opcode validator.

If private probe control requires a new validator state dimension, extend the canonical control-flow analysis.

---

# 10. Failure modes to actively avoid

## 10.1 "Make `unsupported()` return a special value"

Forbidden. This recreates the sentinel design.

## 10.2 "Any active probe means unsupported declines"

Forbidden. Ordinary helpers would gain accidental non-local control authority.

## 10.3 "The checker already selected reflected, so compiler behavior is fine"

False. The checker currently selects a typing target while the compiler still emits an independent bilateral execution strategy.

## 10.4 "Missing static lookup means impossible"

Unsound in open/runtime-dependent dispatch worlds.

## 10.5 "No source `unsupported()` means no probe needed"

Unsound:
- entry checks can decline;
- native code may decline;
- nested/higher-order execution may decline;
- unknown metadata remains unknown.

## 10.6 "Unimplemented is close enough to unsupported"

False. `unimplemented()` must never trigger reflected fallback.

## 10.7 "Fatal can just be another `PhError` variant"

Only if every guest error handler and drive boundary can provably distinguish and never catch/normalize it. The current API does not provide that guarantee. Preserve a host-level fatal channel.

## 10.8 "Reuse V3 opcode tags with changed semantics and keep loading V3"

Forbidden. Old images encode sentinel semantics.

## 10.9 "Serialize the semantic plan with process-local IDs"

Forbidden. Use stable identities/portable recipes.

## 10.10 "Optimize direct-to-reflected because direct always declines"

Forbidden unless candidate execution is proven observationally erasable. P3 does not need this optimization.

---

# 11. Completion evidence required for the walkthrough

The final P3 walkthrough should contain:

## Repository identity

- branch;
- starting revision;
- final revision;
- remote push result;
- local dirty/shared-file notes.

## Decision record

D1–D10 with final wording and any deviations from this plan.

## Implementation map

For each subsystem:
- semantic intrinsic registry/checker;
- bilateral semantic planner;
- lowering projection;
- compiler;
- VM control;
- native ABI;
- structured errors;
- fatal drive;
- artifacts.

List exact files and summarize the final mechanism.

## Semantic-plan examples

Show at least:
- direct refuted / reflected admitted;
- both runtime residual;
- fixed direct-first;
- fixed reflected-first or runtime preference;
- explicit send no bilateral plan.

## Runtime traces

Show conceptual or test-observed transitions for:
- direct decline → reflected success;
- helper ordinary unsupported → `Unsupported::Member`;
- cleanup error replacing decline;
- unreachable fatal terminalization.

## Artifact evidence

- V4 schema/ABI;
- old-schema execution rejection;
- source-free success.

## Gate evidence

For every command:
- command line;
- selected test count;
- pass/fail;
- revision;
- any unrelated failure classification.

Do not state "P3 implemented" if any required gate is skipped or if source-free artifact support remains fail-closed.

---

# 12. Definition of done

P3 is complete only when all of the following are true.

### Semantic

- [ ] all three bottom intrinsics are fully recognized/reserved;
- [ ] all have `Never` and correct flow termination;
- [ ] no ordinary callable/binding/route identity exists;
- [ ] member-context rules are enforced;
- [ ] bilateral expressions publish authoritative plans;
- [ ] static refutation is proof-based;
- [ ] open/dynamic cases remain residual;
- [ ] result contracts are published;
- [ ] decline evidence is distinct from `Never`.

### Universe/runtime errors

- [ ] old unsupported singleton/global removed;
- [ ] old Unimplemented singleton removed;
- [ ] canonical `Unimplemented` data error works;
- [ ] canonical `Unsupported::{Member,Operands}` work;
- [ ] payload holder/receiver semantics are correct.

### Runtime control

- [ ] source candidate `unsupported()` privately declines only its owning probe;
- [ ] ordinary helper does not inherit probe authority;
- [ ] nested lexical closure may decline owner;
- [ ] escaped closure cannot;
- [ ] foreign fiber cannot;
- [ ] nested probes target correctly;
- [ ] `ensure` runs during decline;
- [ ] cleanup error supersedes decline;
- [ ] handlers cannot catch decline;
- [ ] no decline marker can escape.

### Native

- [ ] no native primitive returns unsupported sentinel `Value`;
- [ ] no `SemanticRoots.unsupported`;
- [ ] no GC root for unsupported singleton;
- [ ] native/source candidate behavior agrees.

### Fatal

- [ ] `unreachable()` is non-catchable;
- [ ] no guest cleanup/fallback after fatal under P3 policy;
- [ ] nested drives preserve fatal;
- [ ] scheduler stops;
- [ ] VM terminalizes;
- [ ] later guest drives reject.

### Compiler

- [ ] intrinsic lowering executable;
- [ ] `compile_bilateral_binary` consumes semantic plan;
- [ ] compiler no longer owns candidate semantic discovery;
- [ ] operand evaluation order/count preserved;
- [ ] reflected result contract preserved;
- [ ] exhaustion constructs `Unsupported::Operands`.

### Artifact

- [ ] V4 schema and bytecode ABI;
- [ ] private decline not serialized as a value;
- [ ] no runtime probe IDs serialized;
- [ ] V2/V3 executable loading fails closed;
- [ ] source-free V4 execution passes;
- [ ] malformed control/state rejected by validator.

### Verification

- [ ] semantic focused gate passes;
- [ ] core language focused gate passes;
- [ ] artifact focused gate passes;
- [ ] compile check passes;
- [ ] sentinel search is clean;
- [ ] adversarial tests A–J pass;
- [ ] checkpoint/walkthrough/handoff updated without certifying unrelated P2/P14 work.

---

# 13. Final implementation principle

The implementation should converge on this pipeline:

```text
source bilateral expression
        │
        ▼
semantic analysis
    - type operands
    - prove/refute candidates
    - preserve residual choices
    - define ordering
    - define result contract
    - define decline requirements
        │
        ▼
BilateralDispatchPlan
        │
        ▼
lowering
    - evaluate operands once
    - omit only proven-impossible work
    - establish candidate probes where needed
    - emit runtime residual decisions
        │
        ▼
VM
    - normal late binding only where authorized
    - entry refusal → candidate decline
    - unsupported() in owning candidate → candidate decline
    - ordinary Error → propagate
    - unimplemented() → structured Error
    - unreachable() → fatal
        │
        ▼
result / structured error / fatal fault
```

The core architectural success condition is not "fallback works." It is:

> For every bilateral operator site, runtime execution follows exactly the candidate space and ordering authorized by semantic analysis; private decline can affect only its owning candidate; ordinary errors and fatal faults cannot be mistaken for fallback; and source execution and V4 source-free execution are semantically equivalent.

That is the standard the implementer should use when making local design choices throughout this slice.
