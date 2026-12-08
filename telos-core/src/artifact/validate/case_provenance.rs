use std::collections::{BTreeMap, BTreeSet, VecDeque};

use telos_compiler_artifact::executable::instruction::{ControlFlowKindV1, PortableInstructionV1};
use telos_compiler_artifact::executable::prototype::{PortableCaseAnchorKindV1, PortablePrototypeV1, PrototypeOwnerV1};
use telos_compiler_artifact::executable::semantic::{
    PortableFamilyOperationV1, PortableInvocationTargetV1, PortableRestModeV1, PortableRuntimeTypeRecipeV1, PortableTypeParameterRefV1, PortableTypeRecipeV1,
};
use telos_semantic::checker::analysis::{AnalysisStatus, CallableAnalysis, CaseTraitDispatch, CaseTraitOperator};
use telos_semantic::checker::causal::CausalInvalidity;
use telos_semantic::identity::{BindingId, ExpressionId};
use telos_semantic::match_semantics::PatternResolution;
use telos_semantic::metadata::stable_identity::{from_stable_callable, to_stable_callable, to_stable_declaration, to_stable_variant};
use telos_semantic::types::id::{KindId, TypeId, TypeParameterId};
use telos_semantic::types::rigid::LocalType;
use telos_semantic::types::store::{StaticArgument, TypeData};
use telos_type_meta::identity::StableCallableRef;

use super::{
    ExecutableImageV1, ExecutableValidationError, PrototypeActivationRoles, ReachableStackState, StackDelta, StackTransfer, branch_target, fallthrough_width,
    instruction_stack_transfer, relative_jump_offset, trait_family_requirement_matches, validate_branch_target,
};

