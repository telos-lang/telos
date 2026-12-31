use crate::bytecode::Bytecode;
use crate::compiler::attributes::{AttributeRegistry, CompileMode, ExpandCtx, expand_class_attributes, storage_fields_for_class, stored_property_accessors};
use crate::interner::Symbol;
use crate::method::{
    MemberVisibility, MethodKind, MethodObject, RestLayout, RestMode as RuntimeRestMode, Signature, SignatureKind, encode_label_component, encode_selector,
    make_signature,
};
use crate::value::Value;
use crate::vm::ClassKey;
use indexmap::IndexMap;
use telos_ast::ast::{
    Attribute, ClassDef, ClassMember, ClosureParameters, DelegatedAccessorKind, ImplementationKind, IndexAccessor, RestMode, Statement, Visibility,
};
use telos_common::range::SourceRange;

use super::checked_send_arity;
use super::error::{CompilerError, RestDeclarationErrorKind};
use super::{Compiler, UnitKind};

/// One certified typed route arm whose implementation is a native catalog row.
pub(super) struct NativeRouteArm {
    /// Whether the arm dispatches on the class side.
    class_side: bool,
    /// Encoded selector of the arm's entry.
    selector: String,
    /// Source-callable ordinal within the entry.
    local: u32,
    /// Runtime route contract of the arm.
    spec: crate::modules::semantic_lowering::RouteArmLoweringSpec,
    /// Exact native catalog row, when semantic analysis bound one.
    key: Option<telos_native_meta::PrimitiveKey>,
}

/// Whether a bodyless class member creates no runtime Method.
///
/// A Telos member's absent body is by design. A bodyless `intrinsic` member of
/// a privileged Universe module names a compiler-owned facade, such as
/// `Object.is` (TDR-0103 §1), so it has no selector, Method, or callable
/// reference at runtime. Every other bodyless member still needs a native or
/// foreign binding, and a user module's `intrinsic` member is rejected.
pub(crate) fn skips_bodyless_member(implementation: ImplementationKind, privileged_universe: bool) -> bool {
    implementation == ImplementationKind::Telos || (privileged_universe && implementation == ImplementationKind::Intrinsic)
}

/// Compiler-only attributes carry no matching `Attribute`-subclass runtime
/// instance, so they emit no `Name(args)`/`__attach` codegen. Examples are the
/// guard weave (`@requires`/`@ensures`/`@invariant`) and the field derive
/// (`@data`; U-ANNOT-LAYOUT). `@On` is *not* in this set: it names an ordinary
/// `Attribute` subclass instance (retained via `__attach` like any other),
/// even though its own expansion is also a compiler-side no-op (see
/// `compiler::attributes::OnExpander`).
pub(super) const COMPILER_ONLY_ATTRS: &[&str] = &[
    "requires",
    "ensures",
    "invariant",
    "construct",
    "constructor",
    "class",
    "data",
    "private",
    "protected",
    "internal",
    "__synthetic",
    "On",
    "on",
    "native",
    "ignore",
];

pub(crate) fn member_visibility(visibility: Visibility) -> MemberVisibility {
    visibility
}

/// Validates F.3 method rest declarations after attribute expansion.
fn validate_rest_usage(member: &ClassMember) -> Result<(), CompilerError> {
    match member {
        ClassMember::Method(method) => {
            let positional: Vec<_> = method.params.iter().filter(|p| p.rest_mode == RestMode::Positional).collect();
            let labeled: Vec<_> = method.params.iter().filter(|p| p.rest_mode == RestMode::Labeled).collect();
            let complete: Vec<_> = method.params.iter().filter(|p| p.rest_mode == RestMode::Complete).collect();
            if positional.len() > 1 {
                return Err(CompilerError::InvalidRestDeclaration {
                    kind: RestDeclarationErrorKind::DuplicatePositional,
                    span: positional[1].range,
                });
            }
            if labeled.len() > 1 {
                return Err(CompilerError::InvalidRestDeclaration {
                    kind: RestDeclarationErrorKind::DuplicateLabeled,
                    span: labeled[1].range,
                });
            }
            if complete.len() > 1 {
                return Err(CompilerError::InvalidRestDeclaration {
                    kind: RestDeclarationErrorKind::DuplicateComplete,
                    span: complete[1].range,
                });
            }
            if !complete.is_empty() && (!positional.is_empty() || !labeled.is_empty()) {
                return Err(CompilerError::InvalidRestDeclaration {
                    kind: RestDeclarationErrorKind::CompleteConflict,
                    span: complete[0].range,
                });
            }
            if let Some(rest) = labeled.first().or_else(|| complete.first()) {
                if method.params.last().is_none_or(|p| p.range != rest.range) {
                    return Err(CompilerError::InvalidRestDeclaration {
                        kind: RestDeclarationErrorKind::TerminalRestNotLast,
                        span: rest.range,
                    });
                }
            }
        }
        ClassMember::Initializer(initializer) => {
            if let Some(rest) = initializer.params.iter().find(|param| param.is_rest()) {
                return Err(CompilerError::RestModeUnsupportedForMember(rest.range));
            }
        }
        ClassMember::Index(index) => {
            if let Some(rest) = index.params.iter().find(|param| param.is_rest()) {
                return Err(CompilerError::RestModeUnsupportedForMember(rest.range));
            }
        }
        ClassMember::Getter(_)
        | ClassMember::Setter(_)
        | ClassMember::Delegation(_)
        | ClassMember::Field(_)
        | ClassMember::StoredProperty(_)
        | ClassMember::TypeMember(_) => {}
    }
    Ok(())
}

pub(crate) fn rest_layout(params: &[telos_ast::ast::ParameterDef], interner: &mut crate::interner::Interner) -> Option<RestLayout> {
    let positional = params.iter().position(|p| p.rest_mode == RestMode::Positional);
    let labeled = params.iter().position(|p| p.rest_mode == RestMode::Labeled);
    let complete = params.iter().position(|p| p.rest_mode == RestMode::Complete);
    let mode = match (positional, labeled, complete) {
        (Some(p), Some(l), None) => RuntimeRestMode::Split {
            positional_param_index: p as u16,
            labeled_param_index: l as u16,
        },
        (Some(p), None, None) => RuntimeRestMode::Positional { param_index: p as u16 },
        (None, Some(l), None) => RuntimeRestMode::Labeled { param_index: l as u16 },
        (None, None, Some(c)) => RuntimeRestMode::Complete { param_index: c as u16 },
        (None, None, None) => return None,
        _ => unreachable!("validated rest declaration"),
    };
    let fixed_positionals = params.iter().filter(|p| p.label.is_none() && !p.is_rest()).count() as u8;
    let fixed_labels = params.iter().filter_map(|p| p.label.as_ref()).map(|label| interner.intern(label)).collect();
    Some(RestLayout::new(fixed_positionals, fixed_labels, mode))
}

pub(crate) fn rest_selector(name: &str, params: &[telos_ast::ast::ParameterDef]) -> String {
    encode_rest_selector(name, params.iter().map(|param| (param.label.as_deref(), param.rest_mode)))
}

