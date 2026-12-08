//! ACQ-037-B.1: compiler-private typed portable observed dependency frontier.
//!
//! This representation is deliberately separate from executable artifact query
//! persistence. It transports the original provider observations needed to
//! qualify checked-body acquisition without promoting open-world query kinds
//! into ordinary reusable artifact roots.

use crate::artifact::StableOwnerCatalog;
use crate::db::dependency::SemanticObservation;
use crate::db::{ProductFingerprint, QueryFingerprint, QueryKey};
use crate::identity::CallableId;
use crate::metadata::stable_identity::{
    StableIdentityContext, to_stable_callable_with_context, to_stable_declaration_with_context,
    to_stable_dispatch_side, to_stable_module_with_context, to_stable_variant_with_context,
};
use crate::trait_dispatch::{TraitDispatchBucketKey, TraitDispatchTargetFamily};
use telos_compiler_artifact::{ArtifactError, ValidationError};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::{
    StableCallableRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableVariantRef,
};

/// Byte-exact transport of the provider's observed fingerprint.
///
/// This wrapper does not assert that a query family's fingerprint algorithm is
/// portable across independently allocated semantic stores; ACQ-037 C audits
/// that property separately. B.1 must preserve, never manufacture, the
/// provider observation.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct PortableProductFingerprint([u8; 16]);

impl PortableProductFingerprint {
    fn capture(value: ProductFingerprint) -> Self {
        Self(*value.fingerprint().as_bytes())
    }

