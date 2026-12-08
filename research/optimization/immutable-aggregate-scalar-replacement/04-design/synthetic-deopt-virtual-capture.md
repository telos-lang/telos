# Compiler-synthesized deopt virtual capture

Status: DERIVED DESIGN grounded in current upvalue/runtime behavior. Not implemented or authorized.

## Problem

Semantic while uses a guarded inline fast path and a materialized block fallback. A virtual outer product works in the inline path but ordinary fallback block capture sees only the source-named head leaf.

A blanket capture/materialize gate fixes correctness but prevents T0145 from delivering its Ecom loop objective.

## Runtime capability already available

No new heap capture representation is required for the first synthetic-fallback slice.

Bytecode::Closure iterates the nested callable's ordinary UpvalueDescriptor list at runtime. For each local descriptor it calls capture_upvalue(stack_offset + slot).

capture_upvalue:
- reuses one open cell per absolute stack slot;
- therefore two fallback closures capturing the same leaf share the same cell;
- reads/writes observe the enclosing frame slot while open;
- frame/scope release closes the cell by copying the final Value.

This supports escaping fallback closures and mutable sharing for individual leaf Values.

## Compiler representation

The compiler needs one explicit nested-function fact for this boundary. A conceptual form is:

    CapturedVirtualProduct {
        binding: BindingId?
        shape: VirtualShapePlan
        leaves: Box<[CapturedVirtualLeaf]>
        mutable: bool
    }

    CapturedVirtualLeaf {
        upvalue: u16
    }

Key it by the source binding identity/symbol in the nested synthetic fallback FunctionState.

The capture is compiler-only; there is no guest-visible aggregate object.

## Forming the capture

When compiling a synthetic deopt fallback block and resolving a source variable:

1. search enclosing functions for a local with that source symbol;
2. if its head slot owns an ActiveVirtualProduct, do not call ordinary one-slot resolve_upvalue;
3. add one ordinary UpvalueDescriptor for each leaf slot in the virtual region;
4. record the shape and resulting nested upvalue indices as CapturedVirtualProduct;
5. mark every captured outer leaf local as captured so ordinary closure lifetime rules close them correctly.

For nested compiler function levels, chain each leaf through ordinary non-local UpvalueDescriptors exactly as resolve_upvalue_in already does for one scalar local.

## Reads

For a scalar projection path:

    captured virtual product
      -> shape.scalar_offset_for_path(path)
      -> GetUpvalue(captured_leaf.upvalue)

For a requested nested subshape, preserve it as a captured virtual subproduct where the consumer can stay virtual.

For a whole-value boundary, canonical materialization loads leaf Values from the captured upvalues and emits the existing construction recipe.

Represented Data remains excluded by the representation-effect gate.

## Mutable assignment

A mutable captured virtual product can reuse ordinary SetUpvalue per leaf, but must preserve atomic publication semantics.

For:

    p = Pair(p.second, p.first)

lower as:

1. evaluate every RHS leaf into temporary locals/operands using old captured upvalues;
2. after every RHS computation succeeds, SetUpvalue each destination leaf;
3. release temporaries.

SetUpvalue itself is a direct cell/slot write and does not invoke guest code. The semantic publication point is the commit sequence after staging.

Because the cells are shared with the outer frame while open:
- fallback body writes update outer fast-path leaf slots;
- fallback condition/body closures share updates;
- an escaped closure retains the same cells;
- outer-frame return closes final leaf Values into those cells.

## Why this is smaller than general T0152

The first implementation can be restricted to compiler-synthesized deopt blocks whose source binding and virtual shape are already known.

It does not require:
- escape analysis;
- profitability decisions for source-written closures;
- a compact multi-leaf capture heap object;
- arbitrary source closure capture eligibility;
- a general captured-product ABI.

It does require the same low-level virtual-upvalue primitives that T0152 can later reuse.

## Fast-path cost

The pristine GuardBlock path should retain its current runtime shape. On that path:
- no fallback Closure opcode executes;
- no upvalue cell is allocated;
- no extra aggregate materialization is required.

Compiler metadata and max upvalue descriptors increase, but runtime capture cost remains cold-path only.

## T0145 dependency

This bridge is effectively required for the canonical semantic-while Ecom target if mutable total remains virtual across the loop.

Without it, choices are:
- materialize total before the loop, losing the main optimization;
- violate deopt semantics;
- invent a more complex runtime representation switch.

Therefore T0145 should treat synthetic deopt virtual capture as an implementation prerequisite or explicitly split its acceptance target into non-while loops first.

## E003 dependency

Nested captured products rely on correct relative leaf coordinates. The E003 offset defect must be repaired before nested virtual capture is trusted.

## Qualification

E010 should eventually force Block sacred deoptimization and verify:

- immutable projection from captured virtual leaves;
- mutable reassignment through fallback body;
- condition sees body updates;
- block override retains condition/body closures past the send;
- escaped closure observes later outer reassignment while frame remains open;
- closed upvalues preserve final leaves after outer return;
- forced GC with reference-valued leaves;
- whole-value boundary rematerializes canonically.

## Extension to source-written sacred literal blocks

The same leaf-upvalue mechanism can recover scalar replacement for compiler-recognized literal blocks used by `ifTrue`, `ifFalse`, paired `ifTrue(..., ifFalse: ...)`, `and`, `or`, and `whileTrue`.

Today ProductPlanner marks outer product reads inside any source `Expr::Block` as captured, so these candidates remain canonical even though the sacred fast path inlines the block body into the current function.

A later narrow T0152 slice can distinguish:

- **guarded sacred block:** retain local virtual leaves on the inline path and emit leaf upvalue descriptors for the deopt fallback;
- **ordinary source closure:** keep the current conservative capture boundary until general escape/profitability analysis is justified.

This preserves the existing guard/deopt contract and avoids broad source-closure virtualization.

## Mutable multi-leaf publication under host resource termination

Ordinary open upvalue cells correctly share each leaf, but several `SetUpvalue` instructions do not form one VM service-point transaction.

For a one-leaf product this is irrelevant. For a multi-leaf product whose fallback closure can escape, host execution-control termination between leaf stores can unwind and close a torn version into the escaped cells. Resource termination is not guest-catchable, but the VM can be driven again later.

Therefore the proposed synthetic mutable leaf-capture bridge is immediately safe for one-leaf products such as Ecom `Money`. Before generalizing to multi-leaf mutable capture, add one of:

1. a dedicated commit operation that copies all staged leaves to captured destinations within one opcode/no-safepoint region;
2. a shared version/storage object whose active version changes through one atomic logical store, if measurement justifies that indirection.

Do not implement a sequence of ordinary `SetUpvalue` operations and call it atomic merely because no guest method is invoked.
