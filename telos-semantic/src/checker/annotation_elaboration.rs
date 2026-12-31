//! Annotation elaboration supporting query-local inference holes `_` (COLL006.C1.P1).
//!
//! Law: InferVarId != TypeId. An inference hole creates a query-local inference variable
//! with the target binder's declared KindId/domain. Unsolved variables never escape into
//! durable canonical products.

use crate::checker::causal::CausalInvalidity;
use crate::checker::context::CheckingContext;
use crate::checker::inference::{ConstraintOrigin, InferenceContextId, InferenceFrameId, InferenceRelation, InferenceStaticArgument, InferenceTerm};
use crate::checker::row_inference::{InferenceRecord, InferenceRecordTail};
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::InferVarId;
use crate::types::annotation::{TypeFormationSite, TypeResolver};
use crate::types::id::{KindId, TypeId, TypeParameterId};
use crate::types::kind::KindData;
use crate::types::row_solver::RecordRowVarId;
use telos_ast::ast::{GenericArgumentSyntax, TypeAnnotation, TypeAnnotationExpr};
use telos_common::range::SourceRange;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InferenceHoleVariable {
    Type(InferVarId),
    RecordRow(RecordRowVarId),
}

/// Origin of a single inference hole in an elaborated annotation.
#[derive(Clone, Debug, PartialEq)]
pub struct InferenceHoleOrigin {
    pub range: SourceRange,
    pub parameter: Option<TypeParameterId>,
    pub kind: KindId,
    pub variable: InferenceHoleVariable,
}

/// The checked outcome of elaborating a type annotation.
#[derive(Clone, Debug)]
pub enum AnnotationElaboration {
    /// Fully canonical type without inference holes.
    Canonical(TypeId),

    /// An inference-bearing annotation containing one or more query-local holes.
    Inference {
        context: InferenceContextId,
        frame: InferenceFrameId,
        term: InferenceTerm,
        holes: Box<[InferenceHoleOrigin]>,
    },
}

/// Checks if an annotation syntax contains any `GenericArgumentSyntax::InferenceHole`.
pub fn annotation_contains_inference_hole(annotation: &TypeAnnotation) -> bool {
    match &annotation.expr {
        TypeAnnotationExpr::Application { origin, arguments, .. } => {
            annotation_contains_inference_hole(origin) || arguments.iter().any(argument_contains_inference_hole)
        }
        TypeAnnotationExpr::Union { members, .. } => members.iter().any(annotation_contains_inference_hole),
        TypeAnnotationExpr::Tuple { elements, .. } => elements.iter().any(|el| match el {
            telos_ast::ast::TypeTupleItem::Element(e) => annotation_contains_inference_hole(&e.ty),
            telos_ast::ast::TypeTupleItem::Expansion(e) => annotation_contains_inference_hole(&e.operand),
            telos_ast::ast::TypeTupleItem::Remainder(r) => match &r.remainder {
                telos_ast::ast::AnonymousRemainderSyntax::Typed { constraint, .. } => annotation_contains_inference_hole(constraint),
                _ => false,
            },
        }),
        TypeAnnotationExpr::Callable { parameters, result, .. } => {
            parameters.iter().any(|item| match item {
                telos_ast::ast::TypeCallableItem::Parameter(p) => annotation_contains_inference_hole(&p.ty),
                _ => false,
            }) || annotation_contains_inference_hole(result)
        }
        TypeAnnotationExpr::ExactEnumCase { enum_target, .. } => annotation_contains_inference_hole(enum_target),
        _ => false,
    }
}

