# E013 source analysis

## Construction gate

ProductPlanner::build_virtual_shape handles ConstructVariant by rejecting:
- arity == 0;
- a call_environment_recipe with non-empty conformance_slots.

It does not inspect recipe.bindings.

It also discards VariantConstructionLoweringSpec from VirtualProductKind::Variant.

## Runtime case state

construct_variant_value_with_evidence stores constructor_type_environment and conformance_environment in general AdtCaseObject.

Bytecode::GetVariantPayload calls record_active_case_type_environment before loading the payload when that environment is non-empty.

materialize_type_bindings uses active_caller_type_environment, which merges frame.type_environment with frame.case_type_environment.

## Compiler case provenance

Ordinary match lowering pushes CaseWitnessScope around each arm.

attach_case_checked_call_at requires that scope whenever semantic lowering has a checked_case_call_site for the source range. Missing scope is a hard CompilerError.

The virtual-variant match fast path compiles the branch without pushing CaseWitnessScope.

## Semantic transfer is type-binding based

checked_case_call_transfer requires a generic exact call whose formal/result binder maps to an opened case rigid. Its core eligibility does not require a trait conformance.

Therefore a constructor-local generic variant with no trait bound can pass the current virtual constructor gate while a generic identity-style call in its match arm still requires exact case transfer.

## First repair

Treat any retained constructor environment/evidence requirement as a variant virtualization blocker.

Do not try to repair this only by pushing CaseWitnessScope: the runtime case type environment would still be absent, and checked call materialization would lack the constructor bindings it is meant to authenticate.