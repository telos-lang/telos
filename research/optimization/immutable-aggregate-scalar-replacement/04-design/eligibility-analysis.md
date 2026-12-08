# Eligibility analysis — provisional

Status: SOURCE-GROUNDED. This document separates semantic legality from profitability.

## Eligibility pipeline

A product reaches profitability only after all legality/evidence gates pass.

### 1. Semantic product authority

Require exact recognized construction authority, complete semantic identity, closed/static structural shape where required, canonical argument/source-to-logical mapping, and no unsupported expansion/computed-shape uncertainty.

### 2. Initialization/effect authority

Data:
- reject represented components under the current effectful StorageRepresentation contract;
- requalify when defaults/body structural initializers become executable.

Tuple/Record:
- static literal construction has no user representation adapter analogous to Data StorageRepresentation;
- dynamic expansions/computed labels stay canonical unless separately modeled.

### 3. Lexical publication

A new virtual let must reserve private storage and publish the source symbol only after successful initializer completion. This is a correctness gate (E011), not profitability.

### 4. Coordinate validity

Nested flattening requires corrected subshape-relative coordinates (E003).

### 5. Capture/deopt boundaries

Source-written captured bindings remain canonical until T0152.

Compiler-synthesized semantic-while fallback capture must either reject virtualization or use the qualified multi-leaf upvalue bridge (E010 design).

### 6. Shape budget

The root candidate must remain under the hard leaf ceiling.

Nested recursion may stop and retain an inner product as one scalar Value. Treat this as partial flattening, not root failure.

### 7. Use support

A use must be classified as virtual-safe projection/observation, whole-value materialization frontier, assignment/join transfer, or unsupported/opaque.

Data direct component property reads currently have first-class virtual projection recognition.

Tuple/Record do not currently have equivalent use recognition for their ordinary public operations:
- Tuple indexing is protocol/method based through at(_) and internal rawAt;
- Record lookup is protocol/method based through get(_) and internal rawLookup;
- the planner GetProperty chain recognizes GetDataComponent only.

Therefore construction support for Tuple/Record does not imply effective top-level scalar replacement.

### 8. Mutable/join closure

T0145 requires every admitted assignment to establish the same exact product shape, snapshot aliases to be preserved, and staging before commit when RHS can observe the old value.

T0147 requires every reaching predecessor to establish a compatible exact semantic shape; differing nominal identity rejects even with equal physical layout.

## Current anonymous-product gap

The live code contains VirtualProductKind::Tuple/Record, recursive shape construction, and BuildStaticTuple/BuildStaticRecord rematerialization.

But the primary planner projection recognizer is Data-specific.

The existing test named test_tuple_and_record_scalar_replacement_and_sinking checks only semantic result parity. Its Tuple/Record bindings have one whole-value identity-call use and zero projections, a pattern the planner classifies as NoProfitableVirtualUse. It therefore does not prove those products were virtualized.

This gap should be measured and then either narrow the stated LANG005 capability to anonymous-product representation/rematerialization infrastructure or add exact structural-operation recognition under an owning optimization task.

Do not infer successful optimization from a test name.

## Structural operation safety

For anonymous immutable products, exact compiler-recognized reads can potentially be answered directly from leaves because there is no StorageRepresentation adapter.

However, public Tuple/Record methods remain dispatchable protocol surfaces. Bypassing them requires exact authority that the selected operation is the canonical structural primitive/intrinsic and that override semantics are preserved.

A constant tuple.at(0) should not be rewritten merely from selector spelling. The same principle applies to record.get(#key).
## General variant retained-environment gate

Current variant payload virtualization needs an additional legality gate beyond zero whole-value use.

A general case object can retain constructor-local type/value bindings and conformance evidence. Materialized GetVariantPayload opens constructor type bindings into the frame, and checked generic case-call provenance depends on an active case witness scope.

First-slice rule:

    if variant construction requires retained constructor bindings or evidence:
        do not use payload-only VirtualProductKind::Variant

This includes non-empty constructor call-environment type/value bindings even when conformance_slots is empty.

Do not repair only the compiler provenance scope. Runtime case_type_environment must also be equivalent before a checked case-dependent call is legal.

A richer virtual variant model can be considered later if allocation attribution shows general generic case objects are a material target.
## Hidden structural state

Current executable Data does not admit attribute-reserved hidden layout slots: `compile_data` rejects a Data attribute plan containing `hidden_slots`.

The canonical DataConstructionLoweringSpec layout is built from the concrete semantic Data component shape and requires every declared DataInfo component to map to one logical slot.

Therefore the first IASR implementation does not need a separate hidden-slot virtual state vector beyond declared logical components. StorageRepresentation remains a separate effect/physical-representation gate.

Revisit this rule if Data later admits attribute-reserved hidden structural state or other non-constructor structural slots.