const MAX_CASE_ORDINALS: usize = 1_000_000;
const MAX_CASE_FIELDS: usize = 4_096;
const MAX_CASE_ANCHORS: usize = 16_384;
const MAX_CASE_STATE_CELLS: usize = 200_000;
const MAX_CASE_WORK_CELLS: usize = 4_000_000;
const MAX_CASE_WORKLIST_STEPS: usize = 500_000;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct MatchArmKey {
    match_expression: u32,
    arm: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PayloadOperand {
    expression: u32,
    binding: u32,
    field: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum CaseOperand {
    Direct(PayloadOperand),
    CheckedCall { expression: u32 },
    CheckedResultBinding { expression: u32, binding: u32, producer: u32 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CaseBindingInitializationAuthority {
    binding: u32,
    producer: u32,
    key: MatchArmKey,
    constructor_parameter: TypeParameterId,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ReservationOrigin {
    reserve_instruction: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum CallArgumentAuthority {
    Carrier(PayloadOperand),
    Parameter { expression: u32, binding: u32 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CheckedCallAuthority {
    key: MatchArmKey,
    variant: telos_type_meta::identity::StableVariantRef,
    constructor_parameter: TypeParameterId,
    target: StableCallableRef,
    lookup_owner: telos_type_meta::identity::StableDeclarationRef,
    operation: PortableFamilyOperationV1,
    binder: PortableTypeParameterRefV1,
    case_parameter: PortableTypeParameterRefV1,
    arguments: Vec<CallArgumentAuthority>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CaseOperation {
    instruction: usize,
    key: MatchArmKey,
    variant: telos_type_meta::identity::StableVariantRef,
    constructor_parameter: TypeParameterId,
    witness_local: usize,
    invocation_index: u16,
    left: CaseOperand,
    right: CaseOperand,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CaseOpening {
    key: MatchArmKey,
    variant: telos_type_meta::identity::StableVariantRef,
    constructor_parameter: TypeParameterId,
    scrutinee_expression: u32,
    scrutinee_binding: u32,
    scrutinee_local: usize,
    witness_local: usize,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum ReadRole {
    Scrutinee { key: MatchArmKey, local: usize },
    Operand { key: MatchArmKey, field: u32 },
    CallArgument { local: usize },
    CorrelatedResult { key: MatchArmKey, binding: u32, producer: u32 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ReadAuthority {
    binding: u32,
    roles: BTreeSet<ReadRole>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CaseAuthority {
    operations: BTreeMap<usize, CaseOperation>,
    openings: BTreeMap<MatchArmKey, CaseOpening>,
    payload_fields: BTreeMap<(MatchArmKey, u32), u32>,
    reads: BTreeMap<u32, ReadAuthority>,
    checked_calls: BTreeMap<u32, CheckedCallAuthority>,
    result_initializations: BTreeMap<u32, CaseBindingInitializationAuthority>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct CaseOrigin {
    match_expression: u32,
    arm: u32,
    test_instruction: usize,
    constructor_parameter: TypeParameterId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ValueFact {
    Unknown,
    Parameter {
        binding: u32,
    },
    BindingRead {
        expression: u32,
        binding: u32,
    },
    CaseTest {
        origin: CaseOrigin,
        source_local: usize,
    },
    CaseObject {
        origin: CaseOrigin,
    },
    Payload {
        origin: CaseOrigin,
        binding: u32,
        field: u32,
    },
    PayloadRead {
        origin: CaseOrigin,
        binding: u32,
        field: u32,
        expression: u32,
    },
    CorrelatedCallResult {
        origin: CaseOrigin,
        expression: u32,
    },
    InitializedCaseResultBinding {
        origin: CaseOrigin,
        producer: u32,
        binding: u32,
    },
    CaseResultBindingRead {
        origin: CaseOrigin,
        producer: u32,
        binding: u32,
        expression: u32,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct WitnessFact {
    origin: CaseOrigin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CaseState {
    locals: Vec<ValueFact>,
    stack: Vec<ValueFact>,
    witnesses: BTreeMap<usize, WitnessFact>,
    fresh_reservations: BTreeMap<usize, ReservationOrigin>,
}

impl CaseState {
    fn clear_case_authority(&mut self) {
        self.locals.fill(ValueFact::Unknown);
        self.stack.fill(ValueFact::Unknown);
        self.witnesses.clear();
        self.fresh_reservations.clear();
    }

    fn kill_origin(&mut self, origin: CaseOrigin) {
        for value in self.locals.iter_mut().chain(self.stack.iter_mut()) {
            if fact_origin(value) == Some(origin) {
                *value = ValueFact::Unknown;
            }
        }
        self.witnesses.retain(|_, witness| witness.origin != origin);
    }

    fn normalize_to_live_witnesses(&mut self) {
        let live = self.witnesses.values().map(|witness| witness.origin).collect::<BTreeSet<_>>();
        for value in self.locals.iter_mut().chain(self.stack.iter_mut()) {
            if fact_origin(value).is_some_and(|origin| !live.contains(&origin)) {
                *value = ValueFact::Unknown;
            }
        }
    }

    fn reserve_local(&mut self, slot: usize, prototype: usize, instruction: usize) -> Result<(), ExecutableValidationError> {
        if slot > self.locals.len() {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case provenance local",
                "scratch insertion is outside the live local prefix",
            ));
        }
        let mut shifted = BTreeMap::new();
        for (local, witness) in std::mem::take(&mut self.witnesses) {
            let local = if local >= slot {
                local
                    .checked_add(1)
                    .ok_or_else(|| invalid_instruction(prototype, instruction, "case provenance local", "scratch insertion overflows a witness slot"))?
            } else {
                local
            };
            shifted.insert(local, witness);
        }
        self.witnesses = shifted;
        let mut shifted_reservations = BTreeMap::new();
        for (local, reservation) in std::mem::take(&mut self.fresh_reservations) {
            let local = if local >= slot {
                local.checked_add(1).ok_or_else(|| {
                    invalid_instruction(
                        prototype,
                        instruction,
                        "case provenance local",
                        "scratch insertion overflows a reservation slot",
                    )
                })?
            } else {
                local
            };
            shifted_reservations.insert(local, reservation);
        }
        shifted_reservations.insert(
            slot,
            ReservationOrigin {
                reserve_instruction: instruction,
            },
        );
        self.fresh_reservations = shifted_reservations;
        self.locals.insert(slot, ValueFact::Unknown);
        Ok(())
    }

    fn release_local(&mut self, slot: usize, prototype: usize, instruction: usize) -> Result<(), ExecutableValidationError> {
        let Some(value) = self.locals.get(slot).cloned() else {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case provenance local",
                "scratch release is outside the live local prefix",
            ));
        };
        if let Some(origin) = self.witnesses.get(&slot).map(|witness| witness.origin).or_else(|| fact_origin(&value)) {
            self.kill_origin(origin);
        }
        self.locals.remove(slot);
        let mut shifted = BTreeMap::new();
        for (local, witness) in std::mem::take(&mut self.witnesses) {
            if local == slot {
                continue;
            }
            shifted.insert(if local > slot { local - 1 } else { local }, witness);
        }
        self.witnesses = shifted;
        let mut shifted_reservations = BTreeMap::new();
        for (local, reservation) in std::mem::take(&mut self.fresh_reservations) {
            if local == slot {
                continue;
            }
            shifted_reservations.insert(if local > slot { local - 1 } else { local }, reservation);
        }
        self.fresh_reservations = shifted_reservations;
        Ok(())
    }
}

fn fact_origin(fact: &ValueFact) -> Option<CaseOrigin> {
    match fact {
        ValueFact::CaseTest { origin, .. }
        | ValueFact::CaseObject { origin }
        | ValueFact::Payload { origin, .. }
        | ValueFact::PayloadRead { origin, .. }
        | ValueFact::CorrelatedCallResult { origin, .. }
        | ValueFact::InitializedCaseResultBinding { origin, .. }
        | ValueFact::CaseResultBindingRead { origin, .. } => Some(*origin),
        ValueFact::Unknown | ValueFact::Parameter { .. } | ValueFact::BindingRead { .. } => None,
    }
}

fn invalid_instruction(prototype: usize, instruction: usize, operand: &'static str, detail: impl Into<String>) -> ExecutableValidationError {
    ExecutableValidationError::InvalidInstruction {
        prototype,
        instruction,
        operand,
        detail: detail.into(),
    }
}

pub(super) fn validate_case_trait_sites(image: &ExecutableImageV1, snapshot: &telos_semantic::SemanticSnapshot) -> Result<(), ExecutableValidationError> {
    if !image.requires_executable_schema_v31() {
        return Ok(());
    }
    let activation_roles = super::classify_prototype_activation_roles(image)?;

    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        let has_case_opcode = prototype
            .code
            .iter()
            .any(|instruction| matches!(instruction, PortableInstructionV1::InvokeCaseTraitRequirement { .. }));
        if !has_case_opcode && prototype.case_trait_sites.is_empty() && prototype.case_provenance_anchors.is_empty() {
            continue;
        }
        if prototype.has_binding_initialization_anchors() && image.compatibility.executable_schema < telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V32
        {
            return Err(invalid_instruction(
                prototype_index,
                0,
                "case provenance schema",
                "binding-initialization provenance requires executable schema V32 or newer",
            ));
        }
        if !image.requires_executable_schema_v31() {
            return Err(invalid_instruction(
                prototype_index,
                0,
                "case provenance schema",
                "case-trait authority requires executable schema V31 or newer",
            ));
        }
        let PrototypeOwnerV1::Callable { callable } = &prototype.owner else {
            return Err(invalid_instruction(
                prototype_index,
                0,
                "case-trait owner",
                "case authority requires a callable-owned prototype",
            ));
        };
        if prototype.case_provenance_anchors.len() > MAX_CASE_ANCHORS {
            return Err(invalid_instruction(
                prototype_index,
                0,
                "case-provenance anchors",
                "case proof anchor budget exceeded",
            ));
        }
        let analysis = callable_analysis(snapshot, callable).map_err(|detail| invalid_instruction(prototype_index, 0, "case-trait owner", detail))?;
        let ordinal_maps = CallableOrdinalMaps::new(prototype_index, analysis)?;
        let parameter_locals = parameter_local_bindings(prototype_index, prototype, analysis, snapshot, &ordinal_maps)?;
        let authority = build_case_authority(image, prototype_index, prototype, analysis, snapshot, &ordinal_maps, &parameter_locals)?;
        prove_case_provenance(
            image,
            prototype_index,
            prototype,
            analysis,
            &ordinal_maps,
            &parameter_locals,
            &authority,
            activation_roles.get(prototype_index).copied().unwrap_or_default(),
        )?;
    }
    Ok(())
}

fn callable_analysis<'a>(snapshot: &'a telos_semantic::SemanticSnapshot, stable_callable: &StableCallableRef) -> Result<&'a CallableAnalysis, String> {
    let callable = from_stable_callable(stable_callable)?;
    let mut found = None;
    for (candidate, analysis) in snapshot.executable_analyses() {
        if candidate == &callable {
            if found.is_some() {
                return Err(format!("callable {stable_callable:?} has multiple executable analyses"));
            }
            found = Some(analysis.as_ref());
        }
    }
    found.ok_or_else(|| format!("callable {stable_callable:?} has no validated executable analysis"))
}

struct CallableOrdinalMaps {
    expression_ids: Vec<ExpressionId>,
    expression_ordinals: BTreeMap<ExpressionId, u32>,
    binding_ordinals: BTreeMap<BindingId, u32>,
}

impl CallableOrdinalMaps {
    fn new(prototype: usize, analysis: &CallableAnalysis) -> Result<Self, ExecutableValidationError> {
        if analysis.expressions.len() > MAX_CASE_ORDINALS || analysis.bindings.len() > MAX_CASE_ORDINALS {
            return Err(invalid_instruction(
                prototype,
                0,
                "case semantic ordinals",
                "callable-local ordinal budget exceeded",
            ));
        }
        let identity_ordinals = telos_semantic::artifact::export::callable_analysis_identity_ordinals(&analysis.callable, analysis)
            .map_err(|error| invalid_instruction(prototype, 0, "case semantic ordinals", error.to_string()))?;
        let mut expression_ids = vec![None; analysis.expressions.len()];
        let mut expression_ordinals = BTreeMap::new();
        for (id, ordinal) in identity_ordinals.expressions() {
            let index = usize::try_from(ordinal)
                .map_err(|_| invalid_instruction(prototype, 0, "case semantic ordinals", "expression ordinal exceeds address space"))?;
            let Some(slot) = expression_ids.get_mut(index) else {
                return Err(invalid_instruction(
                    prototype,
                    0,
                    "case semantic ordinals",
                    "expression ordinal lies outside the canonical projection",
                ));
            };
            if slot.replace(id).is_some() || expression_ordinals.insert(id, ordinal).is_some() {
                return Err(invalid_instruction(
                    prototype,
                    0,
                    "case semantic ordinals",
                    "canonical expression ordinal is duplicated",
                ));
            }
        }
        let expression_ids = expression_ids.into_iter().collect::<Option<Vec<_>>>().ok_or_else(|| {
            invalid_instruction(
                prototype,
                0,
                "case semantic ordinals",
                "canonical expression projection contains an ordinal gap",
            )
        })?;
        let mut binding_ordinals = BTreeMap::new();
        let mut seen_binding_ordinals = BTreeSet::new();
        for (binding, ordinal) in identity_ordinals.bindings() {
            let index =
                usize::try_from(ordinal).map_err(|_| invalid_instruction(prototype, 0, "case semantic ordinals", "binding ordinal exceeds address space"))?;
            if index >= analysis.bindings.len() || !seen_binding_ordinals.insert(ordinal) || binding_ordinals.insert(binding, ordinal).is_some() {
                return Err(invalid_instruction(
                    prototype,
                    0,
                    "case semantic ordinals",
                    "canonical binding ordinal is duplicated or outside its projection",
                ));
            }
        }
        if binding_ordinals.len() != analysis.bindings.len() {
            return Err(invalid_instruction(
                prototype,
                0,
                "case semantic ordinals",
                "canonical binding projection contains an ordinal gap",
            ));
        }
        Ok(Self {
            expression_ids,
            expression_ordinals,
            binding_ordinals,
        })
    }

    fn expression(&self, ordinal: u32) -> Option<ExpressionId> {
        self.expression_ids.get(usize::try_from(ordinal).ok()?).copied()
    }
}

fn parameter_local_bindings(
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    analysis: &CallableAnalysis,
    snapshot: &telos_semantic::SemanticSnapshot,
    ordinals: &CallableOrdinalMaps,
) -> Result<BTreeMap<usize, u32>, ExecutableValidationError> {
    let parameter_signature = snapshot
        .callable_signatures()
        .get(&analysis.callable)
        .ok_or_else(|| invalid_instruction(prototype_index, 0, "case parameter layout", "callable signature is absent"))?;
    if parameter_signature.callable != analysis.callable {
        return Err(invalid_instruction(
            prototype_index,
            0,
            "case parameter layout",
            "canonical callable signature belongs to another owner",
        ));
    }
    if prototype.parameters.rest.is_some()
        || parameter_signature
            .parameters
            .iter()
            .any(|parameter| parameter.rest != telos_ast::ast::RestMode::None)
    {
        return Err(invalid_instruction(
            prototype_index,
            0,
            "case parameter layout",
            "rest-parameter callables are outside the direct provenance profile",
        ));
    }
    // Dispatch binds the selector's positional and labeled arguments before
    // activation. The body prototype uses declaration-order positional frame
    // slots, not the selector's external argument lanes (see method recipes).
    let parameter_count = parameter_signature.parameters.len();
    if usize::try_from(prototype.parameters.fixed_positionals).ok() != Some(parameter_count)
        || usize::try_from(prototype.arity).ok() != Some(parameter_count)
        || !prototype.parameters.fixed_labels.is_empty()
    {
        return Err(invalid_instruction(
            prototype_index,
            0,
            "case parameter layout",
            "flattened body parameter slots or arity disagree with the canonical callable signature",
        ));
    }

    let mut slot_by_parameter = Vec::with_capacity(parameter_count);
    for (index, parameter) in parameter_signature.parameters.iter().enumerate() {
        let expected_index =
            u32::try_from(index).map_err(|_| invalid_instruction(prototype_index, 0, "case parameter layout", "parameter index exceeds portable range"))?;
        if parameter.id.callable != analysis.callable || parameter.id.index != expected_index {
            return Err(invalid_instruction(
                prototype_index,
                0,
                "case parameter layout",
                "canonical signature parameter identity disagrees with declaration order",
            ));
        }
        // Slot zero belongs to the receiver (including a hidden module
        // receiver). External labels do not participate in local placement.
        let slot = index
            .checked_add(1)
            .ok_or_else(|| invalid_instruction(prototype_index, 0, "case parameter layout", "parameter local slot overflowed"))?;
        slot_by_parameter.push(slot);
    }

    let mut by_local = BTreeMap::new();
    for (binding, state) in &analysis.bindings {
        let Some(parameter) = &state.parameter else { continue };
        if parameter.callable != analysis.callable {
            return Err(invalid_instruction(
                prototype_index,
                0,
                "case parameter identity",
                "binding parameter belongs to a different callable",
            ));
        }
        let parameter_index = usize::try_from(parameter.index)
            .map_err(|_| invalid_instruction(prototype_index, 0, "case parameter identity", "parameter index exceeds address space"))?;
        let Some(slot) = slot_by_parameter.get(parameter_index).copied() else {
            return Err(invalid_instruction(
                prototype_index,
                0,
                "case parameter identity",
                "binding parameter is absent from the canonical signature",
            ));
        };
        let binding_ordinal = ordinals
            .binding_ordinals
            .get(binding)
            .copied()
            .ok_or_else(|| invalid_instruction(prototype_index, 0, "case parameter identity", "parameter binding has no callable-local ordinal"))?;
        if by_local.insert(slot, binding_ordinal).is_some() {
            return Err(invalid_instruction(
                prototype_index,
                0,
                "case parameter identity",
                "multiple semantic parameter bindings map to one physical local slot",
            ));
        }
    }
    Ok(by_local)
}

fn build_case_authority(
    image: &ExecutableImageV1,
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    analysis: &CallableAnalysis,
    snapshot: &telos_semantic::SemanticSnapshot,
    ordinals: &CallableOrdinalMaps,
    parameter_locals: &BTreeMap<usize, u32>,
) -> Result<CaseAuthority, ExecutableValidationError> {
    use PortableInstructionV1 as I;

    let pool = image
        .semantic_pools
        .get(usize::try_from(prototype.semantics.0).map_err(|_| invalid_instruction(prototype_index, 0, "semantic pool", "pool index exceeds address space"))?)
        .ok_or_else(|| invalid_instruction(prototype_index, 0, "semantic pool", "prototype semantic pool is absent"))?;
    let mut operations = BTreeMap::new();
    let mut openings = BTreeMap::new();
    let mut payload_fields = BTreeMap::new();
    let mut reads = BTreeMap::new();
    let mut seen_operations = BTreeSet::new();
    let mut checked_calls = BTreeMap::new();
    let mut result_initializations = BTreeMap::new();

    for site in &prototype.case_trait_sites {
        let instruction =
            usize::try_from(site.instruction).map_err(|_| invalid_instruction(prototype_index, 0, "case site", "instruction ordinal exceeds address space"))?;
        let Some(I::InvokeCaseTraitRequirement { slot, case_local, variant }) = prototype.code.get(instruction) else {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case site",
                "site does not identify a case-trait invocation",
            ));
        };
        if !seen_operations.insert(site.operation) {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case site",
                "one semantic operation is attached to multiple bytecode instructions",
            ));
        }
        let expression_id = ordinals.expression(site.operation).ok_or_else(|| {
            invalid_instruction(
                prototype_index,
                instruction,
                "case operation",
                "operation ordinal is absent from its owning callable",
            )
        })?;
        let expression = analysis
            .expressions
            .get(&expression_id)
            .ok_or_else(|| invalid_instruction(prototype_index, instruction, "case operation", "operation expression analysis is absent"))?;
        if !matches!(expression.status, AnalysisStatus::Ready) || expression.causal_invalidity != CausalInvalidity::Clean {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case operation",
                "operation expression is not ready and clean",
            ));
        }
        let dispatch = expression.case_trait_dispatch.as_deref().ok_or_else(|| {
            invalid_instruction(
                prototype_index,
                instruction,
                "case operation",
                "operation ordinal has no checked case-trait certificate",
            )
        })?;
        if expression.checked_case_operator.is_some_and(|operator| operator != dispatch.operator)
            || (dispatch.operator == CaseTraitOperator::Equal && expression.checked_case_operator.is_none())
        {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case operation",
                "independent operator identity disagrees with certificate",
            ));
        }
        let variant_target = pool
            .variant_targets
            .get(usize::from(*variant))
            .ok_or_else(|| invalid_instruction(prototype_index, instruction, "case variant", "variant target is absent from the semantic pool"))?;
        if variant_target != &to_stable_variant(&dispatch.variant) {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case variant",
                "instruction variant disagrees with the exact operation certificate",
            ));
        }
        let invocation = pool.trait_requirement_invocations.get(usize::from(*slot)).ok_or_else(|| {
            invalid_instruction(
                prototype_index,
                instruction,
                "case invocation",
                "invocation index is absent from the semantic pool",
            )
        })?;
        if invocation.requirement_slot != dispatch.slot
            || !trait_family_requirement_matches(&invocation.requirement, &dispatch.requirement)
            || invocation.call_environment.is_some()
        {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case invocation",
                "invocation requirement, witness slot, or call environment disagrees with the exact operation certificate",
            ));
        }

        let match_ordinal = ordinals
            .expression_ordinals
            .get(&dispatch.match_expression)
            .copied()
            .ok_or_else(|| invalid_instruction(prototype_index, instruction, "case match", "match expression is outside the owning callable"))?;
        let left_ordinal = ordinals.expression_ordinals.get(&dispatch.left_expression).copied().ok_or_else(|| {
            invalid_instruction(
                prototype_index,
                instruction,
                "case operand",
                "left operand expression is outside the owning callable",
            )
        })?;
        let right_ordinal = ordinals.expression_ordinals.get(&dispatch.right_expression).copied().ok_or_else(|| {
            invalid_instruction(
                prototype_index,
                instruction,
                "case operand",
                "right operand expression is outside the owning callable",
            )
        })?;
        let key = MatchArmKey {
            match_expression: match_ordinal,
            arm: dispatch.arm_index,
        };
        let witness_local = usize::from(*case_local);
        let pattern = resolve_case_pattern(prototype_index, instruction, analysis, ordinals, &dispatch.match_expression, dispatch)?;
        let scrutinee_id = pattern.scrutinee_expression;
        let scrutinee_expression = analysis.expressions.get(&scrutinee_id).ok_or_else(|| {
            invalid_instruction(
                prototype_index,
                instruction,
                "case match scrutinee",
                "exact match scrutinee expression analysis is absent",
            )
        })?;
        let scrutinee_expression_ordinal = ordinals.expression_ordinals.get(&scrutinee_id).copied().ok_or_else(|| {
            invalid_instruction(
                prototype_index,
                instruction,
                "case match scrutinee",
                "scrutinee expression is outside the owning callable",
            )
        })?;
        if !matches!(scrutinee_expression.status, AnalysisStatus::Ready) || scrutinee_expression.causal_invalidity != CausalInvalidity::Clean {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case match scrutinee",
                "scrutinee expression is not ready and clean",
            ));
        }
        let scrutinee_binding_id = scrutinee_expression.binding_read.ok_or_else(|| {
            invalid_instruction(
                prototype_index,
                instruction,
                "case match scrutinee",
                "direct profile requires the exact scrutinee expression to be a binding read",
            )
        })?;
        let scrutinee_binding = ordinals.binding_ordinals.get(&scrutinee_binding_id).copied().ok_or_else(|| {
            invalid_instruction(
                prototype_index,
                instruction,
                "case match scrutinee",
                "scrutinee binding is outside the owning callable",
            )
        })?;
        let scrutinee_local = parameter_locals
            .iter()
            .find_map(|(slot, binding)| (*binding == scrutinee_binding).then_some(*slot))
            .ok_or_else(|| {
                invalid_instruction(
                    prototype_index,
                    instruction,
                    "case match scrutinee",
                    "direct profile has no validated physical local for the scrutinee binding",
                )
            })?;

        let opening = CaseOpening {
            key,
            variant: to_stable_variant(&dispatch.variant),
            constructor_parameter: dispatch.constructor_parameter,
            scrutinee_expression: scrutinee_expression_ordinal,
            scrutinee_binding,
            scrutinee_local,
            witness_local,
        };
        if let Some(previous) = openings.get(&key)
            && previous != &opening
        {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case match",
                "operations in one match arm disagree on case identity or parameter provenance",
            ));
        }
        openings.insert(key, opening);
        insert_read_authority(
            prototype_index,
            instruction,
            &mut reads,
            scrutinee_expression_ordinal,
            scrutinee_binding,
            ReadRole::Scrutinee { key, local: scrutinee_local },
        )?;

        let mut resolve_operand = |expression_ordinal| {
            case_operand_for_expression(
                analysis,
                snapshot,
                ordinals,
                prototype_index,
                instruction,
                expression_ordinal,
                key,
                dispatch,
                &pattern.binding_fields,
                parameter_locals,
                &mut reads,
                &mut payload_fields,
                &mut checked_calls,
                &mut result_initializations,
            )
        };
        let left = resolve_operand(left_ordinal)?;
        let right = resolve_operand(right_ordinal)?;
        let operation = CaseOperation {
            instruction,
            key,
            variant: to_stable_variant(&dispatch.variant),
            constructor_parameter: dispatch.constructor_parameter,
            witness_local,
            invocation_index: *slot,
            left,
            right,
        };
        if operations.insert(instruction, operation).is_some() {
            return Err(invalid_instruction(prototype_index, instruction, "case site", "duplicate executable case site"));
        }
    }

    for (instruction, opcode) in prototype.code.iter().enumerate() {
        if matches!(opcode, I::InvokeCaseTraitRequirement { .. }) && !operations.contains_key(&instruction) {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case site",
                "case-trait instruction has no exact callable operation row",
            ));
        }
    }
    if operations.is_empty() {
        return Err(invalid_instruction(
            prototype_index,
            0,
            "case provenance",
            "case anchors have no certified operation sites",
        ));
    }
    let mut anchored_calls = BTreeSet::new();
    for anchor in &prototype.case_provenance_anchors {
        if let PortableCaseAnchorKindV1::CheckedCall { expression, .. } = anchor.kind {
            if !checked_calls.contains_key(&expression) || !anchored_calls.insert(expression) {
                return Err(invalid_instruction(
                    prototype_index,
                    anchor.instruction as usize,
                    "case checked call",
                    "checked call anchor has no unique operand authority",
                ));
            }
        }
    }
    if anchored_calls.len() != checked_calls.len() {
        return Err(invalid_instruction(
            prototype_index,
            0,
            "case checked call",
            "checked call operand lacks an exact executable anchor",
        ));
    }
    let mut anchored_initializations = BTreeSet::new();
    for anchor in &prototype.case_provenance_anchors {
        if let PortableCaseAnchorKindV1::BindingInitialization { binding, producer_expression } = anchor.kind {
            let Some(init_auth) = result_initializations.get(&binding) else {
                return Err(invalid_instruction(
                    prototype_index,
                    anchor.instruction as usize,
                    "case binding initialization",
                    "binding initialization anchor has no matching semantic authority",
                ));
            };
            if init_auth.producer != producer_expression {
                return Err(invalid_instruction(
                    prototype_index,
                    anchor.instruction as usize,
                    "case binding initialization",
                    "binding initialization anchor producer disagrees with semantic relation",
                ));
            }
            if !anchored_initializations.insert(binding) {
                return Err(invalid_instruction(
                    prototype_index,
                    anchor.instruction as usize,
                    "case binding initialization",
                    "duplicate binding initialization anchor",
                ));
            }
        }
    }
    if anchored_initializations.len() != result_initializations.len() {
        return Err(invalid_instruction(
            prototype_index,
            0,
            "case binding initialization",
            "certified result binding lacks an initialization anchor",
        ));
    }
    Ok(CaseAuthority {
        operations,
        openings,
        payload_fields,
        reads,
        checked_calls,
        result_initializations,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CarrierShape {
    Direct,
    Applied { origin: TypeId },
}

struct CasePatternAuthority {
    scrutinee_expression: ExpressionId,
    binding_fields: BTreeMap<u32, (u32, CarrierShape)>,
}

fn resolve_case_pattern(
    prototype: usize,
    instruction: usize,
    analysis: &CallableAnalysis,
    ordinals: &CallableOrdinalMaps,
    match_expression: &ExpressionId,
    dispatch: &telos_semantic::checker::analysis::CaseTraitDispatch,
) -> Result<CasePatternAuthority, ExecutableValidationError> {
    let match_resolution = analysis
        .match_resolutions
        .get(match_expression)
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case match", "checked match resolution is absent"))?;
    let scrutinee_expression = match_resolution.scrutinee_expression.ok_or_else(|| {
        invalid_instruction(
            prototype,
            instruction,
            "case match scrutinee",
            "semantic artifact lacks the exact match scrutinee relation",
        )
    })?;
    if !ordinals.expression_ordinals.contains_key(&scrutinee_expression) {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case match scrutinee",
            "match scrutinee expression belongs to a different callable",
        ));
    }
    let arm = match_resolution
        .arms
        .get(
            usize::try_from(dispatch.arm_index)
                .map_err(|_| invalid_instruction(prototype, instruction, "case match arm", "arm index exceeds address space"))?,
        )
        .filter(|arm| arm.arm_index == dispatch.arm_index)
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case match arm", "certified match arm is absent"))?;
    let PatternResolution::Variant(pattern) = &arm.pattern else {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case pattern",
            "direct profile requires one top-level variant pattern",
        ));
    };
    if pattern.blocked.is_some() {
        return Err(invalid_instruction(prototype, instruction, "case pattern", "variant candidate set is blocked"));
    }
    if pattern.candidates.len() > MAX_CASE_FIELDS {
        return Err(invalid_instruction(prototype, instruction, "case pattern", "variant candidate budget exceeded"));
    }
    let candidates = pattern
        .candidates
        .iter()
        .filter(|candidate| candidate.variant == dispatch.variant)
        .collect::<Vec<_>>();
    let [candidate] = candidates.as_slice() else {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case pattern",
            "certified variant does not identify one unique top-level candidate",
        ));
    };
    let instantiation = candidate
        .case_instantiation
        .as_ref()
        .filter(|instantiation| instantiation.variant == dispatch.variant)
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case pattern", "variant candidate has no exact case instantiation"))?;
    let rigid = instantiation.local_rigids.get(&dispatch.constructor_parameter).ok_or_else(|| {
        invalid_instruction(
            prototype,
            instruction,
            "case parameter",
            "case instantiation has no rigid for the certified constructor parameter",
        )
    })?;

    let mut binding_fields = BTreeMap::new();
    let mut seen_fields = BTreeSet::new();
    for field in candidate.fields.iter() {
        if field.field.variant != dispatch.variant || !seen_fields.insert(field.field.index) {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case payload",
                "candidate field identities are foreign or duplicated",
            ));
        }
        let field_position = usize::try_from(field.field.index)
            .map_err(|_| invalid_instruction(prototype, instruction, "case payload", "field ordinal exceeds address space"))?;
        let payload_type = instantiation.payload_types.get(field_position).ok_or_else(|| {
            invalid_instruction(
                prototype,
                instruction,
                "case payload",
                "field is absent from the exact case-instantiation payload types",
            )
        })?;
        let Some(shape) = local_carrier_shape(payload_type, rigid) else { continue };
        if field.local_type.as_ref().and_then(|ty| local_carrier_shape(ty, rigid)) != Some(shape) {
            continue;
        }
        let PatternResolution::Binding { binding, .. } = field.child.as_ref() else {
            continue;
        };
        let binding_ordinal = ordinals
            .binding_ordinals
            .get(binding)
            .copied()
            .ok_or_else(|| invalid_instruction(prototype, instruction, "case payload", "direct pattern binding is outside the owning callable"))?;
        let mut arm_binding = arm.bindings.iter().filter(|candidate| candidate.binding == *binding);
        let Some(exact_binding) = arm_binding.next() else {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case payload",
                "direct field binding is absent from the certified arm binding list",
            ));
        };
        if arm_binding.next().is_some() || exact_binding.local_type.as_ref().and_then(|ty| local_carrier_shape(ty, rigid)) != Some(shape) {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case payload",
                "direct field binding is duplicated or has a different local type shape",
            ));
        }
        if binding_fields.insert(binding_ordinal, (field.field.index, shape)).is_some() {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case payload",
                "one binding is attached to multiple candidate fields",
            ));
        }
    }
    Ok(CasePatternAuthority {
        scrutinee_expression,
        binding_fields,
    })
}

