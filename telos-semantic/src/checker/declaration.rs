//! Declaration checking: classes, methods, getters, setters, indexers, and fields.

use super::context::{CallableReturnContract, CheckingContext};
use super::statement::check_statement;
use crate::diagnostic::DiagnosticCode;
use crate::identity::DeclarationId;
use crate::signature::CallableSemanticSignature;
use crate::surface::{DeclarationSurface, MemberVisibility};
use crate::types::evidence::{EvidenceOrigin, TypeKnowledge, UnknownReason};
use crate::types::relation::TypeHierarchy;
use crate::types::substitution::TypeSubstitution;
use std::collections::HashMap;
use telos_ast::ast::{ClassDef, ClassMember, ParameterDef, Statement};

/// Validates declaration-owned behavior members against the dynamically
/// reachable ancestor contract selected for the same selector and side.
pub(crate) fn validate_class_overrides(ctx: &mut CheckingContext<'_>, class_def: &ClassDef, signatures: &crate::signature::CallableSignatureTable) {
    let owner = DeclarationId::new(ctx.current_module.clone(), class_def.name.clone().into());
    let instance_receiver = ctx.instance_type_of(&owner);
    let class_receiver = ctx.store.class_object_type(owner.clone());

    for member in &class_def.members {
        let Some(callable) = super::declaration_signature::callable_id_for_member_in(&owner, &class_def.members, member) else {
            continue;
        };
        let Some(candidate_semantic) = signatures.get(&callable) else {
            continue;
        };
        let receiver = match callable.side {
            crate::identity::DispatchSide::Instance => {
                let Some(receiver) = instance_receiver else { continue };
                receiver
            }
            crate::identity::DispatchSide::Class => class_receiver,
        };
        let inherited = ctx
            .dispatch_ref()
            .dispatch_owners(ctx.hierarchy.inner(), &owner, callable.side)
            .into_iter()
            .skip(1)
            .find_map(|ancestor| {
                let surface = ctx.dispatch_ref().surface(&ancestor.declaration)?;
                let signature = surface.get_callable(ancestor.side, &callable.selector)?.clone();
                Some((ancestor.declaration, ancestor.side, signature))
            });
        let Some((ancestor, ancestor_side, inherited)) = inherited else {
            continue;
        };
        let candidate_range = candidate_semantic.source.as_ref().map(|source| source.range).unwrap_or(class_def.range);

        // D5: Re-abstracting an inherited concrete member is forbidden.
        if crate::class_instantiation::class_member_is_requirement(member)
            && let Some(ancestor_product) = ctx.class_instantiation.and_then(|table| table.get(&ancestor))
        {
            let is_inherited_abstract = ancestor_product
                .unresolved
                .iter()
                .any(|req| req.callable.side == ancestor_side && req.callable.selector == callable.selector);
            if !is_inherited_abstract {
                ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::CannotReabstractConcreteMember,
                    format!(
                        "cannot re-abstract concrete member `{}` inherited from `{}`",
                        callable.selector.encode(),
                        ancestor.name
                    ),
                    candidate_range,
                ));
                continue;
            }
        }
        let base_callable_id = crate::identity::CallableId::new(
            crate::identity::CallableOwnerId::Declaration(ancestor.clone()),
            callable.selector.clone(),
            ancestor_side,
        );
        let base_info = signatures.get(&base_callable_id).map(|sig| {
            (
                sig.is_final,
                sig.static_call_contract,
                sig.source.as_ref().map(|source| (source.module.clone(), source.range)),
            )
        });

        if let Some((is_final, _, source_loc)) = &base_info
            && *is_final
        {
            let (base_module, base_range) = source_loc.clone().unwrap_or((ctx.current_module.clone(), class_def.range));
            ctx.diagnostics.push(
                crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::FinalMemberOverridden,
                    format!("cannot override final member `{}` declared on `{}`", callable.selector.encode(), ancestor.name),
                    candidate_range,
                )
                .with_label_in(base_module, base_range, "the final member is declared here"),
            );
        }

        // SE §15.4 imposes the one-way const override contract on class-side
        // methods. Instance-side native Any equality can be statically callable
        // for admitted Value receivers without making ordinary Object overrides
        // const (class instance const declarations are themselves illegal).
        let is_base_const = base_info
            .as_ref()
            .is_some_and(|(_, contract, _)| *contract == crate::signature::StaticCallContract::DeclaredConst);
        if callable.side == crate::identity::DispatchSide::Class
            && ancestor_side == crate::identity::DispatchSide::Class
            && is_base_const
            && candidate_semantic.static_call_contract == crate::signature::StaticCallContract::RuntimeOrdinary
        {
            let (base_module, base_range) = base_info
                .as_ref()
                .and_then(|(_, _, loc)| loc.clone())
                .unwrap_or((ctx.current_module.clone(), class_def.range));
            ctx.diagnostics.push(
                crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ConstOverrideNotConst,
                    format!(
                        "override `{}` must be declared 'const' because `{}` declares it const",
                        callable.selector.encode(),
                        ancestor.name
                    ),
                    candidate_range,
                )
                .with_label_in(base_module, base_range, "the overridden const member is declared here"),
            );
        }

        // A certified local route contribution is not an ordinary override
        // of the widened parent entry signature. The receiver-relative route
        // product has already checked inherited-domain retention, shadow
        // covariance, coherence and protected arms. Only bypass the ordinary
        // parameter/result comparison when this exact local callable survived
        // that certification against an inherited route.
        let certified_contribution = ctx.dispatch_ref().effective_route(&ancestor, ancestor_side, &callable.selector).is_some()
            && ctx
                .dispatch_ref()
                .effective_route(&owner, callable.side, &callable.selector)
                .is_some_and(|route| {
                    route
                        .arms
                        .iter()
                        .any(|arm| matches!(&arm.binding, crate::routes::EffectiveRouteArmBinding::Local { callable: source } if source == &callable))
                });
        if certified_contribution {
            continue;
        }

        let candidate = super::declaration_signature::project_semantic_signature(candidate_semantic);
        let Ok((mut candidate, _)) = ctx.specialize_dispatch_signature(receiver, &owner, candidate) else {
            continue;
        };
        let Ok((inherited, _)) = ctx.specialize_dispatch_signature(receiver, &ancestor, inherited) else {
            continue;
        };

        let generic_contract_matches = align_callable_generic_binders(ctx, &mut candidate, &inherited);
        let shape_matches = generic_contract_matches
            // A source method may override a native behavior contract. The
            // constructor distinction is semantic, but implementation origin
            // is not part of the caller-visible selector contract.
            && matches!(candidate.kind, crate::dispatch::CallableSemanticKind::Constructor)
                == matches!(inherited.kind, crate::dispatch::CallableSemanticKind::Constructor)
            && candidate.parameters.len() == inherited.parameters.len()
            && candidate
                .parameters
                .iter()
                .zip(&inherited.parameters)
                .all(|(candidate, inherited)| candidate.external_label == inherited.external_label && candidate.rest == inherited.rest);
        let parameters_match = shape_matches
            && candidate
                .parameters
                .iter()
                .zip(&inherited.parameters)
                .zip(candidate_semantic.parameters.iter())
                .all(
                    |((candidate, inherited), candidate_declaration)| match (&candidate.contract, &inherited.contract) {
                        (crate::dispatch::CallableParameterContract::Fixed(_), crate::dispatch::CallableParameterContract::Fixed(_)) => {
                            if !candidate_declaration.declared_type.is_known() {
                                return true;
                            }
                            let (Some(cand_ty), Some(inh_ty)) = (candidate.ty.ty(), inherited.ty.ty()) else {
                                return true;
                            };
                            ctx.check_knowledge_against_type(&TypeKnowledge::established(inh_ty, EvidenceOrigin::CallableSignature), cand_ty)
                                .is_proven()
                        }
                        (
                            crate::dispatch::CallableParameterContract::Rest { mode: m1, contract: c },
                            crate::dispatch::CallableParameterContract::Rest { mode: m2, contract: i },
                        ) if m1 == m2 => match (c, i) {
                            (crate::dispatch::RestValueContractKnowledge::Element(_), crate::dispatch::RestValueContractKnowledge::Element(_)) => {
                                if !candidate_declaration.declared_type.is_known() {
                                    return true;
                                }
                                let (Some(cand_ty), Some(inh_ty)) = (candidate.ty.ty(), inherited.ty.ty()) else {
                                    return true;
                                };
                                ctx.check_knowledge_against_type(&TypeKnowledge::established(inh_ty, EvidenceOrigin::CallableSignature), cand_ty)
                                    .is_proven()
                            }
                            (candidate, inherited) => rest_contract_accepts(ctx, *m1, candidate, inherited),
                        },
                        _ => false,
                    },
                );
        let returns_match = if !candidate_semantic.declared_return.is_known() {
            true
        } else {
            match (candidate.return_type.ty(), inherited.return_type.ty()) {
                (Some(candidate), Some(inherited)) => ctx
                    .check_knowledge_against_type(&TypeKnowledge::established(candidate, EvidenceOrigin::CallableSignature), inherited)
                    .is_proven(),
                _ => true,
            }
        };
        if !parameters_match || !returns_match {
            ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::IncompatibleOverride,
                format!(
                    "override `{}` is incompatible with the inherited contract from `{}`",
                    callable.selector.encode(),
                    ancestor.name
                ),
                candidate_range,
            ));
        }
    }
}