pub fn argument_contains_inference_hole(arg: &GenericArgumentSyntax) -> bool {
    match arg {
        GenericArgumentSyntax::InferenceHole { .. } => true,
        GenericArgumentSyntax::Single(ann) | GenericArgumentSyntax::Labeled { ty: ann, .. } => annotation_contains_inference_hole(ann),
        GenericArgumentSyntax::Expansion(e) => annotation_contains_inference_hole(&e.operand),
        GenericArgumentSyntax::Remainder(r) => match &r.remainder {
            telos_ast::ast::AnonymousRemainderSyntax::Typed { constraint, .. } => annotation_contains_inference_hole(constraint),
            _ => false,
        },
        GenericArgumentSyntax::Value(_) => false,
    }
}

/// Elaborates a type annotation, delegating to canonical resolution if no inference holes
/// are present, or allocating query-local inference variables with destination binder kinds
/// for each hole.
/// Why an annotation produced no elaboration.
#[derive(Debug)]
pub struct AnnotationElaborationFailure {
    /// Diagnostics the caller must still publish.
    pub diagnostics: Vec<SemanticDiagnostic>,
    /// Root cause of diagnostics that resolution has already published.
    pub published_cause: CausalInvalidity,
}

impl AnnotationElaborationFailure {
    fn unpublished(diagnostics: Vec<SemanticDiagnostic>) -> Self {
        Self {
            diagnostics,
            published_cause: CausalInvalidity::Clean,
        }
    }
}

pub fn elaborate_annotation(
    ctx: &mut CheckingContext<'_>,
    resolver: &dyn TypeResolver,
    annotation: &TypeAnnotation,
) -> Result<AnnotationElaboration, AnnotationElaborationFailure> {
    if !annotation_contains_inference_hole(annotation) {
        let (knowledge, causal) = ctx.resolve_type_annotation(resolver, annotation);
        if let Some(ty) = knowledge.ty() {
            if let Some((declaration, arguments)) = ctx.store.applied_nominal_static_parts(ty)
                && declaration == ctx.core_ids.vector
                && let [crate::types::store::StaticArgument::Term(_element), extent] = arguments[..]
                && let Some(value) = ctx.store.int_argument_value(extent)
                && value.to_bigint() < 0.into()
            {
                return Err(AnnotationElaborationFailure::unpublished(vec![SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::GenericInferenceConflict,
                    "Vector extent must be nonnegative",
                    annotation.range,
                )]));
            }
            return Ok(AnnotationElaboration::Canonical(ty));
        } else {
            return Err(AnnotationElaborationFailure {
                diagnostics: Vec::new(),
                published_cause: causal,
            });
        }
    }

    let (context, frame) = ctx.create_inference_context();
    ctx.push_inference_frame(context, frame);

    let mut holes = Vec::new();
    let term = match elaborate_annotation_inner(ctx, resolver, annotation, context, frame, &mut holes) {
        Ok(term) => term,
        Err(diagnostics) => {
            ctx.pop_inference_frame(context, frame);
            ctx.finish_inference_context(context);
            return Err(AnnotationElaborationFailure::unpublished(diagnostics));
        }
    };

    Ok(AnnotationElaboration::Inference {
        context,
        frame,
        term,
        holes: holes.into_boxed_slice(),
    })
}