fn local_carrier_shape(
    ty: &LocalType<telos_semantic::types::proof::ProofRigidOrdinal, telos_semantic::types::proof::ProofFieldKey>,
    rigid: &telos_semantic::types::proof::ProofRigidOrdinal,
) -> Option<CarrierShape> {
    match ty {
        LocalType::Rigid(found) if found == rigid => Some(CarrierShape::Direct),
        LocalType::Applied { origin, arguments } => match (origin.as_ref(), arguments.as_ref()) {
            (LocalType::Canonical(origin), [LocalType::Rigid(found)]) if found == rigid => Some(CarrierShape::Applied { origin: *origin }),
            _ => None,
        },
        _ => None,
    }
}

fn insert_payload_authority(
    prototype: usize,
    instruction: usize,
    key: MatchArmKey,
    operand: &PayloadOperand,
    reads: &mut BTreeMap<u32, ReadAuthority>,
    payload_fields: &mut BTreeMap<(MatchArmKey, u32), u32>,
) -> Result<(), ExecutableValidationError> {
    if payload_fields
        .insert((key, operand.binding), operand.field)
        .is_some_and(|previous| previous != operand.field)
    {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case payload",
            "one binding has conflicting payload fields",
        ));
    }
    insert_read_authority(
        prototype,
        instruction,
        reads,
        operand.expression,
        operand.binding,
        ReadRole::Operand { key, field: operand.field },
    )
}

fn register_checked_call_authority(
    analysis: &CallableAnalysis,
    snapshot: &telos_semantic::SemanticSnapshot,
    ordinals: &CallableOrdinalMaps,
    prototype: usize,
    instruction: usize,
    expression_ordinal: u32,
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    key: MatchArmKey,
    dispatch: &CaseTraitDispatch,
    binding_fields: &BTreeMap<u32, (u32, CarrierShape)>,
    parameter_locals: &BTreeMap<usize, u32>,
    reads: &mut BTreeMap<u32, ReadAuthority>,
    payload_fields: &mut BTreeMap<(MatchArmKey, u32), u32>,
    checked_calls: &mut BTreeMap<u32, CheckedCallAuthority>,
) -> Result<(), ExecutableValidationError> {
    let transfer = expression
        .checked_case_call_transfer
        .as_ref()
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case checked call", "producer has no checked case-call transfer"))?;
    let bad = |detail| invalid_instruction(prototype, instruction, "case checked call", detail);
    if transfer.match_expression != dispatch.match_expression
        || transfer.arm_index != dispatch.arm_index
        || transfer.variant != dispatch.variant
        || transfer.constructor_parameter != dispatch.constructor_parameter
        || expression.callable.as_ref() != Some(&transfer.target)
        || !transfer.target.is_module_function()
    {
        return Err(bad("checked call does not belong to this exact case and resolved module callable"));
    }
    let store = &snapshot.store;
    let specialization = expression
        .call_specialization
        .as_ref()
        .ok_or_else(|| bad("checked call specialization is absent"))?;
    let [(binder, StaticArgument::Term(case_type))] = specialization.bindings.as_ref() else {
        return Err(bad("checked-call profile requires exactly one proper-type specialization"));
    };
    if specialization.callable != transfer.target
        || *binder != transfer.binder
        || !specialization.conformances.is_empty()
        || !matches!(store.get(*case_type), TypeData::Parameter(parameter) if *parameter == transfer.constructor_parameter)
        || expression.knowledge.ty() != Some(*case_type)
    {
        return Err(bad("checked call specialization does not carry the exact case parameter"));
    }
    let signature = snapshot
        .callable_signatures()
        .get(&transfer.target)
        .ok_or_else(|| bad("callee signature is absent"))?;
    let generics = signature.generics.as_ref().ok_or_else(|| bad("callee generic signature is absent"))?;
    if signature.callable != transfer.target
        || generics.parameters.as_ref() != [transfer.binder]
        || signature.implementation != telos_common::modifier::ImplementationKind::Telos
        || !signature
            .declared_return
            .canonical_type()
            .is_some_and(|ty| matches!(store.get(ty), TypeData::Parameter(parameter) if *parameter == transfer.binder))
    {
        return Err(bad("callee must declare exactly one generic binder and return that binder"));
    }
    let binder_data = store.type_parameter(transfer.binder);
    if binder_data.kind != KindId::TYPE
        || binder_data.value_classifier.is_some()
        || binder_data.mode != telos_semantic::types::parameter::GenericParameterMode::Single
        || !matches!(&binder_data.owner, telos_semantic::types::parameter::TypeParameterOwner::Callable(owner) if owner == &transfer.target)
    {
        return Err(bad("callee binder is not an exact proper-type parameter"));
    }
    if signature.parameters.len() != transfer.argument_bindings.len() || signature.parameters.is_empty() || signature.parameters.len() > u8::MAX as usize {
        return Err(bad("checked call has unsupported arity"));
    }
    if signature.selector.slots.len() != signature.parameters.len()
        || !signature
            .selector
            .slots
            .iter()
            .zip(signature.parameters.iter())
            .all(|(slot, formal)| match slot {
                telos_common::selector::SelectorSlot::Positional => formal.external_label.is_none(),
                telos_common::selector::SelectorSlot::Label(label) => formal.external_label.as_deref() == Some(label.as_str()),
            })
    {
        return Err(bad("selector slots disagree with the fixed formal signature"));
    }
    let mut args = Vec::with_capacity(signature.parameters.len());
    let mut carriers = 0;
    for (index, (actual, formal)) in transfer.argument_bindings.iter().zip(signature.parameters.iter()).enumerate() {
        // The fixed module-call opcode pushes actual values in selector order.
        // Do not admit reordered, expanded or rest arguments in this profile.
        if actual.argument_index != index || actual.formal_index != index || formal.rest != telos_ast::ast::RestMode::None {
            return Err(bad("checked call has unsupported actual/formal mapping or rest parameter"));
        }
        let actual_ordinal = ordinals
            .expression_ordinals
            .get(&actual.argument_expression)
            .copied()
            .ok_or_else(|| bad("argument is outside the owning callable"))?;
        let row = analysis
            .expressions
            .get(&actual.argument_expression)
            .ok_or_else(|| bad("argument expression is absent"))?;
        if !matches!(row.status, AnalysisStatus::Ready) || row.causal_invalidity != CausalInvalidity::Clean {
            return Err(bad("argument is not ready and clean"));
        }
        let binding = row
            .binding_read
            .and_then(|id| ordinals.binding_ordinals.get(&id).copied())
            .ok_or_else(|| bad("argument is not an exact binding read"))?;
        let formal_type = formal.declared_type.canonical_type().ok_or_else(|| bad("formal type is absent"))?;
        let actual_type = row.knowledge.ty().ok_or_else(|| bad("actual type is absent"))?;
        if *actual == transfer.carrier {
            carriers += 1;
            let (field, shape) = binding_fields
                .get(&binding)
                .copied()
                .ok_or_else(|| bad("carrier is not a payload of the exact case"))?;
            match shape {
                CarrierShape::Direct
                    if matches!(store.get(formal_type), TypeData::Parameter(parameter) if *parameter == transfer.binder) && actual_type == *case_type => {}
                CarrierShape::Applied { origin } => {
                    let TypeData::Applied {
                        origin: formal_origin,
                        arguments,
                    } = store.get(formal_type)
                    else {
                        return Err(bad("carrier formal is not applied"));
                    };
                    let [StaticArgument::Term(formal_argument)] = arguments.as_ref() else {
                        return Err(bad("carrier formal is not unary"));
                    };
                    let TypeData::Applied {
                        origin: actual_origin,
                        arguments,
                    } = store.get(actual_type)
                    else {
                        return Err(bad("carrier actual is not applied"));
                    };
                    let [StaticArgument::Term(actual_argument)] = arguments.as_ref() else {
                        return Err(bad("carrier actual is not unary"));
                    };
                    let TypeData::Nominal { declaration } = store.get(origin) else {
                        return Err(bad("carrier origin is not nominal"));
                    };
                    let parameters = store.type_parameters_for_owner(&telos_semantic::types::parameter::TypeParameterOwner::Declaration(declaration.clone()));
                    let [nominal_parameter] = parameters.as_slice() else {
                        return Err(bad("carrier nominal is not unary"));
                    };
                    let nominal = store.type_parameter(*nominal_parameter);
                    if *formal_origin != origin
                        || *actual_origin != origin
                        || *actual_argument != *case_type
                        || !matches!(store.get(*formal_argument), TypeData::Parameter(parameter) if *parameter == transfer.binder)
                        || nominal.kind != KindId::TYPE
                        || nominal.value_classifier.is_some()
                        || nominal.mode != telos_semantic::types::parameter::GenericParameterMode::Single
                        || nominal.variance != telos_semantic::types::variance::Variance::Invariant
                    {
                        return Err(bad("applied carrier does not preserve the exact invariant case parameter"));
                    }
                }
                _ => return Err(bad("direct carrier does not match the callee binder")),
            }
            let operand = PayloadOperand {
                expression: actual_ordinal,
                binding,
                field,
            };
            insert_payload_authority(prototype, instruction, key, &operand, reads, payload_fields)?;
            args.push(CallArgumentAuthority::Carrier(operand));
        } else {
            if store.contains_type_parameter(formal_type, transfer.binder) || actual_type != formal_type {
                return Err(bad("noncarrier formal is not independently typed"));
            }
            let local = parameter_locals
                .iter()
                .find_map(|(local, id)| (*id == binding).then_some(*local))
                .ok_or_else(|| bad("noncarrier argument is not a checked caller parameter"))?;
            insert_read_authority(prototype, instruction, reads, actual_ordinal, binding, ReadRole::CallArgument { local })?;
            args.push(CallArgumentAuthority::Parameter {
                expression: actual_ordinal,
                binding,
            });
        }
    }
    if carriers != 1 {
        return Err(bad("checked call must have exactly one certified carrier"));
    }
    let mut exporter = telos_semantic::metadata::MetadataExporter::new(store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic);
    let binder = exporter
        .export_type_parameter(transfer.binder)
        .map_err(|_| bad("callee binder cannot be exported"))?;
    let case_parameter = exporter
        .export_type_parameter(transfer.constructor_parameter)
        .map_err(|_| bad("case parameter cannot be exported"))?;
    let authority = CheckedCallAuthority {
        key,
        variant: to_stable_variant(&transfer.variant),
        constructor_parameter: transfer.constructor_parameter,
        target: to_stable_callable(&transfer.target),
        lookup_owner: to_stable_declaration(transfer.target.declaration_owner()),
        operation: crate::artifact::semantic::portable_operation(&crate::modules::semantic_lowering::behavioral_operation(&transfer.target)),
        binder: crate::artifact::semantic::portable_type_parameter(&binder),
        case_parameter: crate::artifact::semantic::portable_type_parameter(&case_parameter),
        arguments: args,
    };
    if checked_calls
        .insert(expression_ordinal, authority.clone())
        .is_some_and(|previous| previous != authority)
    {
        return Err(bad("checked call has conflicting case authority"));
    }
    Ok(())
}