/// Rejects a declared `const` instance member of a class.
///
/// The parser reports the same shape for syntactically instance-side class
/// members. This resolved-owner pass keeps the invariant on canonical
/// signatures, so an AST that bypasses the parser cannot publish a static-call
/// contract for a class instance receiver.
pub(crate) fn validate_class_const_receivers(ctx: &mut CheckingContext<'_>, class_def: &ClassDef, signatures: &crate::signature::CallableSignatureTable) {
    let owner = DeclarationId::new(ctx.current_module.clone(), class_def.name.clone().into());
    for member in &class_def.members {
        let Some(callable) = super::declaration_signature::callable_id_for_member_in(&owner, &class_def.members, member) else {
            continue;
        };
        let Some(signature) = signatures.get(&callable) else {
            continue;
        };
        if signature.static_call_contract != crate::signature::StaticCallContract::DeclaredConst {
            continue;
        }
        let range = signature.source.as_ref().map(|source| source.range).unwrap_or(class_def.range);
        if signature.implementation == telos_common::modifier::ImplementationKind::Native {
            // A `const native` member follows the native row of Static
            // Evaluation §15.4: Universe only, with a registered static
            // implementation. Its receiver side is not restricted.
            validate_const_native(ctx, &callable, range);
            continue;
        }
        if signature.implementation == telos_common::modifier::ImplementationKind::Intrinsic && ctx.current_module.project.is_universe() {
            continue;
        }
        if callable.side == crate::identity::DispatchSide::Instance {
            ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ConstNoStaticReceiver,
                format!(
                    "instance member `{}` of class `{}` cannot be declared 'const'; use a `Self.` declaration",
                    callable.selector.encode(),
                    class_def.name
                ),
                range,
            ));
        }
    }
}

/// Reports `const.body-not-static` for a `const native` callable outside the
/// Universe or without a registered static implementation (Static Evaluation
/// §15.4, §16).
pub(crate) fn validate_const_native(ctx: &mut CheckingContext<'_>, callable: &crate::identity::CallableId, range: telos_common::range::SourceRange) {
    let reason = if !ctx.current_module.project.is_universe() {
        "`const native` is reserved for the Universe"
    } else if crate::const_native::ConstNativeRegistry::canonical().operation(callable).is_none() {
        "`const native` has no registered static implementation"
    } else {
        return;
    };
    ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::ConstBodyNotStatic,
        format!("{reason}: `{}`", callable.selector.encode()),
        range,
    ));
}

/// Validates class abstractness, constructor visibility, `protected` usage,
/// and Value/Data-stratum `abstract base` constraints (D1, D7).
pub(crate) fn validate_class_abstractness_and_visibility(ctx: &mut CheckingContext<'_>, class_def: &ClassDef) {
    let owner = DeclarationId::new(ctx.current_module.clone(), class_def.name.clone().into());
    let value_decl = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Value);
    let is_value_stratum = ctx.hierarchy.is_subclass(&owner, &value_decl);

    for member in &class_def.members {
        let member_vis = member.visibility();
        let member_range = member.range();

        // D7: `protected` on a member or constructor requires `base`, except
        // when overriding an inherited `protected` member on a concrete subclass.
        if member_vis == telos_ast::ast::Visibility::Protected && !class_def.is_base {
            let overrides_inherited = if matches!(member, ClassMember::Initializer(_)) {
                false
            } else {
                super::declaration_signature::callable_id_for_member_in(&owner, &class_def.members, member).is_some_and(|callable| {
                    ctx.dispatch_ref()
                        .dispatch_owners(ctx.hierarchy.inner(), &owner, callable.side)
                        .into_iter()
                        .skip(1)
                        .any(|ancestor| {
                            ctx.dispatch_ref()
                                .surface(&ancestor.declaration)
                                .is_some_and(|surface| surface.get_callable(ancestor.side, &callable.selector).is_some())
                        })
                })
            };
            if !overrides_inherited {
                ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ProtectedRequiresBase,
                    format!("'protected' member or constructor on class `{}` requires 'base'", class_def.name),
                    member_range,
                ));
            }
        }

        match member {
            ClassMember::Initializer(ctor) => {
                // D1: Value/Data-stratum abstract base classes cannot declare constructors.
                if class_def.is_abstract && is_value_stratum {
                    ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::AbstractConstructorVisibility,
                        format!("value/data-stratum abstract base class `{}` cannot declare constructors", class_def.name),
                        ctor.range,
                    ));
                } else if class_def.is_abstract && matches!(ctor.visibility, telos_ast::ast::Visibility::Public | telos_ast::ast::Visibility::Private) {
                    // D7: `abstract base` constructors require explicit restricted visibility
                    // (`protected`, `module`, `package`, or `internal`).
                    ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::AbstractConstructorVisibility,
                        format!(
                            "constructor on abstract base class `{}` must be 'protected', 'module', 'package', or 'internal'",
                            class_def.name
                        ),
                        ctor.range,
                    ));
                }
            }
            // D1: Value/Data-stratum abstract base classes cannot declare instance fields.
            ClassMember::Field(field) if class_def.is_abstract && is_value_stratum => {
                ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AbstractMembersUnresolved,
                    format!(
                        "value/data-stratum abstract base class `{}` cannot declare instance field `{}`",
                        class_def.name, field.name
                    ),
                    field.range,
                ));
            }
            _ => {}
        }
    }
}

/// Alpha-aligns corresponding method-generic binders for one override relation.
///
/// Receiver specialization has already substituted declaration-owned parameters
/// before this runs. Callable-owned binders remain rigid identities, so a direct
/// relation check would incorrectly reject equivalent declarations such as
/// `map<A, B>` overriding `map<X, Y>`. This operation substitutes only the
/// candidate callable's binders into the inherited callable's binders. It keeps
/// declaration-owner identities, `Self`, and all other free parameters intact.
///
/// Constraints are compared after the same alpha-renaming. Requiring the same
/// normalized constraints is conservative: it prevents an override from
/// strengthening obligations imposed on callers while avoiding a second
/// constraint-implication engine at this soundness boundary.
fn align_callable_generic_binders(
    ctx: &mut CheckingContext<'_>,
    candidate: &mut crate::dispatch::CallableSignature,
    inherited: &crate::dispatch::CallableSignature,
) -> bool {
    let (Some(candidate_generics), Some(inherited_generics)) = (candidate.generics.as_mut(), inherited.generics.as_ref()) else {
        return candidate.generics.is_none() && inherited.generics.is_none();
    };
    if candidate_generics.parameter_count() != inherited_generics.parameter_count() {
        return false;
    }

    let mut substitution = TypeSubstitution::new();
    for (&candidate_parameter, &inherited_parameter) in candidate_generics.parameters.iter().zip(&inherited_generics.parameters) {
        let candidate_data = ctx.store.type_parameter(candidate_parameter);
        let inherited_data = ctx.store.type_parameter(inherited_parameter);
        if candidate_data.kind != inherited_data.kind || candidate_data.variance != inherited_data.variance {
            return false;
        }
        substitution.bind(candidate_parameter, ctx.store.parameter_form(inherited_parameter));
    }

    for parameter in &mut candidate.parameters {
        parameter.ty = parameter.ty.map_type(|ty| substitution.apply(ctx.store, ty));
        parameter.contract = substitute_callable_parameter_contract(ctx, &substitution, &parameter.contract);
        parameter.ty = parameter.contract.ty();
        parameter.rest = parameter.contract.rest_mode();
    }
    candidate.return_type = candidate.return_type.map_type(|ty| substitution.apply(ctx.store, ty));
    candidate_generics.constraints = candidate_generics
        .constraints
        .iter()
        .map(|constraint| substitute_generic_constraint(ctx, &substitution, constraint))
        .collect();

    let mut candidate_constraints = candidate_generics.constraints.to_vec();
    let mut inherited_constraints = inherited_generics.constraints.to_vec();
    candidate_constraints.sort();
    inherited_constraints.sort();
    candidate_constraints == inherited_constraints
}

