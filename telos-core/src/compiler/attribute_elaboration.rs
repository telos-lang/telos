//! Declaration elaboration driver for privileged attributes.
//!
//! Consumes the semantic staging products
//! ([`telos_semantic::attribute_staging::PrivilegedAttributeApplication`]),
//! groups them by host declaration, and runs privileged hooks phase by phase
//! into one [`DeclarationTransaction`] per declaration:
//!
//! ```text
//! Layout → Implementation → Dynamic / DynamicClass → Registration
//! ```
//!
//! - ATTR-STATIC-BEFORE-HOOK: if any application on a declaration failed
//!   staging (non-static configuration, illegal or ambiguous target), no hook
//!   of that declaration runs.
//! - ATTR-ATOMIC-PUBLICATION: one hook rejection or one plan conflict aborts
//!   the declaration; nothing of it publishes.
//! - Within a phase, applications run in canonical (owner, occurrence) order,
//!   which is also the composition order of the frozen plan.
//!
//! Hook *execution* is abstracted by [`HookExecutor`] so the driver and its
//! transactional guarantees are independent of the static-evaluator binding
//! that runs `deriveLayout`/`deriveImplementation`/`bind`/`bindClass`/
//! `register` bodies with compiler-issued contexts.

use crate::compiler::attribute_plan::{ApplicationRef, AttributeEffect, DeclarationTransaction, DeclaredSurface, FrozenAttributePlan, PlanConflict};
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_semantic::attribute_analysis::{AttributeArgumentId, AttributeOwnerId};
use telos_semantic::attribute_staging::{PrivilegedAttributeApplication, PrivilegedProtocol};
use telos_semantic::identity::DeclarationId;

/// Canonical phase order of privileged hooks.
pub const PHASE_ORDER: [PrivilegedProtocol; 5] = [
    PrivilegedProtocol::Layout,
    PrivilegedProtocol::Implementation,
    PrivilegedProtocol::Dynamic,
    PrivilegedProtocol::DynamicClass,
    PrivilegedProtocol::Registration,
];

/// A hook rejected its declaration (`AttributeContext.reject`) or could not
/// be executed statically.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("attribute `@{}` rejected its declaration: {message}", .application.name)]
pub struct HookRejection {
    /// Rejecting application.
    pub application: ApplicationRef,
    /// Diagnostic message.
    pub message: String,
}

/// Executes one privileged hook and reports its compiler-issued effects.
pub trait HookExecutor {
    /// Runs `protocol`'s hook of `application`, appending every context effect
    /// to `effects` in issue order. The executor must only append effects whose
    /// `application` is `reference`.
    fn execute(
        &mut self,
        application: &PrivilegedAttributeApplication,
        reference: &ApplicationRef,
        protocol: PrivilegedProtocol,
        effects: &mut Vec<AttributeEffect>,
    ) -> Result<(), HookRejection>;
}

/// Why one declaration published no attribute plan.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ElaborationFailure {
    /// At least one application failed semantic staging; no hook ran.
    #[error("{0} attribute application(s) failed staging")]
    Staging(usize),
    /// A hook rejected the declaration.
    #[error(transparent)]
    Rejected(HookRejection),
    /// The combined plan failed validation.
    #[error("{} attribute plan conflict(s)", .0.len())]
    Conflicts(Vec<PlanConflict>),
}

/// The nominal host declaration of one application.
pub fn host_declaration(id: &AttributeArgumentId) -> Option<DeclarationId> {
    match &id.owner {
        AttributeOwnerId::Declaration(declaration) => Some(declaration.clone()),
        AttributeOwnerId::Callable(callable) => callable.try_declaration_owner().cloned(),
        AttributeOwnerId::Field(field) => Some(field.owner.clone()),
        AttributeOwnerId::Module(_) => None,
    }
}

/// Groups privileged applications by host declaration in canonical order.
pub fn applications_by_host(
    applications: &BTreeMap<AttributeArgumentId, Arc<PrivilegedAttributeApplication>>,
) -> BTreeMap<DeclarationId, Vec<Arc<PrivilegedAttributeApplication>>> {
    let mut grouped: BTreeMap<DeclarationId, Vec<Arc<PrivilegedAttributeApplication>>> = BTreeMap::new();
    for (id, application) in applications {
        if let Some(host) = host_declaration(id) {
            grouped.entry(host).or_default().push(application.clone());
        }
    }
    grouped
}

/// Elaborates every privileged application of one declaration atomically.
pub fn elaborate_declaration(
    surface: Arc<DeclaredSurface>,
    applications: &[Arc<PrivilegedAttributeApplication>],
    executor: &mut dyn HookExecutor,
) -> Result<FrozenAttributePlan, ElaborationFailure> {
    let rejected = applications.iter().filter(|application| !application.is_admitted()).count();
    if rejected > 0 {
        return Err(ElaborationFailure::Staging(rejected));
    }
    let references = applications
        .iter()
        .enumerate()
        .map(|(ordinal, application)| ApplicationRef {
            ordinal: ordinal as u32,
            name: application.id.attribute_name.clone(),
            range: application.range,
        })
        .collect::<Vec<_>>();
    let mut transaction = DeclarationTransaction::new(surface);
    for phase in PHASE_ORDER {
        for (application, reference) in applications.iter().zip(&references) {
            if application.protocol(phase).is_none() {
                continue;
            }
            let mut effects = Vec::new();
            executor.execute(application, reference, phase, &mut effects).map_err(ElaborationFailure::Rejected)?;
            for effect in effects {
                debug_assert_eq!(effect.application(), reference, "hooks may only issue effects for their own application");
                transaction.record(effect);
            }
        }
    }
    transaction.commit().map_err(ElaborationFailure::Conflicts)
}

