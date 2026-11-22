//! Canonical class-instantiation product.
//!
//! A class is *effectively abstract* when it is declared `abstract` **or** any
//! inherited abstract-member requirement remains unresolved. Declared
//! abstractness never propagates to a subclass; unresolved requirements do
//! (Class Model §20).
//!
//! This module is the single semantic owner of that fact. Compiler layouts,
//! runtime flags, executable recipes and runtime metadata project the product
//! and must never recompute it independently.
//!
//! # Requirement identity
//!
//! A requirement is the exact abstract source callable that introduced it, as a
//! [`CallableId`] (declaring owner, selector, dispatch side, local ordinal). A
//! bare `(side, selector)` pair is not enough evidence that one concrete member
//! discharges every requirement sharing that selector.
//!
//! # Discharge
//!
//! A concrete or re-declared member `M` discharges inherited requirement `R`
//! when both share a dispatch side and selector and:
//!
//! - neither dispatch entry is a typed route set: the established
//!   selector-keyed override rule applies (compatibility is diagnosed by the
//!   override checker, not here); or
//! - at least one entry is a typed route set: both must be route arms with the
//!   identical canonical route domain. An unmatched arm stays unresolved.

use std::collections::{BTreeMap, BTreeSet};

use telos_ast::ast::{ClassMember, ImplementationKind, MemberBody};

use crate::identity::{CallableId, DeclarationId, DispatchSide};
use crate::routes::RouteDomainId;

/// One unresolved abstract-member requirement of a class.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ClassAbstractRequirement {
    /// Abstract source callable that introduced the requirement.
    pub callable: CallableId,
}

/// Canonical instantiation facts of one class declaration.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ClassInstantiationProduct {
    /// Whether the declaration itself carries the `abstract` modifier.
    pub declared_abstract: bool,
    /// Inherited and own abstract-member requirements not yet discharged.
    pub unresolved: BTreeSet<ClassAbstractRequirement>,
}

impl ClassInstantiationProduct {
    /// Whether the class may not be instantiated directly.
    pub fn is_effectively_abstract(&self) -> bool {
        self.declared_abstract || !self.unresolved.is_empty()
    }
}

/// Canonical class-instantiation products keyed by class declaration.
///
/// Absence of a row means the fact is *unavailable* (legacy artifact or a
/// declaration with no class authority). It never means "concrete".
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ClassInstantiationTable {
    entries: BTreeMap<DeclarationId, ClassInstantiationProduct>,
}

impl ClassInstantiationTable {
    /// Creates an empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the product of `declaration`, if available.
    pub fn get(&self, declaration: &DeclarationId) -> Option<&ClassInstantiationProduct> {
        self.entries.get(declaration)
    }

    /// Inserts or replaces the product of `declaration`.
    pub fn insert(&mut self, declaration: DeclarationId, product: ClassInstantiationProduct) {
        self.entries.insert(declaration, product);
    }

    /// Iterates products in canonical declaration order.
    pub fn iter(&self) -> impl Iterator<Item = (&DeclarationId, &ClassInstantiationProduct)> {
        self.entries.iter()
    }

    /// Number of products.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the table has no products.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// One own member of a class as seen by the instantiation derivation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassMemberFact {
    /// Exact source callable of the member.
    pub callable: CallableId,
    /// Whether the member is an abstract requirement (a body-less `Telos`
    /// declaration) rather than a concrete implementation.
    pub is_requirement: bool,
    /// Canonical route domain when the member is an arm of a typed route set.
    pub route_domain: Option<RouteDomainId>,
}

/// Returns whether a class member declares an abstract requirement: a Telos
/// declaration with no body.
pub fn class_member_is_requirement(member: &ClassMember) -> bool {
    match member {
        ClassMember::Method(method) => method.implementation == ImplementationKind::Telos && matches!(method.body, MemberBody::Declaration),
        ClassMember::Getter(getter) => getter.implementation == ImplementationKind::Telos && matches!(getter.body, MemberBody::Declaration),
        ClassMember::Setter(setter) => setter.implementation == ImplementationKind::Telos && matches!(setter.body, MemberBody::Declaration),
        ClassMember::Index(index) => index.implementation == ImplementationKind::Telos && matches!(index.body, MemberBody::Declaration),
        _ => false,
    }
}

fn same_entry(left: &CallableId, right_side: DispatchSide, right_selector: &telos_common::selector::Selector) -> bool {
    left.side == right_side && &left.selector == right_selector
}

/// Derives a class's instantiation product from its inherited product and own
/// members.
///
/// `inherited_domain` resolves the route domain of an inherited requirement
/// (`None` when its entry is not a typed route set).
pub fn derive_class_instantiation(
    declared_abstract: bool,
    inherited: Option<&ClassInstantiationProduct>,
    inherited_domain: impl Fn(&ClassAbstractRequirement) -> Option<RouteDomainId>,
    own_members: &[ClassMemberFact],
) -> ClassInstantiationProduct {
    let mut unresolved = inherited.map(|product| product.unresolved.clone()).unwrap_or_default();
    for member in own_members {
        let side = member.callable.side;
        let selector = &member.callable.selector;
        unresolved.retain(|requirement| {
            if !same_entry(&requirement.callable, side, selector) {
                return true;
            }
            match (inherited_domain(requirement), &member.route_domain) {
                (None, None) => false,
                (Some(inherited), Some(own)) => &inherited != own,
                // A route arm never discharges a plain entry and vice versa.
                _ => true,
            }
        });
        if member.is_requirement {
            unresolved.insert(ClassAbstractRequirement {
                callable: member.callable.clone(),
            });
        }
    }
    ClassInstantiationProduct { declared_abstract, unresolved }
}

/// Route domain of the arm realized by `callable`, when its dispatch entry in
/// `owner` is a typed route set.
fn route_domain_of(dispatch: &crate::dispatch::SurfaceDispatchResolver, owner: &DeclarationId, callable: &CallableId) -> Option<RouteDomainId> {
    let surface = dispatch.surface(owner)?;
    let signature = surface.surface(callable.side).callable_signatures.get(&callable.selector)?;
    let route = signature.route.as_ref()?;
    route.arm_for(callable).map(|arm| arm.id.domain.clone())
}

/// Collects the class definitions of parsed source modules, keyed by declaration.
pub(crate) fn collect_source_classes<'a>(
    programs: impl IntoIterator<Item = (&'a crate::identity::ModuleId, &'a telos_ast::ast::Program)>,
) -> BTreeMap<DeclarationId, &'a telos_ast::ast::ClassDef> {
    let mut classes = BTreeMap::new();
    for (module, program) in programs {
        for statement in &program.statements {
            if let telos_ast::ast::Statement::Class(class_def) = statement {
                classes.insert(DeclarationId::new(module.clone(), class_def.name.clone().into()), class_def);
            }
        }
    }
    classes
}

/// Builds the class-instantiation table for `classes`, starting from `base`
/// (products already established for imported classes).
///
/// Classes are derived superclass-first so inherited requirements are always
/// available. A class whose superclass has no product (unresolved or
/// unavailable authority) inherits nothing; it is already diagnosed elsewhere.
/// A declaration-only member remains a requirement unless semantic provider
/// preflight deferred its body to attribute elaboration.
pub(crate) fn build_class_instantiation_table(
    base: &ClassInstantiationTable,
    classes: &BTreeMap<DeclarationId, &telos_ast::ast::ClassDef>,
    hierarchy: &crate::types::relation::MapTypeHierarchy,
    dispatch: &crate::dispatch::SurfaceDispatchResolver,
    pending: &crate::attribute_staging::PendingAttributeProviders,
) -> ClassInstantiationTable {
    let mut table = base.clone();
    let mut done: BTreeSet<DeclarationId> = BTreeSet::new();
    let order: Vec<DeclarationId> = classes.keys().cloned().collect();
    for declaration in order {
        // Walk to the nearest already-derived ancestor first; bounded by class
        // count so a (diagnosed) superclass cycle cannot loop.
        let mut chain = vec![declaration.clone()];
        while let Some(superclass) = hierarchy.superclass(chain.last().expect("non-empty chain")) {
            if !classes.contains_key(superclass) || done.contains(superclass) || chain.contains(superclass) || chain.len() > classes.len() {
                break;
            }
            chain.push(superclass.clone());
        }
        for current in chain.into_iter().rev() {
            if !done.insert(current.clone()) {
                continue;
            }
            let class_def = classes[&current];
            let inherited = hierarchy.superclass(&current).and_then(|superclass| table.get(superclass)).cloned();
            let own_members: Vec<ClassMemberFact> = class_def
                .members
                .iter()
                .filter_map(|member| {
                    let callable = crate::checker::declaration_signature::callable_id_for_member_in(&current, &class_def.members, member)?;
                    Some(ClassMemberFact {
                        is_requirement: class_member_is_requirement(member) && !pending.contains_key(&callable),
                        route_domain: route_domain_of(dispatch, &current, &callable),
                        callable,
                    })
                })
                .collect();
            let product = derive_class_instantiation(
                class_def.is_abstract,
                inherited.as_ref(),
                |requirement| match &requirement.callable.owner {
                    crate::identity::CallableOwnerId::Declaration(owner) => route_domain_of(dispatch, owner, &requirement.callable),
                    _ => None,
                },
                &own_members,
            );
            table.insert(current, product);
        }
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{CallableOwnerId, ModuleId};
    use telos_common::selector::Selector;

    fn decl(name: &str) -> DeclarationId {
        DeclarationId::new(ModuleId::universe_root(), name.into())
    }

    fn callable(owner: &str, selector: &str, side: DispatchSide) -> CallableId {
        CallableId::new(CallableOwnerId::Declaration(decl(owner)), Selector::decode(selector), side)
    }

    fn member(owner: &str, selector: &str, side: DispatchSide, is_requirement: bool) -> ClassMemberFact {
        ClassMemberFact {
            callable: callable(owner, selector, side),
            is_requirement,
            route_domain: None,
        }
    }

    fn no_domain(_: &ClassAbstractRequirement) -> Option<RouteDomainId> {
        None
    }

    #[test]
    fn declared_abstract_does_not_propagate_but_requirements_do() {
        let parent = derive_class_instantiation(true, None, no_domain, &[]);
        assert!(parent.is_effectively_abstract());
        assert!(parent.unresolved.is_empty());
        let child = derive_class_instantiation(false, Some(&parent), no_domain, &[]);
        assert!(!child.is_effectively_abstract());

        let with_requirement = derive_class_instantiation(false, None, no_domain, &[member("A", "area", DispatchSide::Instance, true)]);
        assert!(with_requirement.is_effectively_abstract());
        let inherited = derive_class_instantiation(false, Some(&with_requirement), no_domain, &[]);
        assert!(inherited.is_effectively_abstract());
    }

    #[test]
    fn concrete_member_discharges_matching_side_and_selector_only() {
        let base = derive_class_instantiation(false, None, no_domain, &[member("A", "area", DispatchSide::Instance, true)]);
        let other_side = derive_class_instantiation(false, Some(&base), no_domain, &[member("B", "area", DispatchSide::Class, false)]);
        assert!(other_side.is_effectively_abstract());
        let other_selector = derive_class_instantiation(false, Some(&base), no_domain, &[member("B", "perimeter", DispatchSide::Instance, false)]);
        assert!(other_selector.is_effectively_abstract());
        let discharged = derive_class_instantiation(false, Some(&base), no_domain, &[member("B", "area", DispatchSide::Instance, false)]);
        assert!(!discharged.is_effectively_abstract());
    }

    #[test]
    fn redeclared_requirement_replaces_inherited_one() {
        let base = derive_class_instantiation(false, None, no_domain, &[member("A", "area", DispatchSide::Instance, true)]);
        let redeclared = derive_class_instantiation(false, Some(&base), no_domain, &[member("B", "area", DispatchSide::Instance, true)]);
        assert_eq!(redeclared.unresolved.len(), 1);
        assert_eq!(
            redeclared.unresolved.iter().next().unwrap().callable.owner,
            CallableOwnerId::Declaration(decl("B"))
        );
    }
}

#[cfg(test)]
mod artifact_round_trip_tests {
    use super::*;
    use crate::artifact::export::export_class_instantiations;
    use crate::artifact::import::import_class_instantiations;
    use crate::artifact::projection::ArtifactProjectionScope;
    use crate::identity::ModuleId;
    use crate::metadata::stable_identity::StableIdentityContext;
    use std::sync::Arc;
    use telos_modules::project::ProjectUniverse;
    use telos_type_meta::allocation::AllocationBudget;

    const SOURCE: &str =
        "abstract base class Marker {}\nbase class Shape {\n  area -> Int\n  perimeter -> Int\n}\nclass Half is Shape {\n  area -> Int { 1 }\n}\n";

    /// Exported rows import to the identical table, and a later analysis that
    /// has only the imported rows for the base classes (no base source)
    /// derives the same subclass product as the full-source analysis.
    #[test]
    fn exported_rows_round_trip_and_seed_source_free_subclass_analysis() {
        let module = ModuleId::universe_root();
        let program = Arc::new(telos_ast::parse(SOURCE, 0).program);
        let analysis = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            Arc::from(SOURCE),
            program.clone(),
            crate::request::SemanticProductRequest::workspace_full(),
        )
        .expect("analysis");
        let snapshot = &analysis.snapshot;

        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let rows = export_class_instantiations(snapshot, &ArtifactProjectionScope::whole_image(), &identity).expect("export");
        assert!(rows.rows().is_some(), "current export is always available");
        let mut budget = AllocationBudget::new(1 << 20);
        let imported = import_class_instantiations(&rows, &mut budget).expect("import");
        assert_eq!(&imported, &*snapshot.class_instantiation, "export then import is lossless");

        // Source-free seed: only the base classes' imported rows are known.
        let mut base = ClassInstantiationTable::new();
        for (declaration, product) in imported.iter().filter(|(declaration, _)| &*declaration.name != "Half") {
            base.insert(declaration.clone(), product.clone());
        }
        let mut classes = collect_source_classes([(&module, &*program)]);
        classes.retain(|declaration, _| &*declaration.name == "Half");
        assert_eq!(classes.len(), 1);

        let seeded = build_class_instantiation_table(&base, &classes, &snapshot.hierarchy, &snapshot.dispatch, &snapshot.pending_attribute_providers);
        let half = DeclarationId::new(module.clone(), "Half".into());
        assert_eq!(
            seeded.get(&half),
            snapshot.class_instantiation.get(&half),
            "seeded subclass agrees with full analysis"
        );
        assert_eq!(seeded.get(&half).expect("Half row").unresolved.len(), 1, "perimeter stays required");
        assert!(seeded.get(&half).expect("Half row").is_effectively_abstract());
    }

    /// A world that never recorded the facts imports as an empty table, which
    /// means unavailable, never concrete.
    #[test]
    fn legacy_unavailable_rows_import_as_an_empty_table() {
        let mut budget = AllocationBudget::new(1 << 20);
        let imported =
            import_class_instantiations(&telos_compiler_artifact::semantic::world::ClassInstantiationRowsV1::Unavailable, &mut budget).expect("import");
        assert!(imported.is_empty());
    }
}

