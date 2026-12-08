//! opt.runtime.source-wrapper-intrinsics: normalized receiver-forwarding executable body evidence.
//!
//! A body digest is not an elision authorization. The first slice reconstructs
//! the semantic target and executable body from an already admitted Universe.
//! It intentionally does not introduce CertifiedWrapper or a new wire schema.

use super::*;
use telos_common::runtime_intrinsic::{RuntimeIntrinsicFastShape, RuntimeIntrinsicOperation};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::executable::constant::{MethodBodyV1, MethodSignatureKindV1, VisibilityV1};
use telos_semantic::runtime_intrinsic::{RuntimeIntrinsicWrapperTarget, WRAPPER_SEMANTIC_NORMALIZATION_VERSION, runtime_intrinsic_wrapper_target};

const WRAPPER_COMPILER_NORMALIZATION_VERSION: u32 = 2;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct WrapperBodyEvidence {
    pub wrapper: StableCallableRef,
    pub delegated: StableCallableRef,
    pub operation: RuntimeIntrinsicOperation,
    pub shape: RuntimeIntrinsicFastShape,
    pub body_digest: ArtifactDigest,
    pub semantic_normalization_version: u32,
    pub compiler_normalization_version: u32,
    method_constant: usize,
}

impl WrapperBodyEvidence {
    pub(super) fn certificate(&self) -> telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1 {
        telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1 {
            callable: self.wrapper.clone(),
            delegated_callable: self.delegated.clone(),
            operation: super::super::semantic::portable_runtime_intrinsic_operation(self.operation),
            body_digest: self.body_digest.0,
            semantic_normalization_version: self.semantic_normalization_version,
            compiler_normalization_version: self.compiler_normalization_version,
        }
    }

    pub(super) fn matches_certificate(&self, claim: &telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1) -> bool {
        &self.certificate() == claim
    }

    pub(super) fn is_intercepted(&self, attributes: &telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1) -> bool {
        attributes
            .method_chains
            .iter()
            .any(|entry| entry.callable == self.wrapper || entry.callable == self.delegated || entry.constant_id as usize == self.method_constant)
    }
}

/// Collect only the current narrow canonical owner, reusing the provenance
/// already computed by formal Universe validation. Package images never mint
/// these evidence records. This is a candidate inventory, not authorization.
pub(super) fn collect_wrapper_body_evidence(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> BTreeMap<StableCallableRef, WrapperBodyEvidence> {
    #[cfg(feature = "perf-observability")]
    let perf = telos_observability::PerfContext::current_thread();
    #[cfg(feature = "perf-observability")]
    let mut active = None::<(telos_observability::PerfContextInstallGuard, telos_observability::PerfSpanGuard)>;
    macro_rules! stage {
        ($phase:ident) => {
            #[cfg(feature = "perf-observability")]
            if perf.collects_details() {
                if let Some((context, span)) = active.take() {
                    drop(context);
                    span.finish(telos_observability::PerfOutcome::Success);
                }
                let span = perf.span(telos_observability::PerfPhase::$phase);
                let context = span.child_context().install_current_thread();
                active = Some((context, span));
            }
        };
    }
    macro_rules! finish {
        () => {
            #[cfg(feature = "perf-observability")]
            if let Some((context, span)) = active.take() {
                drop(context);
                span.finish(telos_observability::PerfOutcome::Success);
            }
        };
    }
    stage!(ExecutableWrapperCandidates);
    let owners: Vec<_> = [
        telos_native_meta::UniverseKey::Bytes,
        telos_native_meta::UniverseKey::List,
        telos_native_meta::UniverseKey::Array,
        telos_native_meta::UniverseKey::Vector,
        telos_native_meta::UniverseKey::Slice,
        telos_native_meta::UniverseKey::Tuple,
    ]
    .into_iter()
    .map(telos_semantic::core_surface::universe_declaration)
    .collect();
    // Only semantically eligible candidates get scratch entries. Never build
    // an owned copy of the entire activation inventory, and fall back to the
    // equivalent streaming scan if scratch reservation cannot be satisfied.
    let mut candidates = Vec::new();
    for (callable, _) in snapshot.callable_signatures.iter() {
        if !callable.try_declaration_owner().is_some_and(|decl| owners.contains(decl)) {
            continue;
        }
        let Some(target) = runtime_intrinsic_wrapper_target(snapshot, callable) else {
            continue;
        };
        if candidates.try_reserve(1).is_err() {
            finish!();
            return collect_wrapper_body_evidence_linear(image, snapshot, activations);
        }
        candidates.push(WrapperCandidate {
            stable: to_stable_callable(callable),
            order: candidates.len(),
            target,
            body: BodyMatch::Absent,
        });
    }
    if candidates.is_empty() {
        finish!();
        return BTreeMap::new();
    }
    // Preserve original iteration order for duplicate stable keys.
    candidates.sort_unstable_by(|a, b| a.stable.cmp(&b.stable).then(a.order.cmp(&b.order)));
    stage!(ExecutableWrapperActivationMatch);
    for (index, activation) in activations.iter().enumerate() {
        let Some(activation) = activation.as_ref() else { continue };
        let ProvenanceFact::Exact(Some(caller)) = &activation.conformance_caller else {
            continue;
        };
        let first = candidates.partition_point(|candidate| &candidate.stable < caller);
        if candidates.get(first).is_none_or(|candidate| &candidate.stable != caller) {
            continue;
        }
        let Some(body) = exact_method_body(image, index, activation) else { continue };
        for candidate in candidates[first..].iter_mut().take_while(|candidate| &candidate.stable == caller) {
            candidate.body.record(body);
        }
    }
    stage!(ExecutableWrapperNormalize);
    let evidence = candidates
        .into_iter()
        .filter_map(|candidate| {
            let BodyMatch::Unique((index, method_constant, layout)) = candidate.body else {
                return None;
            };
            let evidence = normalize_forwarding_body(image, index, method_constant, layout, None, &candidate.target)?;
            Some((evidence.wrapper.clone(), evidence))
        })
        .collect();
    finish!();
    evidence
}

type MethodBody<'a> = (usize, usize, &'a StableClassRefV1);