/// The production [`HookExecutor`]: replays the hooks that semantic staging
/// executed on the static evaluator
/// ([`telos_semantic::attribute_context`]). Hook execution itself is a
/// deterministic semantic product (fresh budget per hook, effects never
/// memoized); this executor only binds each staged effect to the canonical
/// declaration identity of its application's target.
#[derive(Clone, Copy, Debug, Default)]
pub struct StagedHookExecutor;

fn staged_target_rejection(reference: &ApplicationRef, operation: &str) -> HookRejection {
    HookRejection {
        application: reference.clone(),
        message: format!("`{operation}` is not available for this attribute's target"),
    }
}

/// Binds one staged effect to its application's own target declaration.
pub fn bind_staged_effect(
    application: &PrivilegedAttributeApplication,
    reference: &ApplicationRef,
    effect: &telos_semantic::attribute_context::StagedHookEffect,
) -> Result<AttributeEffect, HookRejection> {
    use telos_semantic::attribute_context::StagedHookEffect as Staged;
    let callable = || match &application.id.owner {
        AttributeOwnerId::Callable(callable) => Some(callable.clone()),
        _ => None,
    };
    let application_ref = reference.clone();
    Ok(match effect {
        Staged::Reserve { key, logical } => AttributeEffect::Reserve {
            application: application_ref,
            key: key.clone(),
            logical: *logical,
        },
        Staged::LayoutLookup { key, logical } => AttributeEffect::LayoutLookup {
            application: application_ref,
            key: key.clone(),
            logical: *logical,
        },
        Staged::Represent { representation } => {
            let AttributeOwnerId::Field(storage) = &application.id.owner else {
                return Err(staged_target_rejection(reference, "represent"));
            };
            AttributeEffect::Represent {
                application: application_ref,
                storage: storage.clone(),
                representation: *representation,
            }
        }
        Staged::Transform { frame, transformer } => AttributeEffect::Transform {
            application: application_ref,
            target: callable().ok_or_else(|| staged_target_rejection(reference, "transform"))?,
            frame: *frame,
            transformer: *transformer,
        },
        Staged::Provide { frame, body } => AttributeEffect::Provide {
            application: application_ref,
            target: callable().ok_or_else(|| staged_target_rejection(reference, "provide"))?,
            frame: *frame,
            body: *body,
        },
        Staged::Intercept { class_wide, interceptor } => AttributeEffect::Intercept {
            application: application_ref,
            target: if *class_wide {
                crate::compiler::attribute_plan::InterceptTarget::ClassWide
            } else {
                crate::compiler::attribute_plan::InterceptTarget::Callable(callable().ok_or_else(|| staged_target_rejection(reference, "intercept"))?)
            },
            interceptor: *interceptor,
        },
        Staged::Publish { key, metadata } => AttributeEffect::Publish {
            application: application_ref,
            target: callable().ok_or_else(|| staged_target_rejection(reference, "publish"))?,
            key: *key,
            metadata: *metadata,
        },
    })
}

impl HookExecutor for StagedHookExecutor {
    fn execute(
        &mut self,
        application: &PrivilegedAttributeApplication,
        reference: &ApplicationRef,
        protocol: PrivilegedProtocol,
        effects: &mut Vec<AttributeEffect>,
    ) -> Result<(), HookRejection> {
        use telos_semantic::attribute_context::HookOutcome;
        let rejection = |message: &str| HookRejection {
            application: reference.clone(),
            message: message.into(),
        };
        let hook = application
            .hooks
            .iter()
            .find(|hook| hook.protocol == protocol)
            .ok_or_else(|| rejection("the hook was not executed by semantic staging"))?;
        match &hook.outcome {
            HookOutcome::Rejected(message) | HookOutcome::Failed(message) => Err(rejection(message)),
            HookOutcome::Completed(staged) => {
                for effect in staged.iter() {
                    effects.push(bind_staged_effect(application, reference, effect)?);
                }
                Ok(())
            }
        }
    }
}

/// Elaborates every attributed declaration of one semantic snapshot.
///
/// `pending` is the provider-preflight product: the declaration-only
/// callables of each host whose missing-body check was deferred to a directly
/// attached implementation provider.
pub fn elaborate_snapshot(
    snapshot: &telos_semantic::SemanticSnapshot,
    pending: &BTreeMap<DeclarationId, std::collections::BTreeSet<telos_semantic::identity::CallableId>>,
) -> BTreeMap<DeclarationId, Result<FrozenAttributePlan, ElaborationFailure>> {
    let mut executor = StagedHookExecutor;
    applications_by_host(&snapshot.privileged_attributes)
        .into_iter()
        .map(|(host, applications)| {
            let surface = Arc::new(DeclaredSurface::from_snapshot(snapshot, &host, pending.get(&host).cloned().unwrap_or_default()));
            let plan = elaborate_declaration(surface, &applications, &mut executor);
            (host, plan)
        })
        .collect()
}

