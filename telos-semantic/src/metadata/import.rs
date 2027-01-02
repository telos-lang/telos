//! Reconstructs static values, constants, and types from a validated `SemanticMetadataBundle`.

use crate::identity::{DataComponentId, DeclarationId, VariantFieldId, VariantId};
use crate::metadata::export::MetadataExportError;
use crate::metadata::stable_identity::from_field_key_ref;
use crate::static_constant::{ImportedStaticConstantOrigin, StaticConstantId, StaticConstantProduct, StaticConstantTable};
use crate::static_value::{StaticFloat, StaticValueRef, StaticValueStore};
use crate::types::id::TypeId;
use crate::types::row::{RecordRowField, RecordRowTail};
use crate::types::store::{StaticArgument, TupleTypeElement, TypeStore};
use std::collections::HashMap;
use std::sync::Arc;
use telos_common::selector::Selector;
use telos_modules::ProjectUniverse;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath};
use telos_type_meta::bundle::SemanticMetadataBundle;
use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef};
use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeId};
use telos_type_meta::type_node::{StaticArgumentRef, TypeNode, TypeNodeId};
use telos_type_meta::validate::{ValidationLimits, validate_metadata_bundle};

pub fn resolve_stable_module(module: &StableModuleRef, projects: &ProjectUniverse) -> Option<ModuleId> {
    let project = projects.resolve_stable_project(&module.project)?;
    let components = module
        .path
        .iter()
        .map(|seg| ModuleComponent::from_identifier(seg).ok())
        .collect::<Option<Vec<_>>>()?;
    Some(ModuleId {
        project,
        path: ModulePath::from_components(components),
    })
}

pub fn resolve_stable_declaration(decl: &StableDeclarationRef, projects: &ProjectUniverse) -> Option<DeclarationId> {
    // `DeclarationId` is module + one canonical declaration name. Do not accept
    // a longer stable path and silently collapse it to the last component: that
    // would make distinct wire identities alias the same live declaration.
    if decl.path.len() != 1 {
        return None;
    }
    let module = resolve_stable_module(&decl.module, projects)?;
    let name = decl.path.first()?.clone();
    Some(DeclarationId::new(module, name))
}