enum BodyMatch<'a> {
    Absent,
    Unique(MethodBody<'a>),
    Ambiguous,
}

impl<'a> BodyMatch<'a> {
    fn record(&mut self, body: MethodBody<'a>) {
        *self = match self {
            Self::Absent => Self::Unique(body),
            Self::Unique(_) | Self::Ambiguous => Self::Ambiguous,
        };
    }
}

struct WrapperCandidate<'a> {
    stable: StableCallableRef,
    order: usize,
    target: RuntimeIntrinsicWrapperTarget,
    body: BodyMatch<'a>,
}

fn exact_method_body<'a>(image: &ExecutableImageV1, index: usize, activation: &'a PrototypeActivationProvenance) -> Option<MethodBody<'a>> {
    // A nested closure inheriting a lexical caller is not the method body.
    let ProvenanceFact::Exact(ActivationAuthority {
        layout: FieldLayoutAuthority::Class(layout),
        origin: ReceiverOrigin::Method { method_constant, .. },
    }) = &activation.receiver
    else {
        return None;
    };
    let ConstantRecipeV1::Method { recipe } = image.constants.get(*method_constant)? else {
        return None;
    };
    let (body, _) = method_body_prototype(image, *method_constant, &recipe.body).ok()?;
    (body == Some(index)).then_some((index, *method_constant, layout))
}