fn case_operand_for_expression(
    analysis: &CallableAnalysis,
    snapshot: &telos_semantic::SemanticSnapshot,
    ordinals: &CallableOrdinalMaps,
    prototype: usize,
    instruction: usize,
    expression_ordinal: u32,
    key: MatchArmKey,
    dispatch: &CaseTraitDispatch,
    binding_fields: &BTreeMap<u32, (u32, CarrierShape)>,
    parameter_locals: &BTreeMap<usize, u32>,
    reads: &mut BTreeMap<u32, ReadAuthority>,
    payload_fields: &mut BTreeMap<(MatchArmKey, u32), u32>,
    checked_calls: &mut BTreeMap<u32, CheckedCallAuthority>,
    result_initializations: &mut BTreeMap<u32, CaseBindingInitializationAuthority>,
) -> Result<CaseOperand, ExecutableValidationError> {
    let expression_id = ordinals
        .expression(expression_ordinal)
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case operand", "operand expression ordinal is absent"))?;
    let expression = analysis
        .expressions
        .get(&expression_id)
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case operand", "operand expression analysis is absent"))?;
    if !matches!(expression.status, AnalysisStatus::Ready) || expression.causal_invalidity != CausalInvalidity::Clean {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case operand",
            "operand expression is not ready and clean",
        ));
    }
    if expression.checked_case_call_transfer.is_some() {
        register_checked_call_authority(
            analysis,
            snapshot,
            ordinals,
            prototype,
            instruction,
            expression_ordinal,
            expression,
            key,
            dispatch,
            binding_fields,
            parameter_locals,
            reads,
            payload_fields,
            checked_calls,
        )?;
        return Ok(CaseOperand::CheckedCall {
            expression: expression_ordinal,
        });
    }
    if let Some(binding_id) = expression.binding_read
        && let Some(result_binding) = analysis.checked_case_result_bindings.get(&binding_id)
    {
        let binding = ordinals.binding_ordinals.get(&binding_id).copied().ok_or_else(|| {
            invalid_instruction(
                prototype,
                instruction,
                "case binding initialization",
                "result binding is outside the owning callable",
            )
        })?;
        let binding_state = analysis
            .bindings
            .get(&binding_id)
            .ok_or_else(|| invalid_instruction(prototype, instruction, "case binding initialization", "result binding state is absent"))?;
        if binding_state.mutable
            || binding_state.parameter.is_some()
            || binding_state.initialization != telos_semantic::checker::flow::InitializationState::DefinitelyInitialized
            || binding_state.causal_invalidity != CausalInvalidity::Clean
            || !matches!(
                binding_state.consistency,
                telos_semantic::checker::binding::BindingConsistency::Unconstrained | telos_semantic::checker::binding::BindingConsistency::Validated
            )
            || !binding_state
                .current
                .ty()
                .is_some_and(|ty| matches!(snapshot.store.get(ty), TypeData::Parameter(parameter) if *parameter == dispatch.constructor_parameter))
        {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case binding initialization",
                "result binding lacks immutable, initialized, validated local case-parameter authority",
            ));
        }
        if result_binding.binding != binding_id
            || result_binding.match_expression != dispatch.match_expression
            || result_binding.arm_index != dispatch.arm_index
            || result_binding.variant != dispatch.variant
            || result_binding.constructor_parameter != dispatch.constructor_parameter
        {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case binding initialization",
                "result binding does not belong to this exact case subject",
            ));
        }
        let producer = ordinals.expression_ordinals.get(&result_binding.producer).copied().ok_or_else(|| {
            invalid_instruction(
                prototype,
                instruction,
                "case binding initialization",
                "result producer is outside the owning callable",
            )
        })?;
        let producer_expr = analysis
            .expressions
            .get(&result_binding.producer)
            .ok_or_else(|| invalid_instruction(prototype, instruction, "case binding initialization", "result producer analysis is absent"))?;
        if !matches!(producer_expr.status, AnalysisStatus::Ready) || producer_expr.causal_invalidity != CausalInvalidity::Clean {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case binding initialization",
                "result producer expression is not ready and clean",
            ));
        }
        register_checked_call_authority(
            analysis,
            snapshot,
            ordinals,
            prototype,
            instruction,
            producer,
            producer_expr,
            key,
            dispatch,
            binding_fields,
            parameter_locals,
            reads,
            payload_fields,
            checked_calls,
        )?;
        let init_auth = CaseBindingInitializationAuthority {
            binding,
            producer,
            key,
            constructor_parameter: dispatch.constructor_parameter,
        };
        if result_initializations.insert(binding, init_auth.clone()).is_some_and(|prev| prev != init_auth) {
            return Err(invalid_instruction(
                prototype,
                instruction,
                "case binding initialization",
                "result binding has conflicting initialization authority",
            ));
        }
        insert_read_authority(
            prototype,
            instruction,
            reads,
            expression_ordinal,
            binding,
            ReadRole::CorrelatedResult { key, binding, producer },
        )?;
        return Ok(CaseOperand::CheckedResultBinding {
            expression: expression_ordinal,
            binding,
            producer,
        });
    }
    let binding = expression
        .binding_read
        .and_then(|id| ordinals.binding_ordinals.get(&id).copied())
        .ok_or_else(|| {
            invalid_instruction(
                prototype,
                instruction,
                "case operand",
                "direct profile accepts only exact pattern-binding reads",
            )
        })?;
    let Some((field, CarrierShape::Direct)) = binding_fields.get(&binding).copied() else {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case operand",
            "operand binding is not a direct payload binding of this exact case candidate",
        ));
    };
    let operand = PayloadOperand {
        expression: expression_ordinal,
        binding,
        field,
    };
    insert_payload_authority(prototype, instruction, key, &operand, reads, payload_fields)?;
    Ok(CaseOperand::Direct(operand))
}

fn insert_read_authority(
    prototype: usize,
    instruction: usize,
    reads: &mut BTreeMap<u32, ReadAuthority>,
    expression: u32,
    binding: u32,
    role: ReadRole,
) -> Result<(), ExecutableValidationError> {
    match reads.get_mut(&expression) {
        Some(existing) if existing.binding == binding => {
            existing.roles.insert(role);
            Ok(())
        }
        Some(_) => Err(invalid_instruction(
            prototype,
            instruction,
            "case binding read",
            "one expression ordinal has conflicting binding identities",
        )),
        None => {
            reads.insert(
                expression,
                ReadAuthority {
                    binding,
                    roles: BTreeSet::from([role]),
                },
            );
            Ok(())
        }
    }
}

fn prove_case_provenance(
    image: &ExecutableImageV1,
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    analysis: &CallableAnalysis,
    ordinals: &CallableOrdinalMaps,
    parameter_locals: &BTreeMap<usize, u32>,
    authority: &CaseAuthority,
    activation_roles: PrototypeActivationRoles,
) -> Result<(), ExecutableValidationError> {
    use PortableInstructionV1 as I;

    let code_len = prototype.code.len();
    if code_len == 0 {
        return Err(invalid_instruction(
            prototype_index,
            0,
            "case provenance",
            "case-bearing prototype has empty code",
        ));
    }
    if prototype.case_provenance_anchors.len() > MAX_CASE_ANCHORS {
        return Err(invalid_instruction(prototype_index, 0, "case provenance", "case proof anchor budget exceeded"));
    }
    let entry_slots = super::prototype_entry_slots(prototype_index, prototype)?;
    let frame_budget = usize::try_from(prototype.max_slots)
        .map_err(|_| invalid_instruction(prototype_index, 0, "case provenance", "prototype frame size exceeds address space"))?;
    let state_cells = code_len
        .checked_mul(frame_budget.max(1))
        .ok_or_else(|| invalid_instruction(prototype_index, 0, "case provenance", "state-cell accounting overflowed"))?;
    if state_cells > MAX_CASE_STATE_CELLS {
        return Err(invalid_instruction(
            prototype_index,
            0,
            "case provenance",
            "case proof state-cell budget exceeded",
        ));
    }

    let mut initial = CaseState {
        locals: vec![ValueFact::Unknown; entry_slots],
        stack: Vec::new(),
        witnesses: BTreeMap::new(),
        fresh_reservations: BTreeMap::new(),
    };
    for (local, binding) in parameter_locals {
        let Some(value) = initial.locals.get_mut(*local) else {
            return Err(invalid_instruction(
                prototype_index,
                0,
                "case parameter local",
                "canonical parameter local exceeds the prototype entry frame",
            ));
        };
        *value = ValueFact::Parameter { binding: *binding };
    }
    let mut incoming: Vec<Option<CaseState>> = vec![None; code_len];
    let first = incoming
        .first_mut()
        .ok_or_else(|| invalid_instruction(prototype_index, 0, "case provenance", "case-bearing prototype has no entry instruction"))?;
    *first = Some(initial);
    let mut pending = VecDeque::from([0usize]);
    let mut consumed_anchors = BTreeSet::new();
    let mut work_steps = 0usize;
    let mut work_cells = 0usize;

    while let Some(index) = pending.pop_front() {
        work_steps = work_steps
            .checked_add(1)
            .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance", "worklist step count overflowed"))?;
        if work_steps > MAX_CASE_WORKLIST_STEPS {
            return Err(invalid_instruction(
                prototype_index,
                index,
                "case provenance",
                "case proof worklist step budget exceeded",
            ));
        }
        let mut state = incoming
            .get(index)
            .and_then(Option::as_ref)
            .cloned()
            .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance", "reachable instruction has no incoming proof state"))?;
        work_cells = work_cells
            .checked_add(
                state
                    .locals
                    .len()
                    .checked_add(state.stack.len())
                    .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance", "state size overflowed"))?,
            )
            .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance", "work-cell count overflowed"))?;
        if work_cells > MAX_CASE_WORK_CELLS {
            return Err(invalid_instruction(
                prototype_index,
                index,
                "case provenance",
                "case proof work-cell budget exceeded",
            ));
        }
        let instruction = prototype
            .code
            .get(index)
            .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance", "instruction is absent"))?;

        match instruction {
            I::GetLocal { operand0 } => {
                let local = usize::from(*operand0);
                let fact = state
                    .locals
                    .get(local)
                    .cloned()
                    .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance local", "GetLocal is outside the tracked local prefix"))?;
                let mut result = fact;
                if let Some(anchor) = anchor_at(prototype, index) {
                    match anchor.kind {
                        PortableCaseAnchorKindV1::BindingRead { expression } => {
                            result = validate_binding_read(prototype_index, index, local, expression, result, analysis, ordinals, authority)?;
                            consumed_anchors.insert(index);
                        }
                        _ => {
                            return Err(invalid_instruction(
                                prototype_index,
                                index,
                                "case provenance anchor",
                                "unsupported anchor kind on GetLocal",
                            ));
                        }
                    }
                }
                state.stack.push(result);
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            I::SetLocal { operand0 } => {
                let local = usize::from(*operand0);
                if state.stack.is_empty() {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case provenance stack",
                        "SetLocal has no tracked source value",
                    ));
                }
                let anchor = anchor_at(prototype, index).map(|anchor| anchor.kind);
                let new_fact = match anchor {
                    Some(PortableCaseAnchorKindV1::BindingInitialization { binding, producer_expression }) => {
                        let init_auth = authority.result_initializations.get(&binding).ok_or_else(|| {
                            invalid_instruction(
                                prototype_index,
                                index,
                                "case binding initialization",
                                "binding initialization anchor has no certified semantic authority",
                            )
                        })?;
                        if init_auth.producer != producer_expression {
                            return Err(invalid_instruction(
                                prototype_index,
                                index,
                                "case binding initialization",
                                "binding initialization anchor disagrees with certified producer",
                            ));
                        }
                        if state.witnesses.contains_key(&local) {
                            return Err(invalid_instruction(
                                prototype_index,
                                index,
                                "case binding initialization",
                                "binding initialization cannot overwrite a live case witness slot",
                            ));
                        }
                        let reserved = state.fresh_reservations.remove(&local).is_some();
                        let current_local = state.locals.get(local).ok_or_else(|| {
                            invalid_instruction(prototype_index, index, "case provenance local", "SetLocal is outside the tracked local prefix")
                        })?;
                        if !reserved || *current_local != ValueFact::Unknown {
                            return Err(invalid_instruction(
                                prototype_index,
                                index,
                                "case binding initialization",
                                "initialization target is not freshly reserved on every incoming path",
                            ));
                        }
                        let Some(ValueFact::CorrelatedCallResult { origin, expression }) = state.stack.last().cloned() else {
                            return Err(invalid_instruction(
                                prototype_index,
                                index,
                                "case binding initialization",
                                "initialization source is not a certified checked case-call result",
                            ));
                        };
                        if expression != producer_expression
                            || origin.match_expression != init_auth.key.match_expression
                            || origin.arm != init_auth.key.arm
                            || origin.constructor_parameter != init_auth.constructor_parameter
                        {
                            return Err(invalid_instruction(
                                prototype_index,
                                index,
                                "case binding initialization",
                                "initialization source disagrees with the certified producer or case subject",
                            ));
                        }
                        if !state.witnesses.values().any(|witness| witness.origin == origin) {
                            return Err(invalid_instruction(
                                prototype_index,
                                index,
                                "case binding initialization",
                                "case witness for initialized result binding is not live",
                            ));
                        }
                        consumed_anchors.insert(index);
                        ValueFact::InitializedCaseResultBinding {
                            origin,
                            producer: producer_expression,
                            binding,
                        }
                    }
                    Some(_) => {
                        return Err(invalid_instruction(
                            prototype_index,
                            index,
                            "case provenance anchor",
                            "unsupported anchor kind on SetLocal",
                        ));
                    }
                    None => {
                        state.fresh_reservations.remove(&local);
                        let old_origin = state
                            .witnesses
                            .get(&local)
                            .map(|witness| witness.origin)
                            .or_else(|| state.locals.get(local).and_then(fact_origin));
                        if let Some(origin) = old_origin {
                            state.kill_origin(origin);
                        }
                        let value = state
                            .stack
                            .last()
                            .cloned()
                            .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance stack", "SetLocal source disappeared"))?;
                        match value {
                            ValueFact::CorrelatedCallResult { .. }
                            | ValueFact::InitializedCaseResultBinding { .. }
                            | ValueFact::CaseResultBindingRead { .. } => ValueFact::Unknown,
                            other => other,
                        }
                    }
                };
                let target = state
                    .locals
                    .get_mut(local)
                    .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance local", "SetLocal is outside the tracked local prefix"))?;
                *target = new_fact;
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            I::Pop {} => {
                if state.stack.pop().is_none() {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case provenance stack",
                        "Pop has no tracked operand value",
                    ));
                }
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            I::Dup {} => {
                let value = state
                    .stack
                    .last()
                    .cloned()
                    .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance stack", "Dup has no tracked operand value"))?;
                state.stack.push(value);
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            I::ReserveScratchLocal { operand0 } => {
                state.reserve_local(usize::from(*operand0), prototype_index, index)?;
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            I::ReleaseScratchLocal { operand0 } => {
                state.release_local(usize::from(*operand0), prototype_index, index)?;
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            I::IsVariant { operand0 } => {
                let Some(anchor) = anchor_at(prototype, index) else {
                    // A variant test is a pure stack operation. Uncertified tests
                    // cannot open a witness, but must preserve existing local facts.
                    apply_provenance_delta(&mut state.stack, StackDelta { pop: 1, push: 1 }, prototype_index, index)?;
                    enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                    continue;
                };
                let PortableCaseAnchorKindV1::VariantTest { match_expression, arm } = anchor.kind else {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case provenance anchor",
                        "IsVariant requires a VariantTest anchor",
                    ));
                };
                let key = MatchArmKey { match_expression, arm };
                let opening = authority
                    .openings
                    .get(&key)
                    .ok_or_else(|| invalid_instruction(prototype_index, index, "case variant test", "anchor does not name a certified operation arm"))?;
                let variant = image
                    .semantic_pools
                    .get(usize::try_from(prototype.semantics.0).unwrap_or(usize::MAX))
                    .and_then(|pool| pool.variant_targets.get(usize::from(*operand0)))
                    .ok_or_else(|| invalid_instruction(prototype_index, index, "case variant test", "IsVariant target is absent from the semantic pool"))?;
                if variant != &opening.variant {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case variant test",
                        "IsVariant target disagrees with the certified arm variant",
                    ));
                }
                let previous_index = index
                    .checked_sub(1)
                    .ok_or_else(|| invalid_instruction(prototype_index, index, "case variant test", "VariantTest has no preceding GetLocal"))?;
                let previous = prototype.code.get(previous_index);
                let Some(I::GetLocal { operand0: source_local }) = previous else {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case variant test",
                        "VariantTest must immediately follow GetLocal of the exact match local",
                    ));
                };
                if usize::from(*source_local) != opening.witness_local {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case variant test",
                        "test local disagrees with the executable case witness local",
                    ));
                }
                if index
                    .checked_add(1)
                    .and_then(|next| prototype.code.get(next))
                    .is_none_or(|next| !matches!(next, I::JumpIfFalse { .. }))
                {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case variant test",
                        "VariantTest must be followed by JumpIfFalse",
                    ));
                }
                if branch_targets_into_interior(prototype, index)? {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case variant test",
                        "control flow enters the interior of the guarded variant test",
                    ));
                }
                let Some(ValueFact::BindingRead { expression, binding }) = state.stack.pop() else {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case variant test",
                        "tested value is not the exact checked match scrutinee",
                    ));
                };
                if expression != opening.scrutinee_expression || binding != opening.scrutinee_binding {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case variant test",
                        "tested local is not the certified match scrutinee expression",
                    ));
                }
                let origin = CaseOrigin {
                    match_expression,
                    arm,
                    test_instruction: index,
                    constructor_parameter: opening.constructor_parameter,
                };
                state.kill_origin(origin);
                state.stack.push(ValueFact::CaseTest {
                    origin,
                    source_local: opening.witness_local,
                });
                consumed_anchors.insert(index);
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            I::JumpIfFalse { .. } => {
                if matches!(state.stack.last(), Some(ValueFact::CaseTest { .. })) {
                    let test = state
                        .stack
                        .pop()
                        .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance stack", "case test value disappeared"))?;
                    let ValueFact::CaseTest { origin, source_local } = test else { unreachable!() };
                    let mut success = state.clone();
                    success.kill_origin(origin);
                    let local = success.locals.get_mut(source_local).ok_or_else(|| {
                        invalid_instruction(
                            prototype_index,
                            index,
                            "case witness local",
                            "case witness local is outside the tracked local prefix",
                        )
                    })?;
                    *local = ValueFact::CaseObject { origin };
                    success.witnesses.insert(source_local, WitnessFact { origin });
                    let target = checked_branch_target(prototype_index, prototype, index, instruction)?;
                    let next = checked_fallthrough(prototype_index, prototype, index, 1)?;
                    merge_state(target, state, prototype_index, index, &mut incoming, &mut pending, &mut work_cells)?;
                    merge_state(next, success, prototype_index, index, &mut incoming, &mut pending, &mut work_cells)?;
                    continue;
                }
            }
            I::GetVariantPayload { operand0 } => {
                if state.stack.is_empty() {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case provenance stack",
                        "GetVariantPayload has no tracked source value",
                    ));
                }
                let source = state
                    .stack
                    .pop()
                    .ok_or_else(|| invalid_instruction(prototype_index, index, "case provenance stack", "GetVariantPayload source disappeared"))?;
                let result = match anchor_at(prototype, index).map(|anchor| anchor.kind) {
                    Some(PortableCaseAnchorKindV1::Payload {
                        match_expression,
                        arm,
                        binding,
                        field,
                    }) => {
                        let key = MatchArmKey { match_expression, arm };
                        let expected_field = authority.payload_fields.get(&(key, binding)).copied().ok_or_else(|| {
                            invalid_instruction(
                                prototype_index,
                                index,
                                "case payload",
                                "anchor does not name a certified direct payload binding",
                            )
                        })?;
                        if expected_field != field || field != u32::from(*operand0) {
                            return Err(invalid_instruction(
                                prototype_index,
                                index,
                                "case payload",
                                "projection field disagrees with the exact candidate field and binding",
                            ));
                        }
                        match source {
                            ValueFact::CaseObject { origin } if origin.match_expression == match_expression && origin.arm == arm => {
                                consumed_anchors.insert(index);
                                ValueFact::Payload { origin, binding, field }
                            }
                            _ => {
                                return Err(invalid_instruction(
                                    prototype_index,
                                    index,
                                    "case payload",
                                    "projection source is not the exact live opened case object",
                                ));
                            }
                        }
                    }
                    Some(_) => {
                        return Err(invalid_instruction(
                            prototype_index,
                            index,
                            "case provenance anchor",
                            "unsupported anchor kind on GetVariantPayload",
                        ));
                    }
                    None => ValueFact::Unknown,
                };
                state.stack.push(result);
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            I::InvokeResolvedAssociated { target, arity }
                if matches!(
                    anchor_at(prototype, index).map(|anchor| anchor.kind),
                    Some(PortableCaseAnchorKindV1::CheckedCall { .. })
                ) =>
            {
                let Some(PortableCaseAnchorKindV1::CheckedCall {
                    expression,
                    case_local,
                    variant,
                }) = anchor_at(prototype, index).map(|anchor| anchor.kind)
                else {
                    unreachable!()
                };
                let call = authority
                    .checked_calls
                    .get(&expression)
                    .ok_or_else(|| invalid_instruction(prototype_index, index, "case checked call", "anchor has no checked operand authority"))?;
                let origin = validate_checked_call(
                    image,
                    prototype_index,
                    prototype,
                    index,
                    usize::from(*target),
                    usize::from(*arity),
                    case_local,
                    variant,
                    call,
                    &state,
                )?;
                state.stack.truncate(state.stack.len() - usize::from(*arity));
                state.stack.push(ValueFact::CorrelatedCallResult { origin, expression });
                consumed_anchors.insert(index);
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            I::InvokeCaseTraitRequirement { .. } => {
                if state.stack.len() < 2 {
                    return Err(invalid_instruction(
                        prototype_index,
                        index,
                        "case operands",
                        "case invocation has fewer than two tracked operands",
                    ));
                }
                state.clear_case_authority();
                apply_provenance_delta(&mut state.stack, StackDelta { pop: 2, push: 1 }, prototype_index, index)?;
                enqueue_fallthrough(prototype_index, prototype, index, state, &mut incoming, &mut pending, &mut work_cells)?;
                continue;
            }
            _ => {}
        }

        generic_transfer(
            image,
            prototype_index,
            prototype,
            index,
            instruction,
            state,
            activation_roles,
            &mut incoming,
            &mut pending,
            &mut work_cells,
        )?;
    }

    for (instruction, operation) in &authority.operations {
        let Some(state) = incoming.get(*instruction).and_then(Option::as_ref) else {
            return Err(invalid_instruction(
                prototype_index,
                *instruction,
                "case site",
                "case-trait instruction is unreachable",
            ));
        };
        validate_case_invocation(image, prototype_index, prototype, operation, state)?;
    }
    for anchor in &prototype.case_provenance_anchors {
        let instruction = usize::try_from(anchor.instruction)
            .map_err(|_| invalid_instruction(prototype_index, 0, "case provenance anchor", "anchor instruction exceeds address space"))?;
        if !consumed_anchors.contains(&instruction) {
            return Err(invalid_instruction(
                prototype_index,
                instruction,
                "case provenance anchor",
                "anchor is outside the certified dependency closure",
            ));
        }
    }
    Ok(())
}