fn elaborate_annotation_inner(
    ctx: &mut CheckingContext<'_>,
    resolver: &dyn TypeResolver,
    annotation: &TypeAnnotation,
    context: InferenceContextId,
    frame: InferenceFrameId,
    holes: &mut Vec<InferenceHoleOrigin>,
) -> Result<InferenceTerm, Vec<SemanticDiagnostic>> {
    match &annotation.expr {
        TypeAnnotationExpr::ExactEnumCase {
            enum_target,
            variant_name,
            generic_arguments,
            payload_shape,
            range,
            ..
        } => {
            if !generic_arguments.is_empty() {
                return Err(vec![SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    format!(
                        "variant-local generic arguments cannot be supplied in exact-case type `::{variant_name}<...>`; omit `<...>` to denote the existential exact case"
                    ),
                    *range,
                )]);
            }
            let enum_term = elaborate_annotation_inner(ctx, resolver, enum_target, context, frame, holes)?;
            let origin_ty = match &enum_term {
                InferenceTerm::Canonical(ty) => Some(*ty),
                InferenceTerm::Applied { origin, .. } => match origin.as_ref() {
                    InferenceTerm::Canonical(ty) => Some(*ty),
                    _ => None,
                },
                _ => None,
            };
            let Some(owner_decl) = origin_ty.and_then(|ty| ctx.store.nominal_origin_declaration(ty).cloned()) else {
                return Err(vec![SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    format!("exact-case target `{variant_name}` requires a nominal sum owner"),
                    *range,
                )]);
            };
            let selector = telos_ast::selector::selector_from_exact_case_target(variant_name, payload_shape.as_ref());
            let variant_id = crate::identity::VariantId::new(owner_decl.clone(), selector);
            if resolver.resolve_variant_info(&variant_id).is_none() {
                let matching_shapes: Vec<String> = resolver
                    .resolve_enum_info(&owner_decl)
                    .map(|info| {
                        info.variants
                            .iter()
                            .filter(|v| matches!(&v.selector.base, telos_common::selector::SelectorBase::Named(name) if name == variant_name))
                            .map(|v| format!("`{}::{}`", owner_decl.name, v.selector.encode()))
                            .collect()
                    })
                    .unwrap_or_default();
                let message = if matching_shapes.is_empty() {
                    format!("enum `{}` has no variant `{variant_name}`", owner_decl.name)
                } else {
                    format!(
                        "variant `{variant_name}` on `{}` requires exact selector shape {}",
                        owner_decl.name,
                        matching_shapes.join(" or ")
                    )
                };
                return Err(vec![SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    message,
                    *range,
                )]);
            }
            let variant = ctx.store.intern_variant_identity(variant_id);
            Ok(InferenceTerm::ExactCase {
                variant,
                enum_type: Box::new(enum_term),
            })
        }
        TypeAnnotationExpr::Union { members, .. } => {
            let mut terms = Vec::with_capacity(members.len());
            for member in members {
                let term = if annotation_contains_inference_hole(member) {
                    elaborate_annotation_inner(ctx, resolver, member, context, frame, holes)?
                } else {
                    let (knowledge, _) = ctx.resolve_type_annotation(resolver, member);
                    InferenceTerm::Canonical(knowledge.ty().ok_or_else(Vec::new)?)
                };
                terms.push(term);
            }
            Ok(InferenceTerm::Union(terms.into_boxed_slice()))
        }
        TypeAnnotationExpr::Application { origin, arguments, .. } => {
            let origin_term = if annotation_contains_inference_hole(origin) {
                elaborate_annotation_inner(ctx, resolver, origin, context, frame, holes)?
            } else {
                let ty = resolve_origin_type(ctx, resolver, origin).ok_or_else(Vec::new)?;
                InferenceTerm::Canonical(ty)
            };

            let origin_ty = match &origin_term {
                InferenceTerm::Canonical(ty) => Some(*ty),
                _ => None,
            };

            let origin_decl = origin_ty.and_then(|ty| ctx.store.nominal_origin_declaration(ty).cloned());

            let generic_sig = origin_decl.as_ref().and_then(|decl| ctx.declarations.generic_signature(decl).cloned());

            let arrow_param_kinds = origin_ty.and_then(|ty| match ctx.store.get_kind(ctx.store.kind_of(ty)) {
                KindData::Arrow { parameters, .. } => Some(parameters.clone()),
                _ => None,
            });

            let mut static_args = Vec::with_capacity(arguments.len());
            for (idx, arg) in arguments.iter().enumerate() {
                let param_id = generic_sig.as_ref().and_then(|sig| sig.parameters.get(idx).copied());
                let param_kind = generic_sig
                    .as_ref()
                    .and_then(|sig| sig.parameter_kinds.get(idx).copied())
                    .or_else(|| {
                        arrow_param_kinds.as_ref().and_then(|p| {
                            p.get(idx).map(|param| match ctx.store.get(param.element) {
                                crate::types::store::TypeData::TypeForm(k) => *k,
                                _ => KindId::TYPE,
                            })
                        })
                    })
                    .ok_or_else(|| {
                        vec![SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::ApplicationTooManyArguments,
                            "generic argument has no corresponding parameter",
                            arg.range(),
                        )]
                    })?;

                match arg {
                    GenericArgumentSyntax::InferenceHole { range } => {
                        let session_rc = ctx.inference_session(context).unwrap();
                        if param_kind == KindId::RECORD_ROW {
                            let var = session_rc.borrow_mut().fresh_record_row_variable_in_frame(frame);
                            if let Some(parameter) = param_id {
                                session_rc.borrow_mut().bind_record_row_parameter(frame, parameter, var);
                            }
                            holes.push(InferenceHoleOrigin {
                                range: *range,
                                parameter: param_id,
                                kind: param_kind,
                                variable: InferenceHoleVariable::RecordRow(var),
                            });
                            static_args.push(InferenceStaticArgument::RecordRow(InferenceRecord {
                                fields: Box::new([]),
                                tail: InferenceRecordTail::Var(var),
                            }));
                        } else if param_kind == KindId::COMPLETE_TYPE_PACK {
                            let (var, complete) = {
                                let mut session = session_rc.borrow_mut();
                                let var = session.fresh_variable_in_frame(frame, param_kind);
                                let positionals = session.fresh_variable_in_frame(frame, KindId::POSITIONAL_TYPE_PACK);
                                let labeled = session.fresh_variable_in_frame(frame, KindId::LABELED_TYPE_PACK);
                                let complete = InferenceTerm::CompleteTypePack {
                                    positionals: Box::new(InferenceTerm::Var(positionals)),
                                    labeled: Box::new(InferenceTerm::Var(labeled)),
                                };
                                session.add_constraint(
                                    InferenceRelation::Equivalent(InferenceTerm::Var(var), complete.clone()),
                                    ConstraintOrigin::Explicit,
                                    None,
                                );
                                (var, complete)
                            };
                            holes.push(InferenceHoleOrigin {
                                range: *range,
                                parameter: param_id,
                                kind: param_kind,
                                variable: InferenceHoleVariable::Type(var),
                            });
                            static_args.push(InferenceStaticArgument::Term(complete));
                        } else {
                            let var = session_rc.borrow_mut().fresh_variable_in_frame(frame, param_kind);
                            holes.push(InferenceHoleOrigin {
                                range: *range,
                                parameter: param_id,
                                kind: param_kind,
                                variable: InferenceHoleVariable::Type(var),
                            });
                            static_args.push(InferenceStaticArgument::Term(InferenceTerm::Var(var)));
                        }
                    }
                    GenericArgumentSyntax::Single(arg_ann) => {
                        if annotation_contains_inference_hole(arg_ann) {
                            let sub_term = elaborate_annotation_inner(ctx, resolver, arg_ann, context, frame, holes)?;
                            static_args.push(InferenceStaticArgument::Term(sub_term));
                        } else {
                            let site = TypeFormationSite::module(ctx.current_module.clone());
                            let (res, _) = ctx.resolve_type_form(resolver, &site, arg_ann);
                            let ty = res.into_ready().ok_or_else(Vec::new)?;
                            static_args.push(InferenceStaticArgument::Term(InferenceTerm::Canonical(ty)));
                        }
                    }
                    GenericArgumentSyntax::Value(expr) => {
                        let mut diagnostics = Vec::new();
                        let param_classifier = arrow_param_kinds.as_ref().and_then(|p| p.get(idx).copied());
                        let value = crate::types::annotation::resolve_static_generic_value_argument(
                            ctx.store,
                            param_classifier,
                            param_kind,
                            expr,
                            arg.range(),
                            &mut diagnostics,
                            &ctx.current_module,
                        );
                        let static_arg = value.into_ready().ok_or(diagnostics)?;
                        match static_arg {
                            crate::types::store::StaticArgument::Value(val) => {
                                static_args.push(InferenceStaticArgument::Value(val));
                            }
                            crate::types::store::StaticArgument::Term(ty) => {
                                static_args.push(InferenceStaticArgument::Term(InferenceTerm::Canonical(ty)));
                            }
                            _ => return Err(Vec::new()),
                        }
                    }
                    GenericArgumentSyntax::Labeled { .. } | GenericArgumentSyntax::Expansion(_) | GenericArgumentSyntax::Remainder(_) => {
                        return Err(Vec::new());
                    }
                }
            }

            if origin_ty.and_then(|ty| ctx.store.nominal_origin_declaration(ty)) == Some(&ctx.core_ids.vector) {
                let negative_extent = match static_args.get(1) {
                    Some(InferenceStaticArgument::Value(val)) => matches!(
                        ctx.store.value_data(*val),
                        Some(crate::static_value::StaticValueData::Int(value)) if value.to_bigint() < 0.into()
                    ),
                    Some(InferenceStaticArgument::Term(InferenceTerm::Canonical(extent))) => {
                        ctx.store.exact_int_value(*extent).is_some_and(|value| value.to_bigint() < 0.into())
                    }
                    _ => false,
                };
                if negative_extent {
                    return Err(vec![SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::GenericInferenceConflict,
                        "Vector extent must be nonnegative",
                        annotation.range,
                    )]);
                }
            }

            if let Some(origin_decl) = origin_decl.as_ref() {
                if origin_decl == &ctx.core_ids.tuple || origin_decl == &ctx.core_ids.pack {
                    if let [InferenceStaticArgument::Term(complete)] = static_args.as_slice() {
                        let (positionals, labeled) = match complete {
                            InferenceTerm::CompleteTypePack { positionals, labeled } => ((**positionals).clone(), (**labeled).clone()),
                            _ => (
                                InferenceTerm::PackProjection {
                                    subject: Box::new(complete.clone()),
                                    lane: crate::checker::inference::InferencePackProjectionLane::Positionals,
                                },
                                InferenceTerm::PackProjection {
                                    subject: Box::new(complete.clone()),
                                    lane: crate::checker::inference::InferencePackProjectionLane::Labeled,
                                },
                            ),
                        };
                        return Ok(if origin_decl == &ctx.core_ids.tuple {
                            InferenceTerm::TupleFromPacks {
                                positionals: Box::new(positionals),
                                labeled: Box::new(labeled),
                            }
                        } else {
                            InferenceTerm::PackFromPacks {
                                positionals: Box::new(positionals),
                                labeled: Box::new(labeled),
                            }
                        });
                    }
                }
                if origin_decl == &crate::core_surface::identity::StructuralDomainUniverseIds::canonical().record {
                    if let [InferenceStaticArgument::RecordRow(record)] = static_args.as_slice() {
                        return Ok(InferenceTerm::Record(record.clone()));
                    }
                }
            }

            Ok(InferenceTerm::Applied {
                origin: Box::new(origin_term),
                arguments: static_args.into_boxed_slice(),
            })
        }
        _ => Err(Vec::new()),
    }
}

fn resolve_origin_type(ctx: &mut CheckingContext<'_>, resolver: &dyn TypeResolver, origin: &TypeAnnotation) -> Option<TypeId> {
    let site = TypeFormationSite::module(ctx.current_module.clone());
    if let TypeAnnotationExpr::Reference(reference) = &origin.expr {
        let members = reference.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
        if let Some(decl) = resolver.resolve_type_name(&ctx.current_module, &reference.root, &members) {
            if let Some(form) = ctx.declarations.form(&decl) {
                return Some(form);
            }
        }
    }
    let (res, _) = ctx.resolve_type_form(resolver, &site, origin);
    res.into_ready()
}