fn encode_rest_selector<'a>(name: &str, slots: impl Iterator<Item = (Option<&'a str>, RestMode)>) -> String {
    let slots = slots
        .map(|(label, rest)| match rest {
            RestMode::Positional => "*".to_string(),
            RestMode::Labeled => "**".to_string(),
            RestMode::Complete => "***".to_string(),
            RestMode::None => label.map(encode_label_component).unwrap_or_else(|| "_".to_string()),
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{name}({slots})")
}

/// Runtime declaration spelling retains capture markers; semantic callable
/// identity contains only the fixed selector. Use the certified signature
/// when crossing that boundary.
pub(crate) fn runtime_callable_selector(signature: &telos_semantic::signature::CallableSemanticSignature) -> String {
    if signature.parameters.iter().any(|parameter| parameter.rest != RestMode::None)
        && let telos_common::selector::SelectorBase::Named(name) = &signature.selector.base
    {
        return encode_rest_selector(
            name,
            signature
                .parameters
                .iter()
                .map(|parameter| (parameter.external_label.as_deref(), parameter.rest)),
        );
    }
    signature.selector.encode()
}

fn runtime_callable_signature(vm: &mut crate::vm::VM, signature: &telos_semantic::signature::CallableSemanticSignature) -> Signature {
    let mut result = vm.signature_for_structural_selector(&signature.selector);
    result.selector = vm.interner.intern(&runtime_callable_selector(signature));
    let parameters = &signature.parameters;
    let pos = parameters.iter().position(|p| p.rest == RestMode::Positional);
    let lab = parameters.iter().position(|p| p.rest == RestMode::Labeled);
    let complete = parameters.iter().position(|p| p.rest == RestMode::Complete);
    let mode = match (pos, lab, complete) {
        (Some(p), Some(l), None) => Some(RuntimeRestMode::Split {
            positional_param_index: p as u16,
            labeled_param_index: l as u16,
        }),
        (Some(p), None, None) => Some(RuntimeRestMode::Positional { param_index: p as u16 }),
        (None, Some(l), None) => Some(RuntimeRestMode::Labeled { param_index: l as u16 }),
        (None, None, Some(c)) => Some(RuntimeRestMode::Complete { param_index: c as u16 }),
        (None, None, None) => None,
        _ => unreachable!("certified rest signature"),
    };
    if let Some(mode) = mode {
        let labels = parameters
            .iter()
            .filter_map(|p| p.external_label.as_deref())
            .map(|label| vm.interner.intern(label))
            .collect();
        result.rest = Some(RestLayout::new(result.positional_arity, labels, mode));
    }
    result
}

/// Returns the runtime dispatch identity for a class member that may carry an
/// abstract obligation. The boolean distinguishes instance and class-side
/// contracts; the selector alone is not sufficient because both sides may
/// legally use the same spelling.
fn abstract_member_key(member: &ClassMember, interner: &mut crate::interner::Interner) -> Result<Option<(bool, Symbol)>, CompilerError> {
    let (is_static, selector) = match member {
        ClassMember::Method(method) => {
            let arity = checked_send_arity("method declaration", method.params.len(), method.range)?;
            let sig_kind = SignatureKind::Method(arity);
            let rest = rest_layout(&method.params, interner);
            let selector = if rest.is_some() {
                rest_selector(&method.name, &method.params)
            } else {
                let labels: Vec<Option<String>> = method.params.iter().map(|param| param.label.clone()).collect();
                encode_selector(&method.name, &labels, sig_kind)
            };
            (method.side == telos_ast::ast::MemberSideSyntax::Class, selector)
        }
        ClassMember::Getter(getter) => (
            getter.side == telos_ast::ast::MemberSideSyntax::Class,
            make_signature(&getter.name, SignatureKind::Getter),
        ),
        ClassMember::Setter(setter) => (
            setter.side == telos_ast::ast::MemberSideSyntax::Class,
            make_signature(&setter.name, SignatureKind::Setter),
        ),
        ClassMember::Index(index) => {
            let arity = checked_send_arity("subscript declaration", index.params.len(), index.range)?;
            let labels: Vec<Option<String>> = index.params.iter().map(|param| param.label.clone()).collect();
            let sig_kind = match &index.accessor {
                IndexAccessor::Get => SignatureKind::SubscriptGet(arity),
                IndexAccessor::Set { .. } => {
                    checked_send_arity("subscript declaration", index.params.len() + 1, index.range)?;
                    SignatureKind::SubscriptSet(arity)
                }
            };
            (false, encode_selector("", &labels, sig_kind))
        }
        _ => return Ok(None),
    };
    Ok(Some((is_static, interner.intern(&selector))))
}

fn simple_method_selector(method: &telos_ast::ast::MethodDef) -> String {
    let labels: Vec<Option<String>> = method.params.iter().map(|parameter| parameter.label.clone()).collect();
    encode_selector(&method.name, &labels, SignatureKind::Method(method.params.len().try_into().unwrap_or(u8::MAX)))
}

/// Source parsing catches this first; compiler passes can synthesize members,
/// so preserve the declaration-side selector invariant after expansion too.
fn validate_declaration_labels(params: &[telos_ast::ast::ParameterDef]) -> Result<(), CompilerError> {
    let mut seen = std::collections::HashMap::<String, SourceRange>::new();
    for param in params {
        let Some(label) = &param.label else {
            continue;
        };
        if let Some(first_span) = seen.get(label) {
            return Err(CompilerError::DuplicateArgumentLabel {
                label: label.clone(),
                span: param.range,
                first_span: *first_span,
            });
        }
        seen.insert(label.clone(), param.range);
    }
    Ok(())
}

impl<'vm> Compiler<'vm> {
    /// Lowers a `class Name [extends Super] { members }` declaration
    /// (ADR-0011, ADR-0017, U-INH) — a whole-class field collection pass over
    /// every member body, a compile-time [`crate::vm::ClassLayout`] build
    /// (own fields stacked on top of the superclass's, U-INH §3.5), the
    /// [`Bytecode::Class`] allocation/reopen opcode, then one method/getter/
    /// setter/constructor member at a time attached via [`Bytecode::Method`].
    ///
    /// Before any of that, runs the U-ANNOT-CONTRACTS/U-ANNOT-LAYOUT
    /// attribute-expansion pass ([`expand_class_attributes`]): projects the
    /// canonical `deriving Init` construction path and `@data` primary
    /// constructor, weaves `@requires`/`@ensures`/`@invariant`
    /// guards (mode-gated per [`CompileMode`]), and resolves
    /// `attr.unknown`/`attr.illegal_target` legality — all *before* field
    /// collection and layout build see the class's final member list.
    ///
    /// # Errors
    ///
    /// Propagates any attribute-expansion error (`attr.unknown`,
    /// `attr.illegal_target`, `attr.accessor_collision`,
    /// `contract.impure_predicate`), any error compiling a member body, an
    /// invalid reopen (adding fields or changing the superclass —
    /// ADR-0018/U13), an unknown or self-referential superclass, or a
    /// malformed rest parameter.
    pub(super) fn compile_class(&mut self, class_def: ClassDef) -> Result<(), CompilerError> {
        self.compile_class_impl(class_def, false)
    }

    /// Lowers a `ClassDef::primary_header` + optional `superclass_delegation`
    /// into backing `Field` / `Getter` / `Setter` members and a paired
    /// `InitializerDef` implementing Rule B:
    ///   Phase 1: child header defaults (emitted in initializer prologue before `super`)
    ///   Phase 2: `super(...)` call (with `*super`/`**super`/`***super`, `_`, and omitted parent defaults)
    ///   Phase 3: stored header field assignments
    ///   Phase 4: body field defaults (appended by `attributes.rs` after Phase 3)
    fn lower_class_primary_header(&mut self, class_def: &mut ClassDef, owner: &telos_modules::DeclarationId) {
        use telos_ast::ast::{
            AssignmentExpr, ClassHeaderEntrySyntax, ExpansionMode, Expr, FieldDef, FieldKind, InitializerDef, InitializerFactorySyntax, MemberBody,
            MemberSideSyntax, MethodCallExpr, PackItem, ParameterAnnotationSyntax, ParameterDef, RestMode, SetterDef, SuperclassDelegationArg,
        };
        let Some(header) = class_def.primary_header.take() else {
            return;
        };
        let delegation = class_def.superclass_delegation.take();
        let header_range = header.range;

        let make_field_assign = |field_name: String, param_name: String, range: telos_common::range::SourceRange| Statement::Expr {
            expr: Expr::Assignment(Box::new(AssignmentExpr {
                name: Box::new(Expr::Field {
                    value: field_name,
                    kind: FieldKind::Source,
                    range,
                }),
                value: Expr::Var { value: param_name, range },
                range,
            })),
            range,
        };

        // Read the already-resolved canonical `PrimaryHeader` parameter list
        // (including any forwarded parent parameters) from `lowering`.
        let resolved_params: Vec<(String, Option<String>)> = self
            .lowering()
            .and_then(|l| {
                let factory = l.constructor_initializations.iter().find_map(|(factory, product)| {
                    (factory.owner == *owner && product.origin == telos_semantic::signature::ConstructorOrigin::PrimaryHeader).then_some(factory)
                })?;
                let sig = l.callable_signatures.get(factory)?;
                Some(
                    sig.parameters
                        .iter()
                        .map(|p| (p.local_name.to_string(), p.external_label.as_ref().map(|l| l.to_string())))
                        .collect::<Vec<_>>(),
                )
            })
            .unwrap_or_default();

        // Count how many non-forwarded own entries precede/follow `SuperForward`
        // so we can slice out only the forwarded parameters from `resolved_params`.
        let mut own_before = 0usize;
        let mut own_after = 0usize;
        let mut seen_forward = false;
        for entry in &header.entries {
            match entry {
                ClassHeaderEntrySyntax::SuperForward { .. } => seen_forward = true,
                ClassHeaderEntrySyntax::ShapeExpansion { .. } => {}
                _ => {
                    if seen_forward {
                        own_after += 1;
                    } else {
                        own_before += 1;
                    }
                }
            }
        }
        let forwarded_params: Vec<(String, Option<String>)> = if seen_forward && resolved_params.len() >= own_before + own_after {
            resolved_params[own_before..resolved_params.len() - own_after].to_vec()
        } else {
            Vec::new()
        };

        let mut synthesized_members: Vec<ClassMember> = Vec::new();
        let mut init_params: Vec<ParameterDef> = Vec::new();
        let mut super_forward_locals: Vec<(ExpansionMode, Vec<(String, Option<String>)>)> = Vec::new();
        let mut field_assignments: Vec<Statement> = Vec::new();
        let mut child_header_defaults: Vec<(String, Expr)> = Vec::new();

        for entry in header.entries {
            match entry {
                ClassHeaderEntrySyntax::SuperForward { mode, range } => {
                    let mut locals = Vec::new();
                    for (parent_local, parent_label) in forwarded_params.iter() {
                        let param_name = parent_local.clone();
                        init_params.push(ParameterDef {
                            attributes: Vec::new(),
                            name: param_name.clone(),
                            name_range: Some(range),
                            label: parent_label.clone(),
                            label_range: parent_label.as_ref().map(|_| range),
                            rest_mode: RestMode::None,
                            annotation: None,
                            range,
                        });
                        locals.push((param_name, parent_label.clone()));
                    }
                    super_forward_locals.push((mode, locals));
                }
                ClassHeaderEntrySyntax::RawField {
                    is_mut,
                    is_positional,
                    name,
                    name_range,
                    ty,
                    default,
                    attributes,
                    range,
                } => {
                    synthesized_members.push(ClassMember::Field(FieldDef {
                        name: name.clone(),
                        name_range,
                        mutable: is_mut,
                        side: MemberSideSyntax::Instance,
                        class_side_range: None,
                        visibility: telos_ast::ast::Visibility::Private,
                        visibility_range: None,
                        implementation: telos_common::modifier::ImplementationKind::Telos,
                        implementation_range: None,
                        annotation: Some(ty.clone()),
                        default: None,
                        attributes,
                        range,
                    }));
                    let param_name = name.clone();
                    let clean = name.trim_start_matches('_');
                    let label = (!is_positional).then(|| if clean.is_empty() { name.clone() } else { clean.to_string() });
                    init_params.push(ParameterDef {
                        attributes: Vec::new(),
                        name: param_name.clone(),
                        name_range: Some(name_range),
                        label,
                        label_range: (!is_positional).then_some(name_range),
                        rest_mode: RestMode::None,
                        annotation: Some(ParameterAnnotationSyntax::Type(ty)),
                        range,
                    });
                    if let Some(default_expr) = default {
                        child_header_defaults.push((param_name.clone(), default_expr));
                    }
                    field_assignments.push(make_field_assign(name, param_name, range));
                }
                ClassHeaderEntrySyntax::StoredProperty {
                    visibility,
                    is_mut,
                    is_positional,
                    name,
                    name_range,
                    via_backing,
                    ty,
                    default,
                    attributes,
                    range,
                } => {
                    let backing_name = match &via_backing {
                        Some((b, _)) if b != "_" => b.clone(),
                        _ => format!("_{name}"),
                    };
                    let body_declares_backing = class_def.members.iter().any(|m| matches!(m, ClassMember::Field(f) if f.name == backing_name));
                    if !body_declares_backing {
                        synthesized_members.push(ClassMember::Field(FieldDef {
                            name: backing_name.clone(),
                            name_range,
                            mutable: is_mut,
                            side: MemberSideSyntax::Instance,
                            class_side_range: None,
                            visibility: telos_ast::ast::Visibility::Private,
                            visibility_range: None,
                            implementation: telos_common::modifier::ImplementationKind::Telos,
                            implementation_range: None,
                            annotation: Some(ty.clone()),
                            default: None,
                            attributes: Vec::new(),
                            range,
                        }));
                    }
                    synthesized_members.push(ClassMember::Getter(telos_ast::ast::GetterDef {
                        name: name.clone(),
                        generic_parameters: Vec::new(),
                        visibility,
                        visibility_range: None,
                        implementation: telos_common::modifier::ImplementationKind::Telos,
                        implementation_range: None,
                        is_const: false,
                        const_range: None,
                        is_primitive: false,
                        is_final: true,
                        final_range: None,
                        is_intrinsic: false,
                        intrinsic_range: None,
                        return_annotation: Some(ty.clone()),
                        where_clause: None,
                        body: MemberBody::Block(vec![Statement::Expr {
                            expr: Expr::Field {
                                value: backing_name.clone(),
                                kind: FieldKind::Source,
                                range: name_range,
                            },
                            range,
                        }]),
                        side: MemberSideSyntax::Instance,
                        class_side_range: None,
                        attributes: attributes.clone(),
                        range,
                        name_range,
                    }));
                    if is_mut {
                        synthesized_members.push(ClassMember::Setter(SetterDef {
                            name: name.clone(),
                            generic_parameters: Vec::new(),
                            param: ParameterDef {
                                attributes: Vec::new(),
                                name: "value".to_string(),
                                name_range: Some(name_range),
                                label: None,
                                label_range: None,
                                rest_mode: RestMode::None,
                                annotation: Some(ParameterAnnotationSyntax::Type(ty.clone())),
                                range,
                            },
                            visibility,
                            visibility_range: None,
                            implementation: telos_common::modifier::ImplementationKind::Telos,
                            implementation_range: None,
                            is_const: false,
                            const_range: None,
                            is_primitive: false,
                            is_final: true,
                            final_range: None,
                            is_intrinsic: false,
                            intrinsic_range: None,
                            return_annotation: None,
                            where_clause: None,
                            body: MemberBody::Block(vec![make_field_assign(backing_name.clone(), "value".to_string(), range)]),
                            side: MemberSideSyntax::Instance,
                            class_side_range: None,
                            attributes: Vec::new(),
                            range,
                            name_range,
                        }));
                    }
                    let label = (!is_positional).then(|| name.clone());
                    init_params.push(ParameterDef {
                        attributes: Vec::new(),
                        name: name.clone(),
                        name_range: Some(name_range),
                        label,
                        label_range: (!is_positional).then_some(name_range),
                        rest_mode: RestMode::None,
                        annotation: Some(ParameterAnnotationSyntax::Type(ty)),
                        range,
                    });
                    if let Some(default_expr) = default {
                        child_header_defaults.push((name.clone(), default_expr));
                    }
                    field_assignments.push(make_field_assign(backing_name, name, range));
                }
                ClassHeaderEntrySyntax::LetParam {
                    is_positional,
                    name,
                    name_range,
                    ty,
                    default,
                    range,
                    ..
                } => {
                    let label = (!is_positional).then(|| name.clone());
                    init_params.push(ParameterDef {
                        attributes: Vec::new(),
                        name: name.clone(),
                        name_range: Some(name_range),
                        label,
                        label_range: (!is_positional).then_some(name_range),
                        rest_mode: RestMode::None,
                        annotation: Some(ParameterAnnotationSyntax::Type(ty)),
                        range,
                    });
                    if let Some(default_expr) = default {
                        child_header_defaults.push((name, default_expr));
                    }
                }
                ClassHeaderEntrySyntax::ShapeExpansion { .. } => {}
            }
        }

        if !child_header_defaults.is_empty() {
            self.pending_primary_header_defaults.insert(header_range, child_header_defaults);
        }

        let mut init_body: Vec<Statement> = Vec::new();
        if let Some(del) = delegation {
            // When delegating to a direct parent's primary constructor
            // (`is Parent(...)`), build a canonical `SuperDelegationPlan` so
            // forwarded params, explicit `_`, omitted defaulted parent params,
            // and reordered labeled args all target the parent's single
            // canonical `init call(...)` selector cleanly.
            let parent_primary_info = if del.named_initializer.is_none() {
                self.lowering().and_then(|l| {
                    let parent = l.class_superclasses.get(owner)?;
                    let product = l.constructor_initializations.iter().find_map(|(_, product)| {
                        (product.factory.owner == *parent
                            && matches!(
                                product.origin,
                                telos_semantic::signature::ConstructorOrigin::PrimaryHeader | telos_semantic::signature::ConstructorOrigin::DerivedFields
                            ))
                        .then_some(product)
                    })?;
                    let init_sig = l.callable_signatures.get(&product.initializer)?;
                    let params: Vec<Option<String>> = init_sig.parameters.iter().map(|p| p.external_label.as_ref().map(|s| s.to_string())).collect();
                    Some((product.initializer.selector.encode(), params))
                })
            } else {
                None
            };

            if let Some((parent_init_selector, parent_param_labels)) = parent_primary_info {
                let mut slots: Vec<Option<(usize, Expr)>> = vec![None; parent_param_labels.len()];
                let pos_indices: Vec<usize> = parent_param_labels.iter().enumerate().filter(|(_, l)| l.is_none()).map(|(i, _)| i).collect();
                let mut next_pos = 0usize;
                let mut source_order = 0usize;

                for arg in del.arguments {
                    match arg {
                        SuperclassDelegationArg::SuperForward { mode, range } => {
                            if let Some((_, locals)) = super_forward_locals.iter().find(|(m, _)| *m == mode) {
                                for (local, label) in locals {
                                    let expr = Expr::Var { value: local.clone(), range };
                                    if let Some(label_text) = label {
                                        if let Some(slot_idx) = parent_param_labels.iter().position(|l| l.as_deref() == Some(label_text.as_str())) {
                                            slots[slot_idx] = Some((source_order, expr));
                                            source_order += 1;
                                        }
                                    } else if let Some(&slot_idx) = pos_indices.get(next_pos) {
                                        slots[slot_idx] = Some((source_order, expr));
                                        source_order += 1;
                                        next_pos += 1;
                                    }
                                }
                            }
                        }
                        SuperclassDelegationArg::ExplicitDefault(_) => {
                            // Leave `slots[pos_indices[next_pos]] = None` -> emits `Bytecode::Nil`.
                            next_pos += 1;
                        }
                        SuperclassDelegationArg::Argument(item) => match item {
                            PackItem::Positional { expr, .. } => {
                                let is_default = matches!(&expr, Expr::Var { value, .. } if value == "_");
                                if !is_default && let Some(&slot_idx) = pos_indices.get(next_pos) {
                                    slots[slot_idx] = Some((source_order, expr));
                                    source_order += 1;
                                }
                                next_pos += 1;
                            }
                            PackItem::Labeled { label, value, .. } => {
                                let is_default = matches!(&value, Expr::Var { value: v, .. } if v == "_");
                                if !is_default
                                    && let telos_ast::ast::PackLabel::Static { text, .. } = label
                                    && let Some(slot_idx) = parent_param_labels.iter().position(|l| l.as_deref() == Some(text.as_str()))
                                {
                                    slots[slot_idx] = Some((source_order, value));
                                    source_order += 1;
                                }
                            }
                            PackItem::Expand { .. } => {}
                        },
                    }
                }

                self.pending_super_delegations
                    .insert(del.range, super::SuperDelegationPlan { parent_init_selector, slots });
                let super_call = Expr::MethodCall(Box::new(MethodCallExpr {
                    object: Expr::SuperVar { range: del.range },
                    method: "init call".to_string(),
                    method_range: None,
                    args: Vec::new(),
                    type_arguments: None,
                    invocation_authority: Default::default(),
                    range: del.range,
                }));
                init_body.push(Statement::Expr {
                    expr: super_call,
                    range: del.range,
                });
            } else {
                let mut super_args: Vec<PackItem> = Vec::new();
                for arg in del.arguments {
                    match arg {
                        SuperclassDelegationArg::SuperForward { mode, range } => {
                            if let Some((_, locals)) = super_forward_locals.iter().find(|(m, _)| *m == mode) {
                                for (local, label) in locals {
                                    let value = Expr::Var { value: local.clone(), range };
                                    if let Some(label_text) = label {
                                        super_args.push(PackItem::Labeled {
                                            label: telos_ast::ast::PackLabel::Static {
                                                text: label_text.clone(),
                                                range,
                                            },
                                            value,
                                            range,
                                        });
                                    } else {
                                        super_args.push(PackItem::Positional { expr: value, range });
                                    }
                                }
                            }
                        }
                        SuperclassDelegationArg::Argument(item) => super_args.push(item),
                        SuperclassDelegationArg::ExplicitDefault(_) => {}
                    }
                }
                let method = del
                    .named_initializer
                    .as_ref()
                    .map(|(n, _)| format!("init {n}"))
                    .unwrap_or_else(|| "init call".to_string());
                let super_call = Expr::MethodCall(Box::new(MethodCallExpr {
                    object: Expr::SuperVar { range: del.range },
                    method,
                    method_range: del.named_initializer.as_ref().map(|(_, r)| *r),
                    args: super_args,
                    type_arguments: None,
                    invocation_authority: Default::default(),
                    range: del.range,
                }));
                init_body.push(Statement::Expr {
                    expr: super_call,
                    range: del.range,
                });
            }
        }
        init_body.extend(field_assignments);

        synthesized_members.push(ClassMember::Initializer(InitializerDef {
            init_range: header_range,
            factory: InitializerFactorySyntax::Primary { self_range: header_range },
            generic_parameters: Vec::new(),
            params: init_params,
            where_clause: None,
            visibility: header.constructor_visibility,
            visibility_range: header.constructor_visibility_range,
            implementation: telos_common::modifier::ImplementationKind::Telos,
            implementation_range: None,
            body: MemberBody::Block(init_body),
            attributes: Vec::new(),
            range: header_range,
        }));

        let existing = std::mem::take(&mut class_def.members);
        synthesized_members.extend(existing);
        class_def.members = synthesized_members;
    }

    fn compile_class_impl(&mut self, mut class_def: ClassDef, _allow_synthetic_internal: bool) -> Result<(), CompilerError> {
        let semantic_owner_early = telos_modules::DeclarationId::new(self.vm.heap.module(self.module).id.clone(), class_def.name.clone().into());
        if class_def.primary_header.is_some() {
            self.lower_class_primary_header(&mut class_def, &semantic_owner_early);
        }
        let strip_metadata = match self.vm.compile_mode {
            CompileMode::Debug => false,
            CompileMode::Release => self.vm.strip_contract_metadata,
            CompileMode::Unchecked => true,
        };
        let is_privileged = self.compiling_privileged_universe();
        if class_def.is_primitive {
            if class_def.implementation != telos_common::modifier::ImplementationKind::Native {
                return Err(CompilerError::Message(
                    "primitive.requires_native: primitive classes must also be native".to_string(),
                ));
            }
            if !is_privileged {
                return Err(CompilerError::Message(
                    "primitive.universe_only: primitive declarations are permitted only in the canonical Universe project".to_string(),
                ));
            }
        }
        // Reject source constructor rest before attribute expansion. The
        // constructor expander lowers the marker into paired factory/init
        // methods, where erasing it would otherwise occur before the
        // post-expansion defensive pass below can observe it.
        for member in &class_def.members {
            validate_rest_usage(member)?;
            let primitive_member = match member {
                ClassMember::Method(method) => Some((method.is_primitive, method.implementation)),
                ClassMember::Getter(getter) => Some((getter.is_primitive, getter.implementation)),
                ClassMember::Setter(setter) => Some((setter.is_primitive, setter.implementation)),
                ClassMember::Index(index) => Some((index.is_primitive, index.implementation)),
                _ => None,
            };
            if let Some((true, implementation)) = primitive_member {
                if implementation != telos_common::modifier::ImplementationKind::Native {
                    return Err(CompilerError::Message(
                        "primitive.requires_native: primitive callables must also be native".to_string(),
                    ));
                }
                if !is_privileged {
                    return Err(CompilerError::Message(
                        "primitive.universe_only: primitive declarations are permitted only in the canonical Universe project".to_string(),
                    ));
                }
            }
        }
        let semantic_owner = telos_modules::DeclarationId::new(self.vm.heap.module(self.module).id.clone(), class_def.name.clone().into());
        let is_attribute_class = self.lowering().is_some_and(|lowering| lowering.attribute_classes.contains(&semantic_owner));
        let runtime_attributes = self.lowering().map(|lowering| lowering.runtime_attributes.clone()).unwrap_or_default();
        let (constructor_initializations, callable_signatures, constructor_super_initializers, constructor_module, stored_property_products) =
            self.lowering().map_or((None, None, None, None, None), |lowering| {
                (
                    Some(lowering.constructor_initializations.clone()),
                    Some(lowering.callable_signatures.clone()),
                    Some(lowering.constructor_super_initializers.clone()),
                    Some(lowering.module.clone()),
                    lowering
                        .stored_properties
                        .get(&telos_semantic::identity::DeclarationId::new(
                            lowering.module.clone(),
                            class_def.name.clone().into(),
                        ))
                        .cloned(),
                )
            });
        let constructor_owner = constructor_module.map(|module| telos_semantic::identity::DeclarationId::new(module, class_def.name.clone().into()));
        let allow_repl_unlowered_initializer = self.unit_kind == UnitKind::Repl && self.lowering().is_none();
        let mut ctx = ExpandCtx {
            interner: &mut self.vm.interner,
            compile_mode: self.vm.compile_mode,
            strip_metadata,
            runtime_attributes: &runtime_attributes,
            privileged_universe: is_privileged,
            constructor_initializations: constructor_initializations.as_deref(),
            callable_signatures: callable_signatures.as_deref(),
            constructor_owner,
            constructor_super_initializers: constructor_super_initializers.as_ref(),
            stored_properties: stored_property_products.as_deref(),
            allow_repl_unlowered_initializer,
            constructor_products_by_range: Default::default(),
        };
        let registry = AttributeRegistry::new();
        let (mut class_def, mut constructor_projections) = expand_class_attributes(class_def, &mut ctx, &registry, is_attribute_class)?;
        if let (Some(products), Some(signatures)) = (stored_property_products.as_deref(), callable_signatures.as_deref()) {
            let accessors = stored_property_accessors(&class_def, products, signatures)?;
            class_def.members.extend(accessors);
        }
        drop(ctx);
        // Native source members are declaration anchors for the descriptor
        // installer, not bytecode bodies. Their implementation kind is the
        // canonical authority; do not require a legacy native attribute
        // before removing them from this source compilation unit.
        class_def.members.retain(|member| match member {
            ClassMember::Method(method) => method.implementation != ImplementationKind::Native,
            ClassMember::Initializer(initializer) => initializer.implementation != ImplementationKind::Native,
            ClassMember::Getter(getter) => getter.implementation != ImplementationKind::Native,
            ClassMember::Setter(setter) => setter.implementation != ImplementationKind::Native,
            ClassMember::Index(index) => index.implementation != ImplementationKind::Native,
            ClassMember::TypeMember(_) => false,
            ClassMember::Field(_) | ClassMember::StoredProperty(_) | ClassMember::Delegation(_) => true,
        });
        for projection in &mut constructor_projections {
            projection.factory_member = class_def
                .members
                .iter()
                .position(|member| matches!(member, ClassMember::Method(method) if method.range == projection.range && method.side == telos_ast::ast::MemberSideSyntax::Class && simple_method_selector(method) == projection.factory.selector.encode()))
                .ok_or_else(|| CompilerError::Message(format!("constructor.semantic_projection_missing: factory `{}`", projection.factory.selector.encode())))?;
            projection.initializer_member = class_def
                .members
                .iter()
                .position(|member| matches!(member, ClassMember::Method(method) if method.range == projection.range && method.side == telos_ast::ast::MemberSideSyntax::Instance && simple_method_selector(method) == projection.initializer.selector.encode()))
                .ok_or_else(|| {
                    CompilerError::Message(format!(
                        "constructor.semantic_projection_missing: initializer `{}`",
                        projection.initializer.selector.encode()
                    ))
                })?;
        }
        let factory_by_member = constructor_projections
            .iter()
            .map(|projection| (projection.factory_member, projection))
            .collect::<std::collections::HashMap<_, _>>();
        let initializer_by_member = constructor_projections
            .iter()
            .map(|projection| (projection.initializer_member, projection))
            .collect::<std::collections::HashMap<_, _>>();
        // Rest-scope validation must precede duplicate-selector
        // canonicalization: otherwise constructor/index rest could be erased
        // into an ordinary key.
        for member in &class_def.members {
            validate_rest_usage(member)?;
            match member {
                ClassMember::Method(method) => validate_declaration_labels(&method.params)?,
                ClassMember::Initializer(initializer) => validate_declaration_labels(&initializer.params)?,
                ClassMember::Index(index) => validate_declaration_labels(&index.params)?,
                ClassMember::Getter(_)
                | ClassMember::Setter(_)
                | ClassMember::Delegation(_)
                | ClassMember::Field(_)
                | ClassMember::StoredProperty(_)
                | ClassMember::TypeMember(_) => {}
            }
        }
        // Retained class-level attributes (M-ATTR-ROOT): needed after
        // `DefineGlobal` below, once `class_def.members` has been moved out
        // by the member loop — captured here rather than re-read later.
        let class_level_attrs = std::mem::take(&mut class_def.attributes);
        let storage_member_attrs: Vec<(String, Vec<Attribute>)> = class_def
            .members
            .iter()
            .filter_map(|member| match member {
                ClassMember::Field(field) => Some((field.name.clone(), field.attributes.clone())),
                ClassMember::StoredProperty(property) => Some((property.name.clone(), property.attributes.clone())),
                _ => None,
            })
            .collect();

        let range = class_def.range;
        let name_sym = self.vm.interner.intern(&class_def.name);
        let target_decl = telos_modules::DeclarationId::new(self.vm.heap.module(self.module).id.clone(), class_def.name.clone().into_boxed_str());
        // Use the same canonical source-callable identity constructor as
        // semantic attribute staging. This preserves typed-route source
        // ordinals and avoids reconstructing CallableId from selector text.
        let attribute_callable_by_member = telos_semantic::checker::callable_ids_for_members(&target_decl, &class_def.members);
        let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
        let storage_fields = storage_fields_for_class(&class_def, stored_property_products.as_deref().unwrap_or_default())?;

        #[allow(unused_assignments)]
        let mut native_route_arms: Vec<NativeRouteArm> = Vec::new();
        let mut route_arm_by_member: std::collections::HashMap<usize, crate::modules::semantic_lowering::RouteArmLoweringSpec> =
            std::collections::HashMap::new();
        // Pass -1: duplicate-member scan (U-CTOR §3.2).
        // - Duplicate field declarations -> `class.duplicate_field`
        // - Same-side canonical selector collisions -> `class.duplicate_selector`
        //
        // Runs over `class_def.members` after attribute expansion and before
        // any member compiles,
        // using the member's encoded selector identity (`encode_selector`/`SignatureKind`).
        {
            #[derive(PartialEq, Eq, Hash)]
            enum MemberKey {
                Field(String),
                Selector(bool, String),
            }
            let mut seen: std::collections::HashMap<MemberKey, (String, SourceRange)> = std::collections::HashMap::new();
            let mut rest_families: std::collections::HashMap<(bool, String), (String, SourceRange)> = std::collections::HashMap::new();
            // Certified typed route arms of this class, keyed by (class side,
            // encoded selector, source-callable ordinal). Repeated selectors
            // are legal exactly when semantic analysis certified them as arms.
            let class_declaration = telos_modules::DeclarationId::new(self.vm.heap.module(self.module).id.clone(), class_def.name.clone().into());
            let route_specs = self
                .lowering()
                .map(|lowering| {
                    lowering
                        .effective_route_arms
                        .iter()
                        .filter(|((receiver, callable), _)| receiver == &class_declaration && callable.try_declaration_owner() == Some(&class_declaration))
                        .filter_map(|((_, callable), spec)| {
                            let signature = lowering.callable_signatures.get(callable)?;
                            Some((
                                (
                                    callable.side == telos_semantic::identity::DispatchSide::Class,
                                    runtime_callable_selector(signature),
                                    callable.local.0,
                                ),
                                spec.clone(),
                            ))
                        })
                        .collect::<std::collections::HashMap<_, _>>()
                })
                .unwrap_or_default();
            // Native arms have no member in this unit (they were removed
            // above) but still hold source-callable ordinals of their entry.
            native_route_arms = self.collect_native_route_arms(&class_declaration);
            let mut route_ordinals: std::collections::HashMap<(bool, String), u32> = std::collections::HashMap::new();
            for (member_index, member) in class_def.members.iter().enumerate() {
                let (key, display, member_name_range) = match member {
                    ClassMember::Field(f) => (MemberKey::Field(f.name.clone()), f.name.clone(), f.range),
                    ClassMember::StoredProperty(property) => (MemberKey::Field(property.name.clone()), property.name.clone(), property.range),
                    ClassMember::Method(m) => {
                        let projection = factory_by_member.get(&member_index).or_else(|| initializer_by_member.get(&member_index));
                        let sel = if let Some(projection) = projection {
                            if factory_by_member.contains_key(&member_index) {
                                projection.factory.selector.encode()
                            } else {
                                projection.initializer.selector.encode()
                            }
                        } else if m.params.iter().any(telos_ast::ast::ParameterDef::is_rest) {
                            rest_selector(&m.name, &m.params)
                        } else {
                            let kind = SignatureKind::Method(checked_send_arity("method declaration", m.params.len(), m.range)?);
                            let labels: Vec<Option<String>> = m.params.iter().map(|p| p.label.clone()).collect();
                            encode_selector(&m.name, &labels, kind)
                        };
                        (
                            MemberKey::Selector(m.side == telos_ast::ast::MemberSideSyntax::Class, sel.clone()),
                            sel,
                            m.name_range,
                        )
                    }
                    ClassMember::Getter(g) => {
                        let sel = encode_selector(&g.name, &[], SignatureKind::Getter);
                        (
                            MemberKey::Selector(g.side == telos_ast::ast::MemberSideSyntax::Class, sel.clone()),
                            sel,
                            g.name_range,
                        )
                    }
                    ClassMember::Setter(s) => {
                        let sel = encode_selector(&s.name, &[], SignatureKind::Setter);
                        (
                            MemberKey::Selector(s.side == telos_ast::ast::MemberSideSyntax::Class, sel.clone()),
                            sel,
                            s.name_range,
                        )
                    }
                    ClassMember::Index(idx) => {
                        let labels: Vec<Option<String>> = idx.params.iter().map(|p| p.label.clone()).collect();
                        let arity = checked_send_arity("subscript declaration", idx.params.len(), idx.range)?;
                        let kind = match &idx.accessor {
                            IndexAccessor::Get => SignatureKind::SubscriptGet(arity),
                            IndexAccessor::Set { .. } => SignatureKind::SubscriptSet(arity),
                        };
                        let sel = encode_selector("", &labels, kind);
                        (MemberKey::Selector(false, sel.clone()), sel, idx.name_range)
                    }
                    ClassMember::Initializer(initializer) => {
                        let name = match &initializer.factory {
                            telos_ast::ast::InitializerFactorySyntax::Primary { .. } => "call",
                            telos_ast::ast::InitializerFactorySyntax::Named { name, .. } => name,
                        };
                        let labels: Vec<Option<String>> = initializer.params.iter().map(|parameter| parameter.label.clone()).collect();
                        let selector = encode_selector(
                            name,
                            &labels,
                            SignatureKind::Method(checked_send_arity("initializer declaration", initializer.params.len(), initializer.range)?),
                        );
                        (MemberKey::Selector(true, selector.clone()), selector, initializer.factory.name_range())
                    }
                    ClassMember::Delegation(_) => continue,
                    ClassMember::TypeMember(_) => continue,
                };
                let route_side = match member {
                    ClassMember::Method(m) if !initializer_by_member.contains_key(&member_index) => Some(m.side == telos_ast::ast::MemberSideSyntax::Class),
                    ClassMember::Getter(g) => Some(g.side == telos_ast::ast::MemberSideSyntax::Class),
                    ClassMember::Setter(s) => Some(s.side == telos_ast::ast::MemberSideSyntax::Class),
                    ClassMember::Index(i) => Some(i.side == telos_ast::ast::MemberSideSyntax::Class),
                    _ => None,
                };
                let mut certified_arm = false;
                if let (Some(route_side), MemberKey::Selector(_, selector)) = (route_side, &key) {
                    let ordinal = route_ordinals.entry((route_side, selector.clone())).or_insert(0);
                    while native_route_arms
                        .iter()
                        .any(|arm| arm.class_side == route_side && arm.selector == *selector && arm.local == *ordinal)
                    {
                        *ordinal += 1;
                    }
                    if let Some(spec) = route_specs.get(&(route_side, selector.clone(), *ordinal)) {
                        route_arm_by_member.insert(member_index, spec.clone());
                        certified_arm = true;
                    }
                    *ordinal += 1;
                }
                if let ClassMember::Method(method) = member
                    && method.params.iter().any(telos_ast::ast::ParameterDef::is_rest)
                    && let Some((first_selector, first_span)) =
                        rest_families.get(&(method.side == telos_ast::ast::MemberSideSyntax::Class, method.name.clone()))
                    && first_selector != &display
                {
                    let source = self.source_text();
                    let (first_line, first_col) = crate::diagnostics::line_col(&source, first_span.start);
                    return Err(CompilerError::DuplicateRestMethodFamily {
                        class: class_def.name.clone(),
                        base: method.name.clone(),
                        span: member_name_range,
                        first_span: *first_span,
                        first_line,
                        first_col,
                    });
                }
                if let ClassMember::Method(method) = member
                    && method.params.iter().any(telos_ast::ast::ParameterDef::is_rest)
                {
                    rest_families
                        .entry((method.side == telos_ast::ast::MemberSideSyntax::Class, method.name.clone()))
                        .or_insert_with(|| (display.clone(), member_name_range));
                }
                if certified_arm {
                    seen.entry(key).or_insert((display, member_name_range));
                    continue;
                }
                if let MemberKey::Selector(_, selector) = &key
                    && matches!(selector.as_str(), "===(_)" | "===")
                    && (class_def.name != "Any" || !self.compiling_privileged_universe())
                {
                    return Err(CompilerError::Message(format!("reserved semantic selector `{selector}` cannot be declared",)));
                }
                if let Some((_, first_range)) = seen.get(&key) {
                    let first_range = *first_range;
                    let source = self.source_text();
                    let (line, col) = crate::diagnostics::line_col(&source, first_range.start);
                    let err = match key {
                        MemberKey::Field(_) => CompilerError::DuplicateField(class_def.name.clone(), display, member_name_range, first_range, line, col),
                        MemberKey::Selector(_, _) => {
                            CompilerError::DuplicateSelector(class_def.name.clone(), display, member_name_range, first_range, line, col)
                        }
                    };
                    return Err(err);
                }
                seen.insert(key, (display, member_name_range));
            }
        }

        // Stored fields come only from declarations, in declaration order.
        // Assignments consume these slots and never create layout authority.
        let own_instance_fields: Vec<Symbol> = storage_fields
            .iter()
            .filter(|field| field.side == telos_ast::ast::MemberSideSyntax::Instance)
            .map(|field| self.vm.interner.intern(&field.name))
            .collect();
        let own_static_fields: Vec<Symbol> = storage_fields
            .iter()
            .filter(|field| field.side == telos_ast::ast::MemberSideSyntax::Class)
            .map(|field| self.vm.interner.intern(&field.name))
            .collect();
        let immutable_instance_field_names: std::collections::HashSet<Symbol> = storage_fields
            .iter()
            .filter(|field| !field.mutable && field.side == telos_ast::ast::MemberSideSyntax::Instance)
            .map(|field| self.vm.interner.intern(&field.name))
            .collect();
        let immutable_static_field_names: std::collections::HashSet<Symbol> = storage_fields
            .iter()
            .filter(|field| !field.mutable && field.side == telos_ast::ast::MemberSideSyntax::Class)
            .map(|field| self.vm.interner.intern(&field.name))
            .collect();

        // 1b. Classes are closed (PDR-0001, U-CLASSCLOSE §2.1/§4). A
        // class is defined exactly once, by exactly one module; there is no
        // reopening. "The class being declared" is looked up by an
        // own-module-only key — **no Universe-module fallback** — per
        // U-CLASSNS §4.1's ruling for this site: falling back here would
        // let a non-Universe module's `class List {}` silently resolve onto the
        // kernel `List`'s `ClassId` (the exact hazard that ruling names).
        let name_key = self.class_key(name_sym);
        let is_universe_module = self.vm.is_privileged_universe_module(self.module);

        // Reserved kernel names (ruling 3): exactly `VM::kernel_class_names`
        // — the primitives `add_class!` binds (`Object`, `List`, `Number`,
        // `Error`, …), not every Universe source itself goes on to declare.
        // A library class like `ArgumentError` (`extends Error {}` in
        // `.telos`) is module-scoped like any other (ruling 1) and carries no
        // literal-bound `ClassId`, so redeclaring or subclassing *that* name
        // from a non-Universe module is not the trap this ruling guards
        // against — only the primitives are. Bootstrap-owned universe source
        // is privileged alongside the Universe package for these declarations.
        if !is_privileged && self.vm.kernel_class_names.contains(&name_sym) {
            return Err(CompilerError::ClassReservedName(class_def.name.clone(), class_def.name_range));
        }

        let classes_hit = self.vm.classes.contains_key(&name_key);
        let field_layouts_hit = self.vm.field_layouts.contains_key(&name_key);
        // `field_layouts` alone is the redefinition signal — NOT
        // `classes_hit && field_layouts_hit`. `field_layouts` is written at
        // COMPILE time (synchronously, right below); `classes` is written at
        // RUNTIME, when `Bytecode::Class`/`Bytecode::Constant` actually
        // executes (`create_class`). A same-unit duplicate (`class Point {}`
        // twice in one file) compiles both blocks into *one* closure before
        // either ever runs, so at the second block's compile time
        // `field_layouts_hit` is already `true` but `classes_hit` is still
        // `false` — requiring both would silently let same-unit duplicates
        // through, which is precisely the bug this check exists to catch.
        if self.unit_kind != UnitKind::Repl && field_layouts_hit {
            // Exempt for a REPL cell (PDR-0001 ruling 6): a later
            // cell's `class Foo {}` shadows rather than reopens — it binds
            // a brand-new class and the global rebinds to it; an instance
            // made under the old definition keeps pointing at the old
            // `ClassId` (nothing migrates), and the old class simply
            // becomes unreachable by name. That is the allocate-fresh path
            // below, unconditionally, for a REPL unit — `classes_hit`
            // itself already special-cases REPL out of the stub-completion
            // fork just past this block.
            let first_range = self.vm.field_layouts[&name_key].declared_at;
            let source = self.source_text();
            let (line, col) = crate::diagnostics::line_col(&source, first_range.start);
            return Err(CompilerError::ClassAlreadyDefined(
                class_def.name.clone(),
                class_def.name_range,
                first_range,
                line,
                col,
            ));
        }
        // `classes_hit && !field_layouts_hit` is stub completion — reachable
        // only in the core module (`add_class!`/the `None` row both key to
        // the core module handle; any `.telos` declaration writes both tables
        // together) outside of a REPL cell. Assert it explicitly: an
        // assertion that can never fire is the cheapest documentation of the
        // invariant ruling 4 asks for.
        debug_assert!(
            !classes_hit || field_layouts_hit || is_universe_module,
            "stub completion reachable only in the Universe package"
        );

        // A class name colliding with an `import … as Name` already bound
        // in this compilation unit is also `class.already_defined`
        // (PDR-0002 ruling 8) — the reverse ordering (`class` then
        // `import`) is caught by `declare_global`'s own `binding.redeclared`
        // once this class registers below, so no work is needed there.
        if let Some(&import_range) = self.import_bindings.get(&name_sym) {
            let source = self.source_text();
            let (line, col) = crate::diagnostics::line_col(&source, import_range.start);
            return Err(CompilerError::ClassAlreadyDefined(
                class_def.name.clone(),
                class_def.name_range,
                import_range,
                line,
                col,
            ));
        }

        // Register in `global_bindings` (PDR-0002 ruling 8) — insertion
        // only, never through `declare_global` (see that field's own doc):
        // this class's own checks above are already this unit's sole source
        // of `class.already_defined`, so a later `import … as` Name` of the
        // same name is left to `declare_global`'s ordinary
        // `binding.redeclared` path, unmodified.
        self.global_bindings.insert(name_sym, false);

        // 2. Build the ClassLayout and store it in VM.
        //
        // A subclass's own fields stack on top of the superclass's fields
        // (ADR-0011, U-INH §3.5): own instance/static slots begin at the
        // superclass's field count, so inherited slots keep their offsets
        // and are never aliased. `field_layouts_hit` is `false` here
        // unconditionally — §1b above already rejected the one case where it
        // could be `true` (a real redefinition) — so the superclass's counts
        // always come fresh: either from a Rust-installed stub already in
        // `vm.classes` under this exact own-module key (`classes_hit`, the
        // core-module stub-completion case, §1b's core gate), from the
        // `extends` clause (looked up in the accumulating
        // `field_layouts`/`classes` metadata, since a *user* superclass has
        // not been created at runtime yet), or the implicit `Object` root.
        let layout = {
            let (mut immutable_instance_slots, mut immutable_static_slots) = if self.unit_kind != UnitKind::Repl && classes_hit {
                let existing_class = self.vm.classes[&name_key];
                match self.vm.heap.class(existing_class).superclass {
                    Some(superclass) => {
                        let parent = self.vm.heap.class(superclass);
                        (parent.immutable_instance_slots.clone(), parent.immutable_static_slots.clone())
                    }
                    None => (std::collections::HashSet::new(), std::collections::HashSet::new()),
                }
            } else if let Some(superclass_ref) = class_def.superclass_ref() {
                self.resolve_superclass_ref(superclass_ref)
                    .and_then(|key| {
                        self.vm
                            .field_layouts
                            .get(&key)
                            .map(|layout| (layout.immutable_instance_slots.clone(), layout.immutable_static_slots.clone()))
                            .or_else(|| {
                                self.vm.classes.get(&key).map(|class_id| {
                                    let parent = self.vm.heap.class(*class_id);
                                    (parent.immutable_instance_slots.clone(), parent.immutable_static_slots.clone())
                                })
                            })
                    })
                    .unwrap_or_default()
            } else {
                let object_class = self.vm.universe.classes.object_class;
                let object = self.vm.heap.class(object_class);
                (object.immutable_instance_slots.clone(), object.immutable_static_slots.clone())
            };
            let (sc_field_count, sc_meta_field_count) = if self.unit_kind != UnitKind::Repl && classes_hit {
                let existing_class = self.vm.classes[&name_key];
                // Stub completion: keep the Rust stub's established superclass.
                match self.vm.heap.class(existing_class).superclass {
                    Some(sc_id) => {
                        let meta = self.vm.heap.class(sc_id).class;
                        (self.vm.heap.class(sc_id).field_count, self.vm.heap.class(meta).field_count)
                    }
                    None => (0, 0),
                }
            } else if let Some(sc_ref) = class_def.superclass_ref() {
                let sc_sym = self.vm.interner.intern(sc_ref.leaf_name());
                let sc_key = self.resolve_superclass_ref(sc_ref);
                // Self-inheritance and unknown/forward superclasses are
                // rejected here (U-INH §3.2): a class cannot appear in its own
                // superclass chain (that would make method lookup
                // non-terminating), and the single top-down compile pass
                // requires the superclass to be defined earlier. A longer
                // cycle is rejected transitively — the earlier class in the
                // cycle refers forward to a not-yet-defined name.
                if sc_sym == name_sym {
                    return Err(CompilerError::Message(format!(
                        "A class cannot extend itself: `{}` names itself as its superclass.",
                        class_def.name
                    )));
                }
                // `sealed` class modifier (`attr.sealed_violation`): a direct
                // subclass of a sealed class is only legal within the same
                // module (`VM::sealed_classes`'s own doc) — checked
                // here, at the *subclass's* definition site, not the sealed
                // class's, as required by class-model.md §21.
                // Fires immediately rather than deferring to an end-of-unit
                // pass: the single-pass top-down discipline already
                // guarantees a same-module sealed superclass is recorded
                // before any of its subclasses reach this point.
                let sc_key_for_sealed = sc_key.unwrap_or(ClassKey {
                    module: self.module,
                    name: sc_sym,
                });
                if let Some(&sealed_in_module) = self.vm.sealed_classes.get(&sc_key_for_sealed) {
                    if sealed_in_module != self.module {
                        return Err(CompilerError::Message(format!(
                            "attr.sealed_violation: `{}` extends sealed class `{}`, but was not declared in the same module",
                            class_def.name,
                            sc_ref.leaf_name()
                        )));
                    }
                }
                let counts = if let Some(key) = sc_key {
                    if let Some(layout) = self.vm.field_layouts.get(&key) {
                        (layout.field_count, layout.static_field_count)
                    } else if let Some(&sc_id) = self.vm.classes.get(&key) {
                        let meta = self.vm.heap.class(sc_id).class;
                        (self.vm.heap.class(sc_id).field_count, self.vm.heap.class(meta).field_count)
                    } else {
                        let mut candidates = Vec::new();
                        for key in self.vm.field_layouts.keys().chain(self.vm.classes.keys()) {
                            candidates.push(self.vm.resolve_symbol(key.name).to_string());
                        }
                        for &sym in self.import_bindings.keys() {
                            candidates.push(self.vm.resolve_symbol(sym).to_string());
                        }
                        candidates.sort();
                        candidates.dedup();
                        let cand_refs: Vec<&str> = candidates.iter().map(|s| s.as_str()).collect();
                        let suggestion = crate::diagnostics::suggest::best_match(sc_ref.leaf_name(), cand_refs.into_iter());
                        let mut msg = format!(
                            "unknown superclass '{}': it must be a class defined before '{}'",
                            sc_ref.leaf_name(),
                            class_def.name
                        );
                        if let Some(sug) = suggestion {
                            msg.push_str(&format!("; did you mean '{}'?", sug));
                        }
                        return Err(CompilerError::Message(msg));
                    }
                } else {
                    let mut candidates = Vec::new();
                    for key in self.vm.field_layouts.keys().chain(self.vm.classes.keys()) {
                        candidates.push(self.vm.resolve_symbol(key.name).to_string());
                    }
                    for &sym in self.import_bindings.keys() {
                        candidates.push(self.vm.resolve_symbol(sym).to_string());
                    }
                    candidates.sort();
                    candidates.dedup();
                    let cand_refs: Vec<&str> = candidates.iter().map(|s| s.as_str()).collect();
                    let suggestion = crate::diagnostics::suggest::best_match(sc_ref.leaf_name(), cand_refs.into_iter());
                    let mut msg = format!(
                        "unknown superclass '{}': it must be a class defined before '{}'",
                        sc_ref.leaf_name(),
                        class_def.name
                    );
                    if let Some(sug) = suggestion {
                        msg.push_str(&format!("; did you mean '{}'?", sug));
                    }
                    return Err(CompilerError::Message(msg));
                };
                // Record the compile-time superclass edge (U-INH follow-on)
                // ONLY here — past the self-check, on a known/validated
                // superclass. The reopen branch above and the self/unknown
                // error paths deliberately do not populate `class_parents`, so
                // no self- or dangling edge can enter the map (the VM persists
                // across REPL lines, so a stale edge would otherwise make the
                // guard/alias chain-walks spin). Edges normally point only to a
                // strictly-earlier-defined class; the one residual way to form a
                // back-edge is a reopen-redefinition within a unit (`class A {}`,
                // `class B is A`, then `class A is B`), which the
                // `visited` guard in both chain-walks handles without spinning.
                let sc_key_val = sc_key.unwrap_or(ClassKey {
                    module: self.module,
                    name: sc_sym,
                });
                self.vm.class_parents.insert(name_key, sc_key_val);
                counts
            } else {
                // Implicit `Object` root.
                let object_class = self.vm.universe.classes.object_class;
                let meta = self.vm.heap.class(object_class).class;
                (self.vm.heap.class(object_class).field_count, self.vm.heap.class(meta).field_count)
            };

            let mut field_slots = IndexMap::new();
            if let Some(sc_ref) = class_def.superclass_ref() {
                if let Some(key) = self.resolve_superclass_ref(sc_ref) {
                    if let Some(sc_layout) = self.vm.field_layouts.get(&key) {
                        for (k, v) in &sc_layout.field_slots {
                            field_slots.insert(*k, *v);
                        }
                    } else if let Some(&sc_id) = self.vm.classes.get(&key) {
                        let class_obj = self.vm.heap.class(sc_id);
                        for (k, v) in &class_obj.field_slots {
                            field_slots.insert(*k, *v);
                        }
                    }
                }
            } else if is_universe_module || name_sym != self.vm.interner.intern("Object") {
                let object_class = self.vm.universe.classes.object_class;
                let class_obj = self.vm.heap.class(object_class);
                for (k, v) in &class_obj.field_slots {
                    field_slots.insert(*k, *v);
                }
            }
            for (i, f) in own_instance_fields.iter().enumerate() {
                field_slots.insert(*f, (sc_field_count as usize + i) as u16);
            }
            // Only the layout knows the inherited prefix and the physical
            // length of this class's own fields.
            let plan = self.checked_attribute_plan(&target_decl, class_def.range, true)?;
            if let Some(plan) = plan {
                use crate::compiler::attribute_plan::ChainBody;

                #[derive(Clone, Copy)]
                enum SourceChainSupport {
                    Supported { has_body: bool, can_provide: bool },
                    Unsupported(&'static str),
                }

                let support: std::collections::HashMap<_, _> = class_def
                    .members
                    .iter()
                    .enumerate()
                    .filter_map(|(index, member)| {
                        let target = attribute_callable_by_member[index].as_ref()?;
                        let support = match member {
                            ClassMember::Method(_) if initializer_by_member.contains_key(&index) => {
                                SourceChainSupport::Unsupported("initializer mediation is outside the ATTR001 P3 executable-chain surface")
                            }
                            ClassMember::Method(_) if factory_by_member.contains_key(&index) => {
                                SourceChainSupport::Unsupported("factory mediation is outside the ATTR001 P3 executable-chain surface")
                            }
                            ClassMember::Method(method) => SourceChainSupport::Supported {
                                has_body: method.body.is_executable(),
                                can_provide: method.implementation == ImplementationKind::Telos,
                            },
                            ClassMember::Getter(getter) => SourceChainSupport::Supported {
                                has_body: getter.body.is_executable(),
                                can_provide: getter.implementation == ImplementationKind::Telos,
                            },
                            ClassMember::Setter(setter) => SourceChainSupport::Supported {
                                has_body: setter.body.is_executable(),
                                can_provide: false,
                            },
                            ClassMember::Index(accessor) => SourceChainSupport::Supported {
                                has_body: accessor.body.is_executable(),
                                can_provide: false,
                            },
                            _ => SourceChainSupport::Unsupported("member kind has no ATTR001 P3 executable-chain lowering"),
                        };
                        Some((target, support))
                    })
                    .collect();

                if let Some((target, reason)) = plan.chains().find_map(|(target, chain)| {
                    let reason = match support.get(target).copied() {
                        None => Some("callable has no source member installation site in this declaration"),
                        Some(SourceChainSupport::Unsupported(reason)) => Some(reason),
                        Some(SourceChainSupport::Supported { has_body, .. }) if matches!(&chain.body, ChainBody::Declared) && !has_body => {
                            Some("declared executable chain has no source body to resume")
                        }
                        Some(SourceChainSupport::Supported { has_body, .. }) if matches!(&chain.body, ChainBody::Provided { .. }) && has_body => {
                            Some("provider chain cannot replace an already executable body")
                        }
                        Some(SourceChainSupport::Supported {
                            has_body: false,
                            can_provide: false,
                        }) if matches!(&chain.body, ChainBody::Provided { .. }) => Some("provider lowering is not available for this member shape"),
                        Some(SourceChainSupport::Supported { .. }) => None,
                    };
                    reason.map(|reason| (target, reason))
                }) {
                    return Err(CompilerError::AttributePlanConflict {
                        code: "attribute.executable-target-unsupported",
                        message: format!("executable attribute chain for {} cannot be installed: {reason}", target.selector.encode()),
                        range: class_def.range,
                    });
                }
            }
            let own_field_count = u16::try_from(own_instance_fields.len()).map_err(|_| CompilerError::AttributeHiddenLayoutOverflow(class_def.range))?;
            let mut field_count = sc_field_count
                .checked_add(own_field_count)
                .ok_or(CompilerError::AttributeHiddenLayoutOverflow(class_def.range))?;
            let mut hidden_attribute_slots = std::collections::BTreeMap::new();
            for slot in plan.into_iter().flat_map(|plan| plan.hidden_slots()) {
                hidden_attribute_slots.insert((slot.application.id.clone(), slot.key.clone()), field_count);
                field_count = field_count
                    .checked_add(1)
                    .ok_or(CompilerError::AttributeHiddenLayoutOverflow(class_def.range))?;
            }
            for name in &immutable_instance_field_names {
                if let Some(slot) = field_slots.get(name) {
                    immutable_instance_slots.insert(*slot);
                }
            }

            let mut static_field_slots = IndexMap::new();
            for (i, f) in own_static_fields.iter().enumerate() {
                static_field_slots.insert(*f, (sc_meta_field_count as usize + i) as u16);
            }
            let static_field_count = sc_meta_field_count + own_static_fields.len() as u16;
            for name in &immutable_static_field_names {
                if let Some(slot) = static_field_slots.get(name) {
                    immutable_static_slots.insert(*slot);
                }
            }
            let mut abstract_members = class_def
                .superclass_ref()
                .and_then(|superclass| self.resolve_superclass_ref(superclass))
                .and_then(|key| self.vm.field_layouts.get(&key))
                .map(|layout| layout.abstract_members.clone())
                .unwrap_or_default();
            for member in &class_def.members {
                let Some(key) = abstract_member_key(member, &mut self.vm.interner)? else {
                    continue;
                };
                let is_abstract_member = match member {
                    ClassMember::Method(method) => {
                        method.implementation == ImplementationKind::Telos && matches!(method.body, telos_ast::ast::MemberBody::Declaration)
                    }
                    ClassMember::Getter(getter) => {
                        getter.implementation == ImplementationKind::Telos && matches!(getter.body, telos_ast::ast::MemberBody::Declaration)
                    }
                    ClassMember::Setter(setter) => {
                        setter.implementation == ImplementationKind::Telos && matches!(setter.body, telos_ast::ast::MemberBody::Declaration)
                    }
                    ClassMember::Index(index) => {
                        index.implementation == ImplementationKind::Telos && matches!(index.body, telos_ast::ast::MemberBody::Declaration)
                    }
                    _ => false,
                };
                if is_abstract_member {
                    abstract_members.insert(key);
                } else {
                    abstract_members.remove(&key);
                }
            }
            // The snapshot's class-instantiation product is the authority; the
            // local member scan above is only the fallback for units analyzed
            // without a product (the artifact validator rejects disagreement).
            let is_abstract = self
                .lowering()
                .and_then(|lowering| lowering.abstract_classes.get(&target_decl).copied())
                .unwrap_or(class_def.is_abstract || !abstract_members.is_empty());

            crate::vm::ClassLayout {
                name: name_sym,
                field_slots,
                hidden_attribute_slots,
                field_count,
                static_field_slots,
                static_field_count,
                immutable_instance_fields: immutable_instance_field_names,
                immutable_static_fields: immutable_static_field_names,
                immutable_instance_slots,
                immutable_static_slots,
                abstract_members,
                is_base: class_def.is_base,
                is_abstract,
                declared_at: class_def.range,
            }
        };
        self.vm.field_layouts.insert(name_key, layout);

        self.current_class = Some(name_key);

        if self.unit_kind != UnitKind::Repl && classes_hit {
            // Stub completion (§5.1's core gate — `classes_hit` without a
            // `field_layouts` hit is unreachable outside the Universe package,
            // asserted above): the compiler already knows this is not an
            // allocate-fresh, so it emits `Constant` rather than `Class`,
            // and the runtime's `Bytecode::Class` arm never needs to probe
            // `vm.classes` by name at all (§5.2 deletes that probe).
            let existing_class = self.vm.classes[&name_key];
            // Primordial classes are allocated before their source declarations
            // are compiled. Publish the authored `base` policy on those existing
            // runtime objects as well as in the field layout. Otherwise a later
            // Universe sibling subclass can fail the superclass gate even though
            // its source superclass was explicitly declared `base`.
            if class_def.is_base {
                let metaclass = self.vm.heap.class(existing_class).class;
                self.vm.heap.class_mut(existing_class).is_base = true;
                self.vm.heap.class_mut(metaclass).is_base = true;
            }
            let class_idx = self.add_constant(Value::obj(existing_class), range)?;
            self.emit(Bytecode::Constant(class_idx), range);
        } else {
            // Push the superclass onto the stack for the `Class` handler
            // to consume (vm.rs `Bytecode::Class` pops it and wires both
            // `superclass` and the parallel metaclass via `create_class`,
            // ADR-0002 rule 4). An explicit `extends S` resolves `S` as an
            // ordinary global at runtime; with no `extends` the class
            // implicitly inherits from `Object`.
            if let Some(sc_ref) = class_def.superclass_ref() {
                let sc_sym = self.vm.interner.intern(sc_ref.leaf_name());
                self.emit_global_reference(sc_sym, sc_ref.range)?;
            } else {
                let object_class = self.vm.universe.classes.object_class;
                let superclass_idx = self.add_constant(Value::obj(object_class), range)?;
                self.emit(Bytecode::Constant(superclass_idx), range);
            }
            self.emit(Bytecode::Class(name_idx), range);
        }

        // The class object is now on top of the stack. Certified native arms
        // join their route head first: each is the exact catalog row the
        // semantic layer bound, never a selector-level binding.
        self.emit_native_route_arms(std::mem::take(&mut native_route_arms), range)?;

        // Iterate through members.
        for (member_index, member) in class_def.members.into_iter().enumerate() {
            match member {
                ClassMember::Method(method_def) if !initializer_by_member.contains_key(&member_index) => {
                    let range = method_def.range;

                    let rest = rest_layout(&method_def.params, &mut self.vm.interner);
                    let structural_arity = method_def.params.iter().filter(|param| !param.is_rest()).count();
                    let encoded_arity = checked_send_arity("method declaration", structural_arity, method_def.range)?;
                    let sig_kind = SignatureKind::Method(encoded_arity);
                    let selector = if let Some(projection) = factory_by_member.get(&member_index) {
                        projection.factory.selector.encode()
                    } else if rest.is_some() {
                        rest_selector(&method_def.name, &method_def.params)
                    } else {
                        let labels: Vec<Option<String>> = method_def.params.iter().map(|p| p.label.clone()).collect();
                        encode_selector(&method_def.name, &labels, sig_kind)
                    };
                    let selector_sym = self.vm.interner.intern(&selector);

                    let param_names: Vec<String> = method_def.params.iter().map(|p| p.name.clone()).collect();
                    self.is_static_context = method_def.side == telos_ast::ast::MemberSideSyntax::Class;
                    let attribute_target = attribute_callable_by_member[member_index].as_ref();
                    let kind = match super::member_body_statements(method_def.body) {
                        Some(stmts) => {
                            self.pending_rest_param_names = if rest.is_some() {
                                method_def.params.iter().filter(|p| p.is_rest()).map(|p| p.name.clone()).collect()
                            } else {
                                Vec::new()
                            };
                            let closure = self.compile_block(stmts, selector_sym, ClosureParameters::fixed(param_names), true, false, None)?;
                            if is_universe_module
                                && let Some(id) = attribute_target
                                && let owner = telos_semantic::metadata::stable_identity::to_stable_callable(id)
                                && crate::vm::retained_bilateral::is_order_factory(&owner)
                            {
                                let capture = crate::vm::retained_bilateral::order_factory(&self.vm.heap, &self.vm.heap.closure(closure).callable, owner)
                                    .map_err(CompilerError::Message)?;
                                self.vm.heap.closure_mut(closure).bilateral_capture = Some(capture);
                            }
                            MethodKind::Closure(closure)
                        }
                        None if method_def.implementation == ImplementationKind::Telos && self.has_attribute_provider(attribute_target) => {
                            MethodKind::AttributeProvided
                        }
                        None => {
                            if skips_bodyless_member(method_def.implementation, self.compiling_privileged_universe()) {
                                continue;
                            }
                            if method_def.implementation == ImplementationKind::Foreign {
                                return Err(CompilerError::ForeignBindingUnimplemented(method_def.name, method_def.range));
                            }
                            return Err(CompilerError::DeclarationBodyRequiresImplementation(method_def.name, method_def.range));
                        }
                    };

                    tracing::debug!(
                        "[Compiler] Compiling method: {} (static: {})",
                        selector,
                        method_def.side == telos_ast::ast::MemberSideSyntax::Class
                    );

                    let signature = match rest {
                        Some(rest) => Signature::new_with_arity(selector_sym, sig_kind, rest.fixed_positionals(), Some(rest)),
                        None => {
                            let positional_arity = method_def.params.iter().filter(|param| param.label.is_none()).count();
                            Signature::new(
                                selector_sym,
                                sig_kind,
                                checked_send_arity("method declaration", positional_arity, method_def.range)?,
                            )
                        }
                    };
                    let method_obj = self.alloc_source_method(MethodObject::new_single(signature, kind));
                    {
                        let method = self.vm.heap.method_mut(method_obj);
                        method.visibility = member_visibility(method_def.visibility);
                    }
                    self.attach_attribute_chain_plan(method_obj, attribute_callable_by_member.get(member_index).and_then(Option::as_ref));

                    if !strip_metadata {
                        let contracts = self.build_contracts_metadata(&method_def.attributes)?;
                        if !contracts.is_empty() {
                            self.vm.heap.method_mut(method_obj).contracts = Some(contracts);
                        }
                    }

                    let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
                    self.emit(Bytecode::Constant(method_obj_idx), range);
                    self.emit_route_arm_marker(route_arm_by_member.get(&member_index), method_obj, method_obj_idx, range)?;

                    let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
                    self.emit(
                        Bytecode::Method(selector_idx, method_def.side == telos_ast::ast::MemberSideSyntax::Class),
                        range,
                    );

                    self.emit_member_attribute_attaches(&method_def.attributes, method_obj_idx, range)?;
                }
                ClassMember::Getter(getter_def) => {
                    let range = getter_def.range;

                    let selector = make_signature(&getter_def.name, SignatureKind::Getter);
                    let selector_sym = self.vm.interner.intern(&selector);

                    self.is_static_context = getter_def.side == telos_ast::ast::MemberSideSyntax::Class;
                    let attribute_target = attribute_callable_by_member[member_index].as_ref();
                    let kind = match super::member_body_statements(getter_def.body) {
                        Some(stmts) => MethodKind::Closure(self.compile_block(stmts, selector_sym, ClosureParameters::default(), true, false, None)?),
                        None if getter_def.implementation == ImplementationKind::Telos && self.has_attribute_provider(attribute_target) => {
                            MethodKind::AttributeProvided
                        }
                        None => {
                            if skips_bodyless_member(getter_def.implementation, self.compiling_privileged_universe()) {
                                continue;
                            }
                            if getter_def.implementation == ImplementationKind::Foreign {
                                return Err(CompilerError::ForeignBindingUnimplemented(getter_def.name, getter_def.range));
                            }
                            return Err(CompilerError::DeclarationBodyRequiresImplementation(getter_def.name, getter_def.range));
                        }
                    };

                    tracing::debug!(
                        "[Compiler] Compiling getter: {} (static: {})",
                        selector,
                        getter_def.side == telos_ast::ast::MemberSideSyntax::Class
                    );

                    let method_obj = self.alloc_source_method(MethodObject::new_single_positional(selector_sym, SignatureKind::Getter, kind));
                    self.vm.heap.method_mut(method_obj).visibility = member_visibility(getter_def.visibility);
                    self.attach_attribute_chain_plan(method_obj, attribute_callable_by_member.get(member_index).and_then(Option::as_ref));

                    if !strip_metadata {
                        let contracts = self.build_contracts_metadata(&getter_def.attributes)?;
                        if !contracts.is_empty() {
                            self.vm.heap.method_mut(method_obj).contracts = Some(contracts);
                        }
                    }

                    let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
                    self.emit(Bytecode::Constant(method_obj_idx), range);

                    let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
                    self.emit(
                        Bytecode::Method(selector_idx, getter_def.side == telos_ast::ast::MemberSideSyntax::Class),
                        range,
                    );

                    self.emit_member_attribute_attaches(&getter_def.attributes, method_obj_idx, range)?;
                }
                ClassMember::Setter(setter_def) => {
                    let range = setter_def.range;

                    let selector = make_signature(&setter_def.name, SignatureKind::Setter);
                    let selector_sym = self.vm.interner.intern(&selector);

                    self.is_static_context = setter_def.side == telos_ast::ast::MemberSideSyntax::Class;
                    let body_stmts = match super::member_body_statements(setter_def.body) {
                        Some(stmts) => stmts,
                        None => {
                            if skips_bodyless_member(setter_def.implementation, self.compiling_privileged_universe()) {
                                continue;
                            }
                            if setter_def.implementation == ImplementationKind::Foreign {
                                return Err(CompilerError::ForeignBindingUnimplemented(setter_def.name, setter_def.range));
                            }
                            return Err(CompilerError::DeclarationBodyRequiresImplementation(setter_def.name, setter_def.range));
                        }
                    };
                    let closure = self.compile_block(
                        body_stmts,
                        selector_sym,
                        ClosureParameters::fixed(vec![setter_def.param.name.clone()]),
                        true,
                        false,
                        None,
                    )?;

                    tracing::debug!(
                        "[Compiler] Compiling setter: {} (static: {})",
                        selector,
                        setter_def.side == telos_ast::ast::MemberSideSyntax::Class
                    );

                    let method_obj = self.alloc_source_method(MethodObject::new_single_positional(
                        selector_sym,
                        SignatureKind::Setter,
                        MethodKind::Closure(closure),
                    ));
                    self.vm.heap.method_mut(method_obj).visibility = member_visibility(setter_def.visibility);
                    self.attach_attribute_chain_plan(method_obj, attribute_callable_by_member.get(member_index).and_then(Option::as_ref));

                    if !strip_metadata {
                        let contracts = self.build_contracts_metadata(&setter_def.attributes)?;
                        if !contracts.is_empty() {
                            self.vm.heap.method_mut(method_obj).contracts = Some(contracts);
                        }
                    }

                    let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
                    self.emit(Bytecode::Constant(method_obj_idx), range);
                    self.emit_route_arm_marker(route_arm_by_member.get(&member_index), method_obj, method_obj_idx, range)?;

                    let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
                    self.emit(
                        Bytecode::Method(selector_idx, setter_def.side == telos_ast::ast::MemberSideSyntax::Class),
                        range,
                    );

                    self.emit_member_attribute_attaches(&setter_def.attributes, method_obj_idx, range)?;
                }
                ClassMember::Method(construct_def) if initializer_by_member.contains_key(&member_index) => {
                    let range = construct_def.range;
                    let projection = initializer_by_member
                        .get(&member_index)
                        .copied()
                        .ok_or_else(|| CompilerError::Message(format!("constructor.semantic_projection_missing: initializer `{}`", construct_def.name)))?;
                    let arity = checked_send_arity("constructor declaration", construct_def.params.len(), construct_def.range)?;
                    let selector = projection.initializer.selector.encode();
                    let selector_sym = self.vm.interner.intern(&selector);

                    let param_names: Vec<String> = construct_def.params.iter().map(|p| p.name.clone()).collect();

                    self.is_static_context = false;
                    self.in_constructor = true;
                    if let Some(defaults) = self.pending_primary_header_defaults.remove(&range) {
                        self.pending_initializer_defaults = defaults;
                    }
                    let body_stmts = match super::member_body_statements(construct_def.body) {
                        Some(stmts) => stmts,
                        None => {
                            if construct_def.implementation == ImplementationKind::Foreign {
                                return Err(CompilerError::ForeignBindingUnimplemented(construct_def.name, construct_def.range));
                            }
                            return Err(CompilerError::DeclarationBodyRequiresImplementation(construct_def.name, construct_def.range));
                        }
                    };
                    let closure = self.compile_block(body_stmts, selector_sym, ClosureParameters::fixed(param_names), true, true, None)?;
                    self.in_constructor = false;

                    tracing::debug!("[Compiler] Compiling constructor: {}", selector);

                    let positional_arity = construct_def.params.iter().filter(|param| param.label.is_none()).count();
                    let signature = Signature::new(
                        selector_sym,
                        SignatureKind::Method(arity),
                        checked_send_arity("constructor declaration", positional_arity, construct_def.range)?,
                    );
                    let method_obj = self.alloc_source_method(MethodObject::new_single(signature, MethodKind::Closure(closure)));
                    self.vm.heap.method_mut(method_obj).visibility = member_visibility(construct_def.visibility);

                    let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
                    self.emit(Bytecode::Constant(method_obj_idx), range);

                    let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
                    self.emit(Bytecode::Method(selector_idx, false), range);
                }
                ClassMember::Method(_) => unreachable!("method was classified as a normal method or initializer projection"),
                ClassMember::Initializer(_) => unreachable!("source initializers are expanded into paired method projections before codegen"),
                // A declared field is layout-only (U-ANNOT-LAYOUT §3.1): it
                // already fed `own_instance_fields`/`field_slots` above and
                // emits no bytecode of its own. Its `default` expression, if
                // any, is data for `deriving Init` or `@data` to read — not
                // compiled here.
                ClassMember::Field(field) if field.side == telos_ast::ast::MemberSideSyntax::Class => {
                    if let Some(default) = field.default {
                        let layout = self.vm.field_layouts.get(&name_key).unwrap().clone();
                        let field_sym = self.vm.interner.intern(&field.name);
                        let slot = *layout.static_field_slots.get(&field_sym).unwrap();
                        self.emit(Bytecode::Dup, field.range);
                        self.compile_expr(default)?;
                        self.emit(Bytecode::SetField(slot), field.range);
                        self.emit(Bytecode::Pop, field.range);
                    }
                }
                ClassMember::Field(_) => {}
                ClassMember::StoredProperty(property) if property.side == telos_ast::ast::MemberSideSyntax::Class => {
                    if let Some(default) = property.default {
                        let product = stored_property_products
                            .as_ref()
                            .and_then(|products| products.iter().find(|product| product.property_name.as_ref() == property.name))
                            .ok_or_else(|| CompilerError::Message(format!("stored_property.semantic_product_missing: `{}`", property.name)))?;
                        let layout = self.vm.field_layouts.get(&name_key).unwrap().clone();
                        let field_sym = self.vm.interner.intern(&product.backing_field.name);
                        let slot = *layout
                            .static_field_slots
                            .get(&field_sym)
                            .ok_or_else(|| CompilerError::Message(format!("stored_property.semantic_field_missing: `{}`", product.backing_field.name)))?;
                        self.emit(Bytecode::Dup, property.range);
                        let previous_context = self.is_static_context;
                        self.is_static_context = true;
                        let compile_default = self.compile_expr(default);
                        self.is_static_context = previous_context;
                        compile_default?;
                        self.emit(Bytecode::SetField(slot), property.range);
                        self.emit(Bytecode::Pop, property.range);
                    }
                }
                ClassMember::StoredProperty(_) => {}
                #[allow(unreachable_patterns)]
                ClassMember::Initializer(_) => unreachable!("source initializers are lowered into ordinary methods"),
                ClassMember::Delegation(delegation) => {
                    let setters = match delegation.kind {
                        DelegatedAccessorKind::Getter => [false, false],
                        DelegatedAccessorKind::Setter => [true, false],
                        DelegatedAccessorKind::ReadWrite => [false, true],
                    };
                    for setter in setters
                        .into_iter()
                        .take(if matches!(delegation.kind, DelegatedAccessorKind::ReadWrite) { 2 } else { 1 })
                    {
                        let compiled = self.compile_delegated_accessor(&delegation, &delegation.target_field, setter, None)?;
                        self.emit(Bytecode::Constant(compiled.method_obj_idx), compiled.range);
                        self.emit(Bytecode::Method(compiled.selector_const, false), compiled.range);
                        self.emit_member_attribute_attaches(&compiled.attributes, compiled.method_obj_idx, compiled.range)?;
                    }
                }
                // A bracket subscript method (U-INDEX, ADR-0060: `[idx] {
                // ... }` / `[idx, label:] { ... }`) — same codegen shape as an
                // ordinary `Method`, just with no name token and a
                // `SignatureKind::Subscript` selector (`[_]`, `[_,label]`,
                // `[]`, `[label]`, ...) instead of `name(...)`. Always an
                // instance method — the grammar has no `static [idx] {}`
                // form.
                ClassMember::Index(index_def) => {
                    let range = index_def.range;
                    let arity = checked_send_arity("subscript declaration", index_def.params.len(), index_def.range)?;
                    let labels: Vec<Option<String>> = index_def.params.iter().map(|p| p.label.clone()).collect();

                    let mut param_names: Vec<String> = index_def.params.iter().map(|p| p.name.clone()).collect();
                    let sig_kind = match &index_def.accessor {
                        IndexAccessor::Get => SignatureKind::SubscriptGet(arity),
                        IndexAccessor::Set { value } => {
                            checked_send_arity("subscript declaration", index_def.params.len() + 1, index_def.range)?;
                            param_names.push(value.name.clone());
                            SignatureKind::SubscriptSet(arity)
                        }
                    };

                    let selector = encode_selector("", &labels, sig_kind);
                    let selector_sym = self.vm.interner.intern(&selector);

                    self.is_static_context = false;
                    let body = match super::member_body_statements(index_def.body) {
                        Some(stmts) => stmts,
                        None => {
                            if skips_bodyless_member(index_def.implementation, self.compiling_privileged_universe()) {
                                continue;
                            }
                            if index_def.implementation == ImplementationKind::Foreign {
                                return Err(CompilerError::ForeignBindingUnimplemented("subscript".into(), range));
                            }
                            return Err(CompilerError::DeclarationBodyRequiresImplementation("subscript".into(), range));
                        }
                    };
                    let closure = self.compile_block(body, selector_sym, ClosureParameters::fixed(param_names), true, false, None)?;

                    tracing::debug!("[Compiler] Compiling subscript method: {}", selector);

                    let positional_arity = index_def.params.iter().filter(|param| param.label.is_none()).count()
                        + usize::from(matches!(&index_def.accessor, IndexAccessor::Set { .. }));
                    let positional_arity = checked_send_arity("subscript declaration", positional_arity, index_def.range)?;
                    let signature = Signature::new(selector_sym, sig_kind, positional_arity);
                    let method_obj = self.alloc_source_method(MethodObject::new_single(signature, MethodKind::Closure(closure)));
                    self.vm.heap.method_mut(method_obj).visibility = member_visibility(index_def.visibility);
                    self.attach_attribute_chain_plan(method_obj, attribute_callable_by_member.get(member_index).and_then(Option::as_ref));

                    if !strip_metadata {
                        let contracts = self.build_contracts_metadata(&index_def.attributes)?;
                        if !contracts.is_empty() {
                            self.vm.heap.method_mut(method_obj).contracts = Some(contracts);
                        }
                    }

                    let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
                    self.emit(Bytecode::Constant(method_obj_idx), range);
                    self.emit_route_arm_marker(route_arm_by_member.get(&member_index), method_obj, method_obj_idx, range)?;

                    let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
                    self.emit(Bytecode::Method(selector_idx, false), range);

                    self.emit_member_attribute_attaches(&index_def.attributes, method_obj_idx, range)?;
                }
                ClassMember::TypeMember(_) => {}
            }
        }

        // Project every surviving inherited effective-route arm into this
        // receiver's local route head. These generated aliases never own or
        // rebind the inherited executable body.
        self.emit_inherited_route_aliases(&target_decl, range)?;
        self.emit_inherited_direct_aliases(&target_decl, range)?;

        // Inherent impl members are declarative contributions authorized by
        // semantic lowering. Install them while this target class remains on
        // the stack, before base-name finalization and global definition.
        self.install_accepted_inherent_impl_members(&target_decl)?;

        self.current_class = None;

        // Rebuild the class's (and its metaclass's) base-name index
        // (selectors.md §3.1, U16-Open) now that every member of this
        // body has been attached — peeks, does not pop, the class
        // value still on the stack for `DefineGlobal` below.
        self.emit(Bytecode::FinalizeClass, range);

        // After defining all methods, the class is still on the stack.
        // `None` and `Nil` have hidden class rows whose public names denote
        // immediate values (or no value at all). Preserve those bindings while
        // still allowing canonical source presentations to reopen their rows.
        let is_hidden_value_class = is_universe_module && (self.vm.interner.find("None") == Some(name_sym) || self.vm.interner.find("Nil") == Some(name_sym));
        if is_hidden_value_class {
            self.emit(Bytecode::Pop, range);
        } else {
            self.emit(Bytecode::DefineGlobal(name_idx), range);
        }

        // M-ATTR-ROOT: class-level `@Name(args)` runtime instantiate+attach
        // codegen (`attribute-classes.md` §"What the compiler lowers").
        // `DefineGlobal` above *consumed* the class value off the stack — no
        // prior "run this after the class opcode" mechanism exists in this
        // compiler, so the class is re-fetched here via `GetGlobal` (the
        // closure that follows compiles the attach sends, then *runs* them —
        // `DefineGlobal` already executed by the time these run, so the
        // re-fetch always resolves). Compiler-only names
        // (`COMPILER_ONLY_ATTRS`) are woven directly into method bodies
        // above and carry no runtime `Attribute` instance, so they are
        // skipped here.
        // Hidden-value globals do not resolve to their class rows, so a
        // `GetGlobal` re-fetch here would attach/freeze attributes on the
        // wrong object. Skip this block for the same reason.
        if !is_hidden_value_class {
            let has_runtime_attrs = class_level_attrs.iter().any(|a| !COMPILER_ONLY_ATTRS.contains(&a.name.as_str()));
            if has_runtime_attrs {
                for attr in &class_level_attrs {
                    if COMPILER_ONLY_ATTRS.contains(&attr.name.as_str()) {
                        continue;
                    }
                    self.emit(Bytecode::GetGlobal(name_idx), range);
                    self.emit_attribute_attach(attr)?;
                }
            }
            for (member_name, attrs) in &storage_member_attrs {
                for attr in attrs {
                    if COMPILER_ONLY_ATTRS.contains(&attr.name.as_str()) {
                        continue;
                    }
                    self.emit(Bytecode::GetGlobal(name_idx), range);
                    self.emit_storage_member_attribute_attach(member_name, attr)?;
                }
            }
            // The retention store is frozen once, at the end of class
            // definition (A-5, `attribute-classes.md`'s hazards table) —
            // further `__attach` calls raise `attr.frozen`. Always emitted,
            // even for a class with no attributes at all, so the invariant
            // holds uniformly.
            self.emit(Bytecode::GetGlobal(name_idx), range);
            self.emit_freeze_attributes(range)?;
        }

        // Record the sealed modifier's module-scoped
        // bookkeeping now that `class_def.name`'s global is fully defined —
        // any subclass compiled *after* this point (this unit or another)
        // checks `VM::sealed_classes` at the point in `Self::compile_class`
        // above where its own superclass is resolved.
        if class_def.is_sealed {
            self.vm.sealed_classes.insert(name_key, self.module);
        }

        Ok(())
    }

    /// Emits the member-level counterpart of the class-level attach codegen
    /// above: for each of `attrs` not in [`COMPILER_ONLY_ATTRS`], pushes
    /// `method_obj_idx` (the same constant-pool entry already used for this
    /// member's [`Bytecode::Method`] — the identical [`crate::heap::ObjRef`]
    /// now shared with the class's method dictionary, so attaching here
    /// mutates the installed method object in place) as the `__attach(_)`
    /// receiver. Freezes the method's own store afterward, same rationale as
    /// the class-level freeze.
    ///
    fn has_attribute_provider(&self, callable: Option<&telos_semantic::identity::CallableId>) -> bool {
        use crate::modules::semantic_lowering::AttributeChainBodyLoweringSpec;
        callable
            .and_then(|callable| self.lowering()?.attribute_chains.get(callable))
            .is_some_and(|chain| matches!(chain.body, AttributeChainBodyLoweringSpec::Provided { .. }))
    }

    /// Attaches the already-projected frozen attribute chain to the exact
    /// source method object. No runtime value is materialized here.
    pub(super) fn attach_attribute_chain_plan(&mut self, method: crate::heap::ObjRef, callable: Option<&telos_semantic::identity::CallableId>) {
        let Some(callable) = callable else { return };
        let plan = self
            .lowering()
            .and_then(|lowering| lowering.attribute_chains.get(callable))
            .cloned()
            .map(std::sync::Arc::new);
        if let Some(plan) = plan {
            self.vm.heap.method_mut(method).attribute_chain = Some(crate::method::MethodAttributeChain::Pending(plan));
        }
    }

    /// Attaches a receiver-qualified publication-local class-wide chain to a
    /// generated inherited alias without modifying the source MethodObject.
    fn attach_attribute_publication_chain_plan(
        &mut self,
        method: crate::heap::ObjRef,
        receiver: &telos_semantic::identity::DeclarationId,
        callable: &telos_semantic::identity::CallableId,
    ) {
        let plan = self
            .lowering()
            .and_then(|lowering| lowering.attribute_publication_chains.get(&(receiver.clone(), callable.clone())))
            .cloned()
            .map(std::sync::Arc::new);
        if let Some(plan) = plan {
            self.vm.heap.method_mut(method).attribute_chain = Some(crate::method::MethodAttributeChain::Pending(plan));
        }
    }

    /// Emits compiler-generated aliases for inherited arms of the canonical
    /// receiver-relative route product. Method installation resolves each
    /// alias against the immediate parent's already-published exact arm.
    fn emit_inherited_route_aliases(&mut self, receiver: &telos_semantic::identity::DeclarationId, range: SourceRange) -> Result<(), CompilerError> {
        let aliases = self
            .lowering()
            .and_then(|lowering| lowering.inherited_route_aliases.get(receiver))
            .map(|aliases| aliases.to_vec())
            .unwrap_or_default();

        for alias in aliases {
            let route = self
                .lowering()
                .and_then(|lowering| lowering.effective_route_arms.get(&(receiver.clone(), alias.source_callable.clone())))
                .cloned()
                .ok_or_else(|| {
                    CompilerError::Message(format!(
                        "effective typed-route alias {} parent rank {} has no receiver-relative arm contract",
                        alias.selector.encode(),
                        alias.parent_rank
                    ))
                })?;

            let source_signature = self
                .lowering()
                .and_then(|lowering| lowering.callable_signatures.get(&alias.source_callable))
                .cloned()
                .ok_or_else(|| CompilerError::Message(format!("inherited route alias {:?} has no source signature", alias.source_callable)))?;
            let signature = runtime_callable_signature(self.vm, &source_signature);
            let selector_symbol = signature.selector;
            let mut alias_method = MethodObject::new_single(signature, MethodKind::InheritedAlias);
            alias_method.inherited_alias = Some(crate::method::InheritedMethodAliasRuntime {
                target: crate::method::InheritedMethodAliasTarget::RouteArm {
                    parent_rank: alias.parent_rank,
                },
                delegate: None,
            });
            let alias_method = self.alloc_source_method(alias_method);
            self.attach_attribute_publication_chain_plan(alias_method, receiver, &alias.source_callable);
            let method_constant = self.add_constant(Value::obj(alias_method), range)?;
            self.emit(Bytecode::Constant(method_constant), range);
            self.emit_route_arm_marker(Some(&route), alias_method, method_constant, range)?;

            let selector_constant = self.add_constant(Value::symbol(selector_symbol), range)?;
            self.emit(
                Bytecode::Method(selector_constant, alias.side == telos_semantic::identity::DispatchSide::Class),
                range,
            );
        }

        Ok(())
    }

    /// Emits ordinary inherited aliases needed only to host class-wide
    /// publication mediation. The runtime resolves Direct against the immediate
    /// parent row and preserves the inherited source authority.
    fn emit_inherited_direct_aliases(&mut self, receiver: &telos_semantic::identity::DeclarationId, range: SourceRange) -> Result<(), CompilerError> {
        let aliases = self
            .lowering()
            .and_then(|lowering| lowering.inherited_direct_aliases.get(receiver))
            .map(|aliases| aliases.to_vec())
            .unwrap_or_default();

        for alias in aliases {
            let selector = self
                .lowering()
                .and_then(|lowering| lowering.callable_signatures.get(&alias.source_callable))
                .filter(|signature| signature.parameters.iter().any(|parameter| parameter.rest != RestMode::None))
                .and_then(|signature| {
                    let telos_common::selector::SelectorBase::Named(name) = &alias.selector.base else {
                        return None;
                    };
                    Some(encode_rest_selector(
                        name,
                        signature
                            .parameters
                            .iter()
                            .map(|parameter| (parameter.external_label.as_deref(), parameter.rest)),
                    ))
                })
                .unwrap_or_else(|| alias.selector.encode());
            let selector_symbol = self.vm.interner.intern(&selector);
            let signature = self.vm.signature_for_structural_selector(&alias.selector);
            let mut alias_method = MethodObject::new_single(signature, MethodKind::InheritedAlias);
            alias_method.inherited_alias = Some(crate::method::InheritedMethodAliasRuntime {
                target: crate::method::InheritedMethodAliasTarget::Direct,
                delegate: None,
            });
            let alias_method = self.alloc_source_method(alias_method);
            self.attach_attribute_publication_chain_plan(alias_method, receiver, &alias.source_callable);

            let method_constant = self.add_constant(Value::obj(alias_method), range)?;
            self.emit(Bytecode::Constant(method_constant), range);
            let selector_constant = self.add_constant(Value::symbol(selector_symbol), range)?;
            self.emit(
                Bytecode::Method(selector_constant, alias.side == telos_semantic::identity::DispatchSide::Class),
                range,
            );
        }

        Ok(())
    }

    /// Collects certified native typed-route arms owned by `owner`.
    pub(super) fn collect_native_route_arms(&self, owner: &telos_semantic::identity::DeclarationId) -> Vec<NativeRouteArm> {
        self.lowering()
            .map(|lowering| {
                lowering
                    .effective_route_arms
                    .iter()
                    .filter(|((receiver, callable), _)| receiver == owner && callable.try_declaration_owner() == Some(owner))
                    .filter_map(|((_, callable), spec)| {
                        let signature = lowering.callable_signatures.get(callable)?;
                        (signature.implementation == ImplementationKind::Native).then(|| NativeRouteArm {
                            class_side: callable.side == telos_semantic::identity::DispatchSide::Class,
                            selector: runtime_callable_selector(signature),
                            local: callable.local.0,
                            spec: spec.clone(),
                            key: signature.native_id.map(|id| id.0),
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    }

    /// Emits certified native typed-route arm installations onto the behavior
    /// class currently sitting on top of the stack.
    pub(super) fn emit_native_route_arms(&mut self, arms: Vec<NativeRouteArm>, range: SourceRange) -> Result<(), CompilerError> {
        for arm in arms {
            let key = arm.key.ok_or_else(|| {
                CompilerError::Message(format!(
                    "typed native arm `{}` (source ordinal {}) has no native surface identity",
                    arm.selector, arm.local
                ))
            })?;
            let method_obj = crate::native::install::typed_arm_method(self.vm, key)
                .map_err(|error| CompilerError::Message(format!("typed native arm `{}` cannot be installed: {error:?}", arm.selector)))?;
            let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
            self.emit(Bytecode::Constant(method_obj_idx), range);
            self.emit_route_arm_marker(Some(&arm.spec), method_obj, method_obj_idx, range)?;
            let selector_sym = self.vm.interner.intern(&arm.selector);
            let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
            self.emit(Bytecode::Method(selector_idx, arm.class_side), range);
        }
        Ok(())
    }

    /// Marks the method constant on top of the stack as a certified typed
    /// route arm and schedules its predicate attachment.
    pub(super) fn emit_route_arm_marker(
        &mut self,
        spec: Option<&crate::modules::semantic_lowering::RouteArmLoweringSpec>,
        method: crate::heap::ObjRef,
        method_constant: u16,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        let Some(spec) = spec else { return Ok(()) };
        let slots = u16::try_from(spec.slots.len()).map_err(|_| CompilerError::Message("typed route arm has too many runtime-tested slots".into()))?;
        self.vm.heap.method_mut(method).route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
            rank: spec.rank,
            arm_count: spec.arm_count,
            expected_slots: slots,
            slots: Vec::new(),
            expected: Some(spec.expected.clone()),
        })));
        self.emit(
            Bytecode::RouteArm {
                rank: spec.rank,
                arm_count: spec.arm_count,
                slots,
            },
            range,
        );
        self.pending_route_predicates.push(super::PendingRoutePredicates {
            method_constant,
            slots: spec.slots.clone(),
            range,
        });
        Ok(())
    }

    /// Checks the declaration transaction before emitting any installation.
    pub(crate) fn checked_attribute_plan(
        &self,
        owner: &telos_semantic::identity::DeclarationId,
        range: SourceRange,
        supports_source_chains: bool,
    ) -> Result<Option<&crate::compiler::attribute_plan::FrozenAttributePlan>, CompilerError> {
        use crate::compiler::attribute_elaboration::ElaborationFailure;
        let Some(lowering) = self.lowering() else { return Ok(None) };
        let plans = &lowering.attribute_plans;
        if let Some(failure) = plans.failures.get(owner) {
            match failure {
                ElaborationFailure::Conflicts(conflicts) => {
                    if let Some(conflict) = conflicts.first() {
                        return Err(CompilerError::AttributePlanConflict {
                            code: conflict.code(),
                            message: conflict.to_string(),
                            range: conflict.range().unwrap_or(range),
                        });
                    }
                }
                ElaborationFailure::Staging(_) | ElaborationFailure::Rejected(_) => {
                    return Err(CompilerError::AttributePlanConflict {
                        code: "attribute.elaboration-failed",
                        message: failure.to_string(),
                        range,
                    });
                }
            }
        }
        let plan = plans.plans.get(owner).map(std::sync::Arc::as_ref);
        if let Some(plan) = plan {
            if !supports_source_chains && let Some((target, _)) = plan.chains().next() {
                return Err(CompilerError::AttributePlanConflict {
                    code: "attribute.executable-target-unsupported",
                    message: format!(
                        "executable attribute chain for {} reached a declaration kind without ATTR001 P3 source-chain lowering",
                        target.selector.encode()
                    ),
                    range,
                });
            }
        }
        Ok(plan)
    }

    /// Emits retained member attribute values and freezes the method metadata
    /// store after the final attachment.
    ///
    /// # Errors
    ///
    /// Propagates any error compiling a retained attribute constructor.
    pub(crate) fn emit_member_attribute_attaches(&mut self, attrs: &[Attribute], method_obj_idx: u16, range: SourceRange) -> Result<(), CompilerError> {
        let mut any = false;
        for attr in attrs {
            if COMPILER_ONLY_ATTRS.contains(&attr.name.as_str()) {
                continue;
            }
            any = true;
            self.emit(Bytecode::Constant(method_obj_idx), range);
            self.emit_attribute_attach(attr)?;
        }
        if any {
            self.emit(Bytecode::Constant(method_obj_idx), range);
            self.emit_freeze_attributes(range)?;
        }
        Ok(())
    }

    /// Materializes an accepted static configuration or constructs a passive
    /// attribute, then attaches its value to the class or method object
    /// already on the stack. Pops the attachment call's result.
    ///
    /// # Errors
    ///
    /// Propagates any error compiling the constructor call (e.g. an unknown
    /// global, a malformed argument expression).
    pub(crate) fn emit_attribute_attach(&mut self, attr: &Attribute) -> Result<(), CompilerError> {
        let range = attr.range;
        let configuration = self.lowering().and_then(|lowering| lowering.attribute_configurations.get(&range)).cloned();
        if let Some(configuration) = configuration {
            self.emit_attribute_configuration(&configuration, range)?;
        } else {
            self.compile_expr(telos_semantic::attribute_analysis::runtime_attribute_construction(attr))?;
        }

        let attach_selector = make_signature("attachAttribute", SignatureKind::Method(1));
        let attach_sym = self.vm.interner.intern(&attach_selector);
        let attach_idx = self.add_constant(Value::symbol(attach_sym), range)?;
        self.emit(Bytecode::InvokeCompilerInternal(1, attach_idx), range);
        self.emit(Bytecode::Pop, range);
        Ok(())
    }

    pub(crate) fn emit_storage_member_attribute_attach(&mut self, key: &str, attr: &Attribute) -> Result<(), CompilerError> {
        let range = attr.range;
        let key_sym = self.vm.interner.intern(key);
        let key_idx = self.add_constant(Value::symbol(key_sym), range)?;
        self.emit(Bytecode::Constant(key_idx), range);
        let configuration = self.lowering().and_then(|lowering| lowering.attribute_configurations.get(&range)).cloned();
        if let Some(configuration) = configuration {
            self.emit_attribute_configuration(&configuration, range)?;
        } else {
            self.compile_expr(telos_semantic::attribute_analysis::runtime_attribute_construction(attr))?;
        }
        let attach_selector = make_signature("attachStorageMemberAttribute", SignatureKind::Method(2));
        let attach_sym = self.vm.interner.intern(&attach_selector);
        let attach_idx = self.add_constant(Value::symbol(attach_sym), range)?;
        self.emit(Bytecode::InvokeCompilerInternal(2, attach_idx), range);
        self.emit(Bytecode::Pop, range);
        Ok(())
    }

    pub(crate) fn emit_data_component_attribute_attach(&mut self, key: &str, attr: &Attribute) -> Result<(), CompilerError> {
        let range = attr.range;
        let key_sym = self.vm.interner.intern(key);
        let key_idx = self.add_constant(Value::symbol(key_sym), range)?;
        self.emit(Bytecode::Constant(key_idx), range);
        let configuration = self.lowering().and_then(|lowering| lowering.attribute_configurations.get(&range)).cloned();
        if let Some(configuration) = configuration {
            self.emit_attribute_configuration(&configuration, range)?;
        } else {
            self.compile_expr(telos_semantic::attribute_analysis::runtime_attribute_construction(attr))?;
        }
        let attach_selector = make_signature("attachDataComponentAttribute", SignatureKind::Method(2));
        let attach_sym = self.vm.interner.intern(&attach_selector);
        let attach_idx = self.add_constant(Value::symbol(attach_sym), range)?;
        self.emit(Bytecode::InvokeCompilerInternal(2, attach_idx), range);
        self.emit(Bytecode::Pop, range);
        Ok(())
    }

    /// Sends `__freezeAttributes()` against whatever receiver is already on
    /// top of the stack, then pops its `None` result — see
    /// [`Self::emit_attribute_attach`] for the receiver-already-pushed
    /// convention.
    pub(crate) fn emit_freeze_attributes(&mut self, range: SourceRange) -> Result<(), CompilerError> {
        let freeze_selector = make_signature("freezeAttributes", SignatureKind::Method(0));
        let freeze_sym = self.vm.interner.intern(&freeze_selector);
        let freeze_idx = self.add_constant(Value::symbol(freeze_sym), range)?;
        self.emit(Bytecode::InvokeCompilerInternal(0, freeze_idx), range);
        self.emit(Bytecode::Pop, range);
        Ok(())
    }

    /// Builds `MethodObject::contracts` (U-ANNOT-CONTRACTS plan §3.5,
    /// D-contract-1) from a member's post-expansion `@requires`/`@ensures`
    /// attributes: each predicate is compiled standalone, **un-woven**, as a
    /// zero-argument receiver-shaped closure (same shape as a getter body —
    /// `self` in slot 0), tagged `#requires_<n>`/`#ensures_<n>` with one
    /// counter per attribute kind in source declaration order.
    ///
    /// Returns an empty `Vec` if `attrs` carries neither kind — the caller
    /// stores `None` rather than `Some(vec![])` (`ExpandCtx::strip_metadata`
    /// callers gate on `Option`, not emptiness).
    ///
    /// # Errors
    ///
    /// Propagates any error compiling a predicate expression.
    pub(crate) fn build_contracts_metadata(&mut self, attrs: &[Attribute]) -> Result<Vec<(Symbol, Value)>, CompilerError> {
        let mut contracts = Vec::new();
        let mut requires_n = 0usize;
        let mut ensures_n = 0usize;
        for attr in attrs {
            let kind = match attr.name.as_str() {
                "requires" => "requires",
                "ensures" => "ensures",
                _ => continue,
            };
            for arg in &attr.args {
                let counter = if kind == "requires" { &mut requires_n } else { &mut ensures_n };
                let name = format!("#{}_{}", kind, *counter);
                *counter += 1;
                let name_sym = self.vm.interner.intern(&name);
                let range = arg.range();
                let body = vec![Statement::Expr { expr: arg.clone(), range }];
                let closure_ref = self.compile_block(body, name_sym, ClosureParameters::default(), true, false, None)?;
                contracts.push((name_sym, Value::obj(closure_ref)));
            }
        }
        Ok(contracts)
    }
}

#[cfg(test)]
mod bodyless_member_tests {
    use super::{ImplementationKind, skips_bodyless_member};

    #[test]
    fn telos_bodyless_members_are_always_skipped() {
        assert!(skips_bodyless_member(ImplementationKind::Telos, false));
        assert!(skips_bodyless_member(ImplementationKind::Telos, true));
    }

    #[test]
    fn intrinsic_bodyless_members_are_skipped_only_in_privileged_universe_modules() {
        assert!(skips_bodyless_member(ImplementationKind::Intrinsic, true));
        assert!(!skips_bodyless_member(ImplementationKind::Intrinsic, false));
    }

    #[test]
    fn native_and_foreign_bodyless_members_still_require_a_binding() {
        for privileged in [false, true] {
            assert!(!skips_bodyless_member(ImplementationKind::Native, privileged));
            assert!(!skips_bodyless_member(ImplementationKind::Foreign, privileged));
        }
    }
}
