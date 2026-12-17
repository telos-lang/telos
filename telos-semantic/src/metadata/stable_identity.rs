//! Converts native semantic/module coordinates into context-dependent references.
//!
//! Artifact publishing and in-process query fingerprints have different owner
//! identity requirements. A session representation is not durable authority.
//!
//! Architecture: `docs/spec/arch/semantic/foundations/semantic-identity.md`.

use crate::identity::{CallableId, CallableOwnerId, DeclarationId, DispatchSide, FieldId};
use std::collections::BTreeMap;
use std::sync::Mutex;
use telos_common::identity::BUILTIN_UNIVERSE;
use telos_common::selector::Selector;
use telos_modules::{ModuleId, ProjectIdentity, ProjectUniverse, ResolvedProjectId};
use telos_type_meta::fingerprint::{Fingerprint128, FingerprintBuilder};
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableFieldRef, StableImplRef, StableModuleRef, StableProjectRef,
    StableVariantRef,
};

/// Owner conversion context for artifact publishing or query fingerprinting.
/// The project universe supplies exact project bindings; the conversion mode
/// determines which representation is appropriate for the consumer.
#[derive(Clone, Copy, Debug)]
pub struct StableIdentityContext<'a> {
    pub projects: &'a ProjectUniverse,
    query_fingerprint: bool,
    publishing: Option<(ResolvedProjectId, &'a StableProjectRef)>,
    source_revisions: Option<&'a SourceRevisionReceipt>,
}

impl<'a> StableIdentityContext<'a> {
    /// Creates artifact identity authority from the project's resolved project universe.
    pub fn new(projects: &'a ProjectUniverse) -> Self {
        Self {
            projects,
            query_fingerprint: false,
            publishing: None,
            source_revisions: None,
        }
    }

    /// Use capture-local source revisions; authority selection remains unchanged.
    pub(crate) fn with_source_revisions(mut self, receipt: &'a SourceRevisionReceipt) -> Self {
        self.source_revisions = Some(receipt);
        self
    }

    /// Uses logical project identity for in-process query fingerprints. Unlike
    /// artifact identities, it does not change for an unrelated source edit.
    pub fn for_query(projects: &'a ProjectUniverse) -> Self {
        Self::new(projects).for_query_fingerprints()
    }

    /// Exports `project` as `identity` while publishing that project's artifact.
    ///
    /// The override applies to artifact and query-fingerprint identities and
    /// takes precedence over resolver receipts and source provenance.
    pub fn publishing(projects: &'a ProjectUniverse, project: ResolvedProjectId, identity: &'a StableProjectRef) -> Self {
        Self {
            projects,
            query_fingerprint: false,
            publishing: Some((project, identity)),
            source_revisions: None,
        }
    }

    /// The project this context exports under an override identity, if any.
    pub fn publishing_override(&self) -> Option<(ResolvedProjectId, &'a StableProjectRef)> {
        self.publishing
    }

    /// Enables logical-source query fingerprints while preserving a publishing override.
    pub fn for_query_fingerprints(&self) -> Self {
        Self {
            projects: self.projects,
            query_fingerprint: true,
            publishing: self.publishing,
            source_revisions: self.source_revisions,
        }
    }
}

/// Lazily records the exact existing source revision digest for each fallback
/// project in one graph capture. Never share across captures or project catalogs.
/// Re-reading at the end detects persistent changes during capture and
/// discards affected evidence. This is not a transactional filesystem snapshot.
#[derive(Debug, Default)]
pub(crate) struct SourceRevisionReceipt {
    revisions: Mutex<BTreeMap<ResolvedProjectId, Fingerprint128>>,
}

impl SourceRevisionReceipt {
    fn fingerprint(&self, id: ResolvedProjectId, project: &telos_modules::project::ResolvedProject) -> Fingerprint128 {
        let mut revisions = self.revisions.lock().expect("source revision receipt poisoned");
        if let Some(fingerprint) = revisions.get(&id) {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_distribution_sample("incremental_graph.source_revision_reused", 1);
            return *fingerprint;
        }
        let fingerprint = Self::read_revision(project, false);
        revisions.insert(id, fingerprint);
        fingerprint
    }

    fn read_revision(project: &telos_modules::project::ResolvedProject, verify: bool) -> Fingerprint128 {
        #[cfg(feature = "perf-observability")]
        {
            let perf = telos_observability::PerfContext::current_thread();
            if perf.collects_details() {
                let started = std::time::Instant::now();
                let (revision, files, bytes) = project.revision_fingerprint_with_stats();
                perf.record_distribution_sample(
                    if verify {
                        "incremental_graph.source_revision_verify_ns"
                    } else {
                        "incremental_graph.source_revision_fingerprint_ns"
                    },
                    u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX),
                );
                perf.record_distribution_sample("incremental_graph.source_revision_files", files);
                perf.record_distribution_sample("incremental_graph.source_revision_bytes", bytes);
                return Fingerprint128(revision.0);
            }
        }
        let _ = verify;
        Fingerprint128(project.revision_fingerprint().0)
    }

    pub(crate) fn is_current(&self, projects: &ProjectUniverse) -> bool {
        self.revisions
            .lock()
            .expect("source revision receipt poisoned")
            .iter()
            .all(|(id, fingerprint)| {
                projects
                    .get_project(*id)
                    .is_some_and(|project| Self::read_revision(project, true) == *fingerprint)
            })
    }
}

/// Thread-scoped artifact identity authority for the context-free
/// `to_stable_*` / `from_stable_*` conversions.
///
/// The executable capture, validation and materialization layers were written
/// for the self-contained Universe identity and convert owners without a
/// [`StableIdentityContext`]. A package artifact generation installs its exact
/// composed project catalog (and, while publishing, its own export identity)
/// for the duration of that work; outside a scope the conversions keep their
/// Universe-only contract.
pub mod artifact_scope {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    pub(super) struct AmbientIdentity {
        pub(super) projects: ProjectUniverse,
        pub(super) publishing: Option<(ResolvedProjectId, StableProjectRef)>,
        /// Further native ids of the publishing project (e.g. from a separate
        /// compilation of the same package) that export as its identity.
        pub(super) aliases: Vec<ResolvedProjectId>,
    }

    thread_local! {
        static ACTIVE: RefCell<Vec<Rc<AmbientIdentity>>> = const { RefCell::new(Vec::new()) };
    }

    /// Guard installing artifact identity authority until it drops.
    pub struct ArtifactIdentityScope(());

    impl ArtifactIdentityScope {
        /// Resolves through `projects`; `publishing` exports that project as the given identity.
        pub fn enter(projects: &ProjectUniverse, publishing: Option<(ResolvedProjectId, StableProjectRef)>) -> Self {
            Self::enter_with_aliases(projects, publishing, Vec::new())
        }

        /// Like [`Self::enter`], also exporting every id in `aliases` as the
        /// publishing identity.
        pub fn enter_with_aliases(
            projects: &ProjectUniverse,
            publishing: Option<(ResolvedProjectId, StableProjectRef)>,
            aliases: Vec<ResolvedProjectId>,
        ) -> Self {
            ACTIVE.with(|active| {
                active.borrow_mut().push(Rc::new(AmbientIdentity {
                    projects: projects.clone(),
                    publishing,
                    aliases,
                }))
            });
            Self(())
        }
    }

    impl Drop for ArtifactIdentityScope {
        fn drop(&mut self) {
            ACTIVE.with(|active| {
                active.borrow_mut().pop();
            });
        }
    }

    pub(super) fn current() -> Option<Rc<AmbientIdentity>> {
        ACTIVE.with(|active| active.borrow().last().cloned())
    }
}

/// Converts a project through the available identity authority.
/// Without a suitable context, a resolved project cannot be named here;
/// synthetic projects produce session-scoped references.
pub fn to_stable_project(proj: &ProjectIdentity) -> StableProjectRef {
    if let ProjectIdentity::Resolved(_) = proj
        && let Some(ambient) = artifact_scope::current()
    {
        if let (ProjectIdentity::Resolved(id), Some((_, identity))) = (proj, &ambient.publishing)
            && ambient.aliases.contains(id)
        {
            return identity.clone();
        }
        let context = match &ambient.publishing {
            Some((project, identity)) => StableIdentityContext::publishing(&ambient.projects, *project, identity),
            None => StableIdentityContext::new(&ambient.projects),
        };
        return to_stable_project_with_context(proj, &context);
    }
    match proj {
        ProjectIdentity::Universe => StableProjectRef::Builtin {
            namespace: BUILTIN_UNIVERSE.namespace.into(),
            version: BUILTIN_UNIVERSE.version.into(),
        },
        ProjectIdentity::Resolved(_) => panic!("resolved project requires StableIdentityContext"),
        ProjectIdentity::Synthetic(syn_id) => StableProjectRef::Session {
            session_fingerprint: Fingerprint128::from_u128(syn_id.raw() as u128),
        },
    }
}

/// Selects a project reference for the given conversion purpose.
/// Publishing overrides and resolver-authorized package identities take
/// precedence; query fingerprint mode can use a session or path-derived
/// identity that does not establish durable artifact owner authority.
pub fn to_stable_project_with_context(proj: &ProjectIdentity, context: &StableIdentityContext<'_>) -> StableProjectRef {
    match proj {
        ProjectIdentity::Resolved(id) => {
            if let Some((publishing_project, identity)) = context.publishing {
                if *id == publishing_project {
                    return identity.clone();
                }
            }
            // An active publishing scope also governs explicit contexts built
            // deep inside lowering and materialization.
            if let Some(ambient) = artifact_scope::current()
                && let Some((publishing_project, identity)) = &ambient.publishing
                && (id == publishing_project || ambient.aliases.contains(id))
            {
                return identity.clone();
            }
            // The unique resolver-authorized package identity, including
            // fingerprint, takes precedence over mutable source-manifest
            // provenance for imported immutable project owners.
            if let Some(package) = context.projects.stable_package_owner(*id) {
                return package.clone();
            }
            context.projects.get_project(*id).map_or_else(
                || {
                    // In-process query fingerprints only need identity that is
                    // stable within this session. A standalone workspace (for
                    // example `analyze_single_module`) links a resolved module
                    // without registering its project, so there is no durable
                    // owner to name. Artifact export still fails closed below.
                    if context.query_fingerprint {
                        let mut builder = FingerprintBuilder::new();
                        builder.write_str("unregistered-resolved-project");
                        builder.write_u32(id.raw());
                        StableProjectRef::Session {
                            session_fingerprint: builder.finish(),
                        }
                    } else {
                        to_stable_project(proj)
                    }
                },
                |project| StableProjectRef::SourceArtifact {
                    logical_uri: project.source_identity.0.to_string_lossy().into_owned().into_boxed_str(),
                    source_fingerprint: if context.query_fingerprint {
                        let mut builder = FingerprintBuilder::new();
                        builder.write_str(&project.source_identity.0.to_string_lossy());
                        builder.finish()
                    } else {
                        match context.source_revisions {
                            Some(receipt) => receipt.fingerprint(*id, project),
                            None => Fingerprint128(project.revision_fingerprint().0),
                        }
                    },
                },
            )
        }
        _ => to_stable_project(proj),
    }
}

pub fn to_stable_module_with_context(module: &ModuleId, context: &StableIdentityContext<'_>) -> StableModuleRef {
    StableModuleRef {
        project: to_stable_project_with_context(&module.project, context),
        path: module
            .path
            .components()
            .iter()
            .map(|c| c.to_string().into_boxed_str())
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    }
}

pub fn to_stable_declaration_with_context(decl: &DeclarationId, context: &StableIdentityContext<'_>) -> StableDeclarationRef {
    StableDeclarationRef {
        module: to_stable_module_with_context(&decl.module, context),
        path: Box::new([decl.name.clone()]),
    }
}

/// Encodes the exact owner, side, selector and source-contribution ordinal.
pub fn to_stable_callable_with_context(callable: &CallableId, context: &StableIdentityContext<'_>) -> StableCallableRef {
    StableCallableRef {
        owner: stabilize_callable_owner(&callable.owner, |module| to_stable_module_with_context(module, context)),
        side: to_stable_dispatch_side(callable.side),
        selector: crate::identity::encode_source_callable_selector(&callable.selector, callable.local).into_boxed_str(),
    }
}

pub fn to_stable_field_with_context(field: &FieldId, context: &StableIdentityContext<'_>) -> StableFieldRef {
    StableFieldRef {
        owner: to_stable_declaration_with_context(&field.owner, context),
        side: to_stable_dispatch_side(field.side),
        name: field.name.clone(),
    }
}

pub fn to_stable_module(module: &ModuleId) -> StableModuleRef {
    let project = to_stable_project(&module.project);
    let path_segments: Vec<Box<str>> = module.path.components().iter().map(|c| c.to_string().into_boxed_str()).collect();
    StableModuleRef {
        project,
        path: path_segments.into_boxed_slice(),
    }
}

pub fn to_stable_declaration(decl: &DeclarationId) -> StableDeclarationRef {
    let module = to_stable_module(&decl.module);
    StableDeclarationRef {
        module,
        path: Box::new([decl.name.clone()]),
    }
}

pub fn to_stable_dispatch_side(side: DispatchSide) -> StableDispatchSide {
    match side {
        DispatchSide::Instance => StableDispatchSide::Instance,
        DispatchSide::Class => StableDispatchSide::Class,
    }
}

pub fn to_stable_callable(callable: &CallableId) -> StableCallableRef {
    StableCallableRef {
        owner: stabilize_callable_owner(&callable.owner, to_stable_module),
        side: to_stable_dispatch_side(callable.side),
        selector: crate::identity::encode_source_callable_selector(&callable.selector, callable.local).into_boxed_str(),
    }
}

pub fn to_stable_field(field: &FieldId) -> StableFieldRef {
    StableFieldRef {
        owner: to_stable_declaration(&field.owner),
        side: to_stable_dispatch_side(field.side),
        name: field.name.clone(),
    }
}

fn stabilize_callable_owner(owner: &CallableOwnerId, module: impl Fn(&ModuleId) -> StableModuleRef) -> StableCallableOwnerRef {
    let declaration = |decl: &DeclarationId| StableDeclarationRef {
        module: module(&decl.module),
        path: Box::new([decl.name.clone()]),
    };
    match owner {
        CallableOwnerId::Declaration(decl) => StableCallableOwnerRef::Declaration(declaration(decl)),
        CallableOwnerId::Variant(variant) => StableCallableOwnerRef::Variant(StableVariantRef {
            owner: declaration(&variant.owner),
            selector: variant.selector.encode().into_boxed_str(),
        }),
        CallableOwnerId::Conformance(implementation) => StableCallableOwnerRef::Conformance(StableImplRef {
            module: module(&implementation.module),
            local_id: implementation.local.0,
        }),
    }
}

pub fn to_stable_impl_with_context(r#impl: &crate::identity::ImplId, context: &StableIdentityContext<'_>) -> telos_type_meta::identity::StableImplRef {
    telos_type_meta::identity::StableImplRef {
        module: to_stable_module_with_context(&r#impl.module, context),
        local_id: r#impl.local.0,
    }
}

pub fn to_stable_impl(r#impl: &crate::identity::ImplId) -> telos_type_meta::identity::StableImplRef {
    telos_type_meta::identity::StableImplRef {
        module: to_stable_module(&r#impl.module),
        local_id: r#impl.local.0,
    }
}

pub fn to_stable_static_constant_with_context(
    id: &crate::static_constant::StaticConstantId,
    context: &StableIdentityContext<'_>,
) -> telos_type_meta::identity::StableStaticConstantRef {
    telos_type_meta::identity::StableStaticConstantRef {
        module: to_stable_module_with_context(&id.0.module, context),
        name: id.0.name.to_string().into_boxed_str(),
    }
}

pub fn to_stable_static_constant(id: &crate::static_constant::StaticConstantId) -> telos_type_meta::identity::StableStaticConstantRef {
    telos_type_meta::identity::StableStaticConstantRef {
        module: to_stable_module(&id.0.module),
        name: id.0.name.to_string().into_boxed_str(),
    }
}

pub fn to_stable_variant_with_context(
    variant: &crate::identity::VariantId,
    context: &StableIdentityContext<'_>,
) -> telos_type_meta::identity::StableVariantRef {
    telos_type_meta::identity::StableVariantRef {
        owner: to_stable_declaration_with_context(&variant.owner, context),
        selector: variant.selector.encode().into_boxed_str(),
    }
}

pub fn to_stable_variant(variant: &crate::identity::VariantId) -> telos_type_meta::identity::StableVariantRef {
    telos_type_meta::identity::StableVariantRef {
        owner: to_stable_declaration(&variant.owner),
        selector: variant.selector.encode().into_boxed_str(),
    }
}

pub fn to_stable_variant_field_with_context(
    field: &crate::identity::VariantFieldId,
    context: &StableIdentityContext<'_>,
) -> telos_type_meta::identity::StableVariantFieldRef {
    telos_type_meta::identity::StableVariantFieldRef {
        variant: to_stable_variant_with_context(&field.variant, context),
        index: field.index,
    }
}

pub fn to_stable_variant_field(field: &crate::identity::VariantFieldId) -> telos_type_meta::identity::StableVariantFieldRef {
    telos_type_meta::identity::StableVariantFieldRef {
        variant: to_stable_variant(&field.variant),
        index: field.index,
    }
}

pub fn to_stable_data_component_with_context(
    comp: &crate::identity::DataComponentId,
    context: &StableIdentityContext<'_>,
) -> telos_type_meta::identity::StableDataComponentRef {
    telos_type_meta::identity::StableDataComponentRef {
        owner: to_stable_declaration_with_context(&comp.owner, context),
        index: comp.index,
    }
}

pub fn to_stable_data_component(comp: &crate::identity::DataComponentId) -> telos_type_meta::identity::StableDataComponentRef {
    telos_type_meta::identity::StableDataComponentRef {
        owner: to_stable_declaration(&comp.owner),
        index: comp.index,
    }
}

/// Resolves the canonical built-in Universe or an exact binding in an active
/// artifact identity scope. Without that scope, non-builtin owners fail closed.
///
/// This helper does not establish module-world membership or an external
/// allowlist; artifact owner validation belongs to `StableOwnerCatalog`.
pub fn from_stable_project(project: &StableProjectRef) -> Result<ProjectIdentity, String> {
    match project {
        StableProjectRef::Builtin { namespace, version } if BUILTIN_UNIVERSE.matches_identity(namespace, version) => Ok(ProjectIdentity::Universe),
        _ => {
            let ambient = artifact_scope::current().ok_or_else(|| "stable project requires an exact StableOwnerCatalog binding".to_owned())?;
            if let Some((id, identity)) = &ambient.publishing
                && identity == project
            {
                return Ok(ProjectIdentity::Resolved(*id));
            }
            ambient
                .projects
                .resolve_stable_project(project)
                .ok_or_else(|| format!("stable project {project:?} has no exact binding in the active artifact identity scope"))
        }
    }
}

/// Reconstructs a module under the project conversion scope, validating path
/// components. This is not a module-world membership check.
pub fn from_stable_module(module: &StableModuleRef) -> Result<ModuleId, String> {
    let project = from_stable_project(&module.project)?;
    let components = module
        .path
        .iter()
        .map(|part| telos_modules::ModuleComponent::from_identifier(part).map_err(|_| "invalid stable module path component".to_owned()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ModuleId {
        project,
        path: telos_modules::ModulePath::from_components(components),
    })
}

/// Reconstructs a single-component declaration under the module conversion
/// scope; does not establish declaration existence.
pub fn from_stable_declaration(declaration: &StableDeclarationRef) -> Result<DeclarationId, String> {
    if declaration.path.len() != 1 {
        return Err("stable declaration path must contain one component".into());
    }
    Ok(DeclarationId::new(from_stable_module(&declaration.module)?, declaration.path[0].clone()))
}

pub fn from_stable_dispatch_side(side: StableDispatchSide) -> DispatchSide {
    match side {
        StableDispatchSide::Instance => DispatchSide::Instance,
        StableDispatchSide::Class => DispatchSide::Class,
    }
}

pub fn from_stable_variant(variant: &StableVariantRef) -> Result<crate::identity::VariantId, String> {
    let selector = Selector::decode(&variant.selector);
    if selector.encode() != variant.selector.as_ref() {
        return Err("stable variant selector is not canonical".into());
    }
    Ok(crate::identity::VariantId::new(from_stable_declaration(&variant.owner)?, selector))
}

pub fn from_stable_impl(implementation: &StableImplRef) -> Result<crate::identity::ImplId, String> {
    Ok(crate::identity::ImplId::new(
        from_stable_module(&implementation.module)?,
        crate::identity::ImplLocalId(implementation.local_id),
    ))
}

/// Reconstructs the exact source-callable coordinate under the active owner scope.
///
/// The source-local suffix and canonical selector are decoded separately,
/// preserving both primary and non-primary contributions.
pub fn from_stable_callable(callable: &StableCallableRef) -> Result<CallableId, String> {
    let owner = match &callable.owner {
        StableCallableOwnerRef::Declaration(declaration) => CallableOwnerId::Declaration(from_stable_declaration(declaration)?),
        StableCallableOwnerRef::Variant(variant) => CallableOwnerId::Variant(from_stable_variant(variant)?),
        StableCallableOwnerRef::Conformance(implementation) => CallableOwnerId::Conformance(from_stable_impl(implementation)?),
    };
    let (selector_text, local) =
        crate::identity::split_source_callable_selector(&callable.selector).ok_or("callable source disambiguator is malformed")?;
    let selector = Selector::decode(selector_text);
    if selector.encode() != selector_text {
        return Err("stable callable selector is not canonical".into());
    }
    Ok(CallableId::new(owner, selector, from_stable_dispatch_side(callable.side)).with_local(local))
}

pub fn to_field_key_ref(key: &crate::field_key::FieldKey) -> telos_type_meta::field_key::FieldKeyRef {
    match key {
        crate::field_key::FieldKey::Symbol(s) => telos_type_meta::field_key::FieldKeyRef::Symbol(s.as_ref().into()),
        crate::field_key::FieldKey::String(s) => telos_type_meta::field_key::FieldKeyRef::String(s.as_ref().into()),
        crate::field_key::FieldKey::Int(i) => telos_type_meta::field_key::FieldKeyRef::Int(i.clone()),
        crate::field_key::FieldKey::Bool(b) => telos_type_meta::field_key::FieldKeyRef::Bool(*b),
    }
}

pub fn from_field_key_ref(key: &telos_type_meta::field_key::FieldKeyRef) -> crate::field_key::FieldKey {
    match key {
        telos_type_meta::field_key::FieldKeyRef::Symbol(s) => crate::field_key::FieldKey::symbol(s.as_ref()),
        telos_type_meta::field_key::FieldKeyRef::String(s) => crate::field_key::FieldKey::string(s.as_ref()),
        telos_type_meta::field_key::FieldKeyRef::Int(i) => crate::field_key::FieldKey::Int(i.clone()),
        telos_type_meta::field_key::FieldKeyRef::Bool(b) => crate::field_key::FieldKey::Bool(*b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{ImplId, ImplLocalId, VariantId};
    use telos_common::selector::Selector;

    #[test]
    fn stable_callable_owners_preserve_all_source_identity_categories() {
        let module = ModuleId {
            project: ProjectIdentity::Universe,
            path: Default::default(),
        };
        let declaration = DeclarationId::new(module.clone(), "Box".into());
        let owners = [
            CallableOwnerId::Declaration(declaration.clone()),
            CallableOwnerId::Variant(VariantId::new(declaration.clone(), Selector::getter("A").unwrap())),
            CallableOwnerId::Variant(VariantId::new(declaration, Selector::getter("B").unwrap())),
            CallableOwnerId::Conformance(ImplId::new(module.clone(), ImplLocalId(1))),
            CallableOwnerId::Conformance(ImplId::new(module, ImplLocalId(2))),
        ];
        let projects = ProjectUniverse::new();
        let context = StableIdentityContext::new(&projects);
        let projected: Vec<_> = owners
            .into_iter()
            .map(|owner| {
                let callable = CallableId::new(owner, Selector::getter("foo").unwrap(), DispatchSide::Instance);
                let stable = to_stable_callable(&callable);
                assert_eq!(stable, to_stable_callable_with_context(&callable, &context));
                assert_eq!(stable.selector.as_ref(), callable.selector.encode());
                stable
            })
            .collect();
        assert_eq!(projected.iter().collect::<std::collections::BTreeSet<_>>().len(), projected.len());
        assert!(projected[0].owner.try_declaration().is_some());
        assert!(projected[1].owner.try_declaration().is_none());
        assert!(projected[1].owner.enclosing_declaration().is_some());
        assert!(projected[3].owner.enclosing_declaration().is_none());
    }

    #[test]
    fn source_callable_local_roundtrips_through_all_owner_codecs() {
        use crate::artifact::{StableOwnerCatalog, empty_owner_inputs};
        use crate::identity::{CallableLocalId, SOURCE_CALLABLE_LOCAL_SEPARATOR};
        use telos_type_meta::allocation::AllocationBudget;

        let module = ModuleId::universe_root();
        let declaration = DeclarationId::new(module.clone(), "RouteOwner".into());
        let owners = [
            CallableOwnerId::Declaration(declaration.clone()),
            CallableOwnerId::Variant(VariantId::new(declaration, Selector::getter("Case").unwrap())),
            CallableOwnerId::Conformance(ImplId::new(module, ImplLocalId(3))),
        ];
        let (mut world, projects) = empty_owner_inputs();
        world.external_projects.push(to_stable_module(&ModuleId::universe_root()).project);
        let catalog = StableOwnerCatalog::new(&world, &projects).unwrap();
        let context = StableIdentityContext::new(&projects);
        for owner in owners {
            for side in [DispatchSide::Instance, DispatchSide::Class] {
                for ordinal in [0, 1, 7, u32::MAX] {
                    let callable = CallableId::new(owner.clone(), Selector::getter("route").unwrap(), side)
                        .with_local(CallableLocalId(ordinal));
                    let stable = to_stable_callable(&callable);
                    assert_eq!(stable, to_stable_callable_with_context(&callable, &context));
                    if ordinal == 0 {
                        assert_eq!(stable.selector.as_ref(), callable.selector.encode());
                    }
                    assert_eq!(from_stable_callable(&stable).unwrap(), callable);
                    assert_eq!(catalog.callable(&stable).unwrap(), callable);
                    assert_eq!(
                        catalog.callable_with_allocation_budget(&stable, &mut AllocationBudget::new(1 << 20)).unwrap(),
                        callable
                    );
                    assert_eq!(
                        crate::artifact::import::import_stable_callable_with_allocation_budget(
                            &stable, &mut AllocationBudget::new(1 << 20)
                        ).unwrap(),
                        callable
                    );
                }
            }
        }

        let primary = CallableId::new(
            DeclarationId::new(ModuleId::universe_root(), "RouteOwner".into()),
            Selector::getter("route").unwrap(),
            DispatchSide::Instance,
        );
        for suffix in ["", "0", "-1", "4294967296", "1x", "1\u{1f}2"] {
            let mut stable = to_stable_callable(&primary);
            stable.selector = format!("{}{}{}", primary.selector.encode(), SOURCE_CALLABLE_LOCAL_SEPARATOR, suffix).into_boxed_str();
            assert!(from_stable_callable(&stable).is_err());
            assert!(catalog.callable(&stable).is_err());
            assert!(catalog.callable_with_allocation_budget(&stable, &mut AllocationBudget::new(1 << 20)).is_err());
            assert!(crate::artifact::import::import_stable_callable_with_allocation_budget(
                &stable, &mut AllocationBudget::new(1 << 20)
            ).is_err());
        }
    }

    #[test]
    fn p8_t1_stable_identities_and_field_keys() {
        use crate::identity::{DataComponentId, VariantFieldId};
        use crate::scalar::StaticInt;
        use crate::static_constant::StaticConstantId;
        use telos_common::selector::SelectorSlot;
        use telos_modules::identity::ModuleComponent;
        use telos_type_meta::field_key::FieldKeyRef;

        let mod1 = ModuleId {
            project: ProjectIdentity::Universe,
            path: Default::default(),
        };
        let mod2 = ModuleId {
            project: ProjectIdentity::Universe,
            path: telos_modules::ModulePath::from_components(vec![ModuleComponent::from_identifier("sub").unwrap()]),
        };

        // Same static constant name in two modules does not collide:
        let sc1 = StaticConstantId::new(mod1.clone(), "C");
        let sc2 = StaticConstantId::new(mod2.clone(), "C");
        let stable_sc1 = to_stable_static_constant(&sc1);
        let stable_sc2 = to_stable_static_constant(&sc2);
        assert_ne!(stable_sc1, stable_sc2);
        assert_eq!(stable_sc1.name.as_ref(), "C");
        assert_eq!(stable_sc2.name.as_ref(), "C");

        // Data components with same index but different owner do not collide:
        let decl1 = DeclarationId::new(mod1.clone(), "Point".into());
        let decl2 = DeclarationId::new(mod1.clone(), "Line".into());
        let comp1 = DataComponentId::new(decl1, 0);
        let comp2 = DataComponentId::new(decl2, 0);
        let stable_comp1 = to_stable_data_component(&comp1);
        let stable_comp2 = to_stable_data_component(&comp2);
        assert_ne!(stable_comp1, stable_comp2);
        assert_eq!(stable_comp1.index, 0);
        assert_eq!(stable_comp2.index, 0);

        // Variant fields with same index but different variant do not collide:
        let var_decl = DeclarationId::new(mod1.clone(), "Result".into());
        let var1 = VariantId::new(var_decl.clone(), Selector::method("Ok", [SelectorSlot::Positional]).unwrap());
        let var2 = VariantId::new(var_decl, Selector::method("Err", [SelectorSlot::Positional]).unwrap());
        let field1 = VariantFieldId::new(var1, 0);
        let field2 = VariantFieldId::new(var2, 0);
        let stable_field1 = to_stable_variant_field(&field1);
        let stable_field2 = to_stable_variant_field(&field2);
        assert_ne!(stable_field1, stable_field2);
        assert_eq!(stable_field1.index, 0);
        assert_eq!(stable_field2.index, 0);

        // FieldKeyRef distinctions and round-trip:
        let fk_sym = crate::field_key::FieldKey::symbol("x");
        let fk_str = crate::field_key::FieldKey::string("x");
        let ref_sym = to_field_key_ref(&fk_sym);
        let ref_str = to_field_key_ref(&fk_str);
        assert_ne!(ref_sym, ref_str);
        assert_eq!(ref_sym, FieldKeyRef::Symbol("x".into()));
        assert_eq!(ref_str, FieldKeyRef::String("x".into()));
        assert_eq!(from_field_key_ref(&ref_sym), fk_sym);
        assert_eq!(from_field_key_ref(&ref_str), fk_str);

        // Large / negative exact Int round-trip:
        let bigint = num_bigint::BigInt::parse_bytes(b"-999999999999999999999999999999999999999", 10).unwrap();
        let large_neg = StaticInt::new(bigint);
        let fk_int = crate::field_key::FieldKey::int(large_neg.clone());
        let ref_int = to_field_key_ref(&fk_int);
        assert_eq!(ref_int, FieldKeyRef::Int(large_neg));
        assert_eq!(from_field_key_ref(&ref_int), fk_int);

        // Bool round-trip:
        let fk_bool = crate::field_key::FieldKey::bool(true);
        let ref_bool = to_field_key_ref(&fk_bool);
        assert_eq!(ref_bool, FieldKeyRef::Bool(true));
        assert_eq!(from_field_key_ref(&ref_bool), fk_bool);

        // Ordering equals P4 ordering: Symbol < String < Int < Bool:
        assert!(ref_sym < ref_str);
        assert!(ref_str < ref_int);
        assert!(ref_int < ref_bool);
    }
}

#[cfg(test)]
mod trusted_artifact_project_identity_tests {
    use super::*;
    use telos_compiler_artifact::digest::ArtifactDigest;
    use telos_modules::ValidatedPackageAuthorityReceipt;

    #[test]
    fn registered_package_project_exports_its_exact_stable_identity() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("dependency");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("Archon.toml"),
            "[package]\nname = \"dependency\"\nnamespace = \"dependency\"\nversion = \"1.0.0\"\n[lib]\n",
        )
        .unwrap();
        std::fs::write(root.join("src/.telos"), "").unwrap();
        let mut projects = ProjectUniverse::new();
        let id = projects.load_root(root.join("Archon.toml")).unwrap();
        let native = ProjectIdentity::Resolved(id);
        let before = to_stable_project_with_context(&native, &StableIdentityContext::new(&projects));
        assert!(matches!(before, StableProjectRef::SourceArtifact { .. }));

        let stable = StableProjectRef::Package {
            package: "dependency".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([4; 16]),
        };
        let digest = ArtifactDigest([5; 32]);
        let receipt = ValidatedPackageAuthorityReceipt::from_trusted_resolver(stable.clone(), digest, id).unwrap();
        projects.register_package_authority_receipt(&stable, receipt, Some(digest)).unwrap();
        let revisions = SourceRevisionReceipt::default();
        for context in [
            StableIdentityContext::new(&projects),
            StableIdentityContext::for_query(&projects),
            StableIdentityContext::new(&projects).with_source_revisions(&revisions),
        ] {
            assert_eq!(to_stable_project_with_context(&native, &context), stable);
        }
        assert!(revisions.revisions.lock().unwrap().is_empty());
    }

    #[test]
    fn publishing_identity_overrides_only_its_project_in_both_fingerprint_modes() {
        fn add_project(projects: &mut ProjectUniverse, root: &std::path::Path, name: &str) -> ResolvedProjectId {
            std::fs::create_dir_all(root.join("src")).unwrap();
            std::fs::write(
                root.join("Archon.toml"),
                format!("[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"1.0.0\"\n[lib]\n"),
            )
            .unwrap();
            std::fs::write(root.join("src/.telos"), "").unwrap();
            projects.load_root(root.join("Archon.toml")).unwrap()
        }

        let temp = tempfile::tempdir().unwrap();
        let mut projects = ProjectUniverse::new();
        let publishing_project = add_project(&mut projects, &temp.path().join("publishing"), "publishing");
        let receipt_project = add_project(&mut projects, &temp.path().join("receipt"), "receipt");
        let source_project = add_project(&mut projects, &temp.path().join("source"), "source");

        let publishing_identity = StableProjectRef::Package {
            package: "publishing".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([7; 16]),
        };
        let receipt_identity = StableProjectRef::Package {
            package: "receipt".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([8; 16]),
        };
        let digest = ArtifactDigest([9; 32]);
        let receipt = ValidatedPackageAuthorityReceipt::from_trusted_resolver(receipt_identity.clone(), digest, receipt_project).unwrap();
        projects.register_package_authority_receipt(&receipt_identity, receipt, Some(digest)).unwrap();

        let revisions = SourceRevisionReceipt::default();
        let context = StableIdentityContext::publishing(&projects, publishing_project, &publishing_identity).with_source_revisions(&revisions);
        for context in [&context, &context.for_query_fingerprints()] {
            assert_eq!(
                to_stable_project_with_context(&ProjectIdentity::Resolved(publishing_project), context),
                publishing_identity
            );
            assert_eq!(
                to_stable_project_with_context(&ProjectIdentity::Resolved(receipt_project), context),
                receipt_identity
            );
            assert!(matches!(
                to_stable_project_with_context(&ProjectIdentity::Resolved(source_project), context),
                StableProjectRef::SourceArtifact { .. }
            ));
            assert_eq!(
                to_stable_project_with_context(&ProjectIdentity::Universe, context),
                StableProjectRef::Builtin {
                    namespace: "universe".into(),
                    version: "0.1.0".into(),
                }
            );
        }
    }
}