/// Provider preflight (verification.md §5).
///
/// A concrete declaration-only callable (a Telos member with no body) is
/// *pending* when an admitted application attached directly to it selected
/// the `ImplementationDerive` phase. Its ordinary missing-body check is then
/// deferred to the declaration transaction, which requires exactly one
/// `provide` (`attribute.pending-provider-unsatisfied` /
/// `attribute.pending-provider-ambiguous`). A provider never creates a
/// callable: only callables already declared in source can be pending.
pub fn provider_preflight(
    program: &telos_ast::ast::Program,
    module: &telos_semantic::identity::ModuleId,
    applications: &BTreeMap<AttributeArgumentId, Arc<PrivilegedAttributeApplication>>,
) -> BTreeMap<DeclarationId, std::collections::BTreeSet<telos_semantic::identity::CallableId>> {
    use telos_ast::ast::{ClassMember, MemberBody, Statement};
    use telos_common::modifier::ImplementationKind;
    use telos_common::selector::SelectorKind;
    let mut bodyless = std::collections::BTreeSet::new();
    for statement in &program.statements {
        let Statement::Class(class) = statement else { continue };
        for member in &class.members {
            match member {
                ClassMember::Method(method) if matches!(method.body, MemberBody::Declaration) && method.implementation == ImplementationKind::Telos => {
                    bodyless.insert((class.name.as_str(), method.name.as_str(), SelectorKind::Method));
                }
                ClassMember::Getter(getter) if matches!(getter.body, MemberBody::Declaration) && getter.implementation == ImplementationKind::Telos => {
                    bodyless.insert((class.name.as_str(), getter.name.as_str(), SelectorKind::Getter));
                }
                _ => {}
            }
        }
    }
    let mut pending: BTreeMap<DeclarationId, std::collections::BTreeSet<telos_semantic::identity::CallableId>> = BTreeMap::new();
    for (id, application) in applications {
        if id.module() != module || !application.is_admitted() || application.protocol(PrivilegedProtocol::Implementation).is_none() {
            continue;
        }
        let AttributeOwnerId::Callable(callable) = &id.owner else { continue };
        let Some(owner) = callable.try_declaration_owner() else { continue };
        let Some(name) = callable.selector.name() else { continue };
        if bodyless.contains(&(owner.name.as_ref(), name, callable.selector.kind)) {
            pending.entry(owner.clone()).or_default().insert(callable.clone());
        }
    }
    pending
}

/// Elaborated attribute plans of the declarations owned by one module.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModuleAttributePlans {
    /// Committed, frozen plans by host declaration.
    pub plans: BTreeMap<DeclarationId, Arc<FrozenAttributePlan>>,
    /// Declarations whose transaction aborted. Staging and hook failures are
    /// already semantic diagnostics; conflicts are reported by lowering.
    pub failures: BTreeMap<DeclarationId, ElaborationFailure>,
    /// Provider-preflight result: pending declaration-only callables.
    pub pending: BTreeMap<DeclarationId, std::collections::BTreeSet<telos_semantic::identity::CallableId>>,
}

impl ModuleAttributePlans {
    /// Whether `callable` is a pending declaration-only callable of `owner`.
    pub fn is_pending(&self, owner: &DeclarationId, callable: &telos_semantic::identity::CallableId) -> bool {
        self.pending.get(owner).is_some_and(|pending| pending.contains(callable))
    }
}

/// Runs provider preflight and declaration elaboration for one module.
pub fn elaborate_module(
    snapshot: &telos_semantic::SemanticSnapshot,
    module: &telos_semantic::identity::ModuleId,
    program: Option<&telos_ast::ast::Program>,
) -> ModuleAttributePlans {
    let module_applications = snapshot
        .privileged_attributes
        .iter()
        .filter(|(id, _)| host_declaration(id).is_some_and(|host| &host.module == module))
        .map(|(id, application)| (id.clone(), application.clone()))
        .collect::<BTreeMap<_, _>>();
    if module_applications.is_empty() {
        return ModuleAttributePlans::default();
    }
    let pending = program.map(|program| provider_preflight(program, module, &module_applications)).unwrap_or_default();
    let mut executor = StagedHookExecutor;
    let mut result = ModuleAttributePlans {
        pending,
        ..ModuleAttributePlans::default()
    };
    for (host, applications) in applications_by_host(&module_applications) {
        let surface = Arc::new(DeclaredSurface::from_snapshot(snapshot, &host, result.pending.get(&host).cloned().unwrap_or_default()));
        match elaborate_declaration(surface, &applications, &mut executor) {
            Ok(plan) => {
                result.plans.insert(host, Arc::new(plan));
            }
            Err(failure) => {
                result.failures.insert(host, failure);
            }
        }
    }
    result
}