pub(super) fn collect_wrapper_body_evidence_linear(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> BTreeMap<StableCallableRef, WrapperBodyEvidence> {
    let owners: Vec<_> = [
        telos_native_meta::UniverseKey::Bytes,
        telos_native_meta::UniverseKey::List,
        telos_native_meta::UniverseKey::Array,
        telos_native_meta::UniverseKey::Vector,
        telos_native_meta::UniverseKey::Slice,
        telos_native_meta::UniverseKey::Tuple,
    ]
    .into_iter()
    .map(telos_semantic::core_surface::universe_declaration)
    .collect();
    snapshot
        .callable_signatures
        .iter()
        .filter_map(|(callable, _)| {
            if !callable.try_declaration_owner().is_some_and(|decl| owners.contains(decl)) {
                return None;
            }
            let evidence = derive_wrapper_body_evidence(image, snapshot, activations, None, callable)?;
            Some((evidence.wrapper.clone(), evidence))
        })
        .collect()
}

/// Discover a single installed body by the *validated* method-installation
/// provenance, not the nested prototype name, ordinal or its source span.
pub(super) fn derive_wrapper_body_evidence(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
    attributes: Option<&telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>,
    wrapper: &telos_semantic::identity::CallableId,
) -> Option<WrapperBodyEvidence> {
    let target = runtime_intrinsic_wrapper_target(snapshot, wrapper)?;
    let stable = to_stable_callable(wrapper);
    let mut bodies = activations.iter().enumerate().filter_map(|(index, activation)| {
        let activation = activation.as_ref()?;
        if !matches!(&activation.conformance_caller, ProvenanceFact::Exact(Some(caller)) if caller == &stable) {
            return None;
        }
        exact_method_body(image, index, activation)
    });
    let (index, method_constant, layout) = bodies.next()?;
    if bodies.next().is_some() {
        return None;
    }
    normalize_forwarding_body(image, index, method_constant, layout, attributes, &target)
}

/// The structural half is strict and closed: one self producer, one ordinary
/// zero-argument send, one return, no captures or semantic side effects.
/// This version refuses specialized sends and every send-boundary row.
/// Absence of a row in an old image is NOT proof of an elidable boundary.
fn normalize_forwarding_body(
    image: &ExecutableImageV1,
    index: usize,
    method_constant: usize,
    layout: &StableClassRefV1,
    attributes: Option<&telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>,
    target: &RuntimeIntrinsicWrapperTarget,
) -> Option<WrapperBodyEvidence> {
    use PortableInstructionV1 as I;
    let wrapper = to_stable_callable(&target.wrapper);
    let delegated = to_stable_callable(&target.delegated);
    let StableCallableOwnerRef::Declaration(owner) = &wrapper.owner else {
        return None;
    };
    if layout.declaration != *owner
        || layout.side != wrapper.side
        || wrapper.side != StableDispatchSide::Instance
        || wrapper.owner != delegated.owner
        || wrapper.side != delegated.side
    {
        return None;
    }

    let ConstantRecipeV1::Method { recipe } = image.constants.get(method_constant)? else {
        return None;
    };
    let (body, _) = method_body_prototype(image, method_constant, &recipe.body).ok()?;
    if body != Some(index)
        || recipe.signature.selector != wrapper.selector.as_ref()
        || recipe.signature.kind != MethodSignatureKindV1::Getter
        || recipe.signature.positional_arity != 0
        || recipe.signature.rest.is_some()
        || recipe.visibility != VisibilityV1::Public
        || recipe.contracts.as_ref().is_some_and(|c| !c.is_empty())
        || !recipe.attributes.is_empty()
        || recipe.holder.as_ref().is_some_and(|c| c != layout)
        || recipe.access_owner.as_ref().is_some_and(|c| c != layout)
        || recipe.origin.module.as_ref() != Some(&owner.module)
        || recipe.origin.project.as_ref() != Some(&owner.module.project)
    {
        return None;
    }

    if attributes.is_some_and(|section| {
        section
            .method_chains
            .iter()
            .any(|entry| entry.callable == wrapper || entry.callable == delegated || entry.constant_id as usize == method_constant)
    }) {
        return None;
    }

    let proto = image.prototypes.get(index)?;
    if proto.needs_intrinsic_context
        || proto.arity != 0
        || proto.max_slots != 1
        || !proto.upvalues.is_empty()
        || proto.parameters.fixed_positionals != 0
        || !proto.parameters.fixed_labels.is_empty()
        || proto.parameters.rest.is_some()
        || !proto.send_sites.is_empty()
        || !proto.proxy_creation_sites.is_empty()
        || !proto.family_restriction_sites.is_empty()
        || !proto.resolved_call_environments.is_empty()
        || !proto.variant_constructions.is_empty()
        || !proto.case_trait_sites.is_empty()
        || !proto.case_provenance_anchors.is_empty()
    {
        return None;
    }
    let lane = telos_semantic::runtime_intrinsic::execution_lane_contract(
        &target.binding,
        target.shape,
        telos_common::runtime_intrinsic::RuntimeIntrinsicCoverage::FastShapeOnly,
    )?;
    let pool = image.semantic_pools.get(proto.semantics.0 as usize)?;
    if !pool.runtime_intrinsics.is_empty() {
        return None;
    }
    let selector = match proto.code.as_slice() {
        [
            I::GetSelf {},
            I::Invoke {
                operand0: 0,
                operand1: selector,
            },
            I::Return {},
        ] if !lane.ignores_owner_specialization => {
            if !pool.call_environments.is_empty() {
                return None;
            }
            *selector
        }
        [
            I::GetSelf {},
            I::InvokeSpecialized {
                operand0: 0,
                operand1: selector,
                operand2: env_id,
            },
            I::Return {},
        ] if lane.ignores_owner_specialization => {
            if *env_id != 0 || pool.call_environments.len() != 1 {
                return None;
            }
            let env = &pool.call_environments[0];
            if env.callable != delegated
                || !env.conformance_slots.is_empty()
                || env.bindings.is_empty()
                || !env.bindings.iter().all(|binding| {
                    matches!(
                        &binding.parameter.owner,
                        telos_compiler_artifact::executable::semantic::PortableTypeParameterOwnerV1::Declaration { owner: param_owner }
                            if param_owner == owner
                    )
                })
            {
                return None;
            }
            *selector
        }
        _ => return None,
    };
    let ConstantRecipeV1::Symbol { text } = image.constants.get(proto.constants.get(usize::from(selector))?.0 as usize)? else {
        return None;
    };
    // A spelling comparison only cross-checks the already selected exact
    // semantic callable; it never determines the intrinsic operation.
    if text != &target.delegated.selector.encode() {
        return None;
    }

    let key = target.binding.native_key?;
    let binding_key = crate::native::primitive_binding_key(key);
    let mut anchors = image.native_anchors.iter().enumerate().filter(|(_, a)| a.binding_key == binding_key);
    let (anchor_index, anchor) = anchors.next()?;
    if anchors.next().is_some()
        || anchor.owner != *layout
        || anchor.signature.selector != target.delegated.selector.encode()
        || anchor.signature.kind != MethodSignatureKindV1::Getter
        || anchor.signature.positional_arity != 0
        || anchor.signature.rest.is_some()
        || anchor.contract_identity.is_none()
    {
        return None;
    }
    // The native anchor's contract identity is its host ABI/catalog digest,
    // not a language-level method contract. Recompute it; do not merely
    // trust a string stored in the executable.
    let descriptor = crate::native::PRIMITIVES.iter().find(|d| d.surface.key == key)?;
    if *anchor != expected_native_anchor(descriptor, &telos_native_surface::catalog_fingerprint().0).ok()? {
        return None;
    }
    // Primordial native methods may be installed directly by the host and
    // need not appear as Method constants. Reject any captured native method
    // recipe with attached contracts or attributes.
    let native_methods: Vec<_> = image
        .constants
        .iter()
        .filter_map(|c| {
            let ConstantRecipeV1::Method { recipe } = c else {
                return None;
            };
            let MethodBodyV1::Native { anchor } = &recipe.body else {
                return None;
            };
            (anchor.0 as usize == anchor_index).then_some(recipe)
        })
        .collect();
    if native_methods
        .iter()
        .any(|m| m.contracts.as_ref().is_some_and(|c| !c.is_empty()) || !m.attributes.is_empty())
    {
        return None;
    }

    // Stable identity encoding; no process IDs, constant-pool coordinates,
    // prototype ordinals, diagnostic spans, source text or Debug formatting.
    // The fixed grammar and version jointly describe the only accepted body.
    let body_digest = telos_compiler_artifact::executable::wrapper::forwarding_getter_body_digest(
        WRAPPER_SEMANTIC_NORMALIZATION_VERSION,
        WRAPPER_COMPILER_NORMALIZATION_VERSION,
        &wrapper,
        &delegated,
        target.binding.operation.name(),
        recipe,
        anchor,
    )
    .ok()?;
    Some(WrapperBodyEvidence {
        wrapper,
        delegated,
        operation: target.binding.operation,
        shape: target.shape,
        body_digest,
        semantic_normalization_version: WRAPPER_SEMANTIC_NORMALIZATION_VERSION,
        compiler_normalization_version: WRAPPER_COMPILER_NORMALIZATION_VERSION,
        method_constant,
    })
}
