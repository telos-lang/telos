//! Runtime adapter for the shared Dynamic-`G` inference kernel.
//!
//! The algorithm itself lives once in
//! [`telos_semantic::route_kernel::infer_generic_arguments`] and
//! [`telos_semantic::route_kernel::validate_generic_arguments`]
//! (DSP-DYNAMIC-INFER-SHARED / DYN-G-SHARED-KERNEL). This module only projects
//! runtime type handles ([`RuntimeTypeRef`]) and retained generic-signature
//! metadata into the kernel's [`GenericAlgebra`] view.
//!
//! Every relation is answered exactly or reported undecided:
//!
//! * applied constructors are identified by their resolved runtime class, never
//!   by display name;
//! * subtyping is proven by identity or the nominal superclass chain, refuted
//!   only between two ground nominal classes, and undecided otherwise;
//! * trait bounds use pre-certified forwarding recipes or compiler-derived
//!   call-key evidence. Other trait bounds and existential inference are undecided;
//! * higher-kinded binders are refused at construction instead of being
//!   kind-checked approximately.

use telos_semantic::route_kernel::{GenericAlgebra, GenericInstantiationFailure, GenericParameterBound, GenericShape};
use telos_type_meta::StableTypeParameterRef;
use telos_type_meta::generic::{GenericConstraintRef, StableTraitApplicationRef};
use telos_type_meta::kind::KindNode;
use telos_type_meta::type_node::{StaticArgumentRef, TypeNode};

use crate::heap::{ClassId, Heap};
use crate::typing::context::TypingContextData;
use crate::typing::environment::{RuntimeTypeEnvironment, RuntimeTypeRecipe, instantiate_type_recipe};
use crate::typing::handle::{MetadataPoolId, RuntimeGenericSignatureRef, RuntimeTypeRef};
use crate::typing::inspect;
use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument};
use crate::typing::registry::RuntimeTypingRegistry;
use crate::universe::Universe;

/// Why a runtime generic binder cannot be presented to the shared kernel.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeGenericAlgebraError {
    /// The generic signature metadata is not loaded or is malformed.
    MissingSignature,
    /// A binder parameter has a kind other than proper `Type`; kind checking
    /// of higher-kinded arguments has no exact runtime authority yet.
    HigherKindedParameter {
        /// Binder position of the parameter.
        index: usize,
    },
}

/// Trait application retained by a runtime conformance bound.
#[derive(Clone, Debug)]
pub struct RuntimeTraitBound {
    /// Metadata pool that owns the application's type nodes.
    pub pool: MetadataPoolId,
    /// The exact trait application.
    pub application: StableTraitApplicationRef,
}

/// Exact tuple shape key of a runtime tuple type: element labels in order.
pub type RuntimeTupleKey = Vec<Option<Box<str>>>;

/// [`GenericAlgebra`] over runtime type handles and one retained callable binder.
pub struct RuntimeGenericAlgebra<'a> {
    context: &'a mut TypingContextData,
    registry: &'a RuntimeTypingRegistry,
    heap: &'a Heap,
    universe: &'a Universe,
    signature: Option<RuntimeGenericSignatureRef>,
    parameters: Vec<StableTypeParameterRef>,
    arm_binders: Vec<Vec<StableTypeParameterRef>>,
    constraints: Vec<GenericConstraintRef>,
    certified_environment: Option<&'a RuntimeTypeEnvironment>,
}

impl<'a> RuntimeGenericAlgebra<'a> {
    /// Builds the adapter for `signature`, or for a monomorphic callable when `None`.
    pub fn new(
        context: &'a mut TypingContextData,
        registry: &'a RuntimeTypingRegistry,
        heap: &'a Heap,
        universe: &'a Universe,
        signature: Option<RuntimeGenericSignatureRef>,
    ) -> Result<Self, RuntimeGenericAlgebraError> {
        let (parameters, constraints) = match signature {
            None => (Vec::new(), Vec::new()),
            Some(signature) => {
                let loaded = registry.get_pool(signature.pool).ok_or(RuntimeGenericAlgebraError::MissingSignature)?;
                let record = loaded
                    .bundle
                    .generic_signatures
                    .get(signature.id.0 as usize)
                    .ok_or(RuntimeGenericAlgebraError::MissingSignature)?;
                for (index, parameter) in record.parameters.iter().enumerate() {
                    let parameter_record = loaded
                        .bundle
                        .parameters
                        .iter()
                        .find(|candidate| &candidate.id == parameter)
                        .ok_or(RuntimeGenericAlgebraError::MissingSignature)?;
                    let kind = loaded
                        .bundle
                        .kinds
                        .get(parameter_record.kind.0 as usize)
                        .ok_or(RuntimeGenericAlgebraError::MissingSignature)?;
                    if !matches!(kind.node, KindNode::Type) {
                        return Err(RuntimeGenericAlgebraError::HigherKindedParameter { index });
                    }
                }
                (record.parameters.to_vec(), record.constraints.to_vec())
            }
        };
        Ok(Self {
            context,
            registry,
            heap,
            universe,
            signature,
            parameters,
            arm_binders: Vec::new(),
            constraints,
            certified_environment: None,
        })
    }

    /// Adds the binders of sibling route arms.
    ///
    /// Arms of one route share a uniform, alpha-equivalent binder
    /// (ROUTE-GENERIC-UNIFORM) but each arm's metadata names its own
    /// callable-owned parameters; a sibling parameter observes at its binder
    /// position. Binders of a different arity are ignored, never realigned.
    pub fn with_arm_binders(mut self, binders: Vec<Vec<StableTypeParameterRef>>) -> Self {
        let arity = self.parameters.len();
        self.arm_binders = binders.into_iter().filter(|binder| binder.len() == arity).collect();
        self
    }

    /// The caller has materialized the exact callable's compiler-certified
    /// conformance recipes under the same fixed arguments being validated.
    pub(crate) fn with_certified_environment(mut self, environment: Option<&'a RuntimeTypeEnvironment>) -> Self {
        self.certified_environment = environment;
        self
    }

    fn binder_position(&self, parameter: &StableTypeParameterRef) -> Option<usize> {
        self.parameters.iter().position(|candidate| candidate == parameter).or_else(|| {
            self.arm_binders
                .iter()
                .find_map(|binder| binder.iter().position(|candidate| candidate == parameter))
        })
    }

    fn pool(&self) -> Option<MetadataPoolId> {
        self.signature.map(|signature| signature.pool)
    }

    fn base_form(&self, pool: MetadataPoolId, node: telos_type_meta::type_node::TypeNodeId) -> Option<TypeNode> {
        self.registry.get_pool(pool)?.bundle.types.get(node.0 as usize).map(|entry| entry.form.clone())
    }

    fn base_parameter(&self, ty: RuntimeTypeRef) -> Option<StableTypeParameterRef> {
        match ty {
            RuntimeTypeRef::Base { pool, node } => match self.base_form(pool, node)? {
                TypeNode::Parameter(parameter) => Some(parameter),
                _ => None,
            },
            RuntimeTypeRef::Overlay(_) => None,
        }
    }

    fn constructor_class(&self, origin: RuntimeTypeRef) -> Option<ClassId> {
        inspect::nominal_class(self.context, self.registry, origin)
    }

    fn substitute(&mut self, ty: RuntimeTypeRef, arguments: &[RuntimeTypeRef]) -> Option<RuntimeTypeRef> {
        if let Some(environment) = self.certified_environment {
            return instantiate_type_recipe(RuntimeTypeRecipe::Template(ty), environment, self.context, self.registry);
        }
        let environment = RuntimeTypeEnvironment::new(self.parameters.iter().cloned().zip(arguments.iter().copied()).collect());
        instantiate_type_recipe(RuntimeTypeRecipe::Template(ty), &environment, self.context, self.registry)
    }

    /// Three-valued runtime subtype relation.
    /// Compiler-derived `C |= Call<S>` / `C |= Intercepted<S>` for runtime call
    /// keys. Other conformances stay undecided: no runtime conformance
    /// authority is consulted here yet, and none is assumed.
    fn call_key_conforms(
        &mut self,
        pool: crate::typing::handle::MetadataPoolId,
        subject: RuntimeTypeRef,
        trait_application: &telos_type_meta::generic::StableTraitApplicationRef,
        arguments: &[RuntimeTypeRef],
    ) -> Option<bool> {
        use crate::typing::environment::is_dispatch_declaration;
        use crate::typing::overlay::RuntimeCallEvidenceKind;

        let RuntimeTypeRef::Overlay(id) = subject else {
            return None;
        };
        let Some(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(key)) = self.context.overlay.type_node(id).cloned() else {
            // Only interception builds keys at runtime; anything else stays
            // undecided rather than claimed false.
            return None;
        };
        let kind_matches = if is_dispatch_declaration(&trait_application.declaration, "CallSite") {
            true
        } else if is_dispatch_declaration(&trait_application.declaration, "Call") {
            key.kind == RuntimeCallEvidenceKind::ProvenCall
        } else if is_dispatch_declaration(&trait_application.declaration, "ArmOf") {
            matches!(key.kind, RuntimeCallEvidenceKind::DeclaredArm | RuntimeCallEvidenceKind::InterceptedArm)
        } else if is_dispatch_declaration(&trait_application.declaration, "Intercepted") {
            key.kind == RuntimeCallEvidenceKind::InterceptedArm
        } else {
            return None;
        };
        let [surface] = trait_application.arguments.as_ref() else {
            return None;
        };
        let surface = self.substitute(RuntimeTypeRef::Base { pool, node: *surface }, arguments)?;
        if !kind_matches {
            return Some(false);
        }
        Some(self.same_type(key.surface, surface))
    }

    fn subtype(&mut self, lower: RuntimeTypeRef, upper: RuntimeTypeRef) -> Option<bool> {
        if inspect::subtype(self.context, self.registry, self.heap, lower, upper) {
            return Some(true);
        }
        let any = self.universe.classes.any_class;
        match (self.ground_class(lower), self.ground_class(upper)) {
            (_, Some(upper)) if upper == any => Some(true),
            (Some(_), Some(_)) => Some(false),
            _ => None,
        }
    }

    /// Class of a closed, non-applied nominal type.
    fn ground_class(&self, ty: RuntimeTypeRef) -> Option<ClassId> {
        let class = inspect::nominal_class(self.context, self.registry, ty)?;
        (inspect::remaining_parameter_count(self.context, self.registry, self.universe, ty) == 0).then_some(class)
    }

    fn mentions_parameter(&self, ty: RuntimeTypeRef, depth: usize) -> bool {
        if depth > 64 || self.base_parameter(ty).is_some() {
            return true;
        }
        inspect::children(self.context, self.registry, ty)
            .unwrap_or_default()
            .into_iter()
            .any(|child| self.mentions_parameter(child, depth + 1))
    }
}

impl GenericAlgebra for RuntimeGenericAlgebra<'_> {
    type Type = RuntimeTypeRef;
    type Constructor = ClassId;
    type TupleKey = RuntimeTupleKey;
    type TraitRef = RuntimeTraitBound;

    fn binder_arity(&self) -> Option<usize> {
        self.signature.map(|_| self.parameters.len())
    }

    fn shape(&mut self, ty: RuntimeTypeRef) -> GenericShape<RuntimeTypeRef, ClassId, RuntimeTupleKey> {
        match ty {
            RuntimeTypeRef::Base { pool, node } => match self.base_form(pool, node) {
                Some(TypeNode::Parameter(parameter)) => match self.binder_position(&parameter) {
                    Some(index) => GenericShape::Parameter(index),
                    None => GenericShape::Opaque,
                },
                Some(TypeNode::Applied { origin, arguments }) => match self.constructor_class(RuntimeTypeRef::Base { pool, node: origin }) {
                    Some(constructor) => GenericShape::Applied {
                        constructor,
                        arguments: arguments
                            .iter()
                            .map(|argument| match argument {
                                StaticArgumentRef::Term(term) => Some(RuntimeTypeRef::Base { pool, node: *term }),
                                _ => None,
                            })
                            .collect(),
                    },
                    None => GenericShape::Opaque,
                },
                Some(TypeNode::Tuple(elements)) => GenericShape::Tuple {
                    key: elements.iter().map(|element| element.label.clone()).collect(),
                    elements: elements.iter().map(|element| RuntimeTypeRef::Base { pool, node: element.ty }).collect(),
                },
                _ => GenericShape::Opaque,
            },
            RuntimeTypeRef::Overlay(id) => match self.context.overlay.type_node(id).cloned() {
                Some(RuntimeOverlayTypeNode::Applied { origin, arguments }) => match self.constructor_class(origin) {
                    Some(constructor) => GenericShape::Applied {
                        constructor,
                        arguments: arguments
                            .iter()
                            .map(|argument| match argument {
                                RuntimeStaticArgument::Term(term) => Some(*term),
                                _ => None,
                            })
                            .collect(),
                    },
                    None => GenericShape::Opaque,
                },
                Some(RuntimeOverlayTypeNode::Tuple(elements)) => GenericShape::Tuple {
                    key: elements.iter().map(|element| element.label.clone()).collect(),
                    elements: elements.iter().map(|element| element.ty).collect(),
                },
                _ => GenericShape::Opaque,
            },
        }
    }

    fn same_type(&mut self, left: RuntimeTypeRef, right: RuntimeTypeRef) -> bool {
        inspect::equivalent(self.context, self.registry, left, right)
    }

    fn parameter_bounds(&mut self, index: usize) -> Result<Vec<GenericParameterBound<RuntimeTypeRef, RuntimeTraitBound>>, ()> {
        let Some(pool) = self.pool() else {
            return Ok(Vec::new());
        };
        let parameter = self.parameters.get(index).cloned().ok_or(())?;
        let mut bounds = Vec::new();
        for constraint in self.constraints.clone() {
            match constraint {
                GenericConstraintRef::Subtype { lower, upper } => {
                    if self.base_parameter(RuntimeTypeRef::Base { pool, node: lower }).as_ref() == Some(&parameter) {
                        bounds.push(GenericParameterBound::Upper(RuntimeTypeRef::Base { pool, node: upper }));
                    }
                }
                GenericConstraintRef::Conforms { subject, trait_application } => {
                    if self.base_parameter(RuntimeTypeRef::Base { pool, node: subject }).as_ref() == Some(&parameter) {
                        bounds.push(GenericParameterBound::Trait(RuntimeTraitBound {
                            pool,
                            application: trait_application,
                        }));
                    }
                }
                GenericConstraintRef::Equivalent { .. } => {}
            }
        }
        Ok(bounds)
    }

    fn contains_parameters(&mut self, ty: RuntimeTypeRef) -> bool {
        self.mentions_parameter(ty, 0)
    }

    fn trait_contains_parameters(&mut self, trait_ref: &RuntimeTraitBound) -> bool {
        trait_ref.application.arguments.iter().any(|argument| {
            self.mentions_parameter(
                RuntimeTypeRef::Base {
                    pool: trait_ref.pool,
                    node: *argument,
                },
                0,
            )
        })
    }

    fn existential(&mut self, _trait_ref: &RuntimeTraitBound) -> Option<RuntimeTypeRef> {
        None
    }

    fn any(&mut self) -> RuntimeTypeRef {
        inspect::nominal_overlay(self.context, self.universe.classes.any_class)
    }

    fn kind_matches(&mut self, _index: usize, argument: RuntimeTypeRef) -> bool {
        // Construction admitted only proper-`Type` parameters.
        inspect::remaining_parameter_count(self.context, self.registry, self.universe, argument) == 0
    }

    fn constraint_count(&self) -> usize {
        self.constraints.len()
    }

    fn check_constraint(&mut self, index: usize, arguments: &[RuntimeTypeRef]) -> Result<Option<bool>, GenericInstantiationFailure> {
        let unsupported = GenericInstantiationFailure::UnsupportedConstraint { constraint: index };
        let (Some(pool), Some(constraint)) = (self.pool(), self.constraints.get(index).cloned()) else {
            return Err(unsupported);
        };
        Ok(match constraint {
            GenericConstraintRef::Subtype { lower, upper } => {
                let lower = self
                    .substitute(RuntimeTypeRef::Base { pool, node: lower }, arguments)
                    .ok_or_else(|| unsupported.clone())?;
                let upper = self.substitute(RuntimeTypeRef::Base { pool, node: upper }, arguments).ok_or(unsupported)?;
                self.subtype(lower, upper)
            }
            GenericConstraintRef::Equivalent { left, right } => {
                let left = self
                    .substitute(RuntimeTypeRef::Base { pool, node: left }, arguments)
                    .ok_or_else(|| unsupported.clone())?;
                let right = self.substitute(RuntimeTypeRef::Base { pool, node: right }, arguments).ok_or(unsupported)?;
                match (self.subtype(left, right), self.subtype(right, left)) {
                    (Some(true), Some(true)) => Some(true),
                    (Some(false), _) | (_, Some(false)) => Some(false),
                    _ => None,
                }
            }
            GenericConstraintRef::Conforms { subject, trait_application } => {
                if self.certified_environment.is_some() {
                    return Ok(Some(true));
                }
                let subject = self
                    .substitute(RuntimeTypeRef::Base { pool, node: subject }, arguments)
                    .ok_or_else(|| unsupported.clone())?;
                if self.call_key_conforms(pool, subject, &trait_application, arguments) == Some(true) {
                    Some(true)
                } else {
                    let mut instantiated_trait_args = Vec::with_capacity(trait_application.arguments.len());
                    for &arg in trait_application.arguments.iter() {
                        instantiated_trait_args.push(
                            self.substitute(RuntimeTypeRef::Base { pool, node: arg }, arguments)
                                .ok_or_else(|| unsupported.clone())?,
                        );
                    }
                    crate::typing::runtime_conformance::check_runtime_conformance_constraint(
                        self.context,
                        self.registry,
                        self.heap,
                        subject,
                        &trait_application.declaration,
                        &instantiated_trait_args,
                    )
                }
            }
        })
    }
}