fn validate_binding_read(
    prototype: usize,
    instruction: usize,
    local: usize,
    expression: u32,
    source: ValueFact,
    analysis: &CallableAnalysis,
    ordinals: &CallableOrdinalMaps,
    authority: &CaseAuthority,
) -> Result<ValueFact, ExecutableValidationError> {
    let read = authority.reads.get(&expression).ok_or_else(|| {
        invalid_instruction(
            prototype,
            instruction,
            "case binding read",
            "anchor expression is not a certified scrutinee or operand",
        )
    })?;
    let expression_id = ordinals
        .expression(expression)
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case binding read", "anchor expression ordinal is absent"))?;
    let semantic_expression = analysis
        .expressions
        .get(&expression_id)
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case binding read", "anchor expression analysis is absent"))?;
    if semantic_expression
        .binding_read
        .and_then(|binding| ordinals.binding_ordinals.get(&binding).copied())
        != Some(read.binding)
    {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case binding read",
            "anchor binding identity disagrees with the exact callable expression row",
        ));
    }
    if read.roles.len() != 1
        && !read
            .roles
            .iter()
            .all(|role| matches!(role, ReadRole::Scrutinee { local: expected, .. } if *expected == local))
    {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case binding read",
            "one expression is used as both a scrutinee and payload operand in the direct profile",
        ));
    }
    let role = read
        .roles
        .iter()
        .next()
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case binding read", "binding-read role is absent"))?;
    match (role, source) {
        (ReadRole::Scrutinee { local: expected_local, .. } | ReadRole::CallArgument { local: expected_local }, ValueFact::Parameter { binding })
            if local == *expected_local && binding == read.binding =>
        {
            Ok(ValueFact::BindingRead { expression, binding })
        }
        (
            ReadRole::Operand { key, field },
            ValueFact::Payload {
                origin,
                binding,
                field: actual_field,
            },
        ) if origin.match_expression == key.match_expression && origin.arm == key.arm && binding == read.binding && actual_field == *field => {
            Ok(ValueFact::PayloadRead {
                origin,
                binding,
                field: actual_field,
                expression,
            })
        }
        (
            ReadRole::Operand { key, field },
            ValueFact::PayloadRead {
                origin,
                binding,
                field: actual_field,
                ..
            },
        ) if origin.match_expression == key.match_expression && origin.arm == key.arm && binding == read.binding && actual_field == *field => {
            Ok(ValueFact::PayloadRead {
                origin,
                binding,
                field: actual_field,
                expression,
            })
        }
        (
            ReadRole::CorrelatedResult { key, binding, producer },
            ValueFact::InitializedCaseResultBinding {
                origin,
                producer: actual_producer,
                binding: actual_binding,
            },
        ) if origin.match_expression == key.match_expression
            && origin.arm == key.arm
            && actual_binding == *binding
            && actual_binding == read.binding
            && actual_producer == *producer =>
        {
            Ok(ValueFact::CaseResultBindingRead {
                origin,
                producer: actual_producer,
                binding: actual_binding,
                expression,
            })
        }
        _ => Err(invalid_instruction(
            prototype,
            instruction,
            "case binding read",
            "GetLocal does not read the exact live semantic binding fact",
        )),
    }
}

fn validate_case_invocation(
    image: &ExecutableImageV1,
    prototype: usize,
    prototype_data: &PortablePrototypeV1,
    operation: &CaseOperation,
    state: &CaseState,
) -> Result<(), ExecutableValidationError> {
    use PortableInstructionV1 as I;

    let Some(I::InvokeCaseTraitRequirement { slot, case_local, variant }) = prototype_data.code.get(operation.instruction) else {
        return Err(invalid_instruction(
            prototype,
            operation.instruction,
            "case site",
            "certified case instruction is absent",
        ));
    };
    if *slot != operation.invocation_index {
        return Err(invalid_instruction(
            prototype,
            operation.instruction,
            "case invocation index",
            "instruction invocation index changed after authority resolution",
        ));
    }
    if image
        .semantic_pools
        .get(prototype_data.semantics.0 as usize)
        .and_then(|pool| pool.variant_targets.get(usize::from(*variant)))
        != Some(&operation.variant)
    {
        return Err(invalid_instruction(
            prototype,
            operation.instruction,
            "case variant",
            "instruction variant target changed after authority resolution",
        ));
    }
    let local = usize::from(*case_local);
    if local != operation.witness_local {
        return Err(invalid_instruction(
            prototype,
            operation.instruction,
            "case witness local",
            "instruction witness local changed after authority resolution",
        ));
    }
    let witness = state.witnesses.get(&local).ok_or_else(|| {
        invalid_instruction(
            prototype,
            operation.instruction,
            "case witness",
            "case witness local is not live on every incoming path",
        )
    })?;
    let local_fact = state.locals.get(local).ok_or_else(|| {
        invalid_instruction(
            prototype,
            operation.instruction,
            "case witness local",
            "case witness local is outside the live local prefix",
        )
    })?;
    let ValueFact::CaseObject { origin } = local_fact else {
        return Err(invalid_instruction(
            prototype,
            operation.instruction,
            "case witness local",
            "witness local no longer contains the tested case object",
        ));
    };
    if witness.origin != *origin
        || origin.match_expression != operation.key.match_expression
        || origin.arm != operation.key.arm
        || origin.constructor_parameter != operation.constructor_parameter
    {
        return Err(invalid_instruction(
            prototype,
            operation.instruction,
            "case witness",
            "live witness origin disagrees with the exact case operation",
        ));
    }
    let stack_len = state.stack.len();
    let left = stack_len.checked_sub(2).and_then(|index| state.stack.get(index)).ok_or_else(|| {
        invalid_instruction(
            prototype,
            operation.instruction,
            "case left operand",
            "left operand is absent from the ordered stack suffix",
        )
    })?;
    let right = stack_len.checked_sub(1).and_then(|index| state.stack.get(index)).ok_or_else(|| {
        invalid_instruction(
            prototype,
            operation.instruction,
            "case right operand",
            "right operand is absent from the ordered stack suffix",
        )
    })?;
    if !operand_matches(left, origin, &operation.left) || !operand_matches(right, origin, &operation.right) {
        return Err(invalid_instruction(
            prototype,
            operation.instruction,
            "case operands",
            "ordered operands are not the exact binding reads from this live case origin",
        ));
    }
    Ok(())
}

fn payload_matches(fact: &ValueFact, origin: &CaseOrigin, operand: &PayloadOperand) -> bool {
    matches!(fact, ValueFact::PayloadRead { origin: actual, binding, field, expression }
        if actual == origin && *binding == operand.binding && *field == operand.field && *expression == operand.expression)
}

fn operand_matches(fact: &ValueFact, origin: &CaseOrigin, operand: &CaseOperand) -> bool {
    match operand {
        CaseOperand::Direct(operand) => payload_matches(fact, origin, operand),
        CaseOperand::CheckedCall { expression } => {
            matches!(fact, ValueFact::CorrelatedCallResult { origin: actual, expression: result } if actual == origin && result == expression)
        }
        CaseOperand::CheckedResultBinding { expression, binding, producer } => matches!(
            fact,
            ValueFact::CaseResultBindingRead {
                origin: actual_origin,
                producer: actual_producer,
                binding: actual_binding,
                expression: actual_expression,
            } if actual_origin == origin
                && actual_producer == producer
                && actual_binding == binding
                && actual_expression == expression
        ),
    }
}

fn validate_checked_call(
    image: &ExecutableImageV1,
    prototype: usize,
    prototype_data: &PortablePrototypeV1,
    instruction: usize,
    target: usize,
    arity: usize,
    case_local: u16,
    variant: u16,
    authority: &CheckedCallAuthority,
    state: &CaseState,
) -> Result<CaseOrigin, ExecutableValidationError> {
    let bad = |detail| invalid_instruction(prototype, instruction, "case checked call", detail);
    let pool = image
        .semantic_pools
        .get(prototype_data.semantics.0 as usize)
        .ok_or_else(|| bad("semantic pool is absent"))?;
    if pool.variant_targets.get(usize::from(variant)) != Some(&authority.variant) {
        return Err(bad("checked call variant target disagrees with the exact case variant"));
    }
    let Some(PortableInvocationTargetV1::Behavioral {
        lookup_owner,
        callable,
        operation,
        rest_mode,
    }) = pool.associated_targets.get(target)
    else {
        return Err(bad("checked call does not use an exact behavioral target"));
    };
    if lookup_owner != &authority.lookup_owner || callable != &authority.target || operation != &authority.operation || *rest_mode != PortableRestModeV1::None {
        return Err(bad("executable target disagrees with exact checked call"));
    }
    let mut sites = prototype_data
        .resolved_call_environments
        .iter()
        .filter(|site| site.instruction as usize == instruction);
    let site = sites.next().ok_or_else(|| bad("exact call environment site is absent"))?;
    if sites.next().is_some() {
        return Err(bad("call environment site is duplicated"));
    }
    let recipe = pool
        .call_environments
        .get(site.environment as usize)
        .ok_or_else(|| bad("call environment recipe is absent"))?;
    let [binding] = recipe.bindings.as_slice() else {
        return Err(bad("call environment must have exactly one binder"));
    };
    let PortableRuntimeTypeRecipeV1::Template { ty } = &binding.recipe else {
        return Err(bad("case binding must be a runtime template"));
    };
    if recipe.callable != authority.target
        || binding.parameter != authority.binder
        || !recipe.conformance_slots.is_empty()
        || !matches!(pool.type_recipes.get(ty.0 as usize), Some(PortableTypeRecipeV1::Parameter { parameter }) if parameter == &authority.case_parameter)
    {
        return Err(bad("call recipe does not bind the exact callee binder to the live case parameter"));
    }
    if arity != authority.arguments.len() || state.stack.len() < arity {
        return Err(bad("call stack does not contain the certified argument suffix"));
    }
    let witness_local = usize::from(case_local);
    let witness = state
        .witnesses
        .get(&witness_local)
        .ok_or_else(|| bad("checked call case witness local is not live on every incoming path"))?;
    let local_fact = state
        .locals
        .get(witness_local)
        .ok_or_else(|| bad("checked call case local is outside the live local prefix"))?;
    let ValueFact::CaseObject { origin: witness_origin } = local_fact else {
        return Err(bad("checked call case local no longer contains the tested case object"));
    };
    if witness.origin != *witness_origin {
        return Err(bad("checked call witness local disagrees with its live case origin"));
    }
    let suffix = &state.stack[state.stack.len() - arity..];
    let mut carrier_origin = None;
    for (actual, expected) in suffix.iter().zip(authority.arguments.iter()) {
        match expected {
            CallArgumentAuthority::Carrier(operand) => {
                let Some(origin) = fact_origin(actual) else {
                    return Err(bad("carrier has no live case origin"));
                };
                if origin.match_expression != authority.key.match_expression
                    || origin.arm != authority.key.arm
                    || origin.constructor_parameter != authority.constructor_parameter
                    || !payload_matches(actual, &origin, operand)
                    || origin != *witness_origin
                    || carrier_origin.replace(origin).is_some()
                {
                    return Err(bad("carrier is not the exact live certified payload"));
                }
            }
            CallArgumentAuthority::Parameter { expression, binding } => {
                if !matches!(actual, ValueFact::BindingRead { expression: id, binding: value } if id == expression && value == binding) {
                    return Err(bad("noncarrier argument is not the exact checked parameter read"));
                }
            }
        }
    }
    carrier_origin.ok_or_else(|| bad("call lacks a certified carrier"))
}

