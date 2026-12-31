//! Compiler-owned, protocol-neutral semantic queries for editor features.

pub use crate::access::{AccessContext, DeclarationAccessOrigin, is_member_accessible};
use crate::advisory::{AdvisoryFact, ValueShape, advisory_shape_from_formal};
use crate::identity::{CallableId, DataComponentId, DeclarationId, DispatchSide, FieldId, ModuleId, SemanticTargetId, SourceOwner, SourceSiteId};
use crate::impls::receiver_effective_conditional_members;
use crate::prelude::PreludeTypeMap;
use crate::presentation::{CallablePresentation, FieldPresentation, FormalFactStatus, FormalPresentation, TypePresenter, present_declared_type};
use crate::snapshot::SemanticSnapshot;
use crate::source_index::{SourceBindingInfo, SourceBindingKind};
use crate::surface::MemberVisibility;
use crate::trait_dispatch::{TraitDispatchResolution, selected_callable, target_family_for_receiver};
use crate::types::evidence::TypeKnowledge;
use crate::types::relation::TypeHierarchy;
use crate::types::store::{TypeData, TypeStore};
use std::collections::BTreeSet;
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorSlot};

/// Dispatch classification for a typed route hover.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RouteDispatchView {
    /// One arm is selected statically.
    Static,
    /// Multiple arms remain viable and require residual runtime dispatch.
    Residual,
    /// Cursor sits directly on one declaration arm.
    DeclarationArm,
    /// Multiple distinct selectors share a base name.
    SelectorOverloads,
}

/// Dispatch status of one signature candidate inside an active call site.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RouteDispatchStatus {
    /// Statically selected arm/callable.
    Selected,
    /// Candidate arm requiring residual dispatch.
    CandidateResidual,
    /// Candidate eliminated by written labels/arity.
    Eliminated,
}

/// Protocol-neutral summary of one arm inside a typed route.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteArmPresentation {
    pub index: usize,
    pub signature_text: String,
    pub return_type: String,
    pub predicates: Vec<String>,
    pub is_final: bool,
    pub is_intrinsic: bool,
    pub declaration_range: Option<SourceRange>,
}

/// Protocol-neutral hover view over a typed route entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteHoverView {
    pub domain_name: String,
    pub selector_encoded: String,
    pub discriminating_slots: Vec<u16>,
    pub dispatch: RouteDispatchView,
    pub arms: Vec<RouteArmPresentation>,
    pub sibling_selectors: Vec<String>,
}

/// One ranked signature candidate for a call site.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignatureCandidate {
    pub callable: CallableId,
    pub route_arm_index: Option<usize>,
    pub dispatch_status: RouteDispatchStatus,
    pub match_rank: u32,
}

/// Dispatch side used while resolving an editor receiver.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReceiverMode {
    Instance,
    Class,
}

/// One canonical declaration alternative for a possibly-union receiver.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiverAlternative {
    pub declaration: DeclarationId,
    pub mode: ReceiverMode,
    /// The formal receiver type, when the semantic product retained one.
    /// Declaration-only alternatives remain valid for syntax recovery and
    /// cannot expose generic conditional members without this evidence.
    pub receiver_type: Option<crate::types::id::TypeId>,
}

/// Conservative receiver result. Unknown or unsupported shapes produce no
/// alternatives instead of guessed members.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedReceiver {
    pub alternatives: Arc<[ReceiverAlternative]>,
}

/// Canonical member target returned to protocol adapters.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EditorMemberTarget {
    Callable(CallableId),
    DataComponent(DataComponentId),
    Field(FieldId),
}

/// One visible canonical member, without protocol-specific labels or ranges.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorMember {
    pub target: EditorMemberTarget,
    pub owner: DeclarationId,
    pub visibility: MemberVisibility,
}

/// Structural prefix of a call being written. This is intentionally
/// protocol-neutral: syntax recovery supplies only slots already present in
/// source, while semantic candidate selection remains compiler-owned.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PartialCallPattern {
    pub base: SelectorBase,
    pub kind: SelectorKind,
    pub written_slots: Arc<[SelectorSlot]>,
}

impl PartialCallPattern {
    pub fn from_selector_prefix(selector: &Selector) -> Self {
        Self {
            base: selector.base.clone(),
            kind: selector.kind,
            written_slots: Arc::from(selector.slots.to_vec()),
        }
    }
}

/// One compiler-owned visible symbol and its canonical target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VisibleSymbol {
    pub name: Box<str>,
    pub target: SemanticTargetId,
    /// Declaration site in the current source shard, when this symbol is
    /// introduced locally. Canonical prelude symbols deliberately have no
    /// fabricated local declaration site.
    pub local_declaration_site: Option<SourceSiteId>,
}

/// Compiler-owned presentation metadata for a canonical native callable.
///
/// This deliberately projects only protocol-neutral documentation metadata;
/// clients do not need direct access to the native surface catalog.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeCallablePresentation {
    pub documentation: Option<&'static str>,
    pub conceptual: Option<&'static str>,
}

/// Compiler-owned category for a source type hint.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EditorTypeHintKind {
    Binding,
    Parameter,
    Field,
    Return,
}

/// Protocol-neutral type hint projection.
///
/// Formal and advisory channels remain separate. An advisory shape may explain
/// an otherwise unknown formal position, but it never replaces formal truth.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorTypeHint {
    pub kind: EditorTypeHintKind,
    pub source_range: SourceRange,
    pub insertion_offset: usize,
    pub target: Option<SemanticTargetId>,
    pub formal: Option<FormalPresentation>,
    pub advisory: Option<AdvisoryFact>,
}

/// Protocol-neutral definition location. Module locations carry canonical
/// identity only; URI and range presentation belongs to protocol adapters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SemanticDefinitionLocation {
    SourceSite(SourceSiteId),
    Module(ModuleId),
}

/// Reference search domain distinguishing lexical occurrences from remote definitions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReferenceDomain {
    Lexical,
    Semantic,
}

/// Unified view of rename targets and references.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenameTargetView<'a> {
    pub lexical_target: &'a SemanticTargetId,
    pub semantic_target: Option<&'a SemanticTargetId>,
    pub definitions: &'a [SourceSiteId],
    pub lexical_references: &'a [SourceSiteId],
    pub semantic_references: &'a [SourceSiteId],
}

/// Read-only editor query facade over one immutable semantic snapshot.
#[derive(Clone, Copy, Debug)]
pub struct EditorSemanticQuery<'a> {
    snapshot: &'a SemanticSnapshot,
}

impl<'a> EditorSemanticQuery<'a> {
    pub(crate) fn new(snapshot: &'a SemanticSnapshot) -> Self {
        Self { snapshot }
    }

    /// Returns compiler-owned protocol-neutral presentation for one callable.
    pub fn callable_presentation(&self, callable: &CallableId) -> Option<CallablePresentation> {
        let signature = self.snapshot.callable_signatures.get(callable)?;
        let source = self.snapshot.source_index.callable_source(callable);
        let presenter = TypePresenter::new(&self.snapshot.store);
        Some(CallablePresentation::from_signature(signature, source, &presenter))
    }

    /// Returns compiler-owned protocol-neutral presentation for one field.
    pub fn field_presentation(&self, field: &FieldId) -> Option<FieldPresentation> {
        let signature = self.snapshot.field_signatures.get(field)?;
        let presenter = TypePresenter::new(&self.snapshot.store);
        Some(FieldPresentation::from_signature(signature, &presenter))
    }

    /// Returns the documentation record for a canonical semantic owner, if any.
    pub fn documentation(&self, owner: &crate::documentation::DocumentationOwnerId) -> Option<&'a crate::documentation::DocumentationRecord> {
        self.snapshot.documentation_of(owner)
    }

    /// Returns documentation for a callable by canonical callable identity.
    pub fn callable_documentation(&self, callable: &CallableId) -> Option<&'a crate::documentation::DocumentationRecord> {
        self.snapshot
            .documentation_of(&crate::documentation::DocumentationOwnerId::Callable(callable.clone()))
    }

    /// Returns documentation for a declaration by canonical declaration identity.
    pub fn declaration_documentation(&self, declaration: &DeclarationId) -> Option<&'a crate::documentation::DocumentationRecord> {
        self.snapshot
            .documentation_of(&crate::documentation::DocumentationOwnerId::Declaration(declaration.clone()))
    }

    /// Returns documentation for a module by canonical module identity.
    pub fn module_documentation(&self, module: &ModuleId) -> Option<&'a crate::documentation::DocumentationRecord> {
        self.snapshot
            .documentation_of(&crate::documentation::DocumentationOwnerId::Module(module.clone()))
    }

    /// Returns documentation for a field by canonical field identity.
    pub fn field_documentation(&self, field: &FieldId) -> Option<&'a crate::documentation::DocumentationRecord> {
        self.snapshot
            .documentation_of(&crate::documentation::DocumentationOwnerId::Field(field.clone()))
    }

    /// Returns documentation for a target by semantic target identity.
    pub fn target_documentation(&self, target: &crate::identity::SemanticTargetId) -> Option<&'a crate::documentation::DocumentationRecord> {
        let owner = crate::documentation::DocumentationOwnerId::try_from(target).ok()?;
        self.documentation(&owner)
    }

    /// Returns compiler-owned type hints within one source range.
    ///
    /// Annotation truth, canonical declaration/binding identity, and the formal
    /// versus advisory distinction are decided here. Protocol adapters may
    /// suppress hints for presentation preferences but must not reconstruct
    /// semantic eligibility from the AST.
    pub fn type_hints(&self, module: &ModuleId, visible: SourceRange) -> Vec<EditorTypeHint> {
        let Some(source) = self.snapshot.source_index.module(module) else {
            return Vec::new();
        };
        let presenter = TypePresenter::new(&self.snapshot.store);
        let mut hints = Vec::new();

        for binding in source.structure.bindings.values() {
            if matches!(
                binding.kind,
                SourceBindingKind::Import | SourceBindingKind::MethodParameter | SourceBindingKind::SetterParameter | SourceBindingKind::IndexParameter
            ) || binding.has_explicit_annotation
                || !ranges_overlap(binding.declaration_range, visible)
            {
                continue;
            }
            let formal = self.formal_binding_presentation(&binding.declaration_site, &presenter);
            let advisory = self.snapshot.advisory_fact(&binding.declaration_site).cloned();
            if !type_hint_has_usable_evidence(formal.as_ref(), advisory.as_ref()) {
                continue;
            }
            hints.push(EditorTypeHint {
                kind: EditorTypeHintKind::Binding,
                source_range: binding.declaration_range,
                insertion_offset: binding.declaration_range.end,
                target: source.structure.target_for(&binding.declaration_site).cloned(),
                formal,
                advisory,
            });
        }

        for field in source.structure.field_sources.values() {
            if field.has_explicit_annotation || !ranges_overlap(field.name_range, visible) {
                continue;
            }
            let formal = self
                .snapshot
                .field_signatures
                .get(&field.id)
                .map(|signature| present_declared_type(&signature.declared_type, &presenter));
            let advisory = self.snapshot.advisory.field(&field.id).cloned();
            if !type_hint_has_usable_evidence(formal.as_ref(), advisory.as_ref()) {
                continue;
            }
            hints.push(EditorTypeHint {
                kind: EditorTypeHintKind::Field,
                source_range: field.name_range,
                insertion_offset: field.name_range.end,
                target: Some(SemanticTargetId::Field(field.id.clone())),
                formal,
                advisory,
            });
        }

        for callable in source.structure.callable_sources.values() {
            let Some(signature) = self.snapshot.callable_signatures.get(&callable.id) else {
                continue;
            };
            let advisory = self.snapshot.advisory_callable(&callable.id);

            for parameter in signature.parameters.iter() {
                let Some(site) = callable.parameter_sites.get(&parameter.id) else {
                    continue;
                };
                let Some(binding) = source.structure.bindings.get(site) else {
                    continue;
                };
                if binding.has_explicit_annotation || !ranges_overlap(binding.declaration_range, visible) {
                    continue;
                }
                let formal = Some(present_declared_type(&parameter.declared_type, &presenter));
                let advisory = advisory
                    .and_then(|summary| summary.parameters.iter().find(|(slot, _)| slot == &parameter.id).map(|(_, fact)| fact))
                    .cloned();
                if !type_hint_has_usable_evidence(formal.as_ref(), advisory.as_ref()) {
                    continue;
                }
                hints.push(EditorTypeHint {
                    kind: EditorTypeHintKind::Parameter,
                    source_range: binding.declaration_range,
                    insertion_offset: binding.declaration_range.end,
                    target: source.structure.target_for(site).cloned(),
                    formal,
                    advisory,
                });
            }

            if callable.has_explicit_return_annotation {
                continue;
            }
            let insertion_offset = source
                .structure
                .callable_body_ranges
                .get(&callable.id)
                .map_or(callable.declaration_range.end, |range| range.end);
            if insertion_offset < visible.start || insertion_offset > visible.end {
                continue;
            }
            let formal = Some(presenter.present_knowledge(&signature.published_return_knowledge()));
            let advisory = advisory.map(|summary| summary.return_fact.clone());
            if !type_hint_has_usable_evidence(formal.as_ref(), advisory.as_ref()) {
                continue;
            }
            hints.push(EditorTypeHint {
                kind: EditorTypeHintKind::Return,
                source_range: callable.declaration_range,
                insertion_offset,
                target: Some(SemanticTargetId::Callable(callable.id.clone())),
                formal,
                advisory,
            });
        }

        hints.sort_by_key(|hint| (hint.insertion_offset, hint.kind));
        hints
    }

    fn formal_binding_presentation(&self, site: &SourceSiteId, presenter: &TypePresenter<'_>) -> Option<FormalPresentation> {
        let fact_ref = self.snapshot.formal_fact_for_site(site)?;
        let fact_site = self.snapshot.formal_fact(&fact_ref)?;
        let knowledge = match &fact_ref {
            crate::presentation::FormalFactRef::Binding { callable, binding } => self.snapshot.formal_binding(callable, *binding)?.current.clone(),
            _ => return None,
        };
        Some(match fact_site.status {
            FormalFactStatus::Ready => presenter.present_knowledge(&knowledge),
            FormalFactStatus::Unknown => FormalPresentation::Unknown,
            FormalFactStatus::Dynamic => FormalPresentation::Dynamic,
            FormalFactStatus::Invalid | FormalFactStatus::InvalidMultiple => FormalPresentation::Invalid,
            FormalFactStatus::Blocked => FormalPresentation::Blocked,
            FormalFactStatus::Cancelled => FormalPresentation::Cancelled,
            FormalFactStatus::BudgetExceeded => FormalPresentation::BudgetExceeded,
            FormalFactStatus::InternalFailure => FormalPresentation::InternalFailure,
            FormalFactStatus::Partial => FormalPresentation::Partial,
        })
    }

    /// Returns compiler-owned native presentation metadata for one callable.
    pub fn native_callable_presentation(&self, callable: &CallableId) -> Option<NativeCallablePresentation> {
        let signature = self.snapshot.callable_signatures.get(callable)?;
        let native_id = signature.native_id?;
        let record = telos_native_surface::NATIVE_SURFACE_CATALOG.find(native_id.0)?;
        Some(NativeCallablePresentation {
            documentation: record.docs(),
            conceptual: record.conceptual(),
        })
    }

    /// Returns exact canonical target at a source position.
    pub fn target_at(&self, module: &ModuleId, offset: usize) -> Option<SemanticTargetId> {
        let occurrence = self.snapshot.occurrence_at(module, offset)?;
        occurrence
            .target
            .cloned()
            .or_else(|| self.snapshot.advisory.target(&occurrence.occurrence.site).map(|target| target.target.clone()))
    }

    /// Returns declaration sites for one canonical target.
    pub fn definition_sites(&self, target: &SemanticTargetId) -> &'a [SourceSiteId] {
        self.snapshot.source_index.references().definitions(target)
    }

    /// Returns canonical definition locations, following imported binding
    /// provenance to the upstream declaration or module when available.
    pub fn definition_locations(&self, target: &SemanticTargetId) -> Vec<SemanticDefinitionLocation> {
        if let SemanticTargetId::Binding(site) = target
            && let Some(origin) = self
                .snapshot
                .source_index
                .module_for_site(site)
                .and_then(|module| module.structure.import_origin(site))
        {
            return self.definition_locations(&origin.remote_target);
        }
        match target {
            SemanticTargetId::Module(module) => self
                .snapshot
                .module_queries()
                .definition_source(module)
                .is_some()
                .then(|| SemanticDefinitionLocation::Module(module.clone()))
                .into_iter()
                .collect(),
            SemanticTargetId::Callable(callable) => {
                let sites = self.definition_sites(target);
                if !sites.is_empty() {
                    return sites.iter().cloned().map(SemanticDefinitionLocation::SourceSite).collect();
                }
                if let Some(product) = self.snapshot.constructor_initializations.get(callable)
                    && product.origin == crate::signature::ConstructorOrigin::SourceInitializer
                {
                    let initializer_target = SemanticTargetId::Callable(product.initializer.clone());
                    return self
                        .definition_sites(&initializer_target)
                        .iter()
                        .cloned()
                        .map(SemanticDefinitionLocation::SourceSite)
                        .collect();
                }
                if let crate::identity::CallableOwnerId::Declaration(owner) = &callable.owner
                    && callable.side == DispatchSide::Instance
                    && callable.selector.kind == telos_common::selector::SelectorKind::Getter
                    && let Some(getter_name) = callable.selector.name()
                    && let Some(data_info) = self.snapshot.data_semantics.get(owner)
                    && let Some(component) = data_info.components.iter().find(|c| c.is_projectable() && c.local_name.as_ref() == getter_name)
                {
                    let component_target = SemanticTargetId::DataComponent(component.id.clone());
                    return self
                        .definition_sites(&component_target)
                        .iter()
                        .cloned()
                        .map(SemanticDefinitionLocation::SourceSite)
                        .collect();
                }
                Vec::new()
            }
            _ => self
                .definition_sites(target)
                .iter()
                .cloned()
                .map(SemanticDefinitionLocation::SourceSite)
                .collect(),
        }
    }

    /// Returns reference sites for one canonical target in the given domain.
    pub fn reference_sites_in_domain(&self, target: &SemanticTargetId, domain: ReferenceDomain) -> &'a [SourceSiteId] {
        match domain {
            ReferenceDomain::Lexical => self.snapshot.source_index.references().lexical_references(target),
            ReferenceDomain::Semantic => self.snapshot.source_index.references().semantic_references(target),
        }
    }

    /// Returns non-declaration reference sites for one canonical target.
    pub fn reference_sites(&self, target: &SemanticTargetId) -> Vec<SourceSiteId> {
        self.default_reference_sites(target).to_vec()
    }

    /// Returns slice of default reference sites for one canonical target.
    pub fn default_reference_sites(&self, target: &SemanticTargetId) -> &'a [SourceSiteId] {
        match target {
            SemanticTargetId::Binding(_) => self.reference_sites_in_domain(target, ReferenceDomain::Lexical),
            _ => self.reference_sites_in_domain(target, ReferenceDomain::Semantic),
        }
    }

    /// Returns rename target view containing lexical and semantic target identities and reference sets.
    pub fn rename_target_view(&self, site: &SourceSiteId) -> Option<RenameTargetView<'a>> {
        let lexical_target = self.snapshot.source_index.target_for(site)?;
        let semantic_target = match lexical_target {
            SemanticTargetId::Binding(binding_site) => self
                .snapshot
                .source_index
                .module_for_site(binding_site)
                .and_then(|module| module.structure.import_origin(binding_site))
                .map(|origin| &origin.remote_target),
            _ => None,
        };
        let refs = self.snapshot.source_index.references();
        Some(RenameTargetView {
            lexical_target,
            semantic_target,
            definitions: refs.definitions(lexical_target),
            lexical_references: refs.lexical_references(lexical_target),
            semantic_references: semantic_target.map_or(&[][..], |t| refs.semantic_references(t)),
        })
    }

    /// Searches workspace symbols using the incrementally maintained index.
    pub fn workspace_symbols(&self, query: &str, limit: usize) -> Vec<&'a crate::source_index::symbol::WorkspaceSymbolEntry> {
        self.snapshot.source_index.workspace_symbols().search(query, limit)
    }

    /// Returns lexical access context from the canonical source owner.
    pub fn access_context_at(&self, module: &ModuleId, offset: usize) -> AccessContext {
        let caller_package = self.snapshot.module_queries().owning_package(module);
        let owner = self.snapshot.source_site_at(module, offset).map(|site| &site.id.owner);
        match owner {
            Some(SourceOwner::Callable(callable)) => AccessContext::with_provenance(
                callable.try_declaration_owner().cloned(),
                Some(callable.clone()),
                Some(module.clone()),
                Some(caller_package),
                Some(module.project),
            ),
            _ => AccessContext::with_provenance(None, None, Some(module.clone()), Some(caller_package), Some(module.project)),
        }
    }

    /// Resolves a receiver from exact formal/advisory products at a source
    /// range. No request-time AST inference or name guessing is performed.
    pub fn resolve_receiver_at(&self, module: &ModuleId, range: SourceRange) -> Option<ResolvedReceiver> {
        let source = self.snapshot.source_index.module(module)?;
        let occurrence_site = self.snapshot.occurrence_at(module, range.start).map(|view| view.occurrence.site.clone());
        let expression_site = self
            .snapshot
            .source_index
            .expression_site_at(module, range.end.saturating_sub(1))
            .or_else(|| self.snapshot.source_index.expression_site_at(module, range.start))
            .map(|site| site.id.clone());
        let site = expression_site.clone().or(occurrence_site.clone());
        if let Some(receiver) = self.receiver_for_source_range(module, range) {
            return Some(receiver);
        }
        let range_target = self
            .snapshot
            .source_index
            .module(module)?
            .occurrences
            .all()
            .iter()
            .filter(|occurrence| range.start <= occurrence.range.start && occurrence.range.end <= range.end)
            .filter_map(|occurrence| {
                self.snapshot
                    .source_index
                    .target_for(&occurrence.site)
                    .cloned()
                    .or_else(|| self.snapshot.advisory.target(&occurrence.site).map(|target| target.target.clone()))
            })
            .find(|target| matches!(target, SemanticTargetId::Declaration(_)));
        let target = range_target.or_else(|| {
            site.as_ref()
                .and_then(|site| self.snapshot.source_index.target_for(site))
                .cloned()
                .or_else(|| occurrence_site.as_ref().and_then(|site| self.snapshot.source_index.target_for(site)).cloned())
        });
        let target_site = target.as_ref().and_then(|target| match target {
            SemanticTargetId::Binding(binding) => Some(binding),
            SemanticTargetId::ModuleBinding(symbol) if &symbol.module == module => source
                .structure
                .bindings
                .values()
                .find(|binding| binding.name.as_ref() == symbol.name.as_ref())
                .map(|binding| &binding.declaration_site),
            _ => None,
        });
        let advisory_shape_for_site = |site: &SourceSiteId| {
            self.snapshot
                .advisory_fact(site)
                .filter(|fact| !matches!(fact.shape, ValueShape::Unknown))
                .map(|fact| fact.shape.clone())
        };
        let receiver_type = expression_site
            .as_ref()
            .and_then(|site| self.formal_type_for_site(site))
            .or_else(|| target_site.and_then(|site| self.formal_type_for_site(site)))
            .or_else(|| self.formal_type_at(module, range.start));
        let shape = expression_site
            .as_ref()
            .and_then(|site| self.formal_shape_for_site(site))
            .or_else(|| expression_site.as_ref().and_then(advisory_shape_for_site))
            .or_else(|| target_site.and_then(|site| self.formal_shape_for_site(site)))
            .or_else(|| target_site.and_then(advisory_shape_for_site))
            .or_else(|| self.formal_shape_at(module, range.start))
            .or_else(|| occurrence_site.as_ref().and_then(advisory_shape_for_site))
            .or_else(|| match target.as_ref() {
                Some(SemanticTargetId::Module(module)) => Some(ValueShape::Module(module.clone())),
                Some(SemanticTargetId::Declaration(declaration)) => Some(ValueShape::ClassObject(declaration.clone())),
                _ => None,
            });
        let mut alternatives = Vec::new();
        let mode_hint = shape.as_ref().and_then(receiver_mode_for_shape);
        if let Some(receiver_type) = receiver_type {
            collect_receiver_alternatives_from_type(&self.snapshot.store, receiver_type, mode_hint, &mut alternatives);
        }
        if alternatives.is_empty()
            && let Some(ref shape) = shape
        {
            collect_receiver_alternatives(shape, &mut alternatives);
        }
        if alternatives.is_empty()
            && let Some(SemanticTargetId::Declaration(declaration)) = target.as_ref()
        {
            alternatives.push(ReceiverAlternative {
                declaration: declaration.clone(),
                mode: ReceiverMode::Class,
                receiver_type: None,
            });
        }
        alternatives.sort_by(|left, right| (&left.declaration, left.mode as u8).cmp(&(&right.declaration, right.mode as u8)));
        alternatives.dedup();
        (!alternatives.is_empty()).then(|| ResolvedReceiver {
            alternatives: Arc::from(alternatives.into_boxed_slice()),
        })
    }

    /// Resolves a receiver range to a target module when the receiver denotes
    /// an imported module alias or `currentModule`.
    pub fn resolve_module_receiver_at(&self, module: &ModuleId, range: SourceRange) -> Option<ModuleId> {
        let source = self.snapshot.source_index.module(module)?;
        let occurrence_site = self.snapshot.occurrence_at(module, range.start).map(|view| view.occurrence.site.clone());
        let expression_site = self
            .snapshot
            .source_index
            .expression_site_at(module, range.end.saturating_sub(1))
            .or_else(|| self.snapshot.source_index.expression_site_at(module, range.start))
            .map(|site| site.id.clone());
        for site in [expression_site.as_ref(), occurrence_site.as_ref()].into_iter().flatten() {
            if let Some(target) = self.snapshot.source_index.target_for(site) {
                match target {
                    SemanticTargetId::Module(target_module) => return Some(target_module.clone()),
                    SemanticTargetId::Binding(binding_site) => {
                        if let Some(origin) = self
                            .snapshot
                            .source_index
                            .module_for_site(binding_site)
                            .and_then(|m| m.structure.import_origin(binding_site))
                            && let SemanticTargetId::Module(target_module) = &origin.remote_target
                        {
                            return Some(target_module.clone());
                        }
                    }
                    _ => {}
                }
            }
            if let Some(ValueShape::Module(target_module)) = self.formal_shape_for_site(site) {
                return Some(target_module);
            }
            if let Some(fact) = self.snapshot.advisory_fact(site)
                && let ValueShape::Module(target_module) = &fact.shape
            {
                return Some(target_module.clone());
            }
        }
        for occurrence in source
            .occurrences
            .all()
            .iter()
            .filter(|occurrence| range.start <= occurrence.range.start && occurrence.range.end <= range.end)
        {
            if let Some(SemanticTargetId::Module(target_module)) = self.snapshot.source_index.target_for(&occurrence.site) {
                return Some(target_module.clone());
            }
        }
        None
    }

    fn receiver_for_source_site(&self, module: &ModuleId, site: &Option<SourceSiteId>) -> Option<ResolvedReceiver> {
        let site = site.as_ref()?;
        let kind = self.snapshot.source_index.module(module)?.structure.receiver_kind(site)?;
        let SourceOwner::Callable(callable) = &site.owner else {
            return None;
        };
        let declaration = match kind {
            crate::source_index::SourceReceiverKind::SelfValue => callable.try_declaration_owner().cloned()?,
            crate::source_index::SourceReceiverKind::SelfClassObject => callable.try_declaration_owner().cloned()?,
            crate::source_index::SourceReceiverKind::SuperValue => self.snapshot.hierarchy.superclass(callable.try_declaration_owner()?).cloned()?,
        };
        let receiver_type = self.formal_type_for_site(site);
        let mode_hint = if kind == crate::source_index::SourceReceiverKind::SelfClassObject {
            Some(ReceiverMode::Class)
        } else {
            self.formal_shape_for_site(site).and_then(|shape| receiver_mode_for_shape(&shape))
        };
        let mut alternatives = Vec::new();
        if let Some(receiver_type) = receiver_type {
            collect_receiver_alternatives_from_type(&self.snapshot.store, receiver_type, mode_hint, &mut alternatives);
        }
        if alternatives.is_empty() {
            alternatives.push(ReceiverAlternative {
                declaration,
                mode: mode_hint.unwrap_or(ReceiverMode::Instance),
                receiver_type: None,
            });
        }
        Some(ResolvedReceiver {
            alternatives: Arc::from(alternatives.into_boxed_slice()),
        })
    }

    fn receiver_for_source_range(&self, module: &ModuleId, range: SourceRange) -> Option<ResolvedReceiver> {
        let source = self.snapshot.source_index.module(module)?;
        for site in source.structure.receiver_kinds.keys() {
            let receiver_site = source.structure.site(site)?;
            if receiver_site.range.start < range.start || receiver_site.range.end > range.end {
                continue;
            }
            let callable = source
                .structure
                .callable_body_ranges
                .iter()
                .filter(|(_, range)| range.contains(receiver_site.range.start))
                .min_by_key(|(_, range)| range.len())
                .map(|(callable, _)| callable.clone());
            let Some(_callable) = callable else { continue };
            return self.receiver_for_source_site(module, &Some(site.clone()));
        }
        source
            .occurrences
            .all()
            .iter()
            .filter(|occurrence| range.start <= occurrence.range.start && occurrence.range.end <= range.end)
            .find_map(|occurrence| self.receiver_for_source_site(module, &Some(occurrence.site.clone())))
    }

    fn formal_shape_at(&self, module: &ModuleId, offset: usize) -> Option<ValueShape> {
        let fact = self.snapshot.formal_fact_at(module, offset)?;
        self.formal_shape_for_fact(&fact.fact)
    }

    fn formal_type_at(&self, module: &ModuleId, offset: usize) -> Option<crate::types::id::TypeId> {
        let fact = self.snapshot.formal_fact_at(module, offset)?;
        self.formal_type_for_fact(&fact.fact)
    }

    fn formal_shape_for_site(&self, site: &SourceSiteId) -> Option<ValueShape> {
        let knowledge = self
            .snapshot
            .formal_binding_at(site)
            .map(|state| state.current.clone())
            .or_else(|| self.snapshot.formal_expression_at(site).map(|expression| expression.knowledge.clone()))?;
        (!matches!(&knowledge, TypeKnowledge::Unknown(_) | TypeKnowledge::Dynamic(_))).then(|| advisory_shape_from_formal(&self.snapshot.store, &knowledge))
    }

    fn formal_type_for_site(&self, site: &SourceSiteId) -> Option<crate::types::id::TypeId> {
        if let Some(state) = self.snapshot.formal_binding_at(site) {
            if let Some(crate::types::denotation::SemanticDenotation::TypeForm(form)) = state.denotation.as_ref() {
                return Some(*form);
            }
            return state.current.ty();
        }
        let expression = self.snapshot.formal_expression_at(site)?;
        if let Some(crate::types::denotation::SemanticDenotation::TypeForm(form)) = expression.denotation.as_ref() {
            Some(*form)
        } else {
            expression.knowledge.ty()
        }
    }

    fn formal_type_for_fact(&self, fact: &crate::presentation::FormalFactRef) -> Option<crate::types::id::TypeId> {
        match fact {
            crate::presentation::FormalFactRef::Expression { callable, expression } => {
                let expression = self.snapshot.formal_expression(callable, *expression)?;
                if let Some(crate::types::denotation::SemanticDenotation::TypeForm(form)) = expression.denotation.as_ref() {
                    Some(*form)
                } else {
                    expression.knowledge.ty()
                }
            }
            crate::presentation::FormalFactRef::Binding { callable, binding } => {
                let binding = self.snapshot.formal_binding(callable, *binding)?;
                if let Some(crate::types::denotation::SemanticDenotation::TypeForm(form)) = binding.denotation.as_ref() {
                    Some(*form)
                } else {
                    binding.current.ty()
                }
            }
            crate::presentation::FormalFactRef::Callable(_) => None,
        }
    }

    fn formal_shape_for_fact(&self, fact: &crate::presentation::FormalFactRef) -> Option<ValueShape> {
        let knowledge = match fact {
            crate::presentation::FormalFactRef::Expression { callable, expression } => {
                self.snapshot.formal_expression(callable, *expression)?.knowledge.clone()
            }
            crate::presentation::FormalFactRef::Binding { callable, binding } => self.snapshot.formal_binding(callable, *binding)?.current.clone(),
            crate::presentation::FormalFactRef::Callable(_) => return None,
        };
        (!matches!(&knowledge, TypeKnowledge::Unknown(_) | TypeKnowledge::Dynamic(_))).then(|| advisory_shape_from_formal(&self.snapshot.store, &knowledge))
    }

    /// Returns all visible members across receiver alternatives, including
    /// inherited members, with duplicate canonical targets removed.
    pub fn members_for_receiver(&self, receiver: &ResolvedReceiver, access: &AccessContext) -> Vec<EditorMember> {
        let mut members = Vec::new();
        for alternative in receiver.alternatives.iter() {
            let side = match alternative.mode {
                ReceiverMode::Instance => crate::identity::DispatchSide::Instance,
                ReceiverMode::Class => crate::identity::DispatchSide::Class,
            };
            let mut alternative_members = Vec::new();
            for dispatch_owner in self
                .snapshot
                .dispatch
                .dispatch_owners(self.snapshot.hierarchy.as_ref(), &alternative.declaration, side)
            {
                let current = dispatch_owner.declaration;
                if let Some(surface) = self.snapshot.surfaces.get(&current) {
                    let member_surface = surface.surface(dispatch_owner.side);
                    for (selector, callable) in &member_surface.callables_by_selector {
                        let visibility = member_surface.callable_visibility.get(selector).copied().unwrap_or_default();
                        let declaration_package = self.snapshot.module_queries().owning_package(&current.module);
                        if is_visible(self.snapshot.hierarchy.as_ref(), &current, &declaration_package, visibility, access) {
                            alternative_members.push(EditorMember {
                                target: EditorMemberTarget::Callable(callable.clone()),
                                owner: current.clone(),
                                visibility,
                            });
                        }
                    }
                    for (name, field) in &member_surface.fields_by_name {
                        let visibility = member_surface.field_visibility.get(name).copied().unwrap_or_default();
                        let declaration_package = self.snapshot.module_queries().owning_package(&current.module);
                        if is_visible(self.snapshot.hierarchy.as_ref(), &current, &declaration_package, visibility, access) {
                            alternative_members.push(EditorMember {
                                target: EditorMemberTarget::Field(field.clone()),
                                owner: current.clone(),
                                visibility,
                            });
                        }
                    }
                }
            }
            let conditional_members = self.conditional_members_for_alternative(alternative, side, access);
            let exact_case_selectors = conditional_members
                .iter()
                .filter_map(|member| {
                    let EditorMemberTarget::Callable(callable) = &member.target else {
                        return None;
                    };
                    matches!(callable.owner, crate::identity::CallableOwnerId::Variant(_)).then(|| (callable.side, callable.selector.clone()))
                })
                .collect::<BTreeSet<_>>();
            if !exact_case_selectors.is_empty() {
                alternative_members.retain(|member| match &member.target {
                    EditorMemberTarget::Callable(callable) => !exact_case_selectors.contains(&(callable.side, callable.selector.clone())),
                    EditorMemberTarget::DataComponent(_) | EditorMemberTarget::Field(_) => true,
                });
            }
            alternative_members.extend(conditional_members);
            let inherent_selectors = alternative_members
                .iter()
                .filter_map(|member| match &member.target {
                    EditorMemberTarget::Callable(callable) => Some((callable.side, callable.selector.clone())),
                    EditorMemberTarget::DataComponent(_) | EditorMemberTarget::Field(_) => None,
                })
                .collect::<BTreeSet<_>>();
            alternative_members.extend(
                self.trait_members_for_alternative(alternative, side, access)
                    .into_iter()
                    .filter(|member| match &member.target {
                        EditorMemberTarget::Callable(callable) => !inherent_selectors.contains(&(callable.side, callable.selector.clone())),
                        EditorMemberTarget::DataComponent(_) | EditorMemberTarget::Field(_) => true,
                    }),
            );
            members.extend(alternative_members);
        }
        members.sort_by_key(member_sort_key);
        members.dedup_by(|left, right| left.target == right.target);
        members
    }

    /// Adapts the canonical receiver-effective semantic query into editor
    /// members. Applicability remains owned by the semantic impl/dispatch
    /// layer; this facade applies only visibility and presentation policy.
    fn conditional_members_for_alternative(
        &self,
        alternative: &ReceiverAlternative,
        side: crate::identity::DispatchSide,
        access: &AccessContext,
    ) -> Vec<EditorMember> {
        let Some(receiver_type) = alternative.receiver_type else {
            return Vec::new();
        };
        if side == crate::identity::DispatchSide::Class && !matches!(self.snapshot.store.get(receiver_type), TypeData::Applied { .. }) {
            return Vec::new();
        }
        let mut store = self.snapshot.store.fork_query_overlay();
        let ambient_constraints = access
            .enclosing_callable
            .as_ref()
            .and_then(|callable| self.snapshot.callable_signatures.get(callable))
            .and_then(|signature| signature.generics.as_ref())
            .map_or(&[][..], |generics| generics.constraints.as_ref());
        receiver_effective_conditional_members(
            &mut store,
            self.snapshot.hierarchy.as_ref(),
            &self.snapshot.dispatch,
            receiver_type,
            &alternative.declaration,
            side,
            ambient_constraints,
        )
        .into_iter()
        .filter(|(owner, member)| {
            let declaration_package = self.snapshot.module_queries().owning_package(&owner.module);
            is_visible(self.snapshot.hierarchy.as_ref(), owner, &declaration_package, member.visibility, access)
        })
        .map(|(owner, member)| EditorMember {
            target: EditorMemberTarget::Callable(member.callable),
            owner,
            visibility: member.visibility,
        })
        .collect()
    }

    /// Projects already-proven ordinary trait dispatch into the editor member
    /// surface. This query enumerates the compiler-owned dispatch buckets and
    /// asks the canonical exact resolver for each selector; it never rebuilds
    /// conformance heads, witness evidence, or trait requirements locally.
    fn trait_members_for_alternative(&self, alternative: &ReceiverAlternative, side: DispatchSide, access: &AccessContext) -> Vec<EditorMember> {
        let Some(receiver_type) = alternative.receiver_type else {
            return Vec::new();
        };
        let store = self.snapshot.store.as_ref();
        let Some(target_family) = target_family_for_receiver(store, receiver_type) else {
            return Vec::new();
        };
        let selectors = self
            .snapshot
            .trait_dispatch_index
            .buckets()
            .keys()
            .filter(|key| key.target_family == target_family && key.side == side)
            .map(|key| key.selector.clone())
            .collect::<BTreeSet<_>>();
        let mut query_store = self.snapshot.store.fork_query_overlay();
        let mut members = Vec::new();
        for selector in selectors {
            let resolution = self
                .snapshot
                .resolve_trait_evidenced_candidates_in(&mut query_store, receiver_type, &selector, side);
            let selections = match resolution {
                TraitDispatchResolution::Found(selection) => vec![selection],
                // Preserve every candidate for editor consumers. The LSP may
                // collapse equal labels for display, but it must never make
                // this semantic facade choose one ambiguous source target.
                TraitDispatchResolution::Ambiguous(candidates) => candidates
                    .into_vec()
                    .into_iter()
                    .filter_map(|candidate| {
                        let callable = selected_callable(&candidate.selection);
                        callable.map(|callable| crate::trait_dispatch::TraitDispatchSelection {
                            source_impl: candidate.source_impl,
                            source_head: candidate.source_head,
                            exact_target: receiver_type,
                            exact_trait_ref: candidate.exact_trait_ref,
                            requirement: candidate.requirement,
                            callable: Some(callable),
                            signature: candidate.signature,
                            evidence_fingerprint: candidate.evidence_fingerprint,
                            evidence: candidate.evidence,
                            selection: candidate.selection,
                            requirement_targets: candidate.requirement_targets,
                        })
                    })
                    .collect(),
                TraitDispatchResolution::Missing
                | TraitDispatchResolution::Incomplete(_)
                | TraitDispatchResolution::CoherenceConflict(_)
                | TraitDispatchResolution::Unknown(_)
                | TraitDispatchResolution::Blocked(_)
                | TraitDispatchResolution::Dynamic(_)
                | TraitDispatchResolution::Cancelled
                | TraitDispatchResolution::BudgetExceeded(_)
                | TraitDispatchResolution::InternalFailure(_) => Vec::new(),
            };
            for selection in selections {
                let Some(surface) = self.snapshot.trait_surfaces.get(&selection.exact_trait_ref.declaration) else {
                    continue;
                };
                let Some(requirement) = surface.get(&selection.requirement) else {
                    continue;
                };
                if !is_visible(
                    self.snapshot.hierarchy.as_ref(),
                    &selection.exact_trait_ref.declaration,
                    &self.snapshot.module_queries().owning_package(&selection.exact_trait_ref.declaration.module),
                    requirement.visibility,
                    access,
                ) {
                    continue;
                }
                let target = match &selection.selection {
                    crate::impls::RequirementSelectionTemplate::DataComponent { component, .. } => EditorMemberTarget::DataComponent(component.clone()),
                    _ => {
                        let Some(callable) = selected_callable(&selection.selection) else {
                            continue;
                        };
                        EditorMemberTarget::Callable(callable)
                    }
                };
                let owner = match &target {
                    EditorMemberTarget::Callable(callable) => callable
                        .try_declaration_owner()
                        .cloned()
                        .unwrap_or_else(|| selection.exact_trait_ref.declaration.clone()),
                    EditorMemberTarget::DataComponent(component) => component.owner.clone(),
                    EditorMemberTarget::Field(field) => field.owner.clone(),
                };
                members.push(EditorMember {
                    target,
                    owner,
                    visibility: requirement.visibility,
                });
            }
        }
        members
    }

    /// Returns canonical members matching one exact selector.
    pub fn resolve_member(&self, receiver: &ResolvedReceiver, selector: &Selector, access: &AccessContext) -> Vec<EditorMember> {
        self.members_for_receiver(receiver, access)
            .into_iter()
            .filter(|member| match &member.target {
                EditorMemberTarget::Callable(callable) => &callable.selector == selector,
                EditorMemberTarget::DataComponent(component) => self
                    .snapshot
                    .data_semantics
                    .get(&component.owner)
                    .and_then(|info| info.components.iter().find(|candidate| candidate.id == *component))
                    .is_some_and(|component| {
                        component.local_name.as_ref() == selector.encode().as_str() || component.external_label.as_deref() == Some(selector.encode().as_str())
                    }),
                EditorMemberTarget::Field(field) => field.name.as_ref() == selector.encode().as_str(),
            })
            .collect()
    }

    /// Returns canonical callable candidates compatible with the structural
    /// prefix already written at an incomplete call site. Exact dispatch for
    /// each candidate selector is rechecked from every receiver alternative,
    /// so overridden superclass members cannot become accidental candidates.
    pub fn callable_candidates(&self, receiver: &ResolvedReceiver, pattern: &PartialCallPattern, access: &AccessContext) -> Vec<CallableId> {
        let mut candidates = self
            .members_for_receiver(receiver, access)
            .into_iter()
            .filter_map(|member| match member.target {
                EditorMemberTarget::Callable(callable)
                    if callable.selector.base == pattern.base
                        && callable.selector.kind == pattern.kind
                        && callable.selector.slots.len() >= pattern.written_slots.len()
                        && callable
                            .selector
                            .slots
                            .iter()
                            .zip(pattern.written_slots.iter())
                            .all(|(candidate, written)| candidate == written) =>
                {
                    Some(callable)
                }
                EditorMemberTarget::Callable(_) => None,
                EditorMemberTarget::DataComponent(_) | EditorMemberTarget::Field(_) => None,
            })
            .filter(|callable| {
                receiver.alternatives.iter().any(|alternative| {
                    let side = match alternative.mode {
                        ReceiverMode::Instance => crate::identity::DispatchSide::Instance,
                        ReceiverMode::Class => crate::identity::DispatchSide::Class,
                    };
                    self.snapshot
                        .dispatch
                        .resolve_callable_id(self.snapshot.hierarchy.as_ref(), &alternative.declaration, side, &callable.selector)
                        .as_ref()
                        == Some(callable)
                        || self
                            .conditional_members_for_alternative(alternative, side, access)
                            .iter()
                            .any(|member| member.target == EditorMemberTarget::Callable(callable.clone()))
                })
            })
            .collect::<Vec<_>>();
        candidates.sort();
        candidates.dedup();
        candidates
    }

    /// Projects a canonical typed route into a protocol-neutral hover view for
    /// `target` when `target` belongs to a multi-arm entry in `module_routes`.
    pub fn route_hover_at(&self, _module: &ModuleId, _offset: usize, target: &SemanticTargetId) -> Option<RouteHoverView> {
        let SemanticTargetId::Callable(callable) = target else {
            return None;
        };
        let entry = crate::identity::DispatchEntryId::new(callable.owner.clone(), callable.selector.clone(), callable.side);
        let route = self.snapshot.module_routes.get(&entry)?;
        let presenter = TypePresenter::new(&self.snapshot.store);
        let selector_encoded = entry.selector.encode();
        let domain_name = entry
            .owner
            .try_declaration()
            .map_or_else(|| entry.owner.module().path.to_string(), |d| d.name.to_string());
        let mut sibling_selectors = self
            .snapshot
            .module_routes
            .keys()
            .filter(|other| {
                other.owner == entry.owner && other.side == entry.side && other.selector != entry.selector && other.selector.base == entry.selector.base
            })
            .map(|other| other.selector.encode())
            .collect::<Vec<_>>();
        sibling_selectors.sort();
        sibling_selectors.dedup();

        let arms = route
            .arms
            .iter()
            .enumerate()
            .map(|(index, arm)| {
                let params = arm
                    .signature
                    .parameters
                    .iter()
                    .map(|p| {
                        let ty_text = presenter.present_knowledge(&p.ty).text();
                        match &p.external_label {
                            Some(label) => format!("{label}: {ty_text}"),
                            None => format!("_: {ty_text}"),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let head = match &arm.signature.selector.base {
                    SelectorBase::Named(name) => name.as_str(),
                    SelectorBase::Subscript => "[]",
                };
                let return_type = presenter.present_knowledge(&arm.result).text();
                let predicates = arm
                    .predicates
                    .iter()
                    .map(|pred| match pred {
                        crate::routes::RouteSlotPredicate::Always => "Any".to_string(),
                        crate::routes::RouteSlotPredicate::NominalAncestry { first, rest } => {
                            let mut names = vec![first.name.to_string()];
                            names.extend(rest.iter().map(|d| d.name.to_string()));
                            names.join(" | ")
                        }
                    })
                    .collect();
                RouteArmPresentation {
                    index,
                    signature_text: format!("{head}({params}) -> {return_type}"),
                    return_type,
                    predicates,
                    is_final: arm.is_final,
                    is_intrinsic: arm.is_intrinsic,
                    declaration_range: arm.provenance.declaration_range,
                }
            })
            .collect::<Vec<_>>();

        let dispatch = if arms.len() <= 1 {
            RouteDispatchView::Static
        } else {
            RouteDispatchView::Residual
        };

        Some(RouteHoverView {
            domain_name,
            selector_encoded,
            discriminating_slots: route.discriminating_slots.to_vec(),
            dispatch,
            arms,
            sibling_selectors,
        })
    }

    /// Computes ranked signature candidates for a call site using written
    /// argument labels and canonical receiver dispatch.
    pub fn signature_candidates_for_call(
        &self,
        _module: &ModuleId,
        receiver: Option<&ResolvedReceiver>,
        base_name: &str,
        typed_labels: &[Option<&str>],
        access: &AccessContext,
    ) -> Vec<SignatureCandidate> {
        let Some(receiver) = receiver else {
            return Vec::new();
        };
        let written_slots = typed_labels
            .iter()
            .map(|label| match label {
                Some(name) => SelectorSlot::Label((*name).to_string()),
                None => SelectorSlot::Positional,
            })
            .collect::<Vec<_>>();
        let pattern = PartialCallPattern {
            base: SelectorBase::Named(base_name.to_string()),
            kind: SelectorKind::Method,
            written_slots: written_slots.into(),
        };
        let exact = self.callable_candidates(receiver, &pattern, access);
        let mut out = exact
            .into_iter()
            .enumerate()
            .map(|(rank, callable)| {
                let entry = crate::identity::DispatchEntryId::new(callable.owner.clone(), callable.selector.clone(), callable.side);
                let arm_count = self.snapshot.module_routes.get(&entry).map_or(0, |r| r.arms.len());
                SignatureCandidate {
                    callable,
                    route_arm_index: (arm_count > 1).then_some(0),
                    dispatch_status: if arm_count > 1 {
                        RouteDispatchStatus::CandidateResidual
                    } else {
                        RouteDispatchStatus::Selected
                    },
                    match_rank: rank as u32,
                }
            })
            .collect::<Vec<_>>();
        if out.is_empty() {
            // Widen to any overload sharing the same base name so overload pickers stay informative.
            let wide_pattern = PartialCallPattern {
                base: SelectorBase::Named(base_name.to_string()),
                kind: SelectorKind::Method,
                written_slots: Vec::new().into(),
            };
            out = self
                .callable_candidates(receiver, &wide_pattern, access)
                .into_iter()
                .enumerate()
                .map(|(rank, callable)| SignatureCandidate {
                    callable,
                    route_arm_index: None,
                    dispatch_status: RouteDispatchStatus::Eliminated,
                    match_rank: 100 + rank as u32,
                })
                .collect();
        }
        out
    }

    /// Returns compiler-owned lexical/module/prelude symbols visible at a source position.
    pub fn visible_symbols_at(&self, module: &ModuleId, offset: usize) -> Vec<VisibleSymbol> {
        let Some(index) = self.snapshot.source_index.module(module) else {
            return Vec::new();
        };
        let mut symbols = index
            .structure
            .visible_bindings_at(offset)
            .into_iter()
            .map(|binding| visible_binding(index.structure.as_ref(), binding))
            .collect::<Vec<_>>();
        let binding_names = symbols.iter().map(|symbol| symbol.name.clone()).collect::<BTreeSet<_>>();
        symbols.extend(
            index
                .structure
                .declaration_sources
                .values()
                .filter(|declaration| !binding_names.contains(&declaration.name))
                .map(|declaration| VisibleSymbol {
                    name: declaration.name.clone(),
                    target: SemanticTargetId::Declaration(declaration.id.clone()),
                    local_declaration_site: Some(declaration.declaration_site.clone()),
                }),
        );

        let visible_names = symbols.iter().map(|symbol| symbol.name.clone()).collect::<BTreeSet<_>>();
        let prelude = PreludeTypeMap::shared_canonical_universe();
        symbols.extend(
            prelude
                .iter()
                .filter(|(name, _)| !visible_names.iter().any(|visible| visible.as_ref() == *name))
                .map(|(name, declaration)| VisibleSymbol {
                    name: name.into(),
                    target: SemanticTargetId::Declaration(declaration.clone()),
                    local_declaration_site: None,
                }),
        );
        symbols.sort_by(|left, right| left.name.cmp(&right.name));
        symbols
    }
}

fn ranges_overlap(left: SourceRange, right: SourceRange) -> bool {
    left.start <= right.end && right.start <= left.end
}

fn type_hint_has_usable_evidence(formal: Option<&FormalPresentation>, advisory: Option<&AdvisoryFact>) -> bool {
    if matches!(formal, Some(FormalPresentation::Known(_) | FormalPresentation::Dynamic)) {
        return true;
    }
    if formal.is_some() && !matches!(formal, Some(FormalPresentation::Unknown)) {
        return false;
    }
    advisory.is_some_and(|fact| !matches!(fact.shape, ValueShape::Unknown))
}

fn collect_receiver_alternatives(shape: &ValueShape, alternatives: &mut Vec<ReceiverAlternative>) {
    match shape {
        ValueShape::Instance(declaration) => alternatives.push(ReceiverAlternative {
            declaration: declaration.clone(),
            mode: ReceiverMode::Instance,
            receiver_type: None,
        }),
        ValueShape::ClassObject(declaration) => alternatives.push(ReceiverAlternative {
            declaration: declaration.clone(),
            mode: ReceiverMode::Class,
            receiver_type: None,
        }),
        ValueShape::Union(shapes) => shapes.iter().for_each(|shape| collect_receiver_alternatives(shape, alternatives)),
        _ => {}
    }
}

fn collect_receiver_alternatives_from_type(
    store: &TypeStore,
    ty: crate::types::id::TypeId,
    mode_hint: Option<ReceiverMode>,
    alternatives: &mut Vec<ReceiverAlternative>,
) {
    match store.get(ty) {
        TypeData::ClassObject { declaration } => alternatives.push(ReceiverAlternative {
            declaration: declaration.clone(),
            mode: ReceiverMode::Class,
            receiver_type: Some(ty),
        }),
        TypeData::Nominal { declaration } => alternatives.push(ReceiverAlternative {
            declaration: declaration.clone(),
            mode: mode_hint.unwrap_or(ReceiverMode::Instance),
            receiver_type: Some(ty),
        }),
        TypeData::Applied { .. } | TypeData::ExactCase { .. } => {
            if let (Some(declaration), Some(mode)) = (
                store.nominal_origin_declaration(ty),
                mode_hint.or_else(|| matches!(store.get(ty), TypeData::ExactCase { .. }).then_some(ReceiverMode::Instance)),
            ) {
                alternatives.push(ReceiverAlternative {
                    declaration: declaration.clone(),
                    mode,
                    receiver_type: Some(ty),
                });
            }
        }
        TypeData::Union(types) => types
            .iter()
            .for_each(|ty| collect_receiver_alternatives_from_type(store, *ty, mode_hint, alternatives)),
        _ => {}
    }
}

fn receiver_mode_for_shape(shape: &ValueShape) -> Option<ReceiverMode> {
    match shape {
        ValueShape::Instance(_) => Some(ReceiverMode::Instance),
        ValueShape::ClassObject(_) => Some(ReceiverMode::Class),
        ValueShape::Union(shapes) => {
            let mut modes = shapes.iter().filter_map(receiver_mode_for_shape);
            let first = modes.next()?;
            modes.all(|mode| mode == first).then_some(first)
        }
        _ => None,
    }
}

fn is_visible(
    hierarchy: &dyn TypeHierarchy,
    owner: &DeclarationId,
    declaration_package: &ModuleId,
    visibility: MemberVisibility,
    access: &AccessContext,
) -> bool {
    is_member_accessible(visibility, owner, Some(declaration_package), access, hierarchy)
}

fn member_sort_key(member: &EditorMember) -> (DeclarationId, String, u8) {
    match &member.target {
        EditorMemberTarget::Callable(callable) => (member.owner.clone(), callable.selector.encode(), 0),
        EditorMemberTarget::DataComponent(component) => (member.owner.clone(), format!("#{:08}", component.index), 1),
        EditorMemberTarget::Field(field) => (member.owner.clone(), field.name.to_string(), 2),
    }
}

fn visible_binding(index: &crate::source_index::SourceScopeIndex, binding: &SourceBindingInfo) -> VisibleSymbol {
    let target = index
        .target_for(&binding.declaration_site)
        .cloned()
        .unwrap_or_else(|| SemanticTargetId::Binding(binding.declaration_site.clone()));
    VisibleSymbol {
        name: binding.name.clone(),
        target,
        local_declaration_site: Some(binding.declaration_site.clone()),
    }
}