    fn relocate(self) -> ProductFingerprint {
        ProductFingerprint::from_fingerprint(QueryFingerprint::new(self.0))
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum PortableTraitDispatchTargetFamily {
    Declaration(StableDeclarationRef),
    ExactEnumCase(StableVariantRef),
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum PortableObservedQueryKey {
    DeclarationShell(StableDeclarationRef),
    DeclarationSurface(StableDeclarationRef),
    HierarchyEdge(StableDeclarationRef),
    CallableSignature(StableCallableRef),
    CallableDeclarationContract(StableCallableRef),
    DataDeclaration(StableDeclarationRef),
    EnumDeclaration(StableDeclarationRef),
    AssociatedSurface(StableDeclarationRef),
    LinkedName {
        module: StableModuleRef,
        name: Box<str>,
    },
    PublicExport {
        module: StableModuleRef,
        name: Box<str>,
    },
    ModuleBehaviorRoute {
        module: StableModuleRef,
        selector: Box<str>,
    },
    DerivedDispatchCandidates {
        selector: Box<str>,
        side: StableDispatchSide,
    },
    ModuleStaticBindingCatalog(StableModuleRef),
    ModuleStaticBindings(StableModuleRef),
    TraitDispatchBucket {
        target_family: PortableTraitDispatchTargetFamily,
        selector: Box<str>,
        side: StableDispatchSide,
    },
}

impl PortableObservedQueryKey {
    fn capture(key: &QueryKey, identity: &StableIdentityContext<'_>) -> Result<Self, ArtifactError> {
        Ok(match key {
            QueryKey::DeclarationShell(owner) => {
                Self::DeclarationShell(to_stable_declaration_with_context(owner, identity))
            }
            QueryKey::DeclarationSurface(owner) => {
                Self::DeclarationSurface(to_stable_declaration_with_context(owner, identity))
            }
            QueryKey::HierarchyEdge(owner) => {
                Self::HierarchyEdge(to_stable_declaration_with_context(owner, identity))
            }
            QueryKey::CallableSignature(owner) => {
                Self::CallableSignature(to_stable_callable_with_context(owner, identity))
            }
            QueryKey::CallableDeclarationContract(owner) => {
                Self::CallableDeclarationContract(to_stable_callable_with_context(owner, identity))
            }
            QueryKey::DataDeclaration(owner) => {
                Self::DataDeclaration(to_stable_declaration_with_context(owner, identity))
            }
            QueryKey::EnumDeclaration(owner) => {
                Self::EnumDeclaration(to_stable_declaration_with_context(owner, identity))
            }
            QueryKey::AssociatedSurface(owner) => {
                Self::AssociatedSurface(to_stable_declaration_with_context(owner, identity))
            }
            QueryKey::LinkedName(module, name) => Self::LinkedName {
                module: to_stable_module_with_context(module, identity),
                name: name.clone().into_boxed_str(),
            },
            QueryKey::PublicExport(module, name) => Self::PublicExport {
                module: to_stable_module_with_context(module, identity),
                name: name.clone().into_boxed_str(),
            },
            QueryKey::ModuleBehaviorRoute(module, selector) => Self::ModuleBehaviorRoute {
                module: to_stable_module_with_context(module, identity),
                selector: selector.encode().into_boxed_str(),
            },
            QueryKey::DerivedDispatchCandidates(selector, side) => {
                Self::DerivedDispatchCandidates {
                    selector: selector.encode().into_boxed_str(),
                    side: to_stable_dispatch_side(*side),
                }
            }
            QueryKey::ModuleStaticBindingCatalog(module) => {
                Self::ModuleStaticBindingCatalog(to_stable_module_with_context(module, identity))
            }
            QueryKey::ModuleStaticBindings(module) => {
                Self::ModuleStaticBindings(to_stable_module_with_context(module, identity))
            }
            QueryKey::TraitDispatchBucket(bucket) => {
                let target_family = match &bucket.target_family {
                    TraitDispatchTargetFamily::Declaration(owner) => {
                        PortableTraitDispatchTargetFamily::Declaration(
                            to_stable_declaration_with_context(owner, identity),
                        )
                    }
                    TraitDispatchTargetFamily::ExactEnumCase(owner) => {
                        PortableTraitDispatchTargetFamily::ExactEnumCase(
                            to_stable_variant_with_context(owner, identity),
                        )
                    }
                };
                Self::TraitDispatchBucket {
                    target_family,
                    selector: bucket.selector.encode().into_boxed_str(),
                    side: to_stable_dispatch_side(bucket.side),
                }
            }
            _ => {
                return Err(referential(format!(
                    "unsupported checked-body observed query family: {:?}",
                    key.kind()
                )));
            }
        })
    }

    fn relocate(
        &self,
        owners: &StableOwnerCatalog<'_>,
        allocations: &mut AllocationBudget,
    ) -> Result<QueryKey, ArtifactError> {
        let selector = |encoded: &str| crate::artifact::identity::canonical_selector(encoded);
        Ok(match self {
            Self::DeclarationShell(owner) => QueryKey::DeclarationShell(owners.declaration(owner)?),
            Self::DeclarationSurface(owner) => {
                QueryKey::DeclarationSurface(owners.declaration(owner)?)
            }
            Self::HierarchyEdge(owner) => QueryKey::HierarchyEdge(owners.declaration(owner)?),
            Self::CallableSignature(owner) => QueryKey::CallableSignature(
                owners.callable_with_allocation_budget(owner, allocations)?,
            ),
            Self::CallableDeclarationContract(owner) => QueryKey::CallableDeclarationContract(
                owners.callable_with_allocation_budget(owner, allocations)?,
            ),
            Self::DataDeclaration(owner) => QueryKey::DataDeclaration(owners.declaration(owner)?),
            Self::EnumDeclaration(owner) => QueryKey::EnumDeclaration(owners.declaration(owner)?),
            Self::AssociatedSurface(owner) => {
                QueryKey::AssociatedSurface(owners.declaration(owner)?)
            }
            Self::LinkedName { module, name } => {
                QueryKey::LinkedName(owners.module(module)?, name.to_string())
            }
            Self::PublicExport { module, name } => {
                QueryKey::PublicExport(owners.module(module)?, name.to_string())
            }
            Self::ModuleBehaviorRoute {
                module,
                selector: encoded,
            } => QueryKey::ModuleBehaviorRoute(owners.module(module)?, selector(encoded)?),
            Self::DerivedDispatchCandidates {
                selector: encoded,
                side,
            } => QueryKey::DerivedDispatchCandidates(
                selector(encoded)?,
                crate::artifact::identity::dispatch_side(*side),
            ),
            Self::ModuleStaticBindingCatalog(module) => {
                QueryKey::ModuleStaticBindingCatalog(owners.module(module)?)
            }
            Self::ModuleStaticBindings(module) => {
                QueryKey::ModuleStaticBindings(owners.module(module)?)
            }
            Self::TraitDispatchBucket {
                target_family,
                selector: encoded,
                side,
            } => {
                let target_family = match target_family {
                    PortableTraitDispatchTargetFamily::Declaration(owner) => {
                        TraitDispatchTargetFamily::Declaration(owners.declaration(owner)?)
                    }
                    PortableTraitDispatchTargetFamily::ExactEnumCase(owner) => {
                        TraitDispatchTargetFamily::ExactEnumCase(owners.variant(owner)?)
                    }
                };
                QueryKey::TraitDispatchBucket(TraitDispatchBucketKey {
                    target_family,
                    selector: selector(encoded)?,
                    side: crate::artifact::identity::dispatch_side(*side),
                })
            }
        })
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct PortableSemanticObservation {
    dependency: PortableObservedQueryKey,
    fingerprint: PortableProductFingerprint,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct CheckedBodyDependencyFrontier {
    owner: StableCallableRef,
    pub(super) observations: Box<[PortableSemanticObservation]>,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct RelocatedCheckedBodyDependencyFrontier {
    pub(super) owner: CallableId,
    pub(super) observations: Vec<SemanticObservation>,
}

impl CheckedBodyDependencyFrontier {
    pub(super) fn capture(
        owner: &CallableId,
        observations: &[SemanticObservation],
        identity: &StableIdentityContext<'_>,
    ) -> Result<Self, ArtifactError> {
        let mut portable = observations
            .iter()
            .map(|observation| {
                Ok(PortableSemanticObservation {
                    dependency: PortableObservedQueryKey::capture(
                        &observation.dependency,
                        identity,
                    )?,
                    fingerprint: PortableProductFingerprint::capture(
                        observation.observed_fingerprint,
                    ),
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        portable.sort_unstable();

        let mut canonical: Vec<PortableSemanticObservation> = Vec::with_capacity(portable.len());
        for observation in portable {
            if let Some(previous) = canonical.last() {
                if previous.dependency == observation.dependency {
                    if previous.fingerprint != observation.fingerprint {
                        return Err(referential(
                            "conflicting checked-body observations for one portable dependency key",
                        ));
                    }
                    continue;
                }
            }
            canonical.push(observation);
        }

        Ok(Self {
            owner: to_stable_callable_with_context(owner, identity),
            observations: canonical.into_boxed_slice(),
        })
    }

    pub(super) fn len(&self) -> usize {
        self.observations.len()
    }

    pub(super) fn verify_complete_against_native(
        &self,
        owner: &CallableId,
        trusted: &[SemanticObservation],
        identity: &StableIdentityContext<'_>,
    ) -> Result<(), ArtifactError> {
        let expected = Self::capture(owner, trusted, identity)?;
        if &expected != self {
            return Err(referential(
                "portable checked-body dependency frontier is incomplete or altered",
            ));
        }
        Ok(())
    }

    pub(super) fn relocate(
        &self,
        owners: &StableOwnerCatalog<'_>,
        allocations: &mut AllocationBudget,
    ) -> Result<RelocatedCheckedBodyDependencyFrontier, ArtifactError> {
        let owner = owners.callable_with_allocation_budget(&self.owner, allocations)?;
        let mut observations = Vec::with_capacity(self.observations.len());
        for observation in self.observations.iter() {
            observations.push(SemanticObservation {
                dependency: observation.dependency.relocate(owners, allocations)?,
                observed_fingerprint: observation.fingerprint.relocate(),
            });
        }

        observations.sort_unstable();
        for rows in observations.windows(2) {
            if rows[0].dependency == rows[1].dependency {
                return Err(referential(
                    "portable checked-body frontier relocates duplicate dependency keys",
                ));
            }
        }

        Ok(RelocatedCheckedBodyDependencyFrontier {
            owner,
            observations,
        })
    }
}

fn referential(message: impl Into<String>) -> ArtifactError {
    ArtifactError::Validation(ValidationError::ReferentialIntegrity(message.into()))
}