fn generic_transfer(
    image: &ExecutableImageV1,
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    instruction_index: usize,
    instruction: &PortableInstructionV1,
    mut state: CaseState,
    activation_roles: PrototypeActivationRoles,
    incoming: &mut [Option<CaseState>],
    pending: &mut VecDeque<usize>,
    work_cells: &mut usize,
) -> Result<(), ExecutableValidationError> {
    let height = state
        .locals
        .len()
        .checked_add(state.stack.len())
        .ok_or_else(|| invalid_instruction(prototype_index, instruction_index, "case provenance stack", "stack height overflowed"))?;
    let floor = super::prototype_entry_slots(prototype_index, prototype)?;
    let transfer = instruction_stack_transfer(
        image,
        prototype_index,
        prototype,
        instruction_index,
        instruction,
        &prototype.owner,
        activation_roles,
        ReachableStackState { height, floor },
    )?;

    let control = instruction.control_flow_kind();
    match control {
        ControlFlowKindV1::Fallthrough => {
            let StackTransfer::Linear(delta) = transfer else {
                return Err(invalid_instruction(
                    prototype_index,
                    instruction_index,
                    "case provenance stack",
                    "fallthrough instruction has conditional stack transfer",
                ));
            };
            state.clear_case_authority();
            apply_provenance_delta(&mut state.stack, delta, prototype_index, instruction_index)?;
            enqueue_fallthrough(prototype_index, prototype, instruction_index, state, incoming, pending, work_cells)
        }
        ControlFlowKindV1::UnconditionalBranch => {
            let StackTransfer::Linear(delta) = transfer else {
                return Err(invalid_instruction(
                    prototype_index,
                    instruction_index,
                    "case provenance stack",
                    "unconditional branch has conditional stack transfer",
                ));
            };
            apply_provenance_delta(&mut state.stack, delta, prototype_index, instruction_index)?;
            let target = checked_branch_target(prototype_index, prototype, instruction_index, instruction)?;
            if target <= instruction_index {
                state.clear_case_authority();
            }
            merge_state(target, state, prototype_index, instruction_index, incoming, pending, work_cells)
        }
        ControlFlowKindV1::ConditionalBranch => {
            let (taken_delta, fallthrough_delta) = match transfer {
                StackTransfer::Linear(delta) => (delta, delta),
                StackTransfer::Conditional { taken, fallthrough } => (taken, fallthrough),
            };
            let mut taken = state.clone();
            apply_provenance_delta(&mut taken.stack, taken_delta, prototype_index, instruction_index)?;
            let mut fallthrough = state;
            apply_provenance_delta(&mut fallthrough.stack, fallthrough_delta, prototype_index, instruction_index)?;
            let target = checked_branch_target(prototype_index, prototype, instruction_index, instruction)?;
            if target <= instruction_index {
                taken.clear_case_authority();
            }
            let next = checked_fallthrough(prototype_index, prototype, instruction_index, 1)?;
            merge_state(target, taken, prototype_index, instruction_index, incoming, pending, work_cells)?;
            merge_state(next, fallthrough, prototype_index, instruction_index, incoming, pending, work_cells)
        }
        ControlFlowKindV1::FunctionExit | ControlFlowKindV1::NonLocalExit | ControlFlowKindV1::ExceptionalTermination => Ok(()),
    }
}

fn apply_provenance_delta(stack: &mut Vec<ValueFact>, delta: StackDelta, prototype: usize, instruction: usize) -> Result<(), ExecutableValidationError> {
    if delta.pop > stack.len() {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case provenance stack",
            "structural transfer consumes values outside the tracked operand stack",
        ));
    }
    let new_len = stack
        .len()
        .checked_sub(delta.pop)
        .and_then(|len| len.checked_add(delta.push))
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case provenance stack", "provenance stack size overflowed"))?;
    stack.truncate(stack.len() - delta.pop);
    stack.resize(new_len, ValueFact::Unknown);
    Ok(())
}

fn enqueue_fallthrough(
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    instruction: usize,
    state: CaseState,
    incoming: &mut [Option<CaseState>],
    pending: &mut VecDeque<usize>,
    work_cells: &mut usize,
) -> Result<(), ExecutableValidationError> {
    let target = checked_fallthrough(
        prototype_index,
        prototype,
        instruction,
        fallthrough_width(
            prototype
                .code
                .get(instruction)
                .ok_or_else(|| invalid_instruction(prototype_index, instruction, "case provenance", "instruction is absent"))?,
        ),
    )?;
    merge_state(target, state, prototype_index, instruction, incoming, pending, work_cells)
}

fn checked_fallthrough(prototype: usize, prototype_data: &PortablePrototypeV1, instruction: usize, width: usize) -> Result<usize, ExecutableValidationError> {
    instruction
        .checked_add(width)
        .filter(|target| *target < prototype_data.code.len())
        .ok_or_else(|| ExecutableValidationError::InvalidFallthrough {
            prototype,
            instruction,
            target: instruction.checked_add(width).and_then(|target| i64::try_from(target).ok()).unwrap_or(i64::MAX),
        })
}

fn checked_branch_target(
    prototype: usize,
    prototype_data: &PortablePrototypeV1,
    instruction: usize,
    opcode: &PortableInstructionV1,
) -> Result<usize, ExecutableValidationError> {
    let offset =
        relative_jump_offset(opcode).ok_or_else(|| invalid_instruction(prototype, instruction, "case branch", "branch has no validated relative offset"))?;
    validate_branch_target(prototype, instruction, prototype_data.code.len(), offset)
}

fn merge_state(
    target: usize,
    incoming_state: CaseState,
    prototype: usize,
    instruction: usize,
    incoming: &mut [Option<CaseState>],
    pending: &mut VecDeque<usize>,
    work_cells: &mut usize,
) -> Result<(), ExecutableValidationError> {
    let Some(existing_slot) = incoming.get_mut(target) else {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case control flow",
            "successor is outside the prototype",
        ));
    };
    match existing_slot {
        None => {
            charge_work(work_cells, incoming_state.locals.len(), incoming_state.stack.len(), prototype, instruction)?;
            *existing_slot = Some(incoming_state);
            pending.push_back(target);
        }
        Some(existing) => {
            if existing.locals.len() != incoming_state.locals.len() || existing.stack.len() != incoming_state.stack.len() {
                return Err(invalid_instruction(
                    prototype,
                    instruction,
                    "case control flow",
                    "join has incompatible tracked local or operand-stack shape",
                ));
            }
            charge_work(work_cells, existing.locals.len(), existing.stack.len(), prototype, instruction)?;
            let mut changed = false;
            for (left, right) in existing.locals.iter_mut().zip(&incoming_state.locals) {
                if left != right && *left != ValueFact::Unknown {
                    *left = ValueFact::Unknown;
                    changed = true;
                }
            }
            for (left, right) in existing.stack.iter_mut().zip(&incoming_state.stack) {
                if left != right && *left != ValueFact::Unknown {
                    *left = ValueFact::Unknown;
                    changed = true;
                }
            }
            let witness_count = existing.witnesses.len();
            existing.witnesses.retain(|local, witness| incoming_state.witnesses.get(local) == Some(witness));
            changed |= existing.witnesses.len() != witness_count;
            let reservation_count = existing.fresh_reservations.len();
            existing
                .fresh_reservations
                .retain(|local, reservation| incoming_state.fresh_reservations.get(local) == Some(reservation));
            changed |= existing.fresh_reservations.len() != reservation_count;
            existing.normalize_to_live_witnesses();
            if changed {
                pending.push_back(target);
            }
        }
    }
    Ok(())
}

fn charge_work(work_cells: &mut usize, locals: usize, stack: usize, prototype: usize, instruction: usize) -> Result<(), ExecutableValidationError> {
    *work_cells = work_cells
        .checked_add(
            locals
                .checked_add(stack)
                .ok_or_else(|| invalid_instruction(prototype, instruction, "case provenance", "state size overflowed"))?,
        )
        .ok_or_else(|| invalid_instruction(prototype, instruction, "case provenance", "work-cell count overflowed"))?;
    if *work_cells > MAX_CASE_WORK_CELLS {
        return Err(invalid_instruction(
            prototype,
            instruction,
            "case provenance",
            "case proof work-cell budget exceeded",
        ));
    }
    Ok(())
}

fn anchor_at(prototype: &PortablePrototypeV1, instruction: usize) -> Option<&telos_compiler_artifact::executable::prototype::PortableCaseProvenanceAnchorV1> {
    let instruction = u32::try_from(instruction).ok()?;
    prototype
        .case_provenance_anchors
        .binary_search_by_key(&instruction, |anchor| anchor.instruction)
        .ok()
        .and_then(|index| prototype.case_provenance_anchors.get(index))
}

