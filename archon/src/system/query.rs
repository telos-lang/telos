//! Epistemic static and artifact query execution with strict snapshot version checks.

use crate::system::protocol::{
    ArtifactProductQueryDto, BrowserRelationKindDto, KnownQueryValueDto, QueryRequestDto,
    QueryResponseDto, SemanticQueryDto,
};
use crate::system::static_world::StaticWorld;
use std::collections::HashSet;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct QueryExecutionBudget {
    pub deadline: Instant,
    pub max_ops: usize,
    ops: usize,
}

impl QueryExecutionBudget {
    pub fn new(timeout: Duration, max_ops: usize) -> Self {
        Self {
            deadline: Instant::now() + timeout,
            max_ops,
            ops: 0,
        }
    }

    pub fn step(&mut self) -> Result<(), bool> {
        self.ops += 1;
        if self.ops > self.max_ops || Instant::now() >= self.deadline {
            return Err(true);
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct StaleSnapshotError {
    pub current_snapshot_version: String,
}

pub fn execute_query(
    world: &StaticWorld,
    request: QueryRequestDto,
    mut budget: QueryExecutionBudget,
) -> Result<QueryResponseDto, StaleSnapshotError> {
    let snap_ver = &world.snapshot_version;

    match request {
        QueryRequestDto::Semantic {
            expected_snapshot_version,
            query,
        } => {
            if expected_snapshot_version != *snap_ver {
                return Err(StaleSnapshotError {
                    current_snapshot_version: snap_ver.clone(),
                });
            }
            if budget.step().is_err() {
                return Ok(QueryResponseDto::BudgetExceeded {
                    snapshot_version: snap_ver.clone(),
                    reason: Some("Query operation budget exceeded.".to_string()),
                });
            }
            Ok(execute_semantic_query(world, query, &mut budget))
        }
        QueryRequestDto::Artifact {
            expected_snapshot_version,
            query: ArtifactProductQueryDto::ProductInspection {
                package_identity_key,
                product_identity_key,
            },
        } => {
            if expected_snapshot_version != *snap_ver {
                return Err(StaleSnapshotError {
                    current_snapshot_version: snap_ver.clone(),
                });
            }
            if package_identity_key != world.root_package_identity_key {
                return Ok(QueryResponseDto::Unavailable {
                    snapshot_version: snap_ver.clone(),
                    reason: Some("Requested package does not match session root artifact owner.".to_string()),
                });
            }
            let Some((_target, value)) = world.artifact_products.get(&product_identity_key) else {
                return Ok(QueryResponseDto::Unavailable {
                    snapshot_version: snap_ver.clone(),
                    reason: Some("Unknown artifact product identity key.".to_string()),
                });
            };
            Ok(QueryResponseDto::Known {
                snapshot_version: snap_ver.clone(),
                value: KnownQueryValueDto::ArtifactProduct {
                    package_identity_key,
                    product_identity_key,
                    value: value.clone(),
                },
            })
        }
    }
}

fn execute_semantic_query(
    world: &StaticWorld,
    query: SemanticQueryDto,
    budget: &mut QueryExecutionBudget,
) -> QueryResponseDto {
    let snap_ver = &world.snapshot_version;

    match query {
        SemanticQueryDto::DeclarationLookup {
            declaration_identity_key,
        } => match world.declaration_by_key.get(&declaration_identity_key) {
            Some(decl) => QueryResponseDto::Known {
                snapshot_version: snap_ver.clone(),
                value: KnownQueryValueDto::Declaration {
                    declaration: decl.clone(),
                },
            },
            None => QueryResponseDto::Unavailable {
                snapshot_version: snap_ver.clone(),
                reason: Some("Declaration identity is not present in this snapshot.".to_string()),
            },
        },
        SemanticQueryDto::MemberLookup {
            member_identity_key,
        } => match world.member_by_key.get(&member_identity_key) {
            Some(member) => QueryResponseDto::Known {
                snapshot_version: snap_ver.clone(),
                value: KnownQueryValueDto::Member {
                    member: member.clone(),
                },
            },
            None => QueryResponseDto::Unavailable {
                snapshot_version: snap_ver.clone(),
                reason: Some("Member identity is not present in this snapshot.".to_string()),
            },
        },
        SemanticQueryDto::RelationCheck {
            relation_kind,
            source_identity_key,
            target_identity_key,
        } => {
            if budget.step().is_err() {
                return QueryResponseDto::BudgetExceeded {
                    snapshot_version: snap_ver.clone(),
                    reason: Some("Relation query budget exceeded.".to_string()),
                };
            }
            let known_endpoints = match relation_kind {
                BrowserRelationKindDto::MemberOverride => {
                    world.member_by_key.contains_key(&source_identity_key)
                        && world.member_by_key.contains_key(&target_identity_key)
                }
                _ => {
                    world.declaration_by_key.contains_key(&source_identity_key)
                        && world.declaration_by_key.contains_key(&target_identity_key)
                }
            };
            if !known_endpoints {
                return QueryResponseDto::Unavailable {
                    snapshot_version: snap_ver.clone(),
                    reason: Some("Relation query endpoint identity is not available in this snapshot.".to_string()),
                };
            }

            // Compute direct or transitive closure strictly within the queried relation kind;
            // distinct relations (`metaclassInheritance`, `classInheritance`, `traitRefinement`, etc.)
            // are never conflated or derived from each other.
            let holds = check_relation_kind(
                world,
                relation_kind,
                &source_identity_key,
                &target_identity_key,
                budget,
            );
            match holds {
                Ok(holds) => QueryResponseDto::Known {
                    snapshot_version: snap_ver.clone(),
                    value: KnownQueryValueDto::Relation {
                        relation_kind,
                        source_identity_key,
                        target_identity_key,
                        holds,
                    },
                },
                Err(()) => QueryResponseDto::BudgetExceeded {
                    snapshot_version: snap_ver.clone(),
                    reason: Some("Relation traversal exceeded query budget.".to_string()),
                },
            }
        }
        SemanticQueryDto::ConformanceCheck {
            type_identity_key,
            trait_identity_key,
        } => {
            if !world.declaration_by_key.contains_key(&type_identity_key)
                || !world.declaration_by_key.contains_key(&trait_identity_key)
            {
                return QueryResponseDto::Unavailable {
                    snapshot_version: snap_ver.clone(),
                    reason: Some("Conformance check endpoint identity is not available in this snapshot.".to_string()),
                };
            }
            if world.image.snapshot.has_errors() && !world.conformance_pairs.contains_key(&(type_identity_key.clone(), trait_identity_key.clone())) {
                return QueryResponseDto::Unknown {
                    snapshot_version: snap_ver.clone(),
                    reason: Some("Semantic snapshot contains errors; conformance could not be proven.".to_string()),
                };
            }
            let conforms = world
                .conformance_pairs
                .get(&(type_identity_key.clone(), trait_identity_key.clone()))
                .copied()
                .unwrap_or(false);
            QueryResponseDto::Known {
                snapshot_version: snap_ver.clone(),
                value: KnownQueryValueDto::Conformance {
                    type_identity_key,
                    trait_identity_key,
                    conforms,
                },
            }
        }
    }
}

fn check_relation_kind(
    world: &StaticWorld,
    kind: BrowserRelationKindDto,
    source: &str,
    target: &str,
    budget: &mut QueryExecutionBudget,
) -> Result<bool, ()> {
    if world
        .relation_edges
        .contains(&(kind, source.to_string(), target.to_string()))
    {
        return Ok(true);
    }

    // Only hierarchical/transitive relations walk multiple hops of the SAME kind.
    let transitive = matches!(
        kind,
        BrowserRelationKindDto::ClassInheritance
            | BrowserRelationKindDto::MetaclassInheritance
            | BrowserRelationKindDto::ProperSubtype
            | BrowserRelationKindDto::TraitRefinement
            | BrowserRelationKindDto::MemberOverride
    );
    if !transitive {
        return Ok(false);
    }

    let mut visited = HashSet::new();
    let mut stack = vec![source.to_string()];
    visited.insert(source.to_string());
    while let Some(curr) = stack.pop() {
        budget.step().map_err(|_| ())?;
        for (edge_kind, edge_src, edge_dst) in &world.relation_edges {
            if *edge_kind == kind && edge_src == &curr {
                if edge_dst == target {
                    return Ok(true);
                }
                if visited.insert(edge_dst.clone()) {
                    stack.push(edge_dst.clone());
                }
            }
        }
    }
    Ok(false)
}