fn substitute_callable_parameter_contract(
    ctx: &mut CheckingContext<'_>,
    substitution: &TypeSubstitution,
    contract: &crate::dispatch::CallableParameterContract,
) -> crate::dispatch::CallableParameterContract {
    use crate::dispatch::{CallableParameterContract, RestValueContractKnowledge};
    match contract {
        CallableParameterContract::Fixed(ty) => CallableParameterContract::Fixed(ty.map_type(|ty| substitution.apply(ctx.store, ty))),
        CallableParameterContract::Rest { mode, contract } => CallableParameterContract::Rest {
            mode: *mode,
            contract: match contract {
                RestValueContractKnowledge::Unconstrained => RestValueContractKnowledge::Unconstrained,
                RestValueContractKnowledge::Element(ty) => RestValueContractKnowledge::Element(ty.map_type(|ty| substitution.apply(ctx.store, ty))),
                RestValueContractKnowledge::Lane(lane) => RestValueContractKnowledge::Lane(substitution.apply(ctx.store, *lane)),
                RestValueContractKnowledge::Invalid(reason) => RestValueContractKnowledge::Invalid(reason.clone()),
            },
        },
    }
}

fn rest_contract_accepts(
    ctx: &mut CheckingContext<'_>,
    mode: telos_ast::ast::RestMode,
    candidate: &crate::dispatch::RestValueContractKnowledge,
    inherited: &crate::dispatch::RestValueContractKnowledge,
) -> bool {
    use crate::dispatch::RestValueContractKnowledge;
    match (candidate, inherited) {
        (RestValueContractKnowledge::Unconstrained, RestValueContractKnowledge::Invalid(_))
        | (RestValueContractKnowledge::Invalid(_), _)
        | (_, RestValueContractKnowledge::Invalid(_)) => false,
        (RestValueContractKnowledge::Unconstrained, _) => true,
        (RestValueContractKnowledge::Element(candidate), RestValueContractKnowledge::Element(inherited)) => match (candidate.ty(), inherited.ty()) {
            (Some(candidate), Some(inherited)) => ctx
                .check_knowledge_against_type(&TypeKnowledge::established(inherited, EvidenceOrigin::CallableSignature), candidate)
                .is_proven(),
            _ => true,
        },
        (RestValueContractKnowledge::Lane(candidate), RestValueContractKnowledge::Lane(inherited)) => {
            if candidate == inherited {
                return true;
            }
            let Some(candidate) = rest_lane_slots(ctx, *candidate, mode) else {
                return false;
            };
            let Some(inherited) = rest_lane_slots(ctx, *inherited, mode) else {
                return false;
            };
            if candidate.len() != inherited.len() {
                return false;
            }
            inherited
                .iter()
                .zip(candidate.iter())
                .all(|((inherited_label, inherited), (candidate_label, candidate))| {
                    inherited_label == candidate_label
                        && ctx
                            .check_knowledge_against_type(&TypeKnowledge::established(*inherited, EvidenceOrigin::CallableSignature), *candidate)
                            .is_proven()
                })
        }
        _ => false,
    }
}

fn rest_lane_slots(
    ctx: &mut CheckingContext<'_>,
    lane: crate::types::id::TypeId,
    mode: telos_ast::ast::RestMode,
) -> Option<Vec<(Option<Box<str>>, crate::types::id::TypeId)>> {
    if mode == telos_ast::ast::RestMode::Complete {
        let positionals = ctx.store.project_positionals(lane).ok()?;
        let labeled = ctx.store.project_labeled(lane).ok()?;
        let crate::types::store::TypeData::TypePack(positionals) = ctx.store.get(positionals).clone() else {
            return None;
        };
        let crate::types::store::TypeData::LabeledTypePack(labeled) = ctx.store.get(labeled).clone() else {
            return None;
        };
        let mut slots = positionals.iter().map(|&element| (None, element)).collect::<Vec<_>>();
        slots.extend(labeled.iter().map(|element| (Some(element.label.clone()), element.element)));
        return Some(slots);
    }
    let lane = match mode {
        telos_ast::ast::RestMode::Positional => ctx.store.project_positionals(lane).ok()?,
        telos_ast::ast::RestMode::Labeled => ctx.store.project_labeled(lane).ok()?,
        telos_ast::ast::RestMode::Complete | telos_ast::ast::RestMode::None => return None,
    };
    match ctx.store.get(lane).clone() {
        crate::types::store::TypeData::TypePack(elements) if mode == telos_ast::ast::RestMode::Positional => {
            Some(elements.iter().map(|&element| (None, element)).collect())
        }
        crate::types::store::TypeData::LabeledTypePack(elements) if mode == telos_ast::ast::RestMode::Labeled => {
            Some(elements.iter().map(|element| (Some(element.label.clone()), element.element)).collect())
        }
        _ => None,
    }
}

fn substitute_generic_constraint(
    ctx: &mut CheckingContext<'_>,
    substitution: &TypeSubstitution,
    constraint: &crate::types::parameter::GenericConstraint,
) -> crate::types::parameter::GenericConstraint {
    use crate::types::parameter::{GenericConstraint, TypeTerm};

    let mut substitute_term = |term: &TypeTerm| match term {
        TypeTerm::Canonical(ty) => TypeTerm::Canonical(substitution.apply(ctx.store, *ty)),
        TypeTerm::SelfType(term) => TypeTerm::SelfType(term.clone()),
        TypeTerm::Infer(variable) => TypeTerm::Infer(*variable),
    };

    match constraint {
        GenericConstraint::Subtype { lower, upper } => GenericConstraint::Subtype {
            lower: substitute_term(lower),
            upper: substitute_term(upper),
        },
        GenericConstraint::Equivalent { left, right } => GenericConstraint::Equivalent {
            left: substitute_term(left),
            right: substitute_term(right),
        },
        GenericConstraint::Conforms { subject, trait_ref } => GenericConstraint::Conforms {
            subject: substitute_term(subject),
            trait_ref: crate::traits::TraitRef::new(
                trait_ref.declaration.clone(),
                trait_ref
                    .arguments
                    .iter()
                    .map(|&argument| substitution.apply(ctx.store, argument))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
        },
    }
}

pub(crate) fn member_side(member: &ClassMember) -> crate::identity::DispatchSide {
    match member {
        ClassMember::Method(method) => syntax_side(method.side),
        ClassMember::Initializer(_) => crate::identity::DispatchSide::Class,
        ClassMember::Getter(getter) => syntax_side(getter.side),
        ClassMember::Setter(setter) => syntax_side(setter.side),
        ClassMember::Index(index) => syntax_side(index.side),
        ClassMember::Field(field) => syntax_side(field.side),
        ClassMember::StoredProperty(property) => syntax_side(property.side),
        ClassMember::Delegation(_) | ClassMember::TypeMember(_) => crate::identity::DispatchSide::Instance,
    }
}

/// Converts AST-owned declaration placement into the semantic dispatch domain.
/// This is the sole syntax-to-semantic conversion used by declaration formation.
pub(crate) fn syntax_side(side: telos_ast::ast::MemberSideSyntax) -> crate::identity::DispatchSide {
    match side {
        telos_ast::ast::MemberSideSyntax::Instance => crate::identity::DispatchSide::Instance,
        telos_ast::ast::MemberSideSyntax::Class => crate::identity::DispatchSide::Class,
    }
}

/// Computes the primary declared surface and signature table for a class.
pub fn build_declared_class_surface(
    ctx: &mut CheckingContext<'_>,
    class_def: &ClassDef,
) -> (DeclarationSurface, HashMap<crate::identity::CallableId, CallableSemanticSignature>) {
    let decl_id = DeclarationId::new(ctx.current_module.clone(), class_def.name.clone().into());
    let mut surface = DeclarationSurface::new(Some(decl_id.clone()));
    let mut signatures = HashMap::new();
    let mut callable_visibility = HashMap::new();

    if let Some(primary_header) = &class_def.primary_header {
        for entry in &primary_header.entries {
            let (field_name, vis, prop_info) = match entry {
                telos_ast::ast::ClassHeaderEntrySyntax::RawField { name, .. } => (name.clone(), MemberVisibility::Private, None),
                telos_ast::ast::ClassHeaderEntrySyntax::StoredProperty {
                    name,
                    is_mut,
                    visibility,
                    via_backing,
                    ..
                } => (
                    match via_backing {
                        Some((b, _)) if b != "_" => b.clone(),
                        _ => format!("_{name}"),
                    },
                    MemberVisibility::Private,
                    Some((name.clone(), *is_mut, *visibility)),
                ),
                _ => continue,
            };
            if let Some(signature) = ctx
                .resolve_field_signature(&decl_id, crate::identity::DispatchSide::Instance, &field_name)
                .cloned()
            {
                surface.add_field_with_visibility(
                    signature.side,
                    signature.name.as_ref(),
                    super::declaration_signature::project_field_signature(&signature),
                    vis,
                );
                if let Some((prop_name, is_mut, prop_vis)) = prop_info {
                    if let Ok(selector) = telos_common::selector::Selector::getter(&prop_name) {
                        let getter_id = crate::identity::CallableId::new(decl_id.clone(), selector.clone(), crate::identity::DispatchSide::Instance);
                        let getter_sig = crate::dispatch::CallableSignature {
                            selector: selector.clone(),
                            kind: crate::dispatch::CallableSemanticKind::Ordinary,
                            generics: None,
                            phantom_generic_arity: 0,
                            parameters: Vec::new(),
                            return_type: signature.declared_type.to_knowledge(),
                            route: None,
                        };
                        surface.add_callable_with_visibility(crate::identity::DispatchSide::Instance, getter_sig, prop_vis);
                        signatures.insert(
                            getter_id.clone(),
                            CallableSemanticSignature {
                                static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
                                callable: getter_id,
                                owner: decl_id.clone(),
                                side: crate::identity::DispatchSide::Instance,
                                selector,
                                generics: None,
                                parameters: Box::new([]),
                                declared_return: signature.declared_type.clone(),
                                return_validation: crate::signature::ReturnContractValidation::NotApplicable,
                                inferred_return: None,
                                source: signature.source.clone(),
                                implementation: telos_common::modifier::ImplementationKind::Telos,
                                native_id: None,
                                effects: telos_native_meta::EffectSpec::Unknown,
                                raises: telos_native_meta::RaisesSpec::Unknown,
                                flow: telos_native_meta::ReturnFlowSpec::Value,
                                lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
                                is_final: true,
                                is_intrinsic: false,
                            },
                        );
                    }
                    if is_mut && let Ok(setter_selector) = telos_common::selector::Selector::setter(&prop_name) {
                        let setter_id = crate::identity::CallableId::new(decl_id.clone(), setter_selector.clone(), crate::identity::DispatchSide::Instance);
                        let unit_ty = ctx.store.unit();
                        let unit_fact = crate::declaration_type::DeclaredTypeFact::known(
                            crate::types::parameter::TypeTerm::Canonical(unit_ty),
                            crate::declaration_type::DeclaredTypeBasis::DeclarationSemantics,
                        );
                        let setter_param_id = crate::identity::CallableParameterId::new(setter_id.clone(), 0);
                        let setter_param = crate::signature::CallableParameterSemantic::new(setter_param_id, "value", signature.declared_type.clone());
                        let setter_sig = crate::dispatch::CallableSignature {
                            selector: setter_selector.clone(),
                            kind: crate::dispatch::CallableSemanticKind::Ordinary,
                            generics: None,
                            phantom_generic_arity: 0,
                            parameters: vec![crate::dispatch::CallableParameter::new("value", signature.declared_type.to_knowledge())],
                            return_type: TypeKnowledge::established(unit_ty, EvidenceOrigin::DeclarationSemantics),
                            route: None,
                        };
                        surface.add_callable_with_visibility(crate::identity::DispatchSide::Instance, setter_sig, prop_vis);
                        signatures.insert(
                            setter_id.clone(),
                            CallableSemanticSignature {
                                static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
                                callable: setter_id,
                                owner: decl_id.clone(),
                                side: crate::identity::DispatchSide::Instance,
                                selector: setter_selector,
                                generics: None,
                                parameters: vec![setter_param].into_boxed_slice(),
                                declared_return: unit_fact,
                                return_validation: crate::signature::ReturnContractValidation::NotApplicable,
                                inferred_return: None,
                                source: signature.source.clone(),
                                implementation: telos_common::modifier::ImplementationKind::Telos,
                                native_id: None,
                                effects: telos_native_meta::EffectSpec::Unknown,
                                raises: telos_native_meta::RaisesSpec::Unknown,
                                flow: telos_native_meta::ReturnFlowSpec::Value,
                                lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
                                is_final: true,
                                is_intrinsic: false,
                            },
                        );
                    }
                }
            }
        }
    }

    for member in &class_def.members {
        let visibility = member_visibility(member);
        match member {
            ClassMember::Field(field) => {
                let side = member_side(member);
                let signature = ctx.resolve_field_signature(&decl_id, side, &field.name).cloned().or_else(|| {
                    if field
                        .annotation
                        .as_ref()
                        .is_some_and(super::declaration_signature::annotation_has_computed_record_key)
                    {
                        let owner = crate::db::key::QueryKey::FieldSignature(super::declaration_signature::field_id_for_member(&decl_id, member)?);
                        ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::AnnotationUnresolved,
                            format!("declaration surface requires canonical signature owner {owner:?}"),
                            field.range,
                        ));
                        return None;
                    }
                    super::declaration_signature::semantic_field_signature_for_member(ctx, &decl_id, member)
                });
                let Some(signature) = signature else { continue };
                surface.add_field_with_visibility(
                    signature.side,
                    signature.name.as_ref(),
                    super::declaration_signature::project_field_signature(&signature),
                    visibility,
                );
            }
            ClassMember::StoredProperty(property) => {
                let (product, generated) = match super::declaration_signature::stored_property_products(ctx, &decl_id, property) {
                    Ok(products) => products,
                    Err(error) => {
                        let (code, message, range) = match error {
                            super::declaration_signature::StoredPropertyError::BackingFieldNotFound(range) => (
                                DiagnosticCode::DelegationFieldNotFound,
                                format!(
                                    "stored property `{}` backing field `{}` was not found",
                                    property.name,
                                    match &property.backing {
                                        telos_ast::ast::PropertyBackingSyntax::Implicit => "<generated>",
                                        telos_ast::ast::PropertyBackingSyntax::Existing { field, .. }
                                        | telos_ast::ast::PropertyBackingSyntax::Fused { field, .. } => field,
                                    }
                                ),
                                range,
                            ),
                            super::declaration_signature::StoredPropertyError::BackingFieldMustBeMutable(range) => (
                                DiagnosticCode::DelegationSetterRequiresMutableField,
                                format!("stored property `{}` requires mutable backing storage", property.name),
                                range,
                            ),
                        };
                        ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            code,
                            message,
                            range,
                        ));
                        continue;
                    }
                };
                if let telos_ast::ast::PropertyBackingSyntax::Existing { field, field_range, .. } = &property.backing
                    && class_def.members.iter().any(|member| {
                        matches!(member, ClassMember::Field(candidate) if candidate.name == *field && !candidate.mutable && candidate.annotation.is_none() && candidate.default.is_none())
                    })
                {
                    ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::DelegationFieldTypeRequired,
                        format!("stored property `{}` backing field `{field}` requires an explicit usable type", property.name),
                        *field_range,
                    ));
                    continue;
                }
                let has_collision = generated.iter().any(|signature| {
                    surface.get_callable(signature.side, &signature.selector).is_some()
                        || class_def.members.iter().any(|member| {
                            super::declaration_signature::callable_id_for_member_in(&decl_id, &class_def.members, member)
                                .is_some_and(|callable| callable == signature.callable)
                        })
                });
                if has_collision || surface.get_stored_property(product.side, &product.property_name).is_some() {
                    ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        if has_collision {
                            DiagnosticCode::ImplMemberConflict
                        } else {
                            DiagnosticCode::DeclarationDuplicateSelector
                        },
                        format!("stored property `{}` collides with an existing declaration", property.name),
                        property.range,
                    ));
                    continue;
                }
                surface.add_field_with_visibility(
                    product.side,
                    product.backing_field.name.as_ref(),
                    ctx.resolve_field_signature(&decl_id, product.side, &product.backing_field.name)
                        .map(super::declaration_signature::project_field_signature)
                        .unwrap_or_else(|| TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)),
                    visibility,
                );
                surface.add_stored_property(product);
                for contract in generated {
                    let signature = contract.to_initial_effective_signature();
                    let projection = super::declaration_signature::project_semantic_signature(&signature);
                    surface.add_callable_with_visibility(signature.side, projection, visibility);
                    signatures.insert(signature.callable.clone(), signature);
                }
            }
            ClassMember::Initializer(initializer) => {
                let Some(signature) = super::declaration_signature::semantic_signature_for_initializer(ctx, &decl_id, initializer) else {
                    continue;
                };
                surface.add_callable_with_visibility(signature.side, super::declaration_signature::project_semantic_signature(&signature), visibility);
                signatures.insert(signature.callable.clone(), signature);
            }
            ClassMember::Method(_) | ClassMember::Getter(_) | ClassMember::Setter(_) | ClassMember::Index(_) => {
                let Some(callable) = super::declaration_signature::callable_id_for_member_in(&decl_id, &class_def.members, member) else {
                    continue;
                };
                let has_computed_record_key = super::declaration_signature::callable_type_annotations(member)
                    .into_iter()
                    .any(super::declaration_signature::annotation_has_computed_record_key);
                let signature = if has_computed_record_key {
                    let resolved = ctx.resolve_callable_signature(&callable).cloned();
                    if resolved.is_none() {
                        let owner = crate::db::key::QueryKey::CallableSignature(callable.clone());
                        ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::AnnotationUnresolved,
                            format!("declaration surface requires canonical signature owner {owner:?}"),
                            member.range(),
                        ));
                    }
                    resolved
                } else {
                    super::declaration_signature::semantic_signature_for_member_in(ctx, &decl_id, &class_def.members, member)
                };
                let Some(signature) = signature else { continue };
                let side = signature.side;
                if signature.callable.local.is_primary() {
                    let projection = super::declaration_signature::project_semantic_signature(&signature);
                    surface.add_callable_with_visibility(side, projection, visibility);
                }
                callable_visibility.insert(signature.callable.clone(), visibility);
                signatures.insert(signature.callable.clone(), signature);
            }
            ClassMember::Delegation(_) | ClassMember::TypeMember(_) => {}
        }
    }

    // Repeated callable declarations of one entry are typed route candidates:
    // certify them and replace the primary row with the route-aware row.
    let local_routes = super::route_formation::publish_declared_route_rows(ctx, &mut surface, &signatures, &callable_visibility);
    for route in local_routes {
        let side = route.entry.side;
        let _selector = route.entry.selector.clone();
        let visibility = callable_visibility.get(&route.entry.primary_callable()).copied().unwrap_or_default();
        if let Some(effective) = ctx.publish_effective_route(decl_id.clone(), (*route).clone()) {
            let row = crate::routes::effective_route_entry_signature(ctx.store, &effective);
            surface.add_callable_with_visibility(side, row, visibility);
        }
    }

    // A class with no local contribution to an inherited route still needs a
    // receiver-relative product. Publish that product from the parent's
    // frozen route rather than making downstream consumers walk the hierarchy.
    if let Some(parent) = ctx.hierarchy.superclass(&decl_id).cloned() {
        for side in [crate::identity::DispatchSide::Instance, crate::identity::DispatchSide::Class] {
            for parent_route in ctx.dispatch.get().effective_routes_for(&parent, side) {
                let selector = parent_route.key.selector.clone();
                if surface.surface(side).callables_by_selector.get(&selector).is_some() {
                    continue;
                }
                let route = crate::routes::DeclaredRouteSet {
                    entry: crate::identity::DispatchEntryId::new(decl_id.clone(), selector, side),
                    binder: crate::routes::RouteBinder::EMPTY,
                    arms: Box::new([]),
                    discriminating_slots: Box::new([]),
                    expected_slots: Box::new([]),
                };
                let _ = ctx.publish_effective_route(decl_id.clone(), route);
            }
        }
    }

    // A delegation is source shorthand for one or two ordinary accessors.
    // Expand it after explicit members have been published so duplicate
    // selectors are diagnosed regardless of source order.
    for member in &class_def.members {
        let ClassMember::Delegation(delegation) = member else {
            continue;
        };
        let generated = match super::declaration_signature::delegated_accessor_contracts(ctx, &decl_id, delegation) {
            Ok(contracts) => contracts,
            Err(error) => {
                let (code, message, range) = match error {
                    super::declaration_signature::DelegationError::FieldNotFound(range) => (
                        DiagnosticCode::DelegationFieldNotFound,
                        format!("delegation field `{}` was not found on `{}`", delegation.target_field, decl_id.name),
                        range,
                    ),
                    super::declaration_signature::DelegationError::FieldTypeRequired(range) => (
                        DiagnosticCode::DelegationFieldTypeRequired,
                        format!("delegation field `{}` requires an explicit usable type", delegation.target_field),
                        range,
                    ),
                    super::declaration_signature::DelegationError::SetterRequiresMutableField(range) => (
                        DiagnosticCode::DelegationSetterRequiresMutableField,
                        format!("delegation field `{}` must be mutable for a setter", delegation.target_field),
                        range,
                    ),
                };
                ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    code,
                    message,
                    range,
                ));
                continue;
            }
        };
        for contract in generated {
            let signature = contract.to_initial_effective_signature();
            if surface.get_callable(signature.side, &signature.selector).is_some() || signatures.contains_key(&signature.callable) {
                ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplMemberConflict,
                    format!("delegated accessor `{}` conflicts with an existing member", signature.selector.encode()),
                    delegation.range,
                ));
                continue;
            }
            let side = signature.side;
            let projection = super::declaration_signature::project_semantic_signature(&signature);
            surface.add_callable_with_visibility(side, projection, member_visibility(member));
            signatures.insert(signature.callable.clone(), signature);
        }
    }

    (surface, signatures)
}

/// Pre-registers a class surface and its callable signatures in the context's dispatch table.
pub fn register_class_surface(ctx: &mut CheckingContext<'_>, class_def: &ClassDef) -> HashMap<crate::identity::CallableId, CallableSemanticSignature> {
    let decl_id = DeclarationId::new(ctx.current_module.clone(), class_def.name.clone().into());
    let class_ty = ctx.nominal_type_of(&decl_id).unwrap_or_else(|| ctx.store.nominal(decl_id.clone()));
    ctx.dispatch.make_mut().register_type(class_ty, decl_id.clone());

    let (surface, signatures) = build_declared_class_surface(ctx, class_def);
    ctx.register_surface(decl_id, surface);
    signatures
}

fn member_visibility(member: &ClassMember) -> MemberVisibility {
    member.visibility()
}

/// Field lifecycle seeds and declaration diagnostics must elaborate the same
/// initializer. A payload-free case such as Option::None needs its field type.
pub(crate) fn analyze_field_default(
    ctx: &mut CheckingContext<'_>,
    default: &telos_ast::ast::Expr,
    declared: &TypeKnowledge,
) -> super::typed_expr::TypedExpression {
    let expected = declared
        .ty()
        .map(|ty| super::expected::ExpectedType::proper_from(ty, super::expected::ExpectationOrigin::DeclarationContract))
        .unwrap_or_default();
    super::expression::analyze_expression(ctx, default, &expected)
}

fn check_field_initializer_against_declared(ctx: &mut CheckingContext<'_>, field: &telos_ast::ast::FieldDef, declared: &TypeKnowledge) {
    let Some(default_expr) = &field.default else {
        return;
    };
    let initializer = analyze_field_default(ctx, default_expr, declared).knowledge;
    ctx.apply_assignability(
        &initializer,
        declared,
        DiagnosticCode::FieldMismatch,
        format!("default value for field `{}` does not match declared type", field.name),
        field.range,
    );
}

fn check_field_initializer(ctx: &mut CheckingContext<'_>, resolver: &dyn crate::types::annotation::TypeResolver, field: &telos_ast::ast::FieldDef) {
    let declared_k = field.annotation.as_ref().map(|annotation| ctx.resolve_type_annotation(resolver, annotation).0);

    if let Some(declared) = declared_k {
        check_field_initializer_against_declared(ctx, field, &declared);
    }
}

fn check_stored_property_initializer(
    ctx: &mut CheckingContext<'_>,
    resolver: &dyn crate::types::annotation::TypeResolver,
    property: &telos_ast::ast::StoredPropertyDef,
) {
    let Some(default) = property.default.as_ref() else { return };
    let Some(annotation) = property.annotation.as_ref() else { return };
    let declared = ctx.resolve_type_annotation(resolver, annotation).0;
    let initializer = analyze_field_default(ctx, default, &declared).knowledge;
    ctx.apply_assignability(
        &initializer,
        &declared,
        DiagnosticCode::FieldMismatch,
        format!("default value for stored property `{}` does not match its backing field type", property.name),
        property.range,
    );
}

/// Scans an expression used in a primary-header default or `is Parent(...)`
/// delegation argument (Rule B Phases 1–2) for forbidden `self`, `super`,
/// instance-field, or body-member references before parent initialization.
fn find_forbidden_header_self_ref(
    expr: &telos_ast::ast::Expr,
    body_member_names: &std::collections::HashSet<&str>,
    bound_header_params: &std::collections::HashSet<&str>,
) -> Option<telos_common::range::SourceRange> {
    use telos_ast::ast::{Expr, PackItem, Statement};
    match expr {
        Expr::SelfVar { range } | Expr::SuperVar { range } | Expr::Field { range, .. } => Some(*range),
        Expr::Var { value, range } if !bound_header_params.contains(value.as_str()) && body_member_names.contains(value.as_str()) => Some(*range),
        Expr::Unary(u) => find_forbidden_header_self_ref(&u.expr, body_member_names, bound_header_params),
        Expr::Binary(b) => find_forbidden_header_self_ref(&b.left, body_member_names, bound_header_params)
            .or_else(|| find_forbidden_header_self_ref(&b.right, body_member_names, bound_header_params)),
        Expr::MethodCall(call) => find_forbidden_header_self_ref(&call.object, body_member_names, bound_header_params).or_else(|| {
            call.args.iter().find_map(|item| match item {
                PackItem::Positional { expr, .. } | PackItem::Labeled { value: expr, .. } | PackItem::Expand { expr, .. } => {
                    find_forbidden_header_self_ref(expr, body_member_names, bound_header_params)
                }
            })
        }),
        Expr::UnqualifiedCall(call) => call.args.iter().find_map(|item| match item {
            PackItem::Positional { expr, .. } | PackItem::Labeled { value: expr, .. } | PackItem::Expand { expr, .. } => {
                find_forbidden_header_self_ref(expr, body_member_names, bound_header_params)
            }
        }),
        Expr::GetProperty(gp) => find_forbidden_header_self_ref(&gp.object, body_member_names, bound_header_params),
        Expr::SetProperty(sp) => find_forbidden_header_self_ref(&sp.object, body_member_names, bound_header_params)
            .or_else(|| find_forbidden_header_self_ref(&sp.value, body_member_names, bound_header_params)),
        Expr::If(if_expr) => find_forbidden_header_self_ref(&if_expr.condition, body_member_names, bound_header_params)
            .or_else(|| find_forbidden_header_self_ref(&if_expr.then_branch, body_member_names, bound_header_params))
            .or_else(|| {
                if_expr
                    .else_branch
                    .as_ref()
                    .and_then(|e| find_forbidden_header_self_ref(e, body_member_names, bound_header_params))
            }),
        Expr::LexicalBlock(lb) => lb.body.iter().find_map(|stmt| match stmt {
            Statement::Expr { expr, .. } => find_forbidden_header_self_ref(expr, body_member_names, bound_header_params),
            Statement::Let(l) => l
                .value
                .as_ref()
                .and_then(|v| find_forbidden_header_self_ref(v, body_member_names, bound_header_params)),
            Statement::Return(r) => r
                .value
                .as_ref()
                .and_then(|v| find_forbidden_header_self_ref(v, body_member_names, bound_header_params)),
            _ => None,
        }),
        Expr::Block(block) => block.body.iter().find_map(|stmt| match stmt {
            Statement::Expr { expr, .. } => find_forbidden_header_self_ref(expr, body_member_names, bound_header_params),
            Statement::Let(l) => l
                .value
                .as_ref()
                .and_then(|v| find_forbidden_header_self_ref(v, body_member_names, bound_header_params)),
            Statement::Return(r) => r
                .value
                .as_ref()
                .and_then(|v| find_forbidden_header_self_ref(v, body_member_names, bound_header_params)),
            _ => None,
        }),
        Expr::BracketLiteral(list) => list.elements.iter().find_map(|item| match item {
            telos_ast::ast::BracketLiteralElement::Element { expr: e, .. } | telos_ast::ast::BracketLiteralElement::Expansion { expr: e, .. } => {
                find_forbidden_header_self_ref(e, body_member_names, bound_header_params)
            }
        }),
        Expr::TupleLiteral(tup) => tup.entries.iter().find_map(|entry| match entry {
            telos_ast::ast::TupleLiteralEntry::Positional { expr, .. }
            | telos_ast::ast::TupleLiteralEntry::Labeled { value: expr, .. }
            | telos_ast::ast::TupleLiteralEntry::Expand { expr, .. } => find_forbidden_header_self_ref(expr, body_member_names, bound_header_params),
        }),
        Expr::AssociatedInvoke(inv) => find_forbidden_header_self_ref(&inv.receiver, body_member_names, bound_header_params).or_else(|| {
            inv.args.iter().find_map(|item| match item {
                PackItem::Positional { expr, .. } | PackItem::Labeled { value: expr, .. } | PackItem::Expand { expr, .. } => {
                    find_forbidden_header_self_ref(expr, body_member_names, bound_header_params)
                }
            })
        }),
        Expr::AssociatedLookup(lk) => find_forbidden_header_self_ref(&lk.receiver, body_member_names, bound_header_params),
        Expr::Assignment(a) => find_forbidden_header_self_ref(&a.name, body_member_names, bound_header_params)
            .or_else(|| find_forbidden_header_self_ref(&a.value, body_member_names, bound_header_params)),
        _ => None,
    }
}

/// Checks only field initializer expressions for an already-registered class.
///
/// Workspace-session callable bodies are analyzed by `CallableBody` DB queries.
/// This narrower pass keeps non-callable field initialization diagnostics without
/// re-running every method/getter/setter/index body after query evaluation.
pub fn check_class_field_initializers(ctx: &mut CheckingContext<'_>, class_def: &ClassDef) {
    let decl_id = DeclarationId::new(ctx.current_module.clone(), class_def.name.clone().into());
    let parent_resolver = ctx.resolver.clone();
    let old_class = ctx.current_class.replace(decl_id.clone());

    let mut header_scope_pushed = false;
    if let Some(primary_header) = &class_def.primary_header {
        let instance_resolver = crate::types::annotation::ScopedTypeResolver {
            parent: &parent_resolver,
            type_parameters: super::declaration_signature::declaration_type_level_bindings_for_side(ctx, &decl_id, crate::identity::DispatchSide::Instance),
        };
        let body_member_names: std::collections::HashSet<&str> = class_def
            .members
            .iter()
            .filter_map(|m| match m {
                ClassMember::Field(f) if member_side(m) == crate::identity::DispatchSide::Instance => Some(f.name.as_str()),
                ClassMember::StoredProperty(p) if member_side(m) == crate::identity::DispatchSide::Instance => Some(p.name.as_str()),
                ClassMember::Getter(g) if member_side(m) == crate::identity::DispatchSide::Instance => Some(g.name.as_str()),
                _ => None,
            })
            .collect();
        let mut bound_header_params: std::collections::HashSet<&str> = std::collections::HashSet::new();

        // Rule B Phase 1 & Phase 2: `self`, `super`, parent members, and body
        // fields are NOT in scope before superclass initialization completes.
        ctx.current_class = None;
        ctx.push_scope();
        header_scope_pushed = true;

        for entry in &primary_header.entries {
            let (name, ty, default, range) = match entry {
                telos_ast::ast::ClassHeaderEntrySyntax::RawField { name, ty, default, range, .. }
                | telos_ast::ast::ClassHeaderEntrySyntax::StoredProperty { name, ty, default, range, .. }
                | telos_ast::ast::ClassHeaderEntrySyntax::LetParam { name, ty, default, range, .. } => (name.as_str(), ty, default.as_ref(), *range),
                _ => continue,
            };
            let declared = ctx.resolve_type_annotation(&instance_resolver, ty).0;
            if let Some(default_expr) = default {
                if let Some(bad_range) = find_forbidden_header_self_ref(default_expr, &body_member_names, &bound_header_params) {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::HeaderSelfBeforeSuper,
                        format!("primary header default for `{name}` cannot reference `self`, `super`, or instance fields before parent initialization"),
                        bad_range,
                    ));
                } else {
                    let expected = declared
                        .ty()
                        .map(|t| super::expected::ExpectedType::proper_from(t, super::expected::ExpectationOrigin::ExplicitCheck))
                        .unwrap_or_default();
                    let typed = super::expression::analyze_expression(ctx, default_expr, &expected);
                    ctx.apply_assignability(
                        &typed.knowledge,
                        &declared,
                        DiagnosticCode::FieldMismatch,
                        format!("default value for header parameter `{name}` does not match declared type"),
                        range,
                    );
                }
            }
            ctx.bind_callable_parameter(name.to_string(), declared, range);
            bound_header_params.insert(name);
        }

        // Rule B Phase 2: check `is Parent(...)` delegation expressions with
        // all child header parameters in scope, and `self`/body fields forbidden.
        if let Some(del) = &class_def.superclass_delegation {
            let parent_decl = ctx.hierarchy.superclass(&decl_id);
            let parent_ctor = parent_decl.as_ref().and_then(|parent| {
                let products = ctx.constructor_initializations?;
                let sigs = ctx.callable_signatures?;
                if let Some((named, _)) = &del.named_initializer {
                    products.iter().find_map(|(factory, product)| {
                        (factory.owner == **parent && matches!(&factory.selector.base, telos_common::selector::SelectorBase::Named(n) if n == named))
                            .then(|| sigs.get(factory).cloned().map(|s| (s, product.defaulted_parameters.clone())))
                            .flatten()
                    })
                } else {
                    products.iter().find_map(|(factory, product)| {
                        (factory.owner == **parent
                            && matches!(
                                product.origin,
                                crate::signature::ConstructorOrigin::PrimaryHeader | crate::signature::ConstructorOrigin::DerivedFields
                            ))
                        .then(|| sigs.get(factory).cloned().map(|s| (s, product.defaulted_parameters.clone())))
                        .flatten()
                    })
                }
            });
            let parent_subst = parent_decl.as_ref().and_then(|parent| {
                let parent_sig = ctx.declaration_generic_signature(parent)?;
                let template = ctx.hierarchy.supertype_template(&decl_id)?;
                let (_, args) = ctx.store.applied_nominal_parts(template.supertype)?;
                if args.len() != parent_sig.parameters.len() {
                    return None;
                }
                let mut subst = crate::types::substitution::TypeSubstitution::new();
                for (&param_id, &arg_ty) in parent_sig.parameters.iter().zip(args.iter()) {
                    subst.bind(param_id, arg_ty);
                }
                Some(subst)
            });

            let mut next_pos = 0usize;
            for arg in &del.arguments {
                match arg {
                    telos_ast::ast::SuperclassDelegationArg::SuperForward { .. } => {}
                    telos_ast::ast::SuperclassDelegationArg::ExplicitDefault(r) => {
                        if let Some((ref psig, ref pdefaults)) = parent_ctor {
                            let pos_params: Vec<usize> = psig
                                .parameters
                                .iter()
                                .enumerate()
                                .filter(|(_, p)| p.external_label.is_none())
                                .map(|(i, _)| i)
                                .collect();
                            if let Some(&param_idx) = pos_params.get(next_pos) {
                                if !pdefaults.contains(&(param_idx as u32)) {
                                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                                        ctx.current_module.clone(),
                                        DiagnosticCode::ArgumentMismatch,
                                        format!(
                                            "cannot use `_` in superclass delegation for required parameter `{}`",
                                            psig.parameters[param_idx].local_name
                                        ),
                                        *r,
                                    ));
                                }
                            }
                            next_pos += 1;
                        }
                    }
                    telos_ast::ast::SuperclassDelegationArg::Argument(item) => {
                        let (label_opt, expr, arg_range) = match item {
                            telos_ast::ast::PackItem::Positional { expr, range } => (None, expr, *range),
                            telos_ast::ast::PackItem::Labeled { label, value, range } => {
                                let lbl = match label {
                                    telos_ast::ast::PackLabel::Static { text, .. } => Some(text.as_str()),
                                    telos_ast::ast::PackLabel::Computed { .. } => None,
                                };
                                (lbl, value, *range)
                            }
                            telos_ast::ast::PackItem::Expand { expr, range, .. } => (None, expr, *range),
                        };
                        let is_explicit_default = matches!(expr, telos_ast::ast::Expr::Var { value, .. } if value == "_");
                        let matched_param = parent_ctor.as_ref().and_then(|(psig, pdefaults)| {
                            let param_idx = if let Some(lbl) = label_opt {
                                psig.parameters.iter().position(|p| p.external_label.as_deref() == Some(lbl))
                            } else {
                                let pos_params: Vec<usize> = psig
                                    .parameters
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, p)| p.external_label.is_none())
                                    .map(|(i, _)| i)
                                    .collect();
                                let idx = pos_params.get(next_pos).copied();
                                next_pos += 1;
                                idx
                            }?;
                            Some((param_idx, &psig.parameters[param_idx], pdefaults.contains(&(param_idx as u32))))
                        });
                        if is_explicit_default {
                            if let Some((_, p, has_default)) = matched_param
                                && !has_default
                            {
                                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                                    ctx.current_module.clone(),
                                    DiagnosticCode::ArgumentMismatch,
                                    format!("cannot use `_` in superclass delegation for required parameter `{}`", p.local_name),
                                    arg_range,
                                ));
                            }
                            continue;
                        }
                        if let Some(bad_range) = find_forbidden_header_self_ref(expr, &body_member_names, &bound_header_params) {
                            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::HeaderSelfBeforeSuper,
                                "superclass delegation argument cannot reference `self`, `super`, or instance fields before parent initialization",
                                bad_range,
                            ));
                            continue;
                        }
                        let expected_knowledge = matched_param.map(|(_, p, _)| {
                            let mut k = p.declared_type.to_knowledge();
                            if let Some(ref subst) = parent_subst
                                && let Some(ty) = k.ty()
                            {
                                let sub_ty = subst.apply(ctx.store, ty);
                                k = TypeKnowledge::established(sub_ty, EvidenceOrigin::DeclarationSemantics);
                            }
                            k
                        });
                        let expected = expected_knowledge
                            .as_ref()
                            .and_then(|k| k.ty())
                            .map(|t| super::expected::ExpectedType::proper_from(t, super::expected::ExpectationOrigin::ExplicitCheck))
                            .unwrap_or_default();
                        let typed = super::expression::analyze_expression(ctx, expr, &expected);
                        if let Some(expected_k) = expected_knowledge {
                            ctx.apply_assignability(
                                &typed.knowledge,
                                &expected_k,
                                DiagnosticCode::ArgumentMismatch,
                                "superclass delegation argument does not match parent constructor parameter type",
                                arg_range,
                            );
                        }
                    }
                }
            }
        }

        // Restore `self` / `current_class` for Phase 4 body field defaults while
        // keeping all child header parameters (including `let` params) in scope!
        ctx.current_class = Some(decl_id.clone());
    }

    for member in &class_def.members {
        let side = member_side(member);
        let scoped_resolver = crate::types::annotation::ScopedTypeResolver {
            parent: &parent_resolver,
            type_parameters: super::declaration_signature::declaration_type_level_bindings_for_side(ctx, &decl_id, side),
        };
        let old_side = ctx.current_side;
        ctx.current_side = side;
        match member {
            ClassMember::Field(field) => {
                if side == crate::identity::DispatchSide::Class && !field.mutable && field.default.is_none() {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImmutableClassFieldRequiresInitializer,
                        format!("immutable class-side field `{}` requires a declaration initializer", field.name),
                        field.range,
                    ));
                }
                if let Some(declared) = ctx.get_field(&decl_id, side, &field.name) {
                    check_field_initializer_against_declared(ctx, field, &declared);
                }
            }
            ClassMember::StoredProperty(property) => check_stored_property_initializer(ctx, &scoped_resolver, property),
            _ => {}
        }
        ctx.current_side = old_side;
    }

    if header_scope_pushed {
        ctx.pop_scope();
    }

    ctx.current_class = old_class;
}

/// Checks the member bodies of an already-registered class declaration.
pub fn check_class_bodies(ctx: &mut CheckingContext<'_>, class_def: &ClassDef, signatures: &HashMap<crate::identity::CallableId, CallableSemanticSignature>) {
    let decl_id = DeclarationId::new(ctx.current_module.clone(), class_def.name.clone().into());
    // Keep resolver ownership independent from `ctx` while checking bodies. The
    // body checker mutably borrows the full context, so a scoped resolver that
    // directly borrows `ctx.resolver` would create an overlapping borrow.
    let parent_resolver = ctx.resolver.clone();
    let old_class = ctx.current_class.replace(decl_id.clone());

    for member in &class_def.members {
        let side = member_side(member);
        let scoped_resolver = crate::types::annotation::ScopedTypeResolver {
            parent: &parent_resolver,
            type_parameters: super::declaration_signature::declaration_type_level_bindings_for_side(ctx, &decl_id, side),
        };
        let old_side = ctx.current_side;
        ctx.current_side = side;
        match member {
            ClassMember::Field(f) => {
                check_field_initializer(ctx, &scoped_resolver, f);
            }
            ClassMember::Method(m) => {
                let callable = super::declaration_signature::callable_id_for_member_in(&decl_id, &class_def.members, member);
                if let Some(signature) = callable.as_ref().and_then(|id| signatures.get(id)) {
                    check_callable_body(ctx, &m.params, signature, m.body.statements().unwrap_or(&[]));
                }
            }
            ClassMember::Getter(g) => {
                let callable = super::declaration_signature::callable_id_for_member_in(&decl_id, &class_def.members, member);
                if let Some(signature) = callable.as_ref().and_then(|id| signatures.get(id)) {
                    check_callable_body(ctx, &[], signature, g.body.statements().unwrap_or(&[]));
                }
            }
            ClassMember::Setter(s) => {
                let callable = super::declaration_signature::callable_id_for_member_in(&decl_id, &class_def.members, member);
                if let Some(signature) = callable.as_ref().and_then(|id| signatures.get(id)) {
                    check_callable_body(ctx, std::slice::from_ref(&s.param), signature, s.body.statements().unwrap_or(&[]));
                }
            }
            ClassMember::Index(i) => {
                let mut params = i.params.clone();
                if let telos_ast::ast::IndexAccessor::Set { value } = &i.accessor {
                    params.push((**value).clone());
                }
                let callable = super::declaration_signature::callable_id_for_member_in(&decl_id, &class_def.members, member);
                if let Some(signature) = callable.as_ref().and_then(|id| signatures.get(id)) {
                    check_callable_body(ctx, &params, signature, i.body.statements().unwrap_or(&[]));
                }
            }
            _ => {}
        }
        ctx.current_side = old_side;
    }

    ctx.current_class = old_class;
}

/// Checks a class declaration and all its members.
pub fn check_class(ctx: &mut CheckingContext<'_>, class_def: &ClassDef) {
    let signatures = register_class_surface(ctx, class_def);
    check_class_bodies(ctx, class_def, &signatures);
}

fn check_callable_body(ctx: &mut CheckingContext<'_>, params: &[ParameterDef], signature: &CallableSemanticSignature, body: &[Statement]) {
    ctx.push_scope();

    // Bind parameters
    for (index, param) in params.iter().enumerate() {
        let knowledge = signature
            .parameter_at(index)
            .map(|parameter| parameter.declared_type.to_knowledge())
            .unwrap_or_else(|| TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence));
        let param_k = knowledge;
        let param_invalidity = crate::checker::causal::CausalInvalidity::Clean;
        ctx.bind_callable_parameter_with_causal(param.name.clone(), param_k, param.range, param_invalidity);
    }

    // Reuse declaration-owned return contract. Signature formation already
    // resolved source annotations and generic binders before body analysis.
    let expected_return = {
        let knowledge = signature.declared_return.to_knowledge();
        knowledge.ty().map(|ty| CallableReturnContract {
            ty,
            basis: signature.declared_return.basis,
            origin: knowledge.origin().unwrap_or(EvidenceOrigin::CallableSignature),
            is_dynamic: knowledge.is_dynamic(),
            source: signature.source.as_ref().map(|source| source.range),
        })
    };

    let old_return = ctx.expected_return.take();
    let old_kinded_return = ctx.expected_kinded_return.take();
    ctx.expected_return = expected_return.clone();

    for (i, stmt) in body.iter().enumerate() {
        if i == body.len() - 1 {
            if let Statement::Expr { expr, range } = stmt {
                let expected_ret_type = expected_return
                    .as_ref()
                    .map(|contract| {
                        crate::checker::expected::ExpectedType::proper_from(contract.ty, crate::checker::expected::ExpectationOrigin::ReturnContract)
                    })
                    .unwrap_or_default();
                let tail_typed = crate::checker::expression::analyze_expression(ctx, expr, &expected_ret_type);
                if let Some(expected) = &expected_return {
                    ctx.apply_knowledge_against_type(
                        &tail_typed.knowledge,
                        expected.ty,
                        DiagnosticCode::ReturnMismatch,
                        "tail expression result is not assignable to method's declared return type",
                        *range,
                    );
                }
            } else if let Statement::Let(binding) = stmt {
                let unit = TypeKnowledge::established(ctx.store.unit(), EvidenceOrigin::Flow);
                if let Some(expected) = &expected_return {
                    ctx.apply_knowledge_against_type(
                        &unit,
                        expected.ty,
                        DiagnosticCode::ReturnMismatch,
                        "tail let/const completes with Unit, which is not assignable to method's declared return type",
                        binding.range,
                    );
                }
                check_statement(ctx, stmt);
            } else {
                check_statement(ctx, stmt);
            }
        } else {
            check_statement(ctx, stmt);
        }
    }

    ctx.expected_return = old_return;
    ctx.expected_kinded_return = old_kinded_return;
    ctx.pop_scope();
}