fn branch_targets_into_interior(prototype: &PortablePrototypeV1, test_instruction: usize) -> Result<bool, ExecutableValidationError> {
    let branch_instruction = test_instruction
        .checked_add(1)
        .ok_or_else(|| invalid_instruction(0, test_instruction, "case branch", "test instruction index overflowed"))?;
    for (instruction, opcode) in prototype.code.iter().enumerate() {
        if let Some(offset) = relative_jump_offset(opcode) {
            if let Some(target) = branch_target(instruction, offset) {
                if target == test_instruction || target == branch_instruction {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::{CaseOrigin, CaseState, PrototypeOwnerV1, ValueFact, WitnessFact};
    use std::collections::BTreeMap;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
    use telos_compiler_artifact::executable::prototype::PortableCaseAnchorKindV1 as A;

    fn direct_fixture() -> (
        telos_compiler_artifact::executable::image::ExecutableImageV1,
        std::collections::BTreeSet<telos_type_meta::identity::StableModuleRef>,
        std::sync::Arc<telos_semantic::SemanticSnapshot>,
    ) {
        crate::artifact::validate::tests::direct_case_provenance_fixture()
    }

    fn validate_wire_cfg_and_stack(image: &telos_compiler_artifact::executable::image::ExecutableImageV1) {
        let limits = telos_compiler_artifact::executable::image::ExecutableImageLimitsV1::default();
        image.validate_structure(&limits).expect("hostile mutation remains wire-valid");
        validate_cfg_and_stack(image);
    }

    fn validate_cfg_and_stack(image: &telos_compiler_artifact::executable::image::ExecutableImageV1) {
        crate::artifact::validate::validate_prototype_core_structure(image).expect("shared structural, CFG, and stack preflight");
    }

    fn expect_provenance_rejection(
        image: &telos_compiler_artifact::executable::image::ExecutableImageV1,
        snapshot: &telos_semantic::SemanticSnapshot,
        expected_operand: &str,
    ) {
        validate_wire_cfg_and_stack(image);
        assert_case_provenance_rejection(image, snapshot, expected_operand);
    }

    fn assert_case_provenance_rejection(
        image: &telos_compiler_artifact::executable::image::ExecutableImageV1,
        snapshot: &telos_semantic::SemanticSnapshot,
        expected_operand: &str,
    ) {
        let error = super::validate_case_trait_sites(image, snapshot).expect_err("hostile case artifact must fail provenance proof");
        match &error {
            crate::artifact::validate::ExecutableValidationError::InvalidInstruction { operand, .. } => {
                assert_eq!(*operand, expected_operand, "{error:?}");
            }
            other => panic!("unexpected direct-provenance error: {other:?}"),
        }
    }

    fn expect_interior_entry_rejection(image: &telos_compiler_artifact::executable::image::ExecutableImageV1, snapshot: &telos_semantic::SemanticSnapshot) {
        let limits = telos_compiler_artifact::executable::image::ExecutableImageLimitsV1::default();
        image.validate_structure(&limits).expect("interior-entry mutation remains wire-valid");
        match crate::artifact::validate::validate_prototype_core_structure(image) {
            Ok(()) => assert_case_provenance_rejection(image, snapshot, "case variant test"),
            Err(error) => assert!(
                matches!(
                    &error,
                    crate::artifact::validate::ExecutableValidationError::InvalidBranchTarget { .. }
                        | crate::artifact::validate::ExecutableValidationError::InvalidFallthrough { .. }
                        | crate::artifact::validate::ExecutableValidationError::IncompatibleControlFlowState { .. }
                        | crate::artifact::validate::ExecutableValidationError::StackUnderflow { .. }
                        | crate::artifact::validate::ExecutableValidationError::StackDepthOverflow { .. }
                        | crate::artifact::validate::ExecutableValidationError::InvalidLocalSlot { .. }
                        | crate::artifact::validate::ExecutableValidationError::InvalidInstruction { .. }
                ),
                "interior-entry mutation must be rejected by shared structural preflight: {error:?}"
            ),
        }
    }

    fn origin(ip: usize) -> CaseOrigin {
        CaseOrigin {
            match_expression: 3,
            arm: 1,
            test_instruction: ip,
            constructor_parameter: telos_semantic::types::id::TypeParameterId(4),
        }
    }

    #[test]
    fn case_parameter_layout_uses_flattened_declaration_order() {
        use std::sync::Arc;

        let (image, _, _) = direct_fixture();
        let source: Arc<str> = Arc::from(
            r#"
trait OrdLike { >(_ other: Self) -> Bool }
data Comparison {
    Greater<X>(_ left: X, _ right: X) -> Comparison where X |= OrdLike
}
class Compare {
    greater(_ comparison: Comparison, on context: Comparison) -> Bool {
        match comparison { Comparison::Greater(left, right) => left > right }
    }
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("object").unwrap(),
        ]));
        let snapshot = telos_semantic::analyze_single_module(module, source, Arc::new(parsed)).unwrap().snapshot;
        assert!(!snapshot.has_errors(), "fixture diagnostics: {:#?}", snapshot.diagnostics);
        let analysis = snapshot
            .callable_analyses
            .values()
            .find(|analysis| analysis.expressions.values().any(|expression| expression.case_trait_dispatch.is_some()))
            .expect("mixed-label callable publishes case authority");
        let signature = snapshot.callable_signatures().get(&analysis.callable).unwrap();
        assert_eq!(signature.parameters.len(), 2);
        assert_eq!(signature.parameters[0].external_label, None);
        assert_eq!(signature.parameters[1].external_label.as_deref(), Some("on"));
        let ordinals = super::CallableOrdinalMaps::new(1, analysis).unwrap();
        let mut prototype = image.prototypes[1].clone();
        prototype.owner = PrototypeOwnerV1::Callable {
            callable: telos_semantic::metadata::stable_identity::to_stable_callable(&analysis.callable),
        };
        prototype.arity = 2;
        prototype.parameters.fixed_positionals = 2;
        prototype.parameters.fixed_labels.clear();
        prototype.max_slots += 1;

        let locals = super::parameter_local_bindings(1, &prototype, analysis, &snapshot, &ordinals).unwrap();
        assert_eq!(locals.len(), 2);
        for (binding, state) in &analysis.bindings {
            if let Some(parameter) = &state.parameter {
                assert_eq!(locals.get(&(parameter.index as usize + 1)), ordinals.binding_ordinals.get(binding));
            }
        }

        let reject = |candidate: &super::PortablePrototypeV1| {
            let error = super::parameter_local_bindings(1, candidate, analysis, &snapshot, &ordinals).expect_err("invalid body layout must fail closed");
            assert!(
                matches!(
                    error,
                    super::ExecutableValidationError::InvalidInstruction {
                        operand: "case parameter layout",
                        ..
                    }
                ),
                "{error:?}"
            );
        };
        for count in [1, 3] {
            let mut wrong = prototype.clone();
            wrong.parameters.fixed_positionals = count;
            reject(&wrong);
        }
        let mut selector_shaped = prototype.clone();
        selector_shaped.parameters.fixed_positionals = 1;
        selector_shaped.parameters.fixed_labels.push("on".into());
        reject(&selector_shaped);
        let mut wrong_arity = prototype.clone();
        wrong_arity.arity = 1;
        reject(&wrong_arity);
        let mut rest_parameter = prototype.clone();
        rest_parameter.parameters.rest = Some(telos_compiler_artifact::executable::prototype::RestKindV1::Positional);
        reject(&rest_parameter);

        // Binding identities are independent of the prototype layout: a
        // physically correct frame still cannot authorize a foreign parameter,
        // an out-of-range ordinal, or two bindings claiming the same slot.
        let (binding, state) = analysis
            .bindings
            .iter()
            .find(|(_, state)| state.parameter.as_ref().is_some_and(|id| id.index == 1))
            .expect("labeled parameter binding");
        let binding = *binding;
        let state = state.clone();
        let foreign = snapshot
            .callable_signatures()
            .iter()
            .find(|(id, _)| *id != &analysis.callable)
            .map(|(id, _)| id.clone())
            .expect("independent callable identity");
        for mutation in 0..2 {
            let mut forged_signature = signature.clone();
            match mutation {
                0 => forged_signature.parameters[1].id.callable = foreign.clone(),
                1 => forged_signature.parameters[1].id.index = 0,
                _ => unreachable!(),
            }
            let mut signatures = telos_semantic::signature::CallableSignatureTable::new();
            signatures.insert(forged_signature);
            let mut forged_snapshot = (*snapshot).clone();
            forged_snapshot.callable_signatures = Arc::new(signatures);
            let error = super::parameter_local_bindings(1, &prototype, analysis, &forged_snapshot, &ordinals)
                .expect_err("forged canonical parameter identity must fail closed");
            assert!(
                matches!(
                    &error,
                    super::ExecutableValidationError::InvalidInstruction {
                        operand: "case parameter layout",
                        ..
                    }
                ),
                "{error:?}"
            );
        }
        for mutation in 0..3 {
            let mut corrupt = (**analysis).clone();
            let mut replacement = state.clone();
            let parameter = replacement.parameter.as_mut().unwrap();
            match mutation {
                0 => parameter.callable = foreign.clone(),
                1 => parameter.index = 2,
                2 => parameter.index = 0,
                _ => unreachable!(),
            }
            // Rebuild a source map rather than depending on whether the
            // analyzed fixture retained its mutable or frozen representation.
            corrupt.bindings = analysis
                .bindings
                .iter()
                .map(|(id, original)| (*id, if *id == binding { replacement.clone() } else { original.clone() }))
                .collect();
            let error = super::parameter_local_bindings(1, &prototype, &corrupt, &snapshot, &ordinals)
                .expect_err("forged parameter identity must not authorize a local slot");
            assert!(
                matches!(
                    &error,
                    super::ExecutableValidationError::InvalidInstruction {
                        operand: "case parameter identity",
                        ..
                    }
                ),
                "{error:?}"
            );
        }
    }

    #[test]
    fn joining_different_case_origins_loses_operand_authority() {
        let left_origin = origin(10);
        let right_origin = origin(20);
        let mut incoming = vec![
            Some(CaseState {
                locals: vec![ValueFact::CaseObject { origin: left_origin }],
                stack: vec![ValueFact::PayloadRead {
                    origin: left_origin,
                    binding: 2,
                    field: 0,
                    expression: 7,
                }],
                witnesses: BTreeMap::from([(0, WitnessFact { origin: left_origin })]),
                fresh_reservations: BTreeMap::new(),
            }),
            None,
        ];
        let other_path = CaseState {
            locals: vec![ValueFact::CaseObject { origin: right_origin }],
            stack: vec![ValueFact::PayloadRead {
                origin: right_origin,
                binding: 2,
                field: 0,
                expression: 7,
            }],
            witnesses: BTreeMap::from([(0, WitnessFact { origin: right_origin })]),
            fresh_reservations: BTreeMap::new(),
        };
        let mut pending = std::collections::VecDeque::new();
        let mut work_cells = 0;
        super::merge_state(0, other_path, 0, 9, &mut incoming, &mut pending, &mut work_cells).expect("same CFG state shape");
        let joined = incoming[0].as_ref().expect("existing join state");
        assert_eq!(joined.locals, vec![ValueFact::Unknown]);
        assert_eq!(joined.stack, vec![ValueFact::Unknown]);
        assert!(joined.witnesses.is_empty());
        assert_eq!(pending.pop_front(), Some(0));
    }

    #[test]
    fn releasing_a_witness_origin_drops_case_aliases() {
        let old = origin(10);
        let mut state = CaseState {
            locals: vec![
                ValueFact::CaseObject { origin: old },
                ValueFact::Payload {
                    origin: old,
                    binding: 2,
                    field: 0,
                },
            ],
            stack: vec![ValueFact::PayloadRead {
                origin: old,
                binding: 2,
                field: 0,
                expression: 7,
            }],
            witnesses: BTreeMap::from([(0, WitnessFact { origin: old })]),
            fresh_reservations: BTreeMap::new(),
        };
        state.kill_origin(old);
        assert!(state.locals.iter().all(|fact| *fact == ValueFact::Unknown));
        assert!(state.stack.iter().all(|fact| *fact == ValueFact::Unknown));
        assert!(state.witnesses.is_empty());
    }

    #[test]
    fn direct_provenance_rejects_forged_operation_and_invocation_authority() {
        use telos_compiler_artifact::executable::semantic::{PortableCallEnvironmentId, PortableCallEnvironmentV1};

        let (image, _, snapshot) = direct_fixture();
        let mut wrong_operation = image.clone();
        wrong_operation.prototypes[1].case_trait_sites[0].operation = wrong_operation.prototypes[1].case_trait_sites[0].operation.wrapping_add(1);
        expect_provenance_rejection(&wrong_operation, &snapshot, "case operation");

        let mut wrong_variant = image.clone();
        wrong_variant.semantic_pools[0].variant_targets[0].selector = "Other".into();
        expect_provenance_rejection(&wrong_variant, &snapshot, "case variant");

        let mut wrong_invocation_index = image.clone();
        let mut unrelated = wrong_invocation_index.semantic_pools[0].trait_requirement_invocations[0].clone();
        unrelated.requirement.selector = "unrelated".to_owned();
        wrong_invocation_index.semantic_pools[0].trait_requirement_invocations.push(unrelated);
        let I::InvokeCaseTraitRequirement { case_local, variant, .. } = wrong_invocation_index.prototypes[1].code[15] else {
            panic!("fixture site is a case invocation");
        };
        wrong_invocation_index.prototypes[1].code[15] = I::InvokeCaseTraitRequirement { slot: 1, case_local, variant };
        expect_provenance_rejection(&wrong_invocation_index, &snapshot, "case invocation");

        let mut wrong_witness_slot = image.clone();
        wrong_witness_slot.semantic_pools[0].trait_requirement_invocations[0].requirement_slot ^= 1;
        expect_provenance_rejection(&wrong_witness_slot, &snapshot, "case invocation");

        let mut unexpected_environment = image;
        let I::InvokeCaseTraitRequirement { .. } = unexpected_environment.prototypes[1].code[15] else {
            panic!("fixture site is a case invocation");
        };
        let callable = match &unexpected_environment.prototypes[1].owner {
            PrototypeOwnerV1::Callable { callable } => callable.clone(),
            _ => panic!("fixture is callable-owned"),
        };
        unexpected_environment.semantic_pools[0].call_environments.push(PortableCallEnvironmentV1 {
            callable,
            bindings: Vec::new(),
            conformance_slots: Vec::new(),
        });
        unexpected_environment.semantic_pools[0].trait_requirement_invocations[0].call_environment = Some(PortableCallEnvironmentId(0));
        expect_provenance_rejection(&unexpected_environment, &snapshot, "case invocation");
    }

    #[test]
    fn direct_provenance_rejects_unguarded_edges_and_interior_test_entries() {
        let (image, _, snapshot) = direct_fixture();

        let mut detached_test = image.clone();
        detached_test.prototypes[1].code[4] = I::Pop {};
        expect_provenance_rejection(&detached_test, &snapshot, "case variant test");

        // The false edge joins the success-body entry after consuming the test
        // result. The direct proof must not let the failed test borrow the
        // witness created only on the success edge.
        let mut bypassed_opening = image.clone();
        let I::JumpIfFalse { .. } = bypassed_opening.prototypes[1].code[4] else {
            panic!("fixture has a variant-test branch");
        };
        // Branch offsets are relative to the next instruction. Offset 0
        // targets the same first success-body instruction as fallthrough, so
        // CFG and stack preflight accept the join while provenance loses the
        // success-only witness.
        bypassed_opening.prototypes[1].code[4] = I::JumpIfFalse { operand0: 0 };
        expect_provenance_rejection(&bypassed_opening, &snapshot, "case payload");

        // This branch is unreachable after the fixture's Return, but its
        // in-range target still may not enter either instruction inside the
        // guarded test sequence.
        for target in [3, 4] {
            let mut interior_entry = image.clone();
            let prototype = &mut interior_entry.prototypes[1];
            let next = i32::try_from(prototype.code.len() + 1).expect("small test index");
            prototype.code.push(I::Jump { operand0: target - next });
            prototype.spans.push(prototype.spans.last().expect("fixture has spans").clone());
            expect_interior_entry_rejection(&interior_entry, &snapshot);
        }
    }

    #[test]
    fn direct_provenance_rejects_stale_witness_after_scratch_slot_shifts() {
        let (image, _, snapshot) = direct_fixture();

        let mut reserved_before_witness = image.clone();
        {
            let prototype = &mut reserved_before_witness.prototypes[1];
            prototype.code.insert(5, I::ReserveScratchLocal { operand0: 1 });
            prototype.max_slots += 1;
            for instruction in prototype.code.iter_mut().skip(6) {
                match instruction {
                    I::GetLocal { operand0 } | I::SetLocal { operand0 } if *operand0 >= 1 => *operand0 += 1,
                    _ => {}
                }
            }
            // Keep the invocation's old local deliberately stale. The witness
            // and its aliases have shifted from slot 1 to slot 2.
            prototype.case_trait_sites[0].instruction += 1;
            for anchor in &mut prototype.case_provenance_anchors {
                if anchor.instruction >= 5 {
                    anchor.instruction += 1;
                }
            }
            prototype.spans.insert(5, telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 });
            if let I::JumpIfFalse { operand0 } = prototype.code[4] {
                prototype.code[4] = I::JumpIfFalse { operand0: operand0 + 1 };
            } else {
                panic!("fixture has a variant-test branch");
            }
        }
        expect_provenance_rejection(&reserved_before_witness, &snapshot, "case witness");

        let mut released_before_witness = image;
        {
            let prototype = &mut released_before_witness.prototypes[1];
            // The exact scrutinee binding read stays in its canonical
            // parameter slot. Copy that checked read into a temporary slot
            // after the anchor so a later scratch release can shift the tested
            // witness without invalidating the earlier read fact.
            prototype.code.splice(
                3..3,
                [
                    I::ReserveScratchLocal { operand0: 1 },
                    I::SetLocal { operand0: 2 },
                    I::Pop {},
                    I::GetLocal { operand0: 2 },
                ],
            );
            prototype.max_slots += 1;
            prototype.case_trait_sites[0].instruction += 4;
            // The original case object and scratch payload locals have all
            // shifted by the inserted slot through the invocation.
            for instruction in prototype.code.iter_mut().skip(9).take(10) {
                match instruction {
                    I::GetLocal { operand0 } | I::SetLocal { operand0 } if *operand0 >= 1 => *operand0 += 1,
                    _ => {}
                }
            }
            for anchor in &mut prototype.case_provenance_anchors {
                if anchor.instruction >= 3 {
                    anchor.instruction += 4;
                }
            }
            let inserted_span = telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 };
            for offset in 0..4 {
                prototype.spans.insert(3 + offset, inserted_span.clone());
            }

            // Release the reserved slot after both operands are on the stack.
            // The witness shifts back to slot 1 while the invocation
            // deliberately keeps its stale slot 2 operand.
            prototype.code.insert(19, I::ReleaseScratchLocal { operand0: 1 });
            prototype.case_trait_sites[0].instruction += 1;
            prototype.spans.insert(19, inserted_span);
            let invoke_index = prototype.case_trait_sites[0].instruction as usize;
            if let I::InvokeCaseTraitRequirement { slot, variant, .. } = prototype.code[invoke_index] {
                prototype.code[invoke_index] = I::InvokeCaseTraitRequirement { slot, case_local: 2, variant };
            } else {
                panic!("fixture site is a case invocation");
            }
            if let I::JumpIfFalse { operand0 } = prototype.code[8] {
                prototype.code[8] = I::JumpIfFalse { operand0: operand0 + 1 };
            } else {
                panic!("fixture has a variant-test branch");
            }
        }
        expect_provenance_rejection(&released_before_witness, &snapshot, "case witness");
    }

    #[test]
    fn direct_provenance_rejects_forged_payload_and_ordered_operand_facts() {
        let (image, _, snapshot) = direct_fixture();

        let mut wrong_field = image.clone();
        let left_payload = wrong_field.prototypes[1]
            .case_provenance_anchors
            .iter_mut()
            .find(|anchor| anchor.instruction == 6)
            .expect("left payload anchor");
        let A::Payload {
            match_expression,
            arm,
            binding,
            ..
        } = left_payload.kind
        else {
            panic!("payload anchor");
        };
        left_payload.kind = A::Payload {
            match_expression,
            arm,
            binding,
            field: 1,
        };
        wrong_field.prototypes[1].code[6] = I::GetVariantPayload { operand0: 1 };
        expect_provenance_rejection(&wrong_field, &snapshot, "case payload");

        let mut wrong_binding = image.clone();
        let right_binding = match &wrong_binding.prototypes[1]
            .case_provenance_anchors
            .iter()
            .find(|anchor| anchor.instruction == 10)
            .expect("right payload anchor")
            .kind
        {
            A::Payload { binding, .. } => *binding,
            _ => panic!("payload anchor"),
        };
        let left_payload = wrong_binding.prototypes[1]
            .case_provenance_anchors
            .iter_mut()
            .find(|anchor| anchor.instruction == 6)
            .expect("left payload anchor");
        let A::Payload {
            match_expression, arm, field, ..
        } = left_payload.kind
        else {
            panic!("payload anchor");
        };
        left_payload.kind = A::Payload {
            match_expression,
            arm,
            binding: right_binding,
            field,
        };
        expect_provenance_rejection(&wrong_binding, &snapshot, "case payload");

        let mut unrelated_operand = image.clone();
        unrelated_operand.prototypes[1].code[13] = I::GetLocal { operand0: 1 };
        expect_provenance_rejection(&unrelated_operand, &snapshot, "case binding read");

        let mut swapped_operands = image;
        swapped_operands.prototypes[1].code.swap(13, 14);
        swapped_operands.prototypes[1].case_provenance_anchors.swap(4, 5);
        swapped_operands.prototypes[1].case_provenance_anchors[4].instruction = 13;
        swapped_operands.prototypes[1].case_provenance_anchors[5].instruction = 14;
        expect_provenance_rejection(&swapped_operands, &snapshot, "case operands");
    }

    #[test]
    fn direct_provenance_rejects_payload_projection_from_an_unrelated_local() {
        let (image, _, snapshot) = direct_fixture();
        let mut wrong_producer = image;
        wrong_producer.prototypes[1].code[5] = I::GetLocal { operand0: 2 };
        expect_provenance_rejection(&wrong_producer, &snapshot, "case payload");
    }

    #[test]
    fn direct_provenance_drops_reopened_overwritten_and_transformed_authority() {
        let (image, _, snapshot) = direct_fixture();

        let mut loop_crosses_opening = image.clone();
        loop_crosses_opening.prototypes[1].code.insert(13, I::True {});
        loop_crosses_opening.prototypes[1].code.insert(14, I::JumpIfFalse { operand0: -13 });
        loop_crosses_opening.prototypes[1].case_trait_sites[0].instruction = 17;
        for anchor in &mut loop_crosses_opening.prototypes[1].case_provenance_anchors {
            if anchor.instruction >= 13 {
                anchor.instruction += 2;
            }
        }
        if let I::JumpIfFalse { operand0 } = loop_crosses_opening.prototypes[1].code[4] {
            loop_crosses_opening.prototypes[1].code[4] = I::JumpIfFalse { operand0: operand0 + 2 };
        } else {
            panic!("fixture has a variant-test branch");
        }
        loop_crosses_opening.prototypes[1].spans.extend([
            telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
            telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 },
        ]);
        expect_provenance_rejection(&loop_crosses_opening, &snapshot, "case binding read");

        let mut overwritten_witness = image.clone();
        let prototype = &mut overwritten_witness.prototypes[1];
        prototype.code.splice(
            13..16,
            [
                I::GetLocal { operand0: 3 },
                I::Dup {},
                I::SetLocal { operand0: 1 },
                I::InvokeCaseTraitRequirement {
                    slot: 0,
                    case_local: 1,
                    variant: 0,
                },
            ],
        );
        prototype.case_trait_sites[0].instruction = 16;
        prototype.case_provenance_anchors.retain(|anchor| anchor.instruction < 13);
        prototype.spans.push(telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 });
        if let I::JumpIfFalse { operand0 } = prototype.code[4] {
            prototype.code[4] = I::JumpIfFalse { operand0: operand0 + 1 };
        } else {
            panic!("fixture has a variant-test branch");
        }
        expect_provenance_rejection(&overwritten_witness, &snapshot, "case witness");

        let mut released_payload = image.clone();
        released_payload.prototypes[1].code[12] = I::ReleaseScratchLocal { operand0: 2 };
        released_payload.prototypes[1].code[14] = I::GetLocal { operand0: 2 };
        expect_provenance_rejection(&released_payload, &snapshot, "case binding read");

        let mut wrong_witness_local = image.clone();
        let I::InvokeCaseTraitRequirement { slot, variant, .. } = wrong_witness_local.prototypes[1].code[15] else {
            panic!("fixture site is a case invocation");
        };
        wrong_witness_local.prototypes[1].code[15] = I::InvokeCaseTraitRequirement { slot, case_local: 2, variant };
        expect_provenance_rejection(&wrong_witness_local, &snapshot, "case variant test");

        let mut different_opening_origins_join = image.clone();
        let prototype = &mut different_opening_origins_join.prototypes[1];
        let previous_anchors = prototype.case_provenance_anchors.clone();
        prototype.code = vec![
            I::ReserveScratchLocal { operand0: 2 },
            I::ReserveScratchLocal { operand0: 3 },
            I::GetLocal { operand0: 1 },
            I::IsVariant { operand0: 0 },
            I::JumpIfFalse { operand0: 1 },
            I::Jump { operand0: 3 },
            I::GetLocal { operand0: 1 },
            I::IsVariant { operand0: 0 },
            I::JumpIfFalse { operand0: 13 },
            I::GetLocal { operand0: 1 },
            I::GetVariantPayload { operand0: 0 },
            I::SetLocal { operand0: 2 },
            I::Pop {},
            I::GetLocal { operand0: 1 },
            I::GetVariantPayload { operand0: 1 },
            I::SetLocal { operand0: 3 },
            I::Pop {},
            I::GetLocal { operand0: 2 },
            I::GetLocal { operand0: 3 },
            I::InvokeCaseTraitRequirement {
                slot: 0,
                case_local: 1,
                variant: 0,
            },
            I::Nil {},
            I::Return {},
            I::Return {},
        ];
        prototype.case_trait_sites[0].instruction = 19;
        prototype.case_provenance_anchors = vec![
            previous_anchors[0].clone(),
            previous_anchors[1].clone(),
            previous_anchors[0].clone(),
            previous_anchors[1].clone(),
            previous_anchors[2].clone(),
            previous_anchors[3].clone(),
            previous_anchors[4].clone(),
            previous_anchors[5].clone(),
        ];
        for (anchor, instruction) in prototype.case_provenance_anchors.iter_mut().zip([2, 3, 6, 7, 10, 14, 17, 18]) {
            anchor.instruction = instruction;
        }
        prototype.spans = vec![telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 }; prototype.code.len()];
        expect_provenance_rejection(&different_opening_origins_join, &snapshot, "case payload");

        let mut unsupported_transform = image;
        let prototype = &mut unsupported_transform.prototypes[1];
        prototype.code.splice(
            14..17,
            [
                I::WrapSome {},
                I::GetLocal { operand0: 3 },
                I::InvokeCaseTraitRequirement {
                    slot: 0,
                    case_local: 1,
                    variant: 0,
                },
                I::Return {},
            ],
        );
        prototype.case_trait_sites[0].instruction = 16;
        prototype.case_provenance_anchors.retain(|anchor| anchor.instruction != 14);
        prototype.spans.push(telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 });
        if let I::JumpIfFalse { operand0 } = prototype.code[4] {
            prototype.code[4] = I::JumpIfFalse { operand0: operand0 + 1 };
        } else {
            panic!("fixture has a variant-test branch");
        }
        expect_provenance_rejection(&unsupported_transform, &snapshot, "case witness");
    }

    #[test]
    fn result_binding_provenance_positive_and_hostile_matrix() {
        let (image, scope, snapshot) = crate::artifact::validate::tests::result_binding_case_provenance_fixture();
        let limits = telos_compiler_artifact::executable::image::ExecutableImageLimitsV1::default();
        let admit = |candidate| {
            crate::artifact::validate::validate_package_executable_image(
                std::sync::Arc::new(candidate),
                &scope,
                &[],
                &std::collections::BTreeSet::new(),
                &snapshot,
                &limits,
            )
        };

        // A-P04: two initialized result bindings pass full package admission.
        admit(image.clone()).expect("A-P04: two initialized result bindings must be admitted");

        // A-P06: valid CFG branch preserving identical binding authority passes.
        {
            let mut branch_preserving = image.clone();
            let p = &mut branch_preserving.prototypes[1];
            p.code
                .splice(25..25, [I::GetLocal { operand0: 2 }, I::JumpIfFalse { operand0: 1 }, I::Jump { operand0: 0 }]);
            p.spans.splice(25..25, vec![p.spans[0].clone(); 3]);
            p.case_trait_sites[0].instruction += 3;
            for anchor in &mut p.case_provenance_anchors {
                if anchor.instruction >= 25 {
                    anchor.instruction += 3;
                }
            }
            if let I::JumpIfFalse { operand0 } = &mut p.code[4] {
                *operand0 += 3;
            }
            admit(branch_preserving).expect("A-P06: branch preserving identical binding authority must be admitted");
        }

        let (first_init_idx, first_binding, first_producer) = image.prototypes[1]
            .case_provenance_anchors
            .iter()
            .enumerate()
            .find_map(|(i, a)| match a.kind {
                A::BindingInitialization { binding, producer_expression } => Some((i, binding, producer_expression)),
                _ => None,
            })
            .expect("first init anchor");
        let (second_init_idx, second_binding, second_producer) = image.prototypes[1]
            .case_provenance_anchors
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, a)| match a.kind {
                A::BindingInitialization { binding, producer_expression } => Some((i, binding, producer_expression)),
                _ => None,
            })
            .expect("second init anchor");
        assert_ne!(first_binding, second_binding);
        assert_ne!(first_producer, second_producer);

        // A-N01: remove initialization anchor.
        let mut missing_init = image.clone();
        missing_init.prototypes[1].case_provenance_anchors.remove(first_init_idx);
        expect_provenance_rejection(&missing_init, &snapshot, "case binding initialization");

        // A-N02: move initialization anchor to GetLocal (rejected by wire structure).
        let mut moved_to_get = image.clone();
        moved_to_get.prototypes[1].case_provenance_anchors[first_init_idx].instruction = 25;
        moved_to_get.prototypes[1]
            .case_provenance_anchors
            .retain(|a| !(a.instruction == 25 && matches!(a.kind, A::BindingRead { .. })));
        moved_to_get.prototypes[1].case_provenance_anchors.sort_by_key(|a| a.instruction);
        assert!(
            moved_to_get.validate_structure(&limits).is_err(),
            "A-N02: init anchor on GetLocal must fail wire validation"
        );

        // A-N03: change binding ordinal on initialization anchor.
        let mut wrong_binding = image.clone();
        wrong_binding.prototypes[1].case_provenance_anchors[first_init_idx].kind = A::BindingInitialization {
            binding: second_binding,
            producer_expression: first_producer,
        };
        expect_provenance_rejection(&wrong_binding, &snapshot, "case binding initialization");

        // A-N04: change producer ordinal on initialization anchor.
        let mut wrong_producer = image.clone();
        wrong_producer.prototypes[1].case_provenance_anchors[first_init_idx].kind = A::BindingInitialization {
            binding: first_binding,
            producer_expression: second_producer,
        };
        expect_provenance_rejection(&wrong_producer, &snapshot, "case binding initialization");

        // A-N05: initialize from an unrelated value.
        let mut unrelated_value = image.clone();
        let p = &mut unrelated_value.prototypes[1];
        p.code.splice(17..17, [I::Pop {}, I::GetLocal { operand0: 2 }]);
        p.spans.splice(17..17, vec![p.spans[0].clone(); 2]);
        p.case_trait_sites[0].instruction += 2;
        for anchor in &mut p.case_provenance_anchors {
            if anchor.instruction >= 17 {
                anchor.instruction += 2;
            }
        }
        for site in &mut p.resolved_call_environments {
            if site.instruction >= 17 {
                site.instruction += 2;
            }
        }
        if let I::JumpIfFalse { operand0 } = &mut p.code[4] {
            *operand0 += 2;
        }
        expect_provenance_rejection(&unrelated_value, &snapshot, "case binding initialization");

        // A-N06: initialize a previously occupied slot.
        let mut occupied_slot = image.clone();
        let p = &mut occupied_slot.prototypes[1];
        p.code.splice(17..17, [I::Dup {}, I::SetLocal { operand0: 5 }, I::Pop {}]);
        p.spans.splice(17..17, vec![p.spans[0].clone(); 3]);
        p.case_trait_sites[0].instruction += 3;
        for anchor in &mut p.case_provenance_anchors {
            if anchor.instruction >= 17 {
                anchor.instruction += 3;
            }
        }
        for site in &mut p.resolved_call_environments {
            if site.instruction >= 17 {
                site.instruction += 3;
            }
        }
        if let I::JumpIfFalse { operand0 } = &mut p.code[4] {
            *operand0 += 3;
        }
        expect_provenance_rejection(&occupied_slot, &snapshot, "case binding initialization");

        // A-N07: branch joining fresh and already-initialized reservation before anchored SetLocal(5).
        let mut bypassed_reserve = image.clone();
        let p = &mut bypassed_reserve.prototypes[1];
        p.code.splice(
            17..17,
            [
                I::GetLocal { operand0: 2 },
                I::JumpIfFalse { operand0: 3 },
                I::Dup {},
                I::SetLocal { operand0: 5 },
                I::Pop {},
            ],
        );
        p.spans.splice(17..17, vec![p.spans[0].clone(); 5]);
        p.case_trait_sites[0].instruction += 5;
        for anchor in &mut p.case_provenance_anchors {
            if anchor.instruction >= 17 {
                anchor.instruction += 5;
            }
        }
        for site in &mut p.resolved_call_environments {
            if site.instruction >= 17 {
                site.instruction += 5;
            }
        }
        if let I::JumpIfFalse { operand0 } = &mut p.code[4] {
            *operand0 += 5;
        }
        expect_provenance_rejection(&bypassed_reserve, &snapshot, "case binding initialization");

        // A-N08: duplicate initialization anchor for the same binding.
        let mut dup_init = image.clone();
        let p = &mut dup_init.prototypes[1];
        p.case_provenance_anchors[second_init_idx].kind = A::BindingInitialization {
            binding: first_binding,
            producer_expression: first_producer,
        };
        expect_provenance_rejection(&dup_init, &snapshot, "case binding initialization");

        // A-N09: overwrite initialized binding before consumer read.
        let mut overwrite_binding = image.clone();
        let p = &mut overwrite_binding.prototypes[1];
        p.code.splice(25..25, [I::GetLocal { operand0: 2 }, I::SetLocal { operand0: 5 }, I::Pop {}]);
        p.spans.splice(25..25, vec![p.spans[0].clone(); 3]);
        p.case_trait_sites[0].instruction += 3;
        for anchor in &mut p.case_provenance_anchors {
            if anchor.instruction >= 25 {
                anchor.instruction += 3;
            }
        }
        if let I::JumpIfFalse { operand0 } = &mut p.code[4] {
            *operand0 += 3;
        }
        expect_provenance_rejection(&overwrite_binding, &snapshot, "case binding read");

        // A-N10: read wrong physical slot.
        let mut wrong_slot = image.clone();
        wrong_slot.prototypes[1].code[25] = I::GetLocal { operand0: 6 };
        expect_provenance_rejection(&wrong_slot, &snapshot, "case binding read");

        // A-N11: swap final operands.
        let mut swapped_operands = image.clone();
        let p = &mut swapped_operands.prototypes[1];
        p.code.swap(25, 26);
        let left_read_idx = p.case_provenance_anchors.iter().position(|a| a.instruction == 25).unwrap();
        let right_read_idx = p.case_provenance_anchors.iter().position(|a| a.instruction == 26).unwrap();
        p.case_provenance_anchors.swap(left_read_idx, right_read_idx);
        p.case_provenance_anchors[left_read_idx].instruction = 25;
        p.case_provenance_anchors[right_read_idx].instruction = 26;
        expect_provenance_rejection(&swapped_operands, &snapshot, "case operands");

        // A-N12: release witness before final use (right before InvokeCaseTraitRequirement).
        let mut killed_witness = image.clone();
        let p = &mut killed_witness.prototypes[1];
        p.code.splice(27..27, [I::GetLocal { operand0: 2 }, I::SetLocal { operand0: 1 }, I::Pop {}]);
        p.spans.splice(27..27, vec![p.spans[0].clone(); 3]);
        p.case_trait_sites[0].instruction += 3;
        for anchor in &mut p.case_provenance_anchors {
            if anchor.instruction >= 27 {
                anchor.instruction += 3;
            }
        }
        if let I::JumpIfFalse { operand0 } = &mut p.code[4] {
            *operand0 += 3;
        }
        expect_provenance_rejection(&killed_witness, &snapshot, "case witness");

        // A-N15: merge different producers at CFG join.
        let mut conflicting_join = image.clone();
        let p = &mut conflicting_join.prototypes[1];
        p.code.splice(
            25..25,
            [
                I::GetLocal { operand0: 2 },
                I::JumpIfFalse { operand0: 3 },
                I::GetLocal { operand0: 6 },
                I::SetLocal { operand0: 5 },
                I::Pop {},
            ],
        );
        p.spans.splice(25..25, vec![p.spans[0].clone(); 5]);
        p.case_trait_sites[0].instruction += 5;
        for anchor in &mut p.case_provenance_anchors {
            if anchor.instruction >= 25 {
                anchor.instruction += 5;
            }
        }
        if let I::JumpIfFalse { operand0 } = &mut p.code[4] {
            *operand0 += 5;
        }
        expect_provenance_rejection(&conflicting_join, &snapshot, "case binding read");
    }
}
