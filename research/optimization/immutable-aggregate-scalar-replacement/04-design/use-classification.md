# Use classification — provisional

Status: DERIVED from live ProductPlanner gaps and M3 attribution requirements.

## Goal

Classify product uses by the representation they actually require. Avoid the current broad UseContext::Value bucket, which loses why a virtual value materializes.

## Core classes

### ScalarProjection

A statically proven logical leaf read.

Examples:
- Data component property with GetDataComponent authority;
- future exact Tuple constant-index structural read;
- future exact Record constant-key structural read.

Result can be loaded from a virtual leaf if all operational effects of the canonical read are preserved.

### SubproductProjection

A path identifies a nested transparent product rather than a scalar leaf.

Choices:
- keep a VirtualProductRef for the subshape;
- materialize only that subshape when the consumer requires a whole Value.

### VirtualObservation

An operation whose answer can be produced from semantic shape/type/leaves without canonical backing.

Subcategories need separate proof:
- ExactClass;
- ExactType;
- TransparentSame;
- StructuralEquality;
- StructuralHash;
- Size/shape query.

Do not merge result independence with effect independence. Represented Data reads make several structural observations effect-sensitive.

### WholeValueBoundary

The consumer requires the ordinary universal Value representation.

Diagnostic causes:
- ReturnValue;
- CallReceiver;
- CallArgument;
- CallableCapture;
- StoreBoundary;
- DynamicDispatch;
- GenericWholeValue;
- DeoptBridge;
- Artifact/foreign/native boundary where applicable.

This is a materialization frontier, not a planner rejection reason.

### AssignmentTarget

A mutable binding is being rebound.

Planner must pair the target with the RHS product shape, snapshot aliases and staging requirements.

### JoinIncoming

One control-flow predecessor supplies a value to a virtual destination.

Transfer form:
- virtual leaf forward;
- constant;
- inlined result;
- canonical materialized decomposition;
- reject.

### Alias

An immutable binding/name denotes an existing semantic virtual value or subshape.

Alias classification must distinguish:
- same immutable value;
- snapshot of a mutable binding version;
- subshape alias;
- whole-value materializing alias.

### Capture

Product crosses a function/closure lifetime boundary.

Distinguish:
- source closure capture;
- compiler-synthesized deopt capture;
- capture by immutable leaves;
- mutable shared leaf capture.

### MatchScrutinee

Exact variant matching may consume semantic variant facts without whole-value materialization when case witness requirements permit it.

### Opaque

Use cannot currently be proven representation-independent/effect-safe.

Opaque is a conservative boundary. It must carry a diagnostic cause rather than silently becoming generic Value.

## Product-specific current support

Data:
- direct component projections recognized;
- nested Data/Tuple/Record shapes can participate;
- represented components need an effect gate.

Tuple:
- static construction shape known;
- public at(_) currently ordinary protocol/method use;
- no direct planner projection classification.

Record:
- static construction shape/logical mapping known;
- public get(_) currently ordinary protocol/method use;
- no direct planner projection classification.

Variant:
- exact known variant payload/match support exists under stricter zero-whole-value rules.

## Diagnostic versus optimization classification

Keep a rich diagnostic use kind even when production legality only needs a coarser category.

For example, ReturnValue and CallArgument may both materialize today, but M3 needs to distinguish them to choose between T0025, T0026 and T0031.

## Traversal requirement

Use classification must follow semantic BindingId/expression authority rather than source symbol spelling. Compiler-synthesized paths such as while fallback need explicit synthetic-boundary facts because they are absent from the source AST walk.