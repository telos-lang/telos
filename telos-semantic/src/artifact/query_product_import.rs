//! Reconstruction of reusable typed query products from validated artifact rows.
//!
//! This module deliberately starts with the source-independent structural
//! declaration families whose live query implementations have no dependency
//! edges: `DataDeclaration`, `EnumDeclaration`, `AssociatedSurface`, and
//! `TypeMemberDeclaration`. Other query families remain
//! wire DTOs until their complete current-main dependency contract is imported.

use crate::artifact::identity::StableOwnerCatalog;
use crate::checker::declaration_signature::project_semantic_signature_with_allocation_budget;
use crate::db::fingerprint::{
    associated_surface_input_fingerprint, associated_surface_product_fingerprint, attribute_publication_product_fingerprint,
    callable_declaration_contract_input_fingerprint, callable_declaration_contract_product_fingerprint, callable_definition_input_fingerprint,
    callable_definition_product_fingerprint, data_declaration_input_fingerprint, data_declaration_product_fingerprint, declaration_shell_input_fingerprint,
    declaration_shell_product_fingerprint, declaration_surface_query_input_fingerprint, declaration_surface_with_generated_product_fingerprint,
    enum_declaration_input_fingerprint, enum_declaration_product_fingerprint, hierarchy_edge_input_fingerprint, hierarchy_edge_product_fingerprint,
    type_member_declaration_input_fingerprint, type_member_declaration_product_fingerprint,
};
use crate::db::product::{CallableDeclarationContractProduct, DataDeclarationProduct, DeclarationSurfaceProduct, EnumDeclarationProduct};
use crate::db::{DependencyEdge, InputFingerprint, ProductFingerprint, QueryKey, SemanticDb, SemanticProduct};
use crate::declarations::TypeDeclarationShell;
use crate::diagnostic::SemanticDiagnostic;
use crate::enum_semantics::VariantInfo;
use crate::hierarchy_product::HierarchyEdgeProduct;
use crate::identity::{DeclarationId, DispatchSide};
use crate::surface::{DeclarationSurface, FrozenMemberSurfaceBuilder, FrozenSurfaceMapError};
use crate::types::store::TypeStore;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_compiler_artifact::query::{
    DependencyEvidenceEntryV4, PortableQueryKindV1 as Kind, PortableQueryProductFamilyV1, QueryImageV4, QueryRootEntryV4,
    portable_structural_dependency_product_fingerprint_v4, portable_structural_root_fingerprints_v4,
};
use telos_compiler_artifact::semantic::world::SemanticWorldV4;
use telos_compiler_artifact::{ArtifactError, ValidationError};
use telos_type_meta::allocation::AllocationBudget;

/// One typed, fingerprint-validated query product staged from an artifact.
#[derive(Clone, Debug)]
pub(crate) struct ImportedReadyQueryProduct {
    pub key: QueryKey,
    pub input_fingerprint: InputFingerprint,
    pub product_fingerprint: ProductFingerprint,
    pub product: SemanticProduct,
    pub dependencies: Vec<(QueryKey, ProductFingerprint)>,
}

/// Typed artifact query products that have passed current-main reconstruction
/// and canonical fingerprint validation.
#[derive(Clone, Debug, Default)]
pub struct ImportedQueryProducts {
    ready: Vec<ImportedReadyQueryProduct>,
    /// Fingerprint-validated dependency products. These remain non-authoritative
    /// until a reusable root proves a closed dependency set that references them.
    evidence: Vec<ImportedReadyQueryProduct>,
    /// Dependency-only fingerprints whose authority must be supplied by the
    /// receiving immutable artifact graph. StaticConstant rows are never
    /// promoted to local reusable query products.
    aggregate_evidence: Vec<(QueryKey, ProductFingerprint)>,
}

impl ImportedQueryProducts {
    pub fn len(&self) -> usize {
        self.ready.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ready.is_empty()
    }

    /// Number of validated dependency-only products retained for future closed
    /// dependency-set promotion. This count does not imply reusable authority.
    pub fn validated_evidence_len(&self) -> usize {
        self.evidence.len()
    }

    /// Publishes the staged products into the one current-main semantic database.
    ///
    /// Imported generation publication is deliberately restricted to a fresh
    /// database. T4 owns construction of that database and its surrounding
    /// workspace session; this helper must not overlay artifact authority onto
    /// an unrelated live generation.
    ///
    /// Authenticates staged closure and topological order before trusted
    /// publication in a database transaction. Immutable evidence may already
    /// be attached despite the absence of local rows.
    ///
    /// Architecture: `docs/spec/arch/semantic/queries/query-publication.md`.
    pub(crate) fn publish_into_empty_db(&self, db: &mut SemanticDb) -> Result<(), ArtifactError> {
        if db.query_keys().next().is_some() {
            return Err(invalid("artifact query products require an empty semantic database"));
        }

        let mut by_key = BTreeMap::<&QueryKey, &ImportedReadyQueryProduct>::new();
        for item in &self.ready {
            if by_key.insert(&item.key, item).is_some() {
                return Err(invalid(format!("duplicate ready query product key {:?}", item.key)));
            }
        }

        let mut aggregate_evidence = BTreeMap::<QueryKey, ProductFingerprint>::new();
        for (key, expected_fingerprint) in &self.aggregate_evidence {
            if !matches!(key, QueryKey::StaticConstant(_)) {
                return Err(invalid(format!("unsupported aggregate-only query dependency {key:?}")));
            }
            if let Some(previous) = aggregate_evidence.insert(key.clone(), *expected_fingerprint) {
                if previous != *expected_fingerprint {
                    return Err(invalid(format!("conflicting aggregate dependency evidence for {key:?}")));
                }
                return Err(invalid(format!("duplicate aggregate dependency evidence for {key:?}")));
            }
            let Some(actual_fingerprint) = db.dependency_fingerprint(key) else {
                return Err(invalid(format!("aggregate dependency authority is unavailable for {key:?}")));
            };
            if actual_fingerprint != *expected_fingerprint {
                return Err(invalid(format!("aggregate dependency fingerprint mismatch for {key:?}")));
            }
        }

        let mut in_degree = BTreeMap::<&QueryKey, usize>::new();
        let mut dependents = BTreeMap::<&QueryKey, Vec<&QueryKey>>::new();
        for item in &self.ready {
            in_degree.entry(&item.key).or_insert(0);
            let mut seen_deps = BTreeSet::new();
            for (dep_key, observed_fingerprint) in &item.dependencies {
                if dep_key == &item.key {
                    return Err(invalid(format!("artifact query product {:?} contains a self-dependency", item.key)));
                }
                if !seen_deps.insert(dep_key) {
                    return Err(invalid(format!("artifact query product {:?} has duplicate dependency {:?}", item.key, dep_key)));
                }
                if let Some(dep_item) = by_key.get(dep_key) {
                    if dep_item.product_fingerprint != *observed_fingerprint {
                        return Err(invalid(format!(
                            "artifact query product {:?} dependency {:?} fingerprint mismatch",
                            item.key, dep_key
                        )));
                    }
                    *in_degree.entry(&item.key).or_insert(0) += 1;
                    dependents.entry(&dep_item.key).or_default().push(&item.key);
                } else {
                    let Some(aggregate_fingerprint) = aggregate_evidence.get(dep_key) else {
                        return Err(invalid(format!(
                            "artifact query product {:?} depends on unimported key {:?}",
                            item.key, dep_key
                        )));
                    };
                    if aggregate_fingerprint != observed_fingerprint {
                        return Err(invalid(format!(
                            "artifact query product {:?} dependency {:?} fingerprint does not match aggregate evidence",
                            item.key, dep_key
                        )));
                    }
                }
            }
        }

        let mut ready_queue = BTreeSet::<&QueryKey>::new();
        for (&key, &deg) in &in_degree {
            if deg == 0 {
                ready_queue.insert(key);
            }
        }
        let mut publish_order = Vec::with_capacity(self.ready.len());
        while let Some(key) = ready_queue.pop_first() {
            publish_order.push(key);
            if let Some(children) = dependents.get(key) {
                for &child in children {
                    if let Some(deg) = in_degree.get_mut(child) {
                        *deg -= 1;
                        if *deg == 0 {
                            ready_queue.insert(child);
                        }
                    }
                }
            }
        }
        if publish_order.len() != self.ready.len() {
            return Err(invalid("artifact ready query graph contains a dependency cycle"));
        }

        db.begin_transaction();
        let revision = db.revision();
        for key in publish_order {
            let ready = by_key[key];
            let edges = ready.dependencies.iter().map(|(dep_key, observed)| DependencyEdge {
                dependent: ready.key.clone(),
                dependency: dep_key.clone(),
                observed_fingerprint: *observed,
            });
            if db
                .publish_trusted_product_ready(
                    ready.key.clone(),
                    revision,
                    ready.input_fingerprint,
                    ready.product_fingerprint,
                    ready.product.clone(),
                    edges,
                )
                .is_err()
            {
                db.rollback_transaction();
                return Err(invalid("artifact query product publication became stale"));
            }
        }
        db.commit_transaction();
        Ok(())
    }
}

/// Reconstructs the first reusable structural query-product families.
///
/// Roots are independently bound to exact semantic rows before this function is
/// called. Here their portable wire fingerprints are validated first, then they
/// are relocated to live keys and rebuilt as current-main typed products. The
/// receiving SemanticDb gets freshly computed local input/product fingerprints.
///
/// Structural dependency evidence is also reconstructed and fingerprint-checked,
/// but evidence alone is never promoted to `Ready`. Later query families must
/// explicitly prove a closed dependency set reachable from an imported root
/// before those dependency products become database authority.
pub(crate) fn reconstruct_structural_query_products(
    image: &QueryImageV4,
    aggregates: &super::semantic_import::ImportedSemanticAggregates,
    associated: &super::associated_import::ImportedAssociatedAuthority,
    callables: &super::callable_import::ImportedCallableAuthority,
    dispatch: &super::dispatch_import::ImportedDispatchAuthority,
    attributes: Option<&super::attribute_import::ImportedSemanticAttributes>,
    structural_contracts: Option<&super::import::LoadedStructuralContracts>,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
    allocations: &mut AllocationBudget,
) -> Result<ImportedQueryProducts, ArtifactError> {
    let root_count = image
        .supported_roots
        .iter()
        .filter(|root| is_structural_kind(root.key.kind) || root.key.kind == Kind::AttributePublication)
        .count();
    let evidence_count = image
        .dependency_evidence
        .iter()
        .filter(|evidence| is_structural_kind(evidence.key.kind))
        .count();
    let aggregate_evidence_count = image
        .dependency_evidence
        .iter()
        .filter(|evidence| evidence.key.kind == Kind::StaticConstant)
        .count();

    if root_count == 0 && evidence_count == 0 && aggregate_evidence_count == 0 {
        return Ok(ImportedQueryProducts::default());
    }

    let mut ready = allocations.vector::<ImportedReadyQueryProduct>(root_count).map_err(ArtifactError::Allocation)?;
    let mut evidence_products = allocations
        .vector::<ImportedReadyQueryProduct>(evidence_count)
        .map_err(ArtifactError::Allocation)?;
    let mut aggregate_evidence = allocations
        .vector::<(QueryKey, ProductFingerprint)>(aggregate_evidence_count)
        .map_err(ArtifactError::Allocation)?;
    let empty_diagnostics = allocations.arc_slice(Vec::<SemanticDiagnostic>::new()).map_err(ArtifactError::Allocation)?;
    let mut referenced_evidence_indices = BTreeSet::<usize>::new();

    for root in &image.supported_roots {
        let imported = match root.key.kind {
            Kind::DataDeclaration => reconstruct_data_root(root, aggregates, store, owners, world, empty_diagnostics.clone(), allocations)?,
            Kind::EnumDeclaration => reconstruct_enum_root(root, aggregates, store, owners, world, empty_diagnostics.clone(), allocations)?,
            Kind::AssociatedSurface => reconstruct_associated_surface_root(root, associated, owners, world)?,
            Kind::TypeMemberDeclaration => reconstruct_type_member_root(root, associated, owners, world)?,
            Kind::CallableDefinition => reconstruct_callable_definition_root(root, callables, store, owners, world)?,
            Kind::CallableDeclarationContract => reconstruct_callable_declaration_contract_root(
                root,
                image,
                callables,
                store,
                owners,
                world,
                empty_diagnostics.clone(),
                &mut referenced_evidence_indices,
                allocations,
            )?,
            Kind::AttributePublication => reconstruct_attribute_publication_root(root, image, attributes, owners, world, &mut referenced_evidence_indices)?,
            _ => continue,
        };
        ready.push(imported);
    }

    let mut evidence_by_idx = BTreeMap::<usize, ImportedReadyQueryProduct>::new();
    for (idx, evidence) in image.dependency_evidence.iter().enumerate() {
        if evidence.key.kind == Kind::StaticConstant {
            if evidence.key.owner != evidence.stable_aggregate_owner {
                return Err(invalid("static-constant dependency evidence points at a different exact stable owner"));
            }
            let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
            if !matches!(key, QueryKey::StaticConstant(_)) {
                return Err(invalid("static-constant dependency evidence did not relocate to StaticConstant"));
            }
            aggregate_evidence.push((key, ProductFingerprint::new(evidence.product_fingerprint)));
            continue;
        }
        let imported = match evidence.key.kind {
            Kind::DataDeclaration => Some(reconstruct_data_evidence(
                evidence,
                aggregates,
                store,
                owners,
                world,
                empty_diagnostics.clone(),
                allocations,
            )?),
            Kind::EnumDeclaration => Some(reconstruct_enum_evidence(
                evidence,
                aggregates,
                store,
                owners,
                world,
                empty_diagnostics.clone(),
                allocations,
            )?),
            Kind::AssociatedSurface => Some(reconstruct_associated_surface_evidence(evidence, associated, owners, world)?),
            Kind::TypeMemberDeclaration => Some(reconstruct_type_member_evidence(evidence, associated, owners, world)?),
            Kind::CallableDefinition => Some(reconstruct_callable_definition_evidence(evidence, callables, store, owners, world)?),
            Kind::CallableDeclarationContract => Some(reconstruct_callable_declaration_contract_evidence(
                evidence,
                callables,
                store,
                owners,
                world,
                empty_diagnostics.clone(),
                allocations,
            )?),
            _ => None,
        };
        if let Some(imported) = imported {
            if referenced_evidence_indices.contains(&idx) {
                evidence_by_idx.insert(idx, imported.clone());
            }
            evidence_products.push(imported);
        }
    }

    for dep_idx in referenced_evidence_indices {
        let evidence = image
            .dependency_evidence
            .get(dep_idx)
            .ok_or_else(|| invalid("query root references absent dependency evidence"))?;
        if evidence.key.kind == Kind::StaticConstant {
            continue;
        }
        let promoted = if let Some(existing) = evidence_by_idx.get(&dep_idx) {
            existing.clone()
        } else {
            match evidence.key.kind {
                Kind::AttributePublication => reconstruct_attribute_publication_evidence(evidence, attributes, owners)?,
                Kind::DeclarationShell => reconstruct_declaration_shell_evidence(evidence, structural_contracts, store, owners, world, allocations)?,
                Kind::HierarchyEdge => reconstruct_hierarchy_edge_evidence(evidence, structural_contracts, aggregates, owners)?,
                Kind::DeclarationSurface => {
                    reconstruct_declaration_surface_evidence(evidence, dispatch, callables, store, owners, empty_diagnostics.clone(), allocations)?
                }
                Kind::CallableDeclarationContract => {
                    reconstruct_callable_declaration_contract_evidence(evidence, callables, store, owners, world, empty_diagnostics.clone(), allocations)?
                }
                other => {
                    return Err(invalid(format!("reconstructed root depends on unsupported dependency evidence kind {other:?}")));
                }
            }
        };
        // Structural wire fingerprints authenticate the portable semantic row,
        // while the receiving database uses freshly reconstructed current-main
        // fingerprints. Non-structural evidence still has a single fingerprint
        // representation and must match byte-for-byte here.
        if !is_structural_kind(evidence.key.kind) && promoted.product_fingerprint.raw() != evidence.product_fingerprint {
            return Err(invalid(format!(
                "promoted dependency {:?} product fingerprint does not match evidence",
                evidence.key.kind
            )));
        }
        if let Some(existing_root) = ready.iter().find(|entry| entry.key == promoted.key) {
            if existing_root.product_fingerprint != promoted.product_fingerprint {
                return Err(invalid(format!(
                    "dependency evidence for {:?} conflicts with root product fingerprint",
                    promoted.key
                )));
            }
        } else {
            ready.push(promoted);
        }
    }

    // Dependency indices carry portable evidence fingerprints. Translate them
    // only after every referenced dependency has been reconstructed and
    // authenticated, so the live DB records the exact current-main product
    // fingerprint it will actually publish.
    let local_dependency_fingerprints = ready
        .iter()
        .map(|item| (item.key.clone(), item.product_fingerprint))
        .collect::<BTreeMap<_, _>>();
    for item in &mut ready {
        for (dependency, observed) in &mut item.dependencies {
            if let Some(local_fingerprint) = local_dependency_fingerprints.get(dependency) {
                *observed = *local_fingerprint;
            } else if !aggregate_evidence
                .iter()
                .any(|(aggregate_key, fingerprint)| aggregate_key == dependency && fingerprint == observed)
            {
                return Err(invalid(format!(
                    "artifact query product {:?} depends on unimported key {dependency:?}",
                    item.key
                )));
            }
        }
    }

    // Wire keys are unique already; these checks catch any stable-owner
    // relocation aliasing before either roots or dependency evidence can become
    // database authority.
    ready.sort_by(|left, right| left.key.cmp(&right.key));
    if ready.windows(2).any(|pair| pair[0].key == pair[1].key) {
        return Err(invalid("multiple artifact query roots relocate to the same live query key"));
    }
    evidence_products.sort_by(|left, right| left.key.cmp(&right.key));
    if evidence_products.windows(2).any(|pair| pair[0].key == pair[1].key) {
        return Err(invalid("multiple artifact dependency entries relocate to the same live query key"));
    }

    Ok(ImportedQueryProducts {
        ready,
        evidence: evidence_products,
        aggregate_evidence,
    })
}

fn reconstruct_data_root(
    root: &QueryRootEntryV4,
    aggregates: &super::semantic_import::ImportedSemanticAggregates,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
    diagnostics: Arc<[SemanticDiagnostic]>,
    allocations: &mut AllocationBudget,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_zero_dependency_contract(root)?;
    validate_portable_root_fingerprints(root, world)?;
    let key = QueryKey::from_portable_owner(root.key.kind, &root.key.owner, owners)?;
    let QueryKey::DataDeclaration(owner) = &key else {
        return Err(invalid("data query root did not relocate to DataDeclaration"));
    };
    let product = data_product(owner, aggregates, diagnostics, allocations)?;
    let input_fingerprint = data_declaration_input_fingerprint(&product, store);
    let product_fingerprint = data_declaration_product_fingerprint(&product, store);
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::DataDeclaration(product)))
}

fn reconstruct_enum_root(
    root: &QueryRootEntryV4,
    aggregates: &super::semantic_import::ImportedSemanticAggregates,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
    diagnostics: Arc<[SemanticDiagnostic]>,
    allocations: &mut AllocationBudget,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_zero_dependency_contract(root)?;
    validate_portable_root_fingerprints(root, world)?;
    let key = QueryKey::from_portable_owner(root.key.kind, &root.key.owner, owners)?;
    let QueryKey::EnumDeclaration(owner) = &key else {
        return Err(invalid("enum query root did not relocate to EnumDeclaration"));
    };
    let product = enum_product(owner, aggregates, diagnostics, allocations)?;
    let input_fingerprint = enum_declaration_input_fingerprint(&product, store);
    let product_fingerprint = enum_declaration_product_fingerprint(&product, store);
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::EnumDeclaration(product)))
}

fn reconstruct_data_evidence(
    evidence: &DependencyEvidenceEntryV4,
    aggregates: &super::semantic_import::ImportedSemanticAggregates,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
    diagnostics: Arc<[SemanticDiagnostic]>,
    allocations: &mut AllocationBudget,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    validate_portable_evidence_fingerprint(evidence, world)?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::DataDeclaration(owner) = &key else {
        return Err(invalid("data dependency evidence did not relocate to DataDeclaration"));
    };
    let product = data_product(owner, aggregates, diagnostics, allocations)?;
    let input_fingerprint = data_declaration_input_fingerprint(&product, store);
    let product_fingerprint = data_declaration_product_fingerprint(&product, store);
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::DataDeclaration(product)))
}

fn reconstruct_enum_evidence(
    evidence: &DependencyEvidenceEntryV4,
    aggregates: &super::semantic_import::ImportedSemanticAggregates,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
    diagnostics: Arc<[SemanticDiagnostic]>,
    allocations: &mut AllocationBudget,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    validate_portable_evidence_fingerprint(evidence, world)?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::EnumDeclaration(owner) = &key else {
        return Err(invalid("enum dependency evidence did not relocate to EnumDeclaration"));
    };
    let product = enum_product(owner, aggregates, diagnostics, allocations)?;
    let input_fingerprint = enum_declaration_input_fingerprint(&product, store);
    let product_fingerprint = enum_declaration_product_fingerprint(&product, store);
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::EnumDeclaration(product)))
}

fn reconstruct_associated_surface_root(
    root: &QueryRootEntryV4,
    associated: &super::associated_import::ImportedAssociatedAuthority,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_zero_dependency_contract(root)?;
    validate_portable_root_fingerprints(root, world)?;
    let key = QueryKey::from_portable_owner(root.key.kind, &root.key.owner, owners)?;
    let QueryKey::AssociatedSurface(owner) = &key else {
        return Err(invalid("associated-surface query root did not relocate to AssociatedSurface"));
    };
    let surface = associated
        .surface(owner)
        .cloned()
        .ok_or_else(|| invalid("associated-surface query owner has no reconstructed P7 semantic authority"))?;
    let input_fingerprint = associated_surface_input_fingerprint(&surface);
    let product_fingerprint = associated_surface_product_fingerprint(&surface);
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::AssociatedSurface(surface)))
}

fn reconstruct_associated_surface_evidence(
    evidence: &DependencyEvidenceEntryV4,
    associated: &super::associated_import::ImportedAssociatedAuthority,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    validate_portable_evidence_fingerprint(evidence, world)?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::AssociatedSurface(owner) = &key else {
        return Err(invalid("associated-surface dependency evidence did not relocate to AssociatedSurface"));
    };
    let surface = associated
        .surface(owner)
        .cloned()
        .ok_or_else(|| invalid("associated-surface dependency owner has no reconstructed P7 semantic authority"))?;
    let input_fingerprint = associated_surface_input_fingerprint(&surface);
    let product_fingerprint = associated_surface_product_fingerprint(&surface);
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::AssociatedSurface(surface)))
}

fn reconstruct_type_member_root(
    root: &QueryRootEntryV4,
    associated: &super::associated_import::ImportedAssociatedAuthority,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_zero_dependency_contract(root)?;
    validate_portable_root_fingerprints(root, world)?;
    let key = QueryKey::from_portable_owner(root.key.kind, &root.key.owner, owners)?;
    let QueryKey::TypeMemberDeclaration(id) = &key else {
        return Err(invalid("type-member query root did not relocate to TypeMemberDeclaration"));
    };
    let product = associated
        .type_member(id)
        .cloned()
        .ok_or_else(|| invalid("type-member query owner has no reconstructed P7 semantic authority"))?;
    let input_fingerprint = type_member_declaration_input_fingerprint(None, &product);
    let product_fingerprint = type_member_declaration_product_fingerprint(&product);
    Ok(ready(
        key,
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::TypeMemberDeclaration(product),
    ))
}

fn reconstruct_type_member_evidence(
    evidence: &DependencyEvidenceEntryV4,
    associated: &super::associated_import::ImportedAssociatedAuthority,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    validate_portable_evidence_fingerprint(evidence, world)?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::TypeMemberDeclaration(id) = &key else {
        return Err(invalid("type-member dependency evidence did not relocate to TypeMemberDeclaration"));
    };
    let product = associated
        .type_member(id)
        .cloned()
        .ok_or_else(|| invalid("type-member dependency owner has no reconstructed P7 semantic authority"))?;
    let input_fingerprint = type_member_declaration_input_fingerprint(None, &product);
    let product_fingerprint = type_member_declaration_product_fingerprint(&product);
    Ok(ready(
        key,
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::TypeMemberDeclaration(product),
    ))
}

fn reconstruct_callable_declaration_contract_root(
    root: &QueryRootEntryV4,
    image: &QueryImageV4,
    callables: &super::callable_import::ImportedCallableAuthority,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
    diagnostics: Arc<[SemanticDiagnostic]>,
    referenced_evidence_indices: &mut BTreeSet<usize>,
    allocations: &mut AllocationBudget,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    validate_portable_root_fingerprints(root, world)?;
    let key = QueryKey::from_portable_owner(root.key.kind, &root.key.owner, owners)?;
    let QueryKey::CallableDeclarationContract(callable) = &key else {
        return Err(invalid("callable-declaration-contract root did not relocate to CallableDeclarationContract"));
    };
    let contract = callables
        .contract(callable)
        .cloned()
        .ok_or_else(|| invalid("callable-declaration-contract root has no reconstructed declaration authority"))?;
    let input_fingerprint = callable_declaration_contract_input_fingerprint(&contract, store);
    let product_fingerprint = callable_declaration_contract_product_fingerprint(&contract, store);

    let mut dependencies = Vec::with_capacity(root.dependency_indices.len());
    for &dep_idx in &root.dependency_indices {
        let dep_idx = usize::try_from(dep_idx).map_err(|_| invalid("query dependency index exceeds address space"))?;
        let evidence = image
            .dependency_evidence
            .get(dep_idx)
            .ok_or_else(|| invalid("callable-declaration-contract root references out-of-bounds dependency evidence"))?;
        let dep_key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
        if dep_key == key {
            return Err(invalid("callable-declaration-contract root cannot depend on itself"));
        }
        referenced_evidence_indices.insert(dep_idx);
        dependencies.push((dep_key, ProductFingerprint::new(evidence.product_fingerprint)));
    }

    let product = allocations
        .arc(CallableDeclarationContractProduct::new(contract, diagnostics))
        .map_err(ArtifactError::Allocation)?;
    Ok(ready_with_dependencies(
        key,
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::CallableDeclarationContract(product),
        dependencies,
    ))
}

fn reconstruct_callable_declaration_contract_evidence(
    evidence: &DependencyEvidenceEntryV4,
    callables: &super::callable_import::ImportedCallableAuthority,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
    diagnostics: Arc<[SemanticDiagnostic]>,
    allocations: &mut AllocationBudget,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    validate_portable_evidence_fingerprint(evidence, world)?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::CallableDeclarationContract(callable) = &key else {
        return Err(invalid(
            "callable-declaration-contract evidence did not relocate to CallableDeclarationContract",
        ));
    };
    let contract = callables
        .contract(callable)
        .cloned()
        .ok_or_else(|| invalid("callable-declaration-contract evidence has no reconstructed declaration authority"))?;
    let input_fingerprint = callable_declaration_contract_input_fingerprint(&contract, store);
    let product_fingerprint = callable_declaration_contract_product_fingerprint(&contract, store);
    let product = allocations
        .arc(CallableDeclarationContractProduct::new(contract, diagnostics))
        .map_err(ArtifactError::Allocation)?;
    Ok(ready(
        key,
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::CallableDeclarationContract(product),
    ))
}

fn reconstruct_callable_definition_root(
    root: &QueryRootEntryV4,
    callables: &super::callable_import::ImportedCallableAuthority,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_zero_dependency_contract(root)?;
    validate_portable_root_fingerprints(root, world)?;
    let key = QueryKey::from_portable_owner(root.key.kind, &root.key.owner, owners)?;
    let QueryKey::CallableDefinition(callable) = &key else {
        return Err(invalid("callable-definition query root did not relocate to CallableDefinition"));
    };
    let product = callables
        .definition(callable)
        .cloned()
        .ok_or_else(|| invalid("callable-definition query owner has no reconstructed P7 semantic authority"))?;
    let input_fingerprint = callable_definition_input_fingerprint(&product, store);
    let product_fingerprint = callable_definition_product_fingerprint(&product, store);
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::CallableDefinition(product)))
}

fn reconstruct_callable_definition_evidence(
    evidence: &DependencyEvidenceEntryV4,
    callables: &super::callable_import::ImportedCallableAuthority,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    validate_portable_evidence_fingerprint(evidence, world)?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::CallableDefinition(callable) = &key else {
        return Err(invalid("callable-definition dependency evidence did not relocate to CallableDefinition"));
    };
    let product = callables
        .definition(callable)
        .cloned()
        .ok_or_else(|| invalid("callable-definition dependency owner has no reconstructed P7 semantic authority"))?;
    let input_fingerprint = callable_definition_input_fingerprint(&product, store);
    let product_fingerprint = callable_definition_product_fingerprint(&product, store);
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::CallableDefinition(product)))
}

fn data_product(
    owner: &DeclarationId,
    aggregates: &super::semantic_import::ImportedSemanticAggregates,
    diagnostics: Arc<[SemanticDiagnostic]>,
    allocations: &mut AllocationBudget,
) -> Result<Arc<DataDeclarationProduct>, ArtifactError> {
    let info = aggregates
        .data_semantics
        .data_info(owner)
        .cloned()
        .ok_or_else(|| invalid("data query identity has no reconstructed declaration product"))?;
    allocations.arc(DataDeclarationProduct { info, diagnostics }).map_err(ArtifactError::Allocation)
}

fn enum_product(
    owner: &DeclarationId,
    aggregates: &super::semantic_import::ImportedSemanticAggregates,
    diagnostics: Arc<[SemanticDiagnostic]>,
    allocations: &mut AllocationBudget,
) -> Result<Arc<EnumDeclarationProduct>, ArtifactError> {
    let info = aggregates
        .enum_semantics
        .enums
        .get(owner)
        .cloned()
        .ok_or_else(|| invalid("enum query identity has no reconstructed declaration product"))?;

    let mut variants = allocations.vector::<Arc<VariantInfo>>(info.variants.len()).map_err(ArtifactError::Allocation)?;
    for variant_id in info.variants.iter() {
        let variant = aggregates
            .enum_semantics
            .variants
            .get(variant_id)
            .ok_or_else(|| invalid("enum query identity references a missing reconstructed variant"))?;
        if &variant.id.owner != owner {
            return Err(invalid("enum query identity contains a variant owned by another declaration"));
        }
        variants.push(variant.clone());
    }
    let variants = allocations.arc_slice(variants).map_err(ArtifactError::Allocation)?;
    allocations
        .arc(EnumDeclarationProduct { info, variants, diagnostics })
        .map_err(ArtifactError::Allocation)
}

fn reconstruct_attribute_publication_root(
    root: &QueryRootEntryV4,
    image: &QueryImageV4,
    attributes: Option<&super::attribute_import::ImportedSemanticAttributes>,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
    referenced_evidence_indices: &mut BTreeSet<usize>,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    if root.product.family != PortableQueryProductFamilyV1::NominalDeclarationShell {
        return Err(invalid("attribute-publication root has invalid portable product family"));
    }
    let telos_compiler_artifact::query::PortableQueryOwnerKeyV1::Declaration(stable_decl) = &root.key.owner else {
        return Err(invalid("attribute-publication root requires declaration owner"));
    };
    let shell_matches = world
        .structural_contracts
        .declaration_shells
        .get(root.product.row_index as usize)
        .is_some_and(|row| &row.declaration == stable_decl);
    if !shell_matches {
        return Err(invalid("attribute-publication root points at a different nominal shell row"));
    }
    let attrs = attributes.ok_or_else(|| invalid("attribute-publication root requires semantic Attributes section"))?;
    let key = QueryKey::from_portable_owner(root.key.kind, &root.key.owner, owners)?;
    let QueryKey::AttributePublication(owner) = &key else {
        return Err(invalid("attribute-publication root did not relocate to AttributePublication"));
    };
    let publication = attrs
        .publications
        .get(owner)
        .cloned()
        .ok_or_else(|| invalid("missing imported AttributePublication product for query root"))?;
    let input_fingerprint = attrs
        .input_fingerprints
        .get(owner)
        .copied()
        .ok_or_else(|| invalid("missing imported AttributePublication input fingerprint for query root"))?;
    let product_fingerprint = attribute_publication_product_fingerprint(&publication);
    if input_fingerprint.raw() != root.input_fingerprint || product_fingerprint.raw() != root.product_fingerprint {
        return Err(invalid("attribute-publication root fingerprint does not match reconstructed product"));
    }

    let mut dependencies = Vec::with_capacity(root.dependency_indices.len());
    for &dep_idx in &root.dependency_indices {
        let dep_idx = usize::try_from(dep_idx).map_err(|_| invalid("query dependency index exceeds address space"))?;
        let evidence = image
            .dependency_evidence
            .get(dep_idx)
            .ok_or_else(|| invalid("query root references out-of-bounds dependency evidence"))?;
        let dep_key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
        if dep_key == key {
            return Err(invalid("attribute-publication root cannot depend on itself"));
        }
        referenced_evidence_indices.insert(dep_idx);
        dependencies.push((dep_key, ProductFingerprint::new(evidence.product_fingerprint)));
    }

    Ok(ready_with_dependencies(
        key,
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::AttributePublication(publication),
        dependencies,
    ))
}

fn reconstruct_attribute_publication_evidence(
    evidence: &DependencyEvidenceEntryV4,
    attributes: Option<&super::attribute_import::ImportedSemanticAttributes>,
    owners: &StableOwnerCatalog<'_>,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    let attrs = attributes.ok_or_else(|| invalid("attribute-publication evidence requires semantic Attributes section"))?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::AttributePublication(owner) = &key else {
        return Err(invalid("attribute-publication evidence did not relocate to AttributePublication"));
    };
    let publication = attrs
        .publications
        .get(owner)
        .cloned()
        .ok_or_else(|| invalid("missing imported AttributePublication product for dependency evidence"))?;
    let input_fingerprint = attrs
        .input_fingerprints
        .get(owner)
        .copied()
        .ok_or_else(|| invalid("missing imported AttributePublication input fingerprint for dependency evidence"))?;
    let product_fingerprint = attribute_publication_product_fingerprint(&publication);
    if product_fingerprint.raw() != evidence.product_fingerprint {
        return Err(invalid("attribute-publication dependency evidence fingerprint does not match product"));
    }
    Ok(ready(
        key,
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::AttributePublication(publication),
    ))
}

fn reconstruct_declaration_shell_evidence(
    evidence: &DependencyEvidenceEntryV4,
    structural_contracts: Option<&super::import::LoadedStructuralContracts>,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    world: &SemanticWorldV4,
    allocations: &mut AllocationBudget,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    validate_portable_evidence_fingerprint(evidence, world)?;
    let contracts = structural_contracts.ok_or_else(|| invalid("declaration-shell evidence requires structural contracts"))?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::DeclarationShell(decl) = &key else {
        return Err(invalid("declaration-shell evidence did not relocate to DeclarationShell"));
    };
    let shell = if let Some(info) = contracts.declaration_table.get(decl) {
        TypeDeclarationShell::Nominal(info.clone_with_allocation_budget(allocations).map_err(ArtifactError::Allocation)?)
    } else if let Some(alias) = contracts.type_aliases.get(decl) {
        TypeDeclarationShell::Alias(alias.clone_with_allocation_budget(allocations).map_err(ArtifactError::Allocation)?)
    } else {
        return Err(invalid("missing DeclarationShell product for dependency evidence"));
    };
    let input_fingerprint = declaration_shell_input_fingerprint(&shell, store);
    let product_fingerprint = declaration_shell_product_fingerprint(&shell, store);
    if product_fingerprint.raw() != evidence.product_fingerprint {
        return Err(invalid("declaration-shell dependency evidence fingerprint mismatch"));
    }
    let arc_shell = allocations.arc(shell).map_err(ArtifactError::Allocation)?;
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::DeclarationShell(arc_shell)))
}

fn reconstruct_hierarchy_edge_evidence(
    evidence: &DependencyEvidenceEntryV4,
    structural_contracts: Option<&super::import::LoadedStructuralContracts>,
    aggregates: &super::semantic_import::ImportedSemanticAggregates,
    owners: &StableOwnerCatalog<'_>,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    let contracts = structural_contracts.ok_or_else(|| invalid("hierarchy-edge evidence requires structural contracts"))?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::HierarchyEdge(class_decl) = &key else {
        return Err(invalid("hierarchy-edge evidence did not relocate to HierarchyEdge"));
    };
    let super_decl = contracts.hierarchy.superclass(class_decl).cloned();
    let policy = contracts.hierarchy.inheritance_policy(class_decl).unwrap_or_default();
    let product = Arc::new(HierarchyEdgeProduct::new_with_policy(class_decl.clone(), super_decl.clone(), policy));
    let form = if aggregates.data_semantics.data_info(class_decl).is_some() {
        2
    } else if aggregates.enum_semantics.enum_info(class_decl).is_some() {
        1
    } else {
        0
    };
    let product_fingerprint = hierarchy_edge_product_fingerprint(class_decl, form, super_decl.as_ref(), None, policy);
    let input_fingerprint = hierarchy_edge_input_fingerprint(class_decl, None, &super_decl, policy);
    if product_fingerprint.raw() != evidence.product_fingerprint {
        return Err(invalid("hierarchy-edge dependency evidence fingerprint mismatch"));
    }
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::HierarchyEdge(product)))
}

fn reconstruct_declaration_surface_evidence(
    evidence: &DependencyEvidenceEntryV4,
    dispatch: &super::dispatch_import::ImportedDispatchAuthority,
    callables: &super::callable_import::ImportedCallableAuthority,
    store: &TypeStore,
    owners: &StableOwnerCatalog<'_>,
    empty_diagnostics: Arc<[SemanticDiagnostic]>,
    allocations: &mut AllocationBudget,
) -> Result<ImportedReadyQueryProduct, ArtifactError> {
    require_exact_structural_aggregate_owner(evidence)?;
    let key = QueryKey::from_portable_owner(evidence.key.kind, &evidence.key.owner, owners)?;
    let QueryKey::DeclarationSurface(decl) = &key else {
        return Err(invalid("declaration-surface evidence did not relocate to DeclarationSurface"));
    };
    let imported_surface = dispatch
        .surface(decl)
        .ok_or_else(|| invalid("missing DeclarationSurface product for dependency evidence"))?;
    let mut surface = DeclarationSurface::new(Some(decl.clone()));
    for side in [DispatchSide::Instance, DispatchSide::Class] {
        let field_count = imported_surface.fields.iter().filter(|f| f.field.side == side).count();
        let callable_count = imported_surface.callables.iter().filter(|c| c.callable.side == side).count();
        let stored_count = imported_surface.stored_properties.iter().filter(|p| p.side == side).count();
        let mut builder = FrozenMemberSurfaceBuilder::new(field_count, callable_count, stored_count, allocations).map_err(ArtifactError::Allocation)?;
        for callable in imported_surface.callables.iter().filter(|c| c.callable.side == side) {
            let mut projected = project_semantic_signature_with_allocation_budget(&callable.signature, allocations).map_err(ArtifactError::Allocation)?;
            projected.return_type = callable.knowledge.clone();
            builder
                .add_callable(callable.callable.clone(), projected, callable.visibility, allocations)
                .map_err(ArtifactError::Allocation)?;
        }
        for field in imported_surface.fields.iter().filter(|f| f.field.side == side) {
            builder
                .add_field(field.field.clone(), field.knowledge.clone(), field.visibility, allocations)
                .map_err(ArtifactError::Allocation)?;
        }
        for property in imported_surface.stored_properties.iter().filter(|p| p.side == side) {
            builder.add_stored_property(property.clone(), allocations).map_err(ArtifactError::Allocation)?;
        }
        let map = builder.finish(allocations).map_err(|error| match error {
            FrozenSurfaceMapError::Allocation(error) => ArtifactError::Allocation(error),
            FrozenSurfaceMapError::DuplicateKey => invalid("declaration member surface contains duplicate identities"),
        })?;
        *surface.surface_mut(side) = map;
    }
    let product_fingerprint = declaration_surface_with_generated_product_fingerprint(&surface, |id| callables.signature(id).map(|v| &**v), store);
    let input_fingerprint = declaration_surface_query_input_fingerprint(&surface, &[], store);
    if product_fingerprint.raw() != evidence.product_fingerprint {
        return Err(invalid("declaration-surface dependency evidence fingerprint mismatch"));
    }
    let surface_arc = allocations.arc(surface).map_err(ArtifactError::Allocation)?;
    let product = allocations
        .arc(DeclarationSurfaceProduct::new(surface_arc, empty_diagnostics))
        .map_err(ArtifactError::Allocation)?;
    Ok(ready(key, input_fingerprint, product_fingerprint, SemanticProduct::DeclarationSurface(product)))
}

fn ready(key: QueryKey, input_fingerprint: InputFingerprint, product_fingerprint: ProductFingerprint, product: SemanticProduct) -> ImportedReadyQueryProduct {
    ready_with_dependencies(key, input_fingerprint, product_fingerprint, product, Vec::new())
}

fn ready_with_dependencies(
    key: QueryKey,
    input_fingerprint: InputFingerprint,
    product_fingerprint: ProductFingerprint,
    product: SemanticProduct,
    dependencies: Vec<(QueryKey, ProductFingerprint)>,
) -> ImportedReadyQueryProduct {
    ImportedReadyQueryProduct {
        key,
        input_fingerprint,
        product_fingerprint,
        product,
        dependencies,
    }
}

fn is_structural_kind(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::DataDeclaration
            | Kind::EnumDeclaration
            | Kind::AssociatedSurface
            | Kind::TypeMemberDeclaration
            | Kind::CallableDefinition
            | Kind::CallableDeclarationContract
    )
}

fn require_zero_dependency_contract(root: &QueryRootEntryV4) -> Result<(), ArtifactError> {
    if !root.dependency_indices.is_empty() {
        return Err(invalid(format!(
            "artifact {:?} root carries dependency edges but the current-main query contract has none",
            root.key.kind
        )));
    }
    Ok(())
}

fn require_exact_structural_aggregate_owner(evidence: &DependencyEvidenceEntryV4) -> Result<(), ArtifactError> {
    if evidence.key.owner != evidence.stable_aggregate_owner {
        return Err(invalid("structural dependency evidence points at a different exact stable owner"));
    }
    Ok(())
}

fn validate_portable_root_fingerprints(root: &QueryRootEntryV4, world: &SemanticWorldV4) -> Result<(), ArtifactError> {
    let Some((input, product)) = portable_structural_root_fingerprints_v4(root, world)? else {
        return Err(invalid("portable structural fingerprint requested for a non-structural query root"));
    };
    if root.input_fingerprint != input {
        return Err(invalid(format!(
            "artifact {:?} portable input fingerprint is stale or does not match its canonical semantic row",
            root.key.kind
        )));
    }
    if root.product_fingerprint != product {
        return Err(invalid(format!(
            "artifact {:?} portable product fingerprint is stale or does not match its canonical semantic row",
            root.key.kind
        )));
    }
    Ok(())
}

fn validate_portable_evidence_fingerprint(evidence: &DependencyEvidenceEntryV4, world: &SemanticWorldV4) -> Result<(), ArtifactError> {
    let Some(product) = portable_structural_dependency_product_fingerprint_v4(&evidence.key, world)? else {
        return Err(invalid("portable structural dependency fingerprint requested for a non-structural query key"));
    };
    if evidence.product_fingerprint != product {
        return Err(invalid(format!(
            "artifact {:?} portable dependency fingerprint is stale or does not match its canonical semantic row",
            evidence.key.kind
        )));
    }
    Ok(())
}

fn invalid(message: impl Into<String>) -> ArtifactError {
    ValidationError::ReferentialIntegrity(message.into()).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attribute_publication::AttributePublicationProduct;
    use telos_modules::{ModuleComponent, ModuleId, ModulePath};

    fn sample_declaration(name: &str) -> DeclarationId {
        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("attr_test").expect("valid component"),
        ]));
        DeclarationId::new(module, name.into())
    }

    fn sample_publication_item(name: &str, deps: Vec<(QueryKey, ProductFingerprint)>) -> ImportedReadyQueryProduct {
        let owner = sample_declaration(name);
        let product = Arc::new(AttributePublicationProduct::empty(owner.clone()));
        let product_fp = attribute_publication_product_fingerprint(&product);
        ImportedReadyQueryProduct {
            key: QueryKey::AttributePublication(owner),
            input_fingerprint: InputFingerprint::new(product_fp.raw() ^ 0x9e37),
            product_fingerprint: product_fp,
            product: SemanticProduct::AttributePublication(product),
            dependencies: deps,
        }
    }

    #[test]
    fn publish_into_empty_db_topologically_orders_attribute_dependencies_and_rejects_anomalies() {
        let parent = sample_publication_item("Parent", Vec::new());
        let child = sample_publication_item("Child", vec![(parent.key.clone(), parent.product_fingerprint)]);
        // Reverse order in `ready` (Child before Parent) so topological sort must reorder.
        let staged = ImportedQueryProducts {
            ready: vec![child.clone(), parent.clone()],
            evidence: Vec::new(),
            aggregate_evidence: Vec::new(),
        };
        let mut db = SemanticDb::new();
        staged.publish_into_empty_db(&mut db).expect("topological publish must succeed");
        assert!(db.product(&parent.key).is_some(), "parent AttributePublication published");
        assert!(db.product(&child.key).is_some(), "child AttributePublication published");

        // Cycle rejection: A -> B, B -> A
        let owner_a = sample_declaration("CycleA");
        let owner_b = sample_declaration("CycleB");
        let mut item_a = sample_publication_item("CycleA", Vec::new());
        let mut item_b = sample_publication_item("CycleB", Vec::new());
        item_a.dependencies = vec![(QueryKey::AttributePublication(owner_b.clone()), item_b.product_fingerprint)];
        item_b.dependencies = vec![(QueryKey::AttributePublication(owner_a.clone()), item_a.product_fingerprint)];
        let cycle = ImportedQueryProducts {
            ready: vec![item_a, item_b],
            evidence: Vec::new(),
            aggregate_evidence: Vec::new(),
        };
        let mut cycle_db = SemanticDb::new();
        assert!(cycle.publish_into_empty_db(&mut cycle_db).is_err(), "dependency cycle must be rejected");

        // Missing dependency rejection
        let missing = ImportedQueryProducts {
            ready: vec![child.clone()],
            evidence: Vec::new(),
            aggregate_evidence: Vec::new(),
        };
        let mut missing_db = SemanticDb::new();
        assert!(missing.publish_into_empty_db(&mut missing_db).is_err(), "unclosed dependency must be rejected");

        // Fingerprint mismatch rejection
        let mismatch_child = sample_publication_item(
            "Child",
            vec![(parent.key.clone(), ProductFingerprint::new(parent.product_fingerprint.raw() ^ 1))],
        );
        let mismatch = ImportedQueryProducts {
            ready: vec![parent.clone(), mismatch_child],
            evidence: Vec::new(),
            aggregate_evidence: Vec::new(),
        };
        let mut mismatch_db = SemanticDb::new();
        assert!(
            mismatch.publish_into_empty_db(&mut mismatch_db).is_err(),
            "stale dependency fingerprint must be rejected"
        );

        // Duplicate key rejection
        let dup = ImportedQueryProducts {
            ready: vec![parent.clone(), parent],
            evidence: Vec::new(),
            aggregate_evidence: Vec::new(),
        };
        let mut dup_db = SemanticDb::new();
        assert!(dup.publish_into_empty_db(&mut dup_db).is_err(), "duplicate ready key must be rejected");
    }

    #[test]
    fn static_constant_dependency_uses_immutable_fingerprint_without_local_product() {
        let image = crate::canonical_image::canonical_universe_formal_image().unwrap().clone();
        let (id, _) = image
            .snapshot()
            .static_constants
            .iter()
            .find(|(id, product)| product.is_authoritative_reduced_leaf(id))
            .expect("Universe fixture retains an authoritative reduced static constant");
        let dependency = QueryKey::StaticConstant(id.clone());
        let fingerprint = image
            .dependency_fingerprint(&dependency)
            .expect("canonical image provides exact reduced constant dependency evidence");
        let root = sample_publication_item("StaticDependency", vec![(dependency.clone(), fingerprint)]);
        let staged = ImportedQueryProducts {
            ready: vec![root.clone()],
            evidence: Vec::new(),
            aggregate_evidence: vec![(dependency.clone(), fingerprint)],
        };
        let mut db = SemanticDb::with_canonical_image(crate::identity::WorkspaceId::from_raw(92), image.clone());
        staged
            .publish_into_empty_db(&mut db)
            .expect("immutable reduced-leaf fingerprint authenticates the retained dependency edge");
        assert!(db.product(&root.key).is_some(), "dependent reusable query is published");
        assert!(db.product(&dependency).is_none(), "StaticConstant is not made into a local query product");
        assert_eq!(db.dependency_fingerprint(&dependency), Some(fingerprint));

        let missing_authority = ImportedQueryProducts {
            ready: vec![root.clone()],
            evidence: Vec::new(),
            aggregate_evidence: vec![(dependency.clone(), fingerprint)],
        };
        let mut missing_db = SemanticDb::new();
        assert!(
            missing_authority.publish_into_empty_db(&mut missing_db).is_err(),
            "missing immutable reduced-leaf authority must fail closed"
        );

        let altered_authority = ImportedQueryProducts {
            ready: vec![root],
            evidence: Vec::new(),
            aggregate_evidence: vec![(dependency, ProductFingerprint::new(fingerprint.raw() ^ 1))],
        };
        let mut altered_db = SemanticDb::with_canonical_image(crate::identity::WorkspaceId::from_raw(93), image);
        assert!(
            altered_authority.publish_into_empty_db(&mut altered_db).is_err(),
            "an altered static dependency fingerprint must fail closed"
        );
    }
}