fn import_selector_pattern_argument(
    pattern: &telos_type_meta::type_node::SelectorPatternRef,
) -> Result<telos_common::selector::SelectorPattern, MetadataExportError> {
    use telos_common::selector::{Selector, SelectorBase, SelectorBasePattern, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorSlot};
    use telos_type_meta::type_node::{SelectorKindPatternRef as Pattern, SelectorKindRef as Kind, SelectorSlotRef as Slot, TypeMemberSelectorRef as Base};
    let base = match &pattern.base {
        Base::Named(name) => SelectorBasePattern::Named(name.to_string()),
        Base::Subscript => SelectorBasePattern::Subscript,
        Base::Any => SelectorBasePattern::Any,
    };
    let kind = match &pattern.kind {
        Pattern::Any => SelectorKindPattern::Any,
        Pattern::AnyNamed => SelectorKindPattern::AnyNamed,
        Pattern::NamedAccessors => SelectorKindPattern::NamedAccessors,
        Pattern::AnySubscript => SelectorKindPattern::AnySubscript,
        Pattern::Exact(kind) => SelectorKindPattern::Exact(match kind {
            Kind::Getter => SelectorKind::Getter,
            Kind::Setter => SelectorKind::Setter,
            Kind::Method => SelectorKind::Method,
            Kind::SubscriptGet => SelectorKind::SubscriptGet,
            Kind::SubscriptSet => SelectorKind::SubscriptSet,
        }),
    };
    let slots = |slots: &[Slot]| {
        slots
            .iter()
            .map(|slot| match slot {
                Slot::Positional => SelectorSlot::Positional,
                Slot::Label(label) => SelectorSlot::Label(label.to_string()),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice()
    };
    let prefix = slots(&pattern.prefix);
    let suffix = slots(&pattern.suffix);
    let invalid = || MetadataExportError::StaticValue("invalid selector-pattern argument in metadata".into());
    if !pattern.has_gap
        && let SelectorKindPattern::Exact(kind) = kind
    {
        if !suffix.is_empty() {
            return Err(invalid());
        }
        let exact_base = match base {
            SelectorBasePattern::Named(name) => Some(SelectorBase::Named(name)),
            SelectorBasePattern::Subscript => Some(SelectorBase::Subscript),
            SelectorBasePattern::Any => None,
        };
        if let Some(exact_base) = exact_base {
            let selector = Selector::new(exact_base, kind, prefix).map_err(|_| invalid())?;
            return Ok(SelectorPattern {
                base: selector.base.into(),
                kind: SelectorKindPattern::Exact(selector.kind),
                prefix: selector.slots,
                suffix,
                has_gap: false,
            });
        }
        return SelectorPattern::new(SelectorBasePattern::Any, SelectorKindPattern::Exact(kind), prefix, suffix, false).map_err(|_| invalid());
    }
    SelectorPattern::new(base, kind, prefix, suffix, pattern.has_gap).map_err(|_| invalid())
}

pub struct SemanticMetadataImporter<'a> {
    bundle: &'a SemanticMetadataBundle,
    store: &'a mut StaticValueStore,
    types: &'a mut TypeStore,
    projects: &'a ProjectUniverse,
    validated: bool,
    type_map: HashMap<TypeNodeId, TypeId>,
    value_map: HashMap<StaticValueNodeId, StaticValueRef>,
}

impl<'a> SemanticMetadataImporter<'a> {
    pub fn new(bundle: &'a SemanticMetadataBundle, store: &'a mut StaticValueStore, types: &'a mut TypeStore, projects: &'a ProjectUniverse) -> Self {
        Self {
            bundle,
            store,
            types,
            projects,
            validated: false,
            type_map: HashMap::new(),
            value_map: HashMap::new(),
        }
    }

    // The bundle is immutably borrowed for the lifetime of this importer.
    // Validate once even for callers using the single-node entry points.
    fn ensure_validated(&mut self) -> Result<(), MetadataExportError> {
        if !self.validated {
            validate_metadata_bundle(self.bundle, &ValidationLimits::default()).map_err(|e| MetadataExportError::StaticValue(e.to_string()))?;
            self.validated = true;
        }
        Ok(())
    }

    pub fn resolve_type(&mut self, node_id: TypeNodeId) -> Result<TypeId, MetadataExportError> {
        self.ensure_validated()?;
        if let Some(&existing) = self.type_map.get(&node_id) {
            return Ok(existing);
        }

        let entry = self
            .bundle
            .types
            .get(node_id.0 as usize)
            .ok_or_else(|| MetadataExportError::StaticValue("invalid type node index".into()))?;

        let ty = match &entry.form {
            TypeNode::Unit => self.types.unit(),
            TypeNode::Never => self.types.never(),
            TypeNode::Any => self.types.any(),
            TypeNode::Nominal { declaration } => {
                let decl = resolve_stable_declaration(declaration, self.projects)
                    .ok_or_else(|| MetadataExportError::StaticValue("unknown nominal declaration".into()))?;
                self.types.nominal_type(decl)
            }
            TypeNode::Tuple(elements) => {
                let mut elems = Vec::with_capacity(elements.len());
                for el in elements.iter() {
                    let ty = self.resolve_type(el.ty)?;
                    elems.push(TupleTypeElement { label: el.label.clone(), ty });
                }
                self.types
                    .try_tuple(elems.into_boxed_slice())
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            TypeNode::OpenTuple(open) => {
                use crate::types::store::AnonymousTupleRemainder as R;
                use telos_type_meta::type_node::AnonymousTupleRemainderRef as M;
                let mut elements = Vec::with_capacity(open.elements.len());
                for el in open.elements.iter() {
                    let ty = self.resolve_type(el.ty)?;
                    elements.push(TupleTypeElement { label: el.label.clone(), ty });
                }
                let mut tail = |remainder| match remainder {
                    M::None => Ok(R::None),
                    M::Unconstrained => Ok(R::Unconstrained),
                    M::Typed(ty) => self.resolve_type(ty).map(R::Typed),
                };
                let pos = tail(open.positional_remainder)?;
                let lab = tail(open.labeled_remainder)?;
                self.types
                    .try_open_tuple(elements.into_boxed_slice(), pos, lab)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            TypeNode::Record(fields) => {
                let mut rec_fields = Vec::with_capacity(fields.len());
                for f in fields.iter() {
                    let ty = self.resolve_type(f.ty)?;
                    rec_fields.push(RecordRowField {
                        key: from_field_key_ref(&f.key),
                        ty,
                        presence: crate::types::store::StructuralMemberPresence::Required,
                    });
                }
                self.types
                    .record_row_type_checked(rec_fields, RecordRowTail::Closed)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            TypeNode::Pack(pack) => {
                let mut elems = Vec::with_capacity(pack.elements.len());
                for el in pack.elements.iter() {
                    let ty = self.resolve_type(el.ty)?;
                    elems.push(TupleTypeElement { label: el.label.clone(), ty });
                }
                self.types
                    .pack(elems.into_boxed_slice())
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            TypeNode::ConstInt(i) => self.types.const_int(i.to_bigint()),
            TypeNode::Exact(value) => {
                let value = self.resolve_value(*value)?;
                self.types
                    .exact(self.store, value)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            TypeNode::Union(members) => {
                let mut member_tys = Vec::with_capacity(members.len());
                for m in members.iter() {
                    member_tys.push(self.resolve_type(*m)?);
                }
                self.types.union(&member_tys)
            }
            TypeNode::Intersection(members) => {
                let mut member_tys = Vec::with_capacity(members.len());
                for m in members.iter() {
                    member_tys.push(self.resolve_type(*m)?);
                }
                self.types.intersection(&member_tys)
            }
            TypeNode::Applied { origin, arguments } => {
                let origin_ty = self.resolve_type(*origin)?;
                let mut static_args = Vec::with_capacity(arguments.len());
                for arg in arguments.iter() {
                    match arg {
                        StaticArgumentRef::Term(t) => {
                            let ty = self.resolve_type(*t)?;
                            static_args.push(StaticArgument::Term(ty));
                        }
                        StaticArgumentRef::DynamicType => {
                            static_args.push(StaticArgument::DynamicType);
                        }
                        StaticArgumentRef::Value(value) => {
                            let value = self.resolve_value(*value)?;
                            let argument = self
                                .types
                                .value_argument(self.store, value)
                                .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?;
                            static_args.push(argument);
                        }
                        _ => {
                            return Err(MetadataExportError::StaticValue("unsupported applied argument in import".into()));
                        }
                    }
                }
                self.types
                    .apply_static_form(origin_ty, &static_args)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            TypeNode::StaticApplication(application) => {
                let definition = resolve_stable_declaration(&application.definition, self.projects)
                    .ok_or_else(|| MetadataExportError::StaticValue("unknown static type definition".into()))?;
                let mut arguments = Vec::with_capacity(application.arguments.len());
                for argument in application.arguments.iter().copied() {
                    arguments.push(StaticArgument::Term(self.resolve_type(argument)?));
                }
                self.types.intern_with_kind(
                    crate::types::store::TypeData::StaticApplication {
                        definition,
                        arguments: arguments.into_boxed_slice(),
                        result_kind: crate::types::id::KindId::TYPE,
                    },
                    crate::types::id::KindId::TYPE,
                )
            }
            TypeNode::Surface(row) => {
                let row_data = self.resolve_surface_row(row)?;
                self.types.surface(row_data)
            }
            TypeNode::RecursiveSurface(row) => {
                let row_data = self.resolve_surface_row(row)?;
                let row_id = self.types.intern_surface_row(row_data);
                self.types.recursive_surface(row_id)
            }
            TypeNode::Existential { trait_application, associated } => {
                let declaration = resolve_stable_declaration(&trait_application.declaration, self.projects)
                    .ok_or_else(|| MetadataExportError::StaticValue("unknown existential trait declaration".into()))?;
                let arguments = trait_application
                    .arguments
                    .iter()
                    .map(|&arg| self.resolve_type(arg))
                    .collect::<Result<Vec<_>, _>>()?;
                let mut bindings = Vec::with_capacity(associated.len());
                for binding in associated {
                    // Validation establishes owner equality and strict requirement order.
                    let requirement = crate::traits::AssociatedTypeRequirementId::new(declaration.clone(), binding.requirement.index);
                    bindings.push((requirement, self.resolve_type(binding.ty)?));
                }
                self.types.existential(crate::traits::TraitRef::new(declaration, arguments), bindings)
            }
            TypeNode::SurfaceSelf(depth) => self.types.surface_self(*depth),
            TypeNode::ExactCase { variant, enum_type } => {
                let owner = resolve_stable_declaration(&variant.owner, self.projects)
                    .ok_or_else(|| MetadataExportError::StaticValue("unknown exact-case enum declaration".into()))?;
                let selector = telos_common::selector::Selector::try_decode_exact(&variant.selector)
                    .map_err(|_| MetadataExportError::StaticValue("invalid exact-case variant selector".into()))?;
                let variant_id = crate::identity::VariantId::new(owner, selector);
                let enum_ty = self.resolve_type(*enum_type)?;
                self.types
                    .exact_case_type(&variant_id, enum_ty)
                    .map_err(|error| MetadataExportError::StaticValue(format!("invalid exact-case type: {error:?}")))?
            }
            TypeNode::Callable(callable) => {
                let mut parameters = Vec::with_capacity(callable.parameters.len());
                for parameter in callable.parameters.iter() {
                    use telos_type_meta::declaration::RestModeRef as R;
                    let rest = match parameter.exact_rest_mode() {
                        Some(R::None) => telos_ast::ast::RestMode::None,
                        Some(R::Positional) => telos_ast::ast::RestMode::Positional,
                        Some(R::Labeled) => telos_ast::ast::RestMode::Labeled,
                        Some(R::Complete) => telos_ast::ast::RestMode::Complete,
                        _ => {
                            return Err(MetadataExportError::StaticValue(
                                "callable metadata does not preserve the exact rest lane".into(),
                            ));
                        }
                    };
                    parameters.push(crate::types::store::CallableParameterType {
                        label: parameter.label.clone(),
                        ty: self.resolve_type(parameter.ty)?,
                        rest,
                        rest_value: parameter.rest_value,
                    });
                }
                let return_type = self.resolve_type(callable.return_type)?;
                self.types.callable(crate::types::store::CallableType {
                    parameters: parameters.into_boxed_slice(),
                    return_type,
                })
            }
            TypeNode::TypeMemberProjection(projection) => {
                use crate::types::type_member::{
                    ConstTerm, ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector,
                };
                use telos_type_meta::type_node::{TypeMemberArgumentRef, TypeMemberSelectorRef};
                if !matches!(self.bundle.kinds[entry.kind.0 as usize].node, telos_type_meta::kind::KindNode::Type) {
                    return Err(MetadataExportError::StaticValue("unsupported non-Type projection metadata".into()));
                }
                let subject = self.resolve_type(projection.subject)?;
                let selector = match &projection.selector {
                    TypeMemberSelectorRef::Named(name) => TypeMemberSelector::Named(name.clone()),
                    TypeMemberSelectorRef::Subscript => TypeMemberSelector::Subscript,
                    TypeMemberSelectorRef::Any => {
                        return Err(MetadataExportError::StaticValue("wildcard selector is invalid for type-member projection selector".into()));
                    }
                };
                let mut arguments = Vec::with_capacity(projection.arguments.len());
                for argument in projection.arguments.iter() {
                    arguments.push(match argument {
                        TypeMemberArgumentRef::Type(ty) => TypeMemberArgument::Type(self.resolve_type(*ty)?),
                        TypeMemberArgumentRef::ConstInt(value) => TypeMemberArgument::Const(ConstTerm::Int(value.clone())),
                        TypeMemberArgumentRef::SelectorPattern(pattern) => {
                            TypeMemberArgument::Const(ConstTerm::SelectorPattern(import_selector_pattern_argument(pattern)?))
                        }
                    });
                }
                let source_declaration = projection
                    .source_declaration
                    .as_ref()
                    .map(|source| {
                        let owner = resolve_stable_declaration(&source.owner, self.projects)
                            .ok_or_else(|| MetadataExportError::StaticValue("unknown type-member owner".into()))?;
                        Ok::<_, MetadataExportError>(TypeMemberDeclarationId::new(owner, TypeMemberSelector::Named(source.selector.clone())))
                    })
                    .transpose()?;
                self.types.type_member_projection(
                    TypeLevelProjection {
                        subject: ProjectionSubject::Type(subject),
                        selector,
                        arguments: arguments.into_boxed_slice(),
                        source_declaration,
                        viewer: None,
                    },
                    crate::types::id::KindId::TYPE,
                )
            }
            _ => return Err(MetadataExportError::StaticValue("unsupported type node in metadata import".into())),
        };

        self.type_map.insert(node_id, ty);
        Ok(ty)
    }

    fn resolve_surface_row(&mut self, row: &telos_type_meta::type_node::SurfaceRowRef) -> Result<crate::types::row::SurfaceRowData, MetadataExportError> {
        let mut entries = Vec::with_capacity(row.entries.len());
        for entry in row.entries.iter() {
            let selector = telos_common::selector::Selector::try_decode_exact(&entry.selector)
                .map_err(|e| MetadataExportError::StaticValue(format!("invalid surface selector: {e}")))?;
            let mut arms = Vec::with_capacity(entry.arms.len());
            for arm in entry.arms.iter() {
                arms.push(crate::types::row::SurfaceRouteArm {
                    signature: self.resolve_type(arm.signature)?,
                    is_final: arm.is_final,
                    routable: arm.routable,
                });
            }
            entries.push(crate::types::row::SurfaceRowEntry {
                selector,
                optional: entry.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let mut rest_entries = Vec::with_capacity(row.rest_entries.len());
        for rest in row.rest_entries.iter() {
            let domain = telos_common::selector::SurfaceRestDomain::try_decode(&rest.pattern)
                .map_err(|e| MetadataExportError::StaticValue(format!("invalid surface rest pattern: {e}")))?;
            let mut arms = Vec::with_capacity(rest.arms.len());
            for arm in rest.arms.iter() {
                arms.push(crate::types::row::SurfaceRouteArm {
                    signature: self.resolve_type(arm.signature)?,
                    is_final: arm.is_final,
                    routable: arm.routable,
                });
            }
            rest_entries.push(crate::types::row::SurfaceRestEntry {
                domain,
                optional: rest.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let tail = match &row.tail {
            telos_type_meta::type_node::SurfaceRowTailRef::Closed => crate::types::row::SurfaceRowTail::Closed,
            telos_type_meta::type_node::SurfaceRowTailRef::Open => crate::types::row::SurfaceRowTail::Open,
            telos_type_meta::type_node::SurfaceRowTailRef::Projection(proj) => crate::types::row::SurfaceRowTail::Projection(self.resolve_type(*proj)?),
            telos_type_meta::type_node::SurfaceRowTailRef::Parameter(_) => {
                return Err(MetadataExportError::StaticValue(
                    "parameterized surface row tail is not supported in static-value import".into(),
                ));
            }
        };
        crate::types::row::SurfaceRowData::new(entries, rest_entries, tail)
            .map_err(|e| MetadataExportError::StaticValue(format!("invalid imported surface row: {e}")))
    }

    /// Reconstructs one static value, and the values and types it mentions, on demand. Types and
    /// values reference each other, so import order follows the references, not table order.
    pub fn resolve_value(&mut self, node_id: StaticValueNodeId) -> Result<StaticValueRef, MetadataExportError> {
        self.ensure_validated()?;
        if let Some(&existing) = self.value_map.get(&node_id) {
            return Ok(existing);
        }
        let bundle = self.bundle;
        let entry = bundle
            .static_values
            .get(node_id.0 as usize)
            .ok_or_else(|| MetadataExportError::StaticValue("invalid static value node index".into()))?;
        let val_ref = match &entry.node {
            StaticValueNode::Unit => self.store.intern_unit(),
            StaticValueNode::Bool(b) => self.store.intern_bool(*b),
            StaticValueNode::Char(c) => self.store.intern_char(*c),
            StaticValueNode::Int(i) => self.store.intern_int(i.to_bigint()),
            StaticValueNode::FloatBits(bits) => self.store.intern_float(StaticFloat::from_bits(*bits)),
            StaticValueNode::Range(range) => self.store.intern_range((**range).clone()),
            StaticValueNode::String(s) => self.store.intern_string(s),
            StaticValueNode::Symbol(s) => self.store.intern_symbol(s),
            StaticValueNode::SelectorPattern(encoded) => {
                let pattern = telos_common::selector::SelectorPattern::try_decode_pattern(encoded)
                    .map_err(|_| MetadataExportError::StaticValue("invalid static selector pattern".into()))?;
                self.store.intern_selector_pattern(pattern)
            }
            StaticValueNode::Type(node) => {
                let ty = self.resolve_type(*node)?;
                self.store
                    .intern_type(ty, self.types)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            StaticValueNode::StaticTerm(node) => {
                let ty = self.resolve_type(*node)?;
                self.store
                    .intern_static_term(ty, self.types)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            StaticValueNode::Tuple(elements) => {
                let children = elements.iter().map(|id| self.resolve_value(*id)).collect::<Result<Vec<_>, _>>()?;
                self.store.intern_tuple(children).map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            StaticValueNode::LabeledTuple { positionals, labeled } => {
                let positionals = positionals.iter().map(|id| self.resolve_value(*id)).collect::<Result<Vec<_>, _>>()?;
                let labeled = labeled
                    .iter()
                    .map(|(label, id)| {
                        let value = self.resolve_value(*id)?;
                        Ok((self.store.intern_symbol_id(label), value))
                    })
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                self.store
                    .intern_tuple_lanes(positionals, labeled)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            StaticValueNode::Sequence {
                family: _,
                result_type,
                elements,
            } => {
                let children = elements.iter().map(|id| self.resolve_value(*id)).collect::<Result<Vec<_>, _>>()?;
                let res_ty = self.resolve_type(*result_type)?;
                self.store
                    .intern_sequence(res_ty, children, self.types)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            StaticValueNode::Record(fields) => {
                let rec_fields = fields
                    .iter()
                    .map(|(k, v)| Ok((from_field_key_ref(k), self.resolve_value(*v)?)))
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                self.store
                    .intern_record(rec_fields)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            StaticValueNode::Pack { positionals, labeled } => {
                let pos = positionals.iter().map(|id| self.resolve_value(*id)).collect::<Result<Vec<_>, _>>()?;
                let lab = labeled
                    .iter()
                    .map(|(lbl, id)| {
                        let value = self.resolve_value(*id)?;
                        Ok((self.store.intern_symbol_id(lbl), value))
                    })
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                self.store.intern_pack(pos, lab).map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            StaticValueNode::Data {
                owner,
                result_type,
                components,
            } => {
                let res_ty = self.resolve_type(*result_type)?;
                let decl =
                    resolve_stable_declaration(owner, self.projects).ok_or_else(|| MetadataExportError::StaticValue("unknown data owner in import".into()))?;
                let constructor = crate::identity::DataConstructorId::new(decl.clone());
                let comp_values = components
                    .iter()
                    .map(|(comp, val_id)| Ok((DataComponentId::new(decl.clone(), comp.index), self.resolve_value(*val_id)?)))
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                self.store
                    .intern_data_reconstructed(decl, constructor, res_ty, comp_values)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
            StaticValueNode::Variant { variant, result_type, fields } => {
                let res_ty = self.resolve_type(*result_type)?;
                let decl = resolve_stable_declaration(&variant.owner, self.projects)
                    .ok_or_else(|| MetadataExportError::StaticValue("unknown variant owner in import".into()))?;
                let selector = Selector::try_decode_exact(&variant.selector).map_err(|e| MetadataExportError::StaticValue(e.to_string()))?;
                let var_id = VariantId::new(decl, selector);
                let field_values = fields
                    .iter()
                    .map(|(f, val_id)| Ok((VariantFieldId::new(var_id.clone(), f.index), self.resolve_value(*val_id)?)))
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                self.store
                    .intern_variant_reconstructed(var_id, res_ty, field_values)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
            }
        };
        self.value_map.insert(node_id, val_ref);
        Ok(val_ref)
    }

    pub fn import_all(mut self, constants_table: &mut StaticConstantTable) -> Result<Vec<StaticValueRef>, MetadataExportError> {
        self.ensure_validated()?;

        // Reconstruct static values; types they mention are resolved on demand:
        for index in 0..self.bundle.static_values.len() {
            self.resolve_value(StaticValueNodeId(index as u32))?;
        }

        // Reconstruct static constants:
        for constant in self.bundle.static_constants.iter() {
            let module = resolve_stable_module(&constant.id.module, self.projects)
                .ok_or_else(|| MetadataExportError::StaticValue("unknown module in imported constant".into()))?;
            let id = StaticConstantId::new(module, &*constant.id.name);
            let val_ref = self
                .value_map
                .get(&constant.value)
                .copied()
                .ok_or_else(|| MetadataExportError::StaticValue("unknown value index in imported constant".into()))?;
            let origin = ImportedStaticConstantOrigin {
                provider: constant.id.clone(),
                value_fingerprint: constant.value_fingerprint,
                dependency_fingerprint: constant.dependency_fingerprint,
            };
            let product = Arc::new(StaticConstantProduct::for_imported(id, val_ref, origin));
            constants_table.insert(product);
        }

        Ok(self.value_map.values().copied().collect())
    }
}

#[cfg(test)]
mod stable_module_identity_tests {
    use super::resolve_stable_module;
    use std::fs;
    use telos_modules::ProjectUniverse;
    use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ProjectIdentity};
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::identity::{StableModuleRef, StableProjectRef};
    use tempfile::TempDir;

    fn loaded_project() -> (TempDir, ProjectUniverse, StableModuleRef) {
        let temp = TempDir::new().expect("create temporary project");
        let root = temp.path().join("project");
        fs::create_dir_all(root.join("src")).expect("create source root");
        fs::write(
            root.join("Archon.toml"),
            "[package]\nname = \"sample\"\nnamespace = \"sample\"\nversion = \"1.0.0\"\n[lib]\n",
        )
        .expect("write manifest");
        fs::write(root.join("src/.telos"), "").expect("write package root");

        let mut projects = ProjectUniverse::new();
        let project_id = projects.load_root(root.join("Archon.toml")).expect("load project");
        let project = projects.get_project(project_id).expect("loaded project exists");
        let stable_module = StableModuleRef {
            project: StableProjectRef::SourceArtifact {
                logical_uri: project.source_identity.0.to_string_lossy().into_owned().into_boxed_str(),
                source_fingerprint: Fingerprint128(project.revision_fingerprint().0),
            },
            path: Box::new(["sample".into()]),
        };
        (temp, projects, stable_module)
    }

    #[test]
    fn source_artifact_resolution_checks_uri_and_source_fingerprint() {
        let (_temp, projects, stable_module) = loaded_project();
        let components = vec![ModuleComponent::from_identifier("sample").expect("module component")];
        let expected = ModuleId {
            project: ProjectIdentity::Resolved(projects.projects()[0].id),
            path: ModulePath::from_components(components),
        };
        assert_eq!(resolve_stable_module(&stable_module, &projects), Some(expected));

        let mut stale = stable_module;
        if let StableProjectRef::SourceArtifact { source_fingerprint, .. } = &mut stale.project {
            source_fingerprint.0[0] ^= 1;
        }
        assert_eq!(
            resolve_stable_module(&stale, &projects),
            None,
            "matching URI cannot authorize a stale fingerprint"
        );
    }

    #[test]
    fn only_exact_builtin_identity_resolves_and_session_identity_fails_closed() {
        let builtin = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.0".into(),
            },
            path: Box::new([]),
        };
        assert_eq!(resolve_stable_module(&builtin, &ProjectUniverse::new()), Some(ModuleId::universe_root()));

        let wrong_version = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.1".into(),
            },
            path: Box::new([]),
        };
        assert_eq!(resolve_stable_module(&wrong_version, &ProjectUniverse::new()), None);

        let session = StableModuleRef {
            project: StableProjectRef::Session {
                session_fingerprint: Fingerprint128::ZERO,
            },
            path: Box::new([]),
        };
        assert_eq!(resolve_stable_module(&session, &ProjectUniverse::new()), None);
    }
}
