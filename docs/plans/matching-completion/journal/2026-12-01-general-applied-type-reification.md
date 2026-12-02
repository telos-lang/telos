# General applied-type reification

Status: implemented and focused-tested for nominal type-term applications.
C1 / TASK-0458 remain open.

## Implementation

- Generalized executable type-form root census and ReifiedApplication
  projection beyond all-Dynamic applications. Concrete and mixed arguments
  and runtime-groundable templates use the existing schema-23 ReifyTypeForm
  instruction and the existing metadata-pool relocation path.
- ReifiedApplication retains an optional recipe. Missing recipes reject
  ordinary value emission with StaticTypeFormHasNoRuntimeValue instead of
  silently loading a nominal origin. Class-side dispatch still uses the
  origin class.
- Projected checked class-side ordinary invocation sites and scoped receiver
  context to direct receiver evaluation, including the dynamic-pack path.
- At ordinary binding validation, the checked proper applied denotation
  supplies SubtypeOf<form> initializer evidence. Inferred and explicitly
  annotated Type/SubtypeOf contracts describe the reified value instead of
  the erased dispatch classifier. The initializer expression retains its
  original denotation and class dispatch information. No TestOf evidence is
  synthesized.
- Source-denied regression inspects VM-owned descriptors and canonical
  arguments for Box<Int>, Box<String>, Pair<Int, Dynamic>, frame-instantiated
  Box<T>, inferred bindings, and plain Type annotations. It verifies
  constructor/class-side dispatch and clean asTest refusal for unsupported
  concrete/mixed generic membership. Negative consumer checks reject wrong
  bounds and implicit TestOf conversion.

## Verification

- Fresh canonical Universe artifact built and loaded:
  /tmp/telos-c1-general-applied-fresh-20261201.telosc
  Existing carrier integration passed (1/1).
- Extended combined source-denied integration passed (1/1) against that
  fresh artifact, including negative compilation and actual descriptor
  identity assertions.
- Kernel compiler unit applied_type_value_without_runtime_recipe_fails_closed
  passed (1/1), asserting no origin-class load emitted.
- git diff --check passed; 17 preexisting staged entries preserved.

## Remaining

General runtime membership certification for concrete/mixed generic
applications remains unsupported; reification does not grant it. Wider
structural/non-nominal type-value expressions, all value-position classifier
contexts beyond the binding path, higher-kinded/value-domain template
reification, and absence of the entire semantic lowering attachment still
need explicit coverage. Fresh Universe artifact compilation does not resolve
the distinct semantic session overlay SuppressedDependency fixture. Portable
static-callable type values/matches and TASK-0457 remain open.