#[cfg(test)]
mod canonical_baseline_coverage_tests {
    /// Every class declared in Universe source has a canonical instantiation
    /// row, and the baseline inheritance policy of every native-surface class
    /// matches its source modifiers. Native-only classes without source have
    /// no row, which means unavailable.
    #[test]
    fn universe_source_classes_have_rows_and_matching_policy() {
        let baseline = crate::CanonicalUniverseSemanticBaseline::build();
        let mut source_classes = 0usize;
        let mut policy_mismatches = Vec::new();
        let mut missing_rows = Vec::new();
        for node in baseline.provider.nodes() {
            let path = telos_modules::ModulePath::from_components(
                node.path
                    .iter()
                    .map(|part| telos_modules::ModuleComponent::from_identifier(part).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module = telos_modules::ModuleId::universe(path);
            let parsed = baseline.provider.load_parsed(&module).expect("universe module parses");
            for statement in &parsed.program.statements {
                let telos_ast::ast::Statement::Class(class_def) = statement else { continue };
                source_classes += 1;
                let declaration = crate::identity::DeclarationId::new(module.clone(), class_def.name.clone().into());
                if baseline.base_class_instantiation.get(&declaration).is_none() {
                    missing_rows.push(declaration.clone());
                }
                if let Some(policy) = baseline.base_hierarchy.inheritance_policy(&declaration)
                    && (policy.is_base != class_def.is_base || policy.is_sealed != class_def.is_sealed)
                {
                    policy_mismatches.push(format!(
                        "{}: baseline (base={}, sealed={}) vs source (base={}, sealed={})",
                        declaration.name, policy.is_base, policy.is_sealed, class_def.is_base, class_def.is_sealed
                    ));
                }
            }
        }
        assert!(source_classes > 0, "Universe must declare source classes");
        assert!(
            missing_rows.is_empty(),
            "Universe source classes without an instantiation row: {missing_rows:?}"
        );
        assert!(policy_mismatches.is_empty(), "baseline policy disagrees with source: {policy_mismatches:#?}");
    }
}
