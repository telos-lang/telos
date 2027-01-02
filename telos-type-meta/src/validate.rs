use crate::bundle::SemanticMetadataBundle;
use crate::declaration::{CallableParameterRoleRef, PublishedTypeSlot, RestContractRef, RestModeRef};
use crate::generic::{GenericParameterModeRef, VarianceRef};
use crate::header::{MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION, SEMANTIC_MODEL_VERSION, TYPE_METADATA_SCHEMA_VERSION, supports_type_metadata_schema};
use crate::identity::StableStaticDomainDeclarationRef;
use crate::kind::{KindNode, KindNodeId, PackLaneRef, StaticDomainRef};
use crate::scoped_type::{ScopedAnonymousRecordRemainderRef, ScopedAnonymousTupleRemainderRef, ScopedRecordRowTailRef, ScopedRecordTailRef, ScopedTypeNode};
use crate::type_node::{AnonymousRecordRemainderRef, AnonymousTupleRemainderRef, PackTypeRef, StaticArgumentRef, StructuralMemberPresenceRef, TypeNode};
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationLimits {
    pub max_total_bytes: usize,
    pub max_kind_nodes: usize,
    pub max_type_nodes: usize,
    pub max_scoped_nodes: usize,
    pub max_parameters: usize,
    pub max_signatures: usize,
    pub max_declarations: usize,
    pub max_callables: usize,
    pub max_fields: usize,
    pub max_occurrences: usize,
    pub max_lambda_depth: u32,
    pub max_static_values: usize,
    pub max_static_constants: usize,
    pub max_static_definitions: usize,
}

impl Default for ValidationLimits {
    fn default() -> Self {
        Self {
            max_total_bytes: 32 * 1024 * 1024,
            max_kind_nodes: 65536,
            max_type_nodes: 262144,
            max_scoped_nodes: 131072,
            max_parameters: 65536,
            max_signatures: 65536,
            max_declarations: 65536,
            max_callables: 262144,
            max_fields: 262144,
            max_occurrences: 524288,
            max_lambda_depth: 32,
            max_static_values: 262144,
            max_static_constants: 65536,
            max_static_definitions: 65536,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Error)]
pub enum MetadataValidationError {
    #[error(transparent)]
    Allocation(#[from] crate::allocation::AllocationError),
    #[error("unsupported schema version: found {found}, supported range [{minimum}..={maximum}]")]
    UnsupportedSchemaVersion { found: u32, minimum: u32, maximum: u32 },
    #[error("unsupported semantic model version: {0} (expected {SEMANTIC_MODEL_VERSION})")]
    UnsupportedSemanticModelVersion(u32),
    #[error("record rows feature required for record row kinds and open records")]
    RecordRowFeatureRequired,
    #[error("record tail parameter missing: owner {owner:?}, index {index}")]
    RecordTailParameterMissing { owner: String, index: u32 },
    #[error("record tail kind mismatch: expected RecordRow, found kind index {actual_kind}")]
    RecordTailKindMismatch { actual_kind: u32 },
    #[error("record field order invalid at node {node}: fields must be sorted")]
    RecordFieldOrderInvalid { node: u32 },
    #[error("duplicate record field '{field}' at node {node}")]
    RecordDuplicateField { node: u32, field: Box<str> },
    #[error("scoped record tail out of scope at node {node}: depth {depth} index {index}")]
    ScopedRecordTailOutOfScope { node: u32, depth: u32, index: u32 },
    #[error("scoped record tail kind mismatch at node {node}: depth {depth} index {index} is not RecordRow")]
    ScopedRecordTailKindMismatch { node: u32, depth: u32, index: u32 },
    #[error("budget exceeded: {resource} count {count} exceeds limit {limit}")]
    BudgetExceeded { resource: &'static str, count: usize, limit: usize },
    #[error("invalid kind index: {index} (max {total})")]
    InvalidKindIndex { index: u32, total: usize },
    #[error("invalid type index: {index} (max {total})")]
    InvalidTypeIndex { index: u32, total: usize },
    #[error("invalid scoped type index: {index} (max {total})")]
    InvalidScopedTypeIndex { index: u32, total: usize },
    #[error("invalid generic signature index: {index} (max {total})")]
    InvalidSignatureIndex { index: u32, total: usize },
    #[error("topological order violation: node {index} references future node {target}")]
    TopologicalOrderViolation { index: u32, target: u32 },
    #[error("lambda scope violation: bound variable at depth {depth} index {index} exceeds max depth")]
    LambdaScopeViolation { depth: u32, index: u32 },
    #[error("duplicate type parameter owner: {0:?} index {1}")]
    DuplicateParameterOwner(String, u32),
    #[error("static-domain declaration is missing from the metadata catalog: {0:?}")]
    MissingStaticDomainCatalogEntry(StableStaticDomainDeclarationRef),
    #[error("duplicate static-domain declaration catalog entry: {0:?}")]
    DuplicateStaticDomainCatalogEntry(StableStaticDomainDeclarationRef),
    #[error("static-domain case is missing from its declaration catalog: {declaration:?}::{case}")]
    MissingStaticDomainCase {
        declaration: StableStaticDomainDeclarationRef,
        case: Box<str>,
    },
    #[error("duplicate static-domain case in catalog: {declaration:?}::{case}")]
    DuplicateStaticDomainCase {
        declaration: StableStaticDomainDeclarationRef,
        case: Box<str>,
    },
    #[error("associated static-domain owner environment arity mismatch for {declaration:?}: expected {expected}, found {actual}")]
    StaticDomainOwnerArityMismatch {
        declaration: StableStaticDomainDeclarationRef,
        expected: usize,
        actual: usize,
    },
    #[error(
        "associated static-domain owner argument kind mismatch for {declaration:?} at index {index}: expected kind {expected_kind}, found kind {actual_kind}"
    )]
    StaticDomainOwnerKindMismatch {
        declaration: StableStaticDomainDeclarationRef,
        index: usize,
        expected_kind: u32,
        actual_kind: u32,
    },
    #[error("static-domain case payload arity mismatch for {declaration:?}::{case}: expected {expected}, found {actual}")]
    StaticDomainCaseArityMismatch {
        declaration: Box<StableStaticDomainDeclarationRef>,
        case: Box<str>,
        expected: usize,
        actual: usize,
    },
    #[error("static-domain case payload kind mismatch for {declaration:?}::{case} at index {index}: expected kind {expected_kind}, found kind {actual_kind}")]
    StaticDomainCaseKindMismatch {
        declaration: Box<StableStaticDomainDeclarationRef>,
        case: Box<str>,
        index: usize,
        expected_kind: u32,
        actual_kind: u32,
    },
    #[error("type application arity mismatch at node {node}: supplied {actual}, accepted at most {maximum}")]
    TypeApplicationArityMismatch { node: u32, maximum: usize, actual: usize },
    #[error("type application argument kind mismatch at node {node}, index {index}: expected kind {expected_kind}, found kind {actual_kind}")]
    TypeApplicationArgumentKindMismatch {
        node: u32,
        index: usize,
        expected_kind: u32,
        actual_kind: u32,
    },
    #[error("type application result kind mismatch at node {node}")]
    TypeApplicationResultKindMismatch { node: u32 },
    #[error("malformed metadata: {0}")]
    Malformed(String),
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BorrowedStaticDomainDecl<'a> {
    Nominal(&'a crate::identity::StableDeclarationRef),
    Associated(&'a crate::identity::StableAssociatedStaticDomainDeclarationRef),
}

impl<'a> From<&'a StableStaticDomainDeclarationRef> for BorrowedStaticDomainDecl<'a> {
    fn from(r: &'a StableStaticDomainDeclarationRef) -> Self {
        match r {
            StableStaticDomainDeclarationRef::Nominal(d) => BorrowedStaticDomainDecl::Nominal(d),
            StableStaticDomainDeclarationRef::Associated(d) => BorrowedStaticDomainDecl::Associated(d),
        }
    }
}

fn borrowed_static_domain_declaration<'a>(domain: &'a StaticDomainRef) -> Option<BorrowedStaticDomainDecl<'a>> {
    match domain {
        StaticDomainRef::ConstInt => None,
        StaticDomainRef::Nominal { declaration } => Some(BorrowedStaticDomainDecl::Nominal(declaration)),
        StaticDomainRef::Associated { declaration, .. } => Some(BorrowedStaticDomainDecl::Associated(declaration)),
    }
}

/// Whether `node` is the record-row kind in either the legacy or the classifier schema.
fn is_record_row_kind(node: &KindNode) -> bool {
    matches!(node, KindNode::RecordRow | KindNode::Row { .. })
}

/// Whether `node` represents the requested pack lane in either the legacy or current schema.
fn is_pack_kind_for_lane(node: &KindNode, lane: PackLaneRef) -> bool {
    match node {
        KindNode::TypePack => lane == PackLaneRef::Positional,
        KindNode::LabeledTypePack => lane == PackLaneRef::Labeled,
        KindNode::CompleteTypePack => lane == PackLaneRef::Complete,
        KindNode::PackRepr { lane: actual, .. } => *actual == lane,
        _ => false,
    }
}

/// Whether a binder collecting arguments in `mode` may be classified by `node`.
fn pack_mode_accepts_kind(mode: GenericParameterModeRef, node: &KindNode) -> bool {
    match mode {
        GenericParameterModeRef::Single => true,
        GenericParameterModeRef::PositionalPack => is_pack_kind_for_lane(node, PackLaneRef::Positional),
        GenericParameterModeRef::LabeledPack => is_pack_kind_for_lane(node, PackLaneRef::Labeled) || is_record_row_kind(node),
        GenericParameterModeRef::CompletePack => is_pack_kind_for_lane(node, PackLaneRef::Complete),
    }
}

/// Whether a value classifier shaped like `pack` is fitted by an argument classified by `node`.
fn pack_classifier_accepts(pack: &PackTypeRef, node: &KindNode) -> bool {
    let KindNode::PackRepr { lane, element } = node else {
        return false;
    };
    let lane_matches = match (pack.positional_remainder, pack.labeled_remainder) {
        (AnonymousTupleRemainderRef::None, AnonymousTupleRemainderRef::None) => true,
        (_, AnonymousTupleRemainderRef::None) => *lane == PackLaneRef::Positional,
        (AnonymousTupleRemainderRef::None, _) => *lane == PackLaneRef::Labeled,
        _ => *lane == PackLaneRef::Complete,
    };
    let element_matches = [pack.positional_remainder, pack.labeled_remainder]
        .into_iter()
        .all(|remainder| !matches!(remainder, AnonymousTupleRemainderRef::Typed(typed) if typed != *element));
    lane_matches && element_matches
}

fn argument_kind_id(argument: &StaticArgumentRef, bundle: &SemanticMetadataBundle) -> Result<Option<KindNodeId>, MetadataValidationError> {
    match argument {
        StaticArgumentRef::Term(term) => {
            let Some(entry) = bundle.types.get(term.0 as usize) else {
                return Err(MetadataValidationError::InvalidTypeIndex {
                    index: term.0,
                    total: bundle.types.len(),
                });
            };
            Ok(Some(entry.kind))
        }
        StaticArgumentRef::RecordRow(_) => Ok(bundle
            .kinds
            .iter()
            .position(|entry| is_record_row_kind(&entry.node))
            .map(|index| KindNodeId(index as u32))),
        StaticArgumentRef::GeneralRecordRow(_) => Err(MetadataValidationError::Malformed(
            "query-only RecordRow argument cannot be published in a versioned bundle".to_string(),
        )),
        StaticArgumentRef::DynamicType | StaticArgumentRef::Value(_) => Ok(bundle
            .kinds
            .iter()
            .position(|entry| matches!(entry.node, KindNode::Type))
            .map(|index| KindNodeId(index as u32))),
    }
}

fn argument_matches_kind(
    argument: &StaticArgumentRef,
    expected: KindNodeId,
    bundle: &SemanticMetadataBundle,
) -> Result<Option<KindNodeId>, MetadataValidationError> {
    let expected_entry = bundle.kinds.get(expected.0 as usize).ok_or(MetadataValidationError::InvalidKindIndex {
        index: expected.0,
        total: bundle.kinds.len(),
    })?;
    let actual = argument_kind_id(argument, bundle)?;
    match (argument, actual) {
        (StaticArgumentRef::RecordRow(_), _) if is_record_row_kind(&expected_entry.node) => Ok(Some(expected)),
        (StaticArgumentRef::DynamicType | StaticArgumentRef::Value(_), _) => Ok(matches!(expected_entry.node, KindNode::Type).then_some(expected)),
        (_, Some(actual_id)) if actual_id == expected => Ok(Some(actual_id)),
        _ => Ok(None),
    }
}

fn validate_application_kinds(
    node: u32,
    callee_kind: KindNodeId,
    actual_kinds: &[KindNodeId],
    result_kind: KindNodeId,
    bundle: &SemanticMetadataBundle,
) -> Result<(), MetadataValidationError> {
    if actual_kinds.is_empty() {
        let callee = bundle.kinds.get(callee_kind.0 as usize).ok_or(MetadataValidationError::InvalidKindIndex {
            index: callee_kind.0,
            total: bundle.kinds.len(),
        })?;
        let actual_result = bundle.kinds.get(result_kind.0 as usize).ok_or(MetadataValidationError::InvalidKindIndex {
            index: result_kind.0,
            total: bundle.kinds.len(),
        })?;
        if callee.node != actual_result.node {
            return Err(MetadataValidationError::TypeApplicationResultKindMismatch { node });
        }
        return Ok(());
    }
    let callee = bundle.kinds.get(callee_kind.0 as usize).ok_or(MetadataValidationError::InvalidKindIndex {
        index: callee_kind.0,
        total: bundle.kinds.len(),
    })?;
    match &callee.node {
        KindNode::LegacyArrow { parameters, result } => {
            if actual_kinds.len() > parameters.len() {
                return Err(MetadataValidationError::TypeApplicationArityMismatch {
                    node,
                    maximum: parameters.len(),
                    actual: actual_kinds.len(),
                });
            }
            for (index, (&actual, &expected)) in actual_kinds.iter().zip(parameters.iter()).enumerate() {
                if actual != expected {
                    return Err(MetadataValidationError::TypeApplicationArgumentKindMismatch {
                        node,
                        index,
                        expected_kind: expected.0,
                        actual_kind: actual.0,
                    });
                }
            }
            let actual_result = bundle.kinds.get(result_kind.0 as usize).ok_or(MetadataValidationError::InvalidKindIndex {
                index: result_kind.0,
                total: bundle.kinds.len(),
            })?;
            let matches = if actual_kinds.len() == parameters.len() {
                bundle.kinds.get(result.0 as usize).is_some_and(|entry| entry.node == actual_result.node)
            } else {
                matches!(&actual_result.node, KindNode::LegacyArrow { parameters: tail, result: r } if tail.as_ref() == &parameters[actual_kinds.len()..] && r == result)
            };
            if !matches {
                return Err(MetadataValidationError::TypeApplicationResultKindMismatch { node });
            }
        }
        KindNode::Arrow { parameters, result } => {
            if actual_kinds.len() > parameters.len() {
                return Err(MetadataValidationError::TypeApplicationArityMismatch {
                    node,
                    maximum: parameters.len(),
                    actual: actual_kinds.len(),
                });
            }
            for (index, (&actual, param)) in actual_kinds.iter().zip(parameters.iter()).enumerate() {
                let elem_entry = bundle.types.get(param.element.0 as usize).ok_or(MetadataValidationError::InvalidKindIndex {
                    index: param.element.0,
                    total: bundle.types.len(),
                })?;
                let value_classifier = !matches!(elem_entry.form, TypeNode::TypeForm(_));
                let expected = if let TypeNode::TypeForm(k) = elem_entry.form { k } else { elem_entry.kind };
                // A static value argument fits a value-typed classifier such as `Int`; membership is a semantic check.
                let static_value_argument = value_classifier
                    && bundle
                        .kinds
                        .get(actual.0 as usize)
                        .is_some_and(|entry| matches!(entry.node, KindNode::StaticDomain(_)));
                // A pack-typed classifier is fitted by a pack representation argument of the matching lane.
                let pack_argument = match (&elem_entry.form, bundle.kinds.get(actual.0 as usize)) {
                    (TypeNode::Pack(pack), Some(entry)) => pack_classifier_accepts(pack, &entry.node),
                    _ => false,
                };
                if actual != expected && !static_value_argument && !pack_argument {
                    return Err(MetadataValidationError::TypeApplicationArgumentKindMismatch {
                        node,
                        index,
                        expected_kind: expected.0,
                        actual_kind: actual.0,
                    });
                }
            }
            let actual_result = bundle.kinds.get(result_kind.0 as usize).ok_or(MetadataValidationError::InvalidKindIndex {
                index: result_kind.0,
                total: bundle.kinds.len(),
            })?;
            let res_entry = bundle.types.get(result.0 as usize).ok_or(MetadataValidationError::InvalidKindIndex {
                index: result.0,
                total: bundle.types.len(),
            })?;
            let res_expected_kind = if let TypeNode::TypeForm(k) = res_entry.form { k } else { res_entry.kind };
            let matches = if actual_kinds.len() == parameters.len() {
                bundle
                    .kinds
                    .get(res_expected_kind.0 as usize)
                    .is_some_and(|entry| entry.node == actual_result.node)
            } else {
                matches!(&actual_result.node, KindNode::Arrow { parameters: tail, result: r } if tail.as_ref() == &parameters[actual_kinds.len()..] && r == result)
            };
            if !matches {
                return Err(MetadataValidationError::TypeApplicationResultKindMismatch { node });
            }
        }
        _ => {
            return Err(MetadataValidationError::TypeApplicationArityMismatch {
                node,
                maximum: 0,
                actual: actual_kinds.len(),
            });
        }
    }
    Ok(())
}

fn validate_static_domain_catalog<'a>(
    bundle: &'a SemanticMetadataBundle,
    budget: &mut crate::allocation::AllocationBudget,
) -> Result<Vec<(BorrowedStaticDomainDecl<'a>, &'a crate::declaration::StaticDomainDeclarationRecord)>, MetadataValidationError> {
    let mut catalog = budget.vector::<(BorrowedStaticDomainDecl<'a>, &'a crate::declaration::StaticDomainDeclarationRecord)>(bundle.static_domains.len())?;
    for record in bundle.static_domains.iter() {
        catalog.push((BorrowedStaticDomainDecl::from(&record.declaration), record));
        for parameter in record.owner_parameters.iter() {
            if parameter.kind.0 as usize >= bundle.kinds.len() {
                return Err(MetadataValidationError::InvalidKindIndex {
                    index: parameter.kind.0,
                    total: bundle.kinds.len(),
                });
            }
            let kind = &bundle.kinds[parameter.kind.0 as usize].node;
            let mode_valid = pack_mode_accepts_kind(parameter.mode, kind);
            if !mode_valid {
                return Err(MetadataValidationError::Malformed(
                    "static-domain owner parameter mode does not match its kind".to_string(),
                ));
            }
        }
        let mut previous_case: Option<&str> = None;
        for case in record.cases.iter() {
            if let Some(previous) = previous_case {
                if case.name.as_ref() == previous {
                    return Err(MetadataValidationError::DuplicateStaticDomainCase {
                        declaration: record.declaration.clone(),
                        case: case.name.clone(),
                    });
                }
                if case.name.as_ref() < previous {
                    return Err(MetadataValidationError::Malformed(
                        "static-domain cases must be sorted by stable case name".to_string(),
                    ));
                }
            }
            previous_case = Some(&case.name);
            for &kind in case.parameter_kinds.iter() {
                if kind.0 as usize >= bundle.kinds.len() {
                    return Err(MetadataValidationError::InvalidKindIndex {
                        index: kind.0,
                        total: bundle.kinds.len(),
                    });
                }
                if !matches!(bundle.kinds[kind.0 as usize].node, KindNode::Type | KindNode::StaticDomain(_)) {
                    return Err(MetadataValidationError::Malformed(
                        "static-domain case payload kinds must be Type or StaticDomain".to_string(),
                    ));
                }
            }
        }
    }
    // Stability is irrelevant because duplicate identities are rejected below.
    // Use the in-place sorter so validation has no hidden merge scratch.
    catalog.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    for window in catalog.windows(2) {
        if window[0].0 == window[1].0 {
            return Err(MetadataValidationError::DuplicateStaticDomainCatalogEntry(window[0].1.declaration.clone()));
        }
    }
    Ok(catalog)
}

fn lookup_static_domain<'a>(
    catalog: &[(BorrowedStaticDomainDecl<'a>, &'a crate::declaration::StaticDomainDeclarationRecord)],
    decl: BorrowedStaticDomainDecl<'_>,
) -> Option<&'a crate::declaration::StaticDomainDeclarationRecord> {
    catalog.binary_search_by(|(k, _)| k.cmp(&decl)).ok().map(|pos| catalog[pos].1)
}

fn lookup_parameter<'a>(
    param_map: &[((&'a crate::generic::StableTypeParameterOwnerRef, u32), &'a crate::generic::TypeParameterRecord)],
    owner: &crate::generic::StableTypeParameterOwnerRef,
    index: u32,
) -> Option<&'a crate::generic::TypeParameterRecord> {
    param_map
        .binary_search_by(|((o, idx), _)| (o, *idx).cmp(&(&owner, index)))
        .ok()
        .map(|pos| param_map[pos].1)
}

fn validate_static_domain_instance<'a>(
    domain: &StaticDomainRef,
    catalog: &[(BorrowedStaticDomainDecl<'a>, &'a crate::declaration::StaticDomainDeclarationRecord)],
    bundle: &'a SemanticMetadataBundle,
    param_map: &[((&'a crate::generic::StableTypeParameterOwnerRef, u32), &'a crate::generic::TypeParameterRecord)],
    value_type_bounds: &[u32],
    before_type_node: Option<u32>,
) -> Result<(), MetadataValidationError> {
    let Some(decl) = borrowed_static_domain_declaration(domain) else {
        return Ok(());
    };
    let Some(record) = lookup_static_domain(catalog, decl) else {
        let owned_decl = match decl {
            BorrowedStaticDomainDecl::Nominal(d) => StableStaticDomainDeclarationRef::Nominal(d.clone()),
            BorrowedStaticDomainDecl::Associated(d) => StableStaticDomainDeclarationRef::Associated(d.clone()),
        };
        return Err(MetadataValidationError::MissingStaticDomainCatalogEntry(owned_decl));
    };
    if let StaticDomainRef::Associated { owner_environment, .. } = domain {
        if owner_environment.len() != record.owner_parameters.len() {
            let owned_decl = match decl {
                BorrowedStaticDomainDecl::Nominal(d) => StableStaticDomainDeclarationRef::Nominal(d.clone()),
                BorrowedStaticDomainDecl::Associated(d) => StableStaticDomainDeclarationRef::Associated(d.clone()),
            };
            return Err(MetadataValidationError::StaticDomainOwnerArityMismatch {
                declaration: owned_decl,
                expected: record.owner_parameters.len(),
                actual: owner_environment.len(),
            });
        }
        for (index, (argument, parameter)) in owner_environment.iter().zip(record.owner_parameters.iter()).enumerate() {
            let actual = argument_matches_kind(argument, parameter.kind, bundle)?;
            if actual.is_none() || actual != Some(parameter.kind) {
                let owned_decl = match decl {
                    BorrowedStaticDomainDecl::Nominal(d) => StableStaticDomainDeclarationRef::Nominal(d.clone()),
                    BorrowedStaticDomainDecl::Associated(d) => StableStaticDomainDeclarationRef::Associated(d.clone()),
                };
                return Err(MetadataValidationError::StaticDomainOwnerKindMismatch {
                    declaration: owned_decl,
                    index,
                    expected_kind: parameter.kind.0,
                    actual_kind: actual.map_or(u32::MAX, |kind| kind.0),
                });
            }
            validate_static_argument_row(argument, before_type_node, bundle, param_map)?;
            if let StaticArgumentRef::Value(value) = argument {
                // Associated-domain environments are generic arguments too.
                // A kind entry has no containing type ordinal, but must still
                // reject unsupported nested leaves and invalid value indices.
                validate_value_argument(bundle, *value, before_type_node.unwrap_or(u32::MAX), value_type_bounds)?;
            }
        }
    }
    Ok(())
}

fn validate_static_argument_row<'a>(
    argument: &StaticArgumentRef,
    before_type_node: Option<u32>,
    bundle: &'a SemanticMetadataBundle,
    param_map: &[((&'a crate::generic::StableTypeParameterOwnerRef, u32), &'a crate::generic::TypeParameterRecord)],
) -> Result<(), MetadataValidationError> {
    if matches!(argument, StaticArgumentRef::GeneralRecordRow(_)) {
        return Err(MetadataValidationError::Malformed(
            "query-only RecordRow argument cannot be published in a versioned bundle".to_string(),
        ));
    }
    let StaticArgumentRef::RecordRow(row) = argument else {
        return Ok(());
    };
    let mut previous_key: Option<&crate::field_key::FieldKeyRef> = None;
    for field in row.fields.iter() {
        let index = field.ty.0 as usize;
        if index >= bundle.types.len() {
            return Err(MetadataValidationError::InvalidTypeIndex {
                index: field.ty.0,
                total: bundle.types.len(),
            });
        }
        if before_type_node.is_some_and(|before| field.ty.0 >= before) {
            return Err(MetadataValidationError::TopologicalOrderViolation {
                index: before_type_node.unwrap_or_default(),
                target: field.ty.0,
            });
        }
        if !matches!(bundle.kinds[bundle.types[index].kind.0 as usize].node, KindNode::Type) {
            return Err(MetadataValidationError::Malformed("record-row field values must have kind Type".to_string()));
        }
        if let Some(previous) = previous_key {
            if &field.key < previous {
                return Err(MetadataValidationError::RecordFieldOrderInvalid {
                    node: before_type_node.unwrap_or(u32::MAX),
                });
            }
            if &field.key == previous {
                return Err(MetadataValidationError::RecordDuplicateField {
                    node: before_type_node.unwrap_or(u32::MAX),
                    field: field.key.to_string().into_boxed_str(),
                });
            }
        }
        previous_key = Some(&field.key);
    }
    if let Some(tail) = &row.tail {
        let parameter = lookup_parameter(param_map, &tail.owner, tail.index).ok_or_else(|| MetadataValidationError::RecordTailParameterMissing {
            owner: format!("{:?}", tail.owner),
            index: tail.index,
        })?;
        if !is_record_row_kind(&bundle.kinds[parameter.kind.0 as usize].node) {
            return Err(MetadataValidationError::RecordTailKindMismatch { actual_kind: parameter.kind.0 });
        }
    }
    if let Some(remainder) = &row.remainder {
        validate_record_remainder(remainder, before_type_node, bundle)?;
    }
    Ok(())
}

fn validate_record_remainder(
    remainder: &AnonymousRecordRemainderRef,
    before_type_node: Option<u32>,
    bundle: &SemanticMetadataBundle,
) -> Result<(), MetadataValidationError> {
    let children = match remainder {
        AnonymousRecordRemainderRef::Unconstrained => [None, None],
        AnonymousRecordRemainderRef::Typed(ty) => [Some(*ty), None],
        AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => [Some(*key_type), None],
        AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => [Some(*key_type), Some(*value_type)],
    };
    if bundle.header.schema_version < 20
        && matches!(
            remainder,
            AnonymousRecordRemainderRef::KeyedUnconstrained { .. } | AnonymousRecordRemainderRef::KeyedTyped { .. }
        )
    {
        return Err(MetadataValidationError::Malformed(
            "explicit Record remainder key domains require schema 20+".into(),
        ));
    }
    for ty in children.into_iter().flatten() {
        let index = ty.0 as usize;
        if index >= bundle.types.len() {
            return Err(MetadataValidationError::InvalidTypeIndex {
                index: ty.0,
                total: bundle.types.len(),
            });
        }
        if before_type_node.is_some_and(|before| ty.0 >= before) {
            return Err(MetadataValidationError::TopologicalOrderViolation {
                index: before_type_node.unwrap_or_default(),
                target: ty.0,
            });
        }
        if !matches!(bundle.kinds[bundle.types[index].kind.0 as usize].node, KindNode::Type) {
            return Err(MetadataValidationError::Malformed("record remainder must have kind Type".to_string()));
        }
    }
    Ok(())
}

fn validate_scoped_record_remainder(
    remainder: &ScopedAnonymousRecordRemainderRef,
    before_node: u32,
    bundle: &SemanticMetadataBundle,
) -> Result<(), MetadataValidationError> {
    let children = match remainder {
        ScopedAnonymousRecordRemainderRef::Unconstrained => [None, None],
        ScopedAnonymousRecordRemainderRef::Typed(ty) => [Some(*ty), None],
        ScopedAnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => [Some(*key_type), None],
        ScopedAnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => [Some(*key_type), Some(*value_type)],
    };
    if bundle.header.schema_version < 20
        && matches!(
            remainder,
            ScopedAnonymousRecordRemainderRef::KeyedUnconstrained { .. } | ScopedAnonymousRecordRemainderRef::KeyedTyped { .. }
        )
    {
        return Err(MetadataValidationError::Malformed(
            "explicit Record remainder key domains require schema 20+".into(),
        ));
    }
    for ty in children.into_iter().flatten() {
        if ty.0 >= before_node {
            return Err(MetadataValidationError::TopologicalOrderViolation {
                index: before_node,
                target: ty.0,
            });
        }
        let Some(entry) = bundle.scoped_types.get(ty.0 as usize) else {
            return Err(MetadataValidationError::InvalidTypeIndex {
                index: ty.0,
                total: bundle.scoped_types.len(),
            });
        };
        if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type) {
            return Err(MetadataValidationError::Malformed("scoped record remainder must have kind Type".to_string()));
        }
    }
    Ok(())
}

fn pre_v13_has_heterogeneous_record_key(bundle: &SemanticMetadataBundle) -> bool {
    let global_fields = |fields: &[crate::type_node::RecordFieldRef]| fields.iter().any(|field| !matches!(field.key, crate::field_key::FieldKeyRef::Symbol(_)));
    let scoped_fields =
        |fields: &[crate::scoped_type::ScopedRecordFieldRef]| fields.iter().any(|field| !matches!(field.key, crate::field_key::FieldKeyRef::Symbol(_)));
    let arguments = |args: &[StaticArgumentRef]| {
        args.iter()
            .any(|arg| matches!(arg, StaticArgumentRef::RecordRow(row) if global_fields(&row.fields)))
    };
    bundle.types.iter().any(|entry| match &entry.form {
        TypeNode::Record(fields) => global_fields(fields),
        TypeNode::OpenRecord(record) => global_fields(&record.fields),
        TypeNode::AnonymousRecord(record) => global_fields(&record.fields),
        TypeNode::Applied { arguments: args, .. } => arguments(args),
        TypeNode::StaticData(data) => {
            arguments(&data.arguments) || matches!(&data.domain, StaticDomainRef::Associated { owner_environment, .. } if arguments(owner_environment))
        }
        _ => false,
    }) || bundle.scoped_types.iter().any(|entry| match &entry.form {
        ScopedTypeNode::Record(fields) => scoped_fields(fields),
        ScopedTypeNode::OpenRecord(record) => scoped_fields(&record.fields),
        ScopedTypeNode::AnonymousRecord(record) => scoped_fields(&record.fields),
        ScopedTypeNode::RecordRow(row) => scoped_fields(&row.fields),
        _ => false,
    }) || bundle.kinds.iter().any(|entry| {
        matches!(&entry.node,
        KindNode::StaticDomain(StaticDomainRef::Associated { owner_environment, .. }) if arguments(owner_environment))
    })
}

fn validate_schema_v1_feature_floor(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    if bundle.header.features.record_rows {
        return Err(MetadataValidationError::Malformed("schema v1 cannot enable record_rows feature".to_string()));
    }
    for entry in bundle.kinds.iter() {
        if matches!(entry.node, KindNode::RecordRow) {
            return Err(MetadataValidationError::Malformed("schema v1 cannot contain KindNode::RecordRow".to_string()));
        }
    }
    for entry in bundle.types.iter() {
        if matches!(entry.form, TypeNode::OpenRecord(_)) {
            return Err(MetadataValidationError::Malformed("schema v1 cannot contain TypeNode::OpenRecord".to_string()));
        }
    }
    for entry in bundle.scoped_types.iter() {
        if matches!(entry.form, ScopedTypeNode::OpenRecord(_)) {
            return Err(MetadataValidationError::Malformed(
                "schema v1 cannot contain ScopedTypeNode::OpenRecord".to_string(),
            ));
        }
    }
    Ok(())
}

fn validate_schema_v2_feature_floor(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    let mut has_row_construct = false;
    for entry in bundle.kinds.iter() {
        if matches!(entry.node, KindNode::RecordRow) {
            has_row_construct = true;
            break;
        }
    }
    if !has_row_construct {
        for entry in bundle.types.iter() {
            if matches!(entry.form, TypeNode::OpenRecord(_)) {
                has_row_construct = true;
                break;
            }
        }
    }
    if !has_row_construct {
        for entry in bundle.scoped_types.iter() {
            if matches!(entry.form, ScopedTypeNode::OpenRecord(_) | ScopedTypeNode::RecordRow(_)) {
                has_row_construct = true;
                break;
            }
        }
    }

    if has_row_construct && !bundle.header.features.record_rows {
        return Err(MetadataValidationError::RecordRowFeatureRequired);
    }

    validate_pre_v3_pack_floor(bundle)
}

fn validate_pre_v3_pack_floor(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    if bundle.kinds.iter().any(|entry| matches!(entry.node, KindNode::CompleteTypePack)) {
        return Err(MetadataValidationError::Malformed(
            "schema before v3 cannot contain KindNode::CompleteTypePack".to_string(),
        ));
    }
    if bundle.types.iter().any(|entry| {
        matches!(
            entry.form,
            TypeNode::CompleteTypePack { .. } | TypeNode::TypePackConcat(_) | TypeNode::LabeledTypePackConcat(_)
        )
    }) {
        return Err(MetadataValidationError::Malformed(
            "schema before v3 cannot contain C2 pack composition nodes".to_string(),
        ));
    }
    if bundle.parameters.iter().any(|parameter| parameter.mode != GenericParameterModeRef::Single) {
        return Err(MetadataValidationError::Malformed(
            "schema before v3 cannot contain variadic generic parameter modes".to_string(),
        ));
    }
    Ok(())
}

fn validate_schema_v3_feature_floor(_bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    Ok(())
}

fn validate_pre_v4_scoped_pack_floor(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    if bundle.scoped_types.iter().any(|entry| {
        matches!(
            entry.form,
            ScopedTypeNode::TypePack(_)
                | ScopedTypeNode::LabeledTypePack(_)
                | ScopedTypeNode::CompleteTypePack { .. }
                | ScopedTypeNode::TypePackConcat(_)
                | ScopedTypeNode::LabeledTypePackConcat(_)
                | ScopedTypeNode::TupleFromPacks { .. }
                | ScopedTypeNode::CallableFromPacks { .. }
                | ScopedTypeNode::PackProjection { .. }
                | ScopedTypeNode::Lambda { parameter_modes: Some(_), .. }
        )
    }) {
        return Err(MetadataValidationError::Malformed(
            "schema before v4 cannot contain C2 scoped pack nodes or explicit lambda parameter modes".to_string(),
        ));
    }
    if bundle.types.iter().any(|entry| {
        if let TypeNode::TypeLambda(lambda) = &entry.form {
            lambda.parameter_modes.is_some()
        } else {
            false
        }
    }) {
        return Err(MetadataValidationError::Malformed(
            "schema before v4 cannot contain explicit type lambda parameter modes".to_string(),
        ));
    }
    Ok(())
}

fn validate_schema_v4_feature_floor(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    // In schema v4, all emitted top-level lambdas and scoped lambdas must provide explicit parameter modes aligned with kinds
    for entry in bundle.types.iter() {
        if let TypeNode::TypeLambda(lambda) = &entry.form {
            let Some(modes) = &lambda.parameter_modes else {
                return Err(MetadataValidationError::Malformed(
                    "schema v4 requires explicit parameter modes for type lambdas".to_string(),
                ));
            };
            if modes.len() != lambda.parameter_kinds.len() {
                return Err(MetadataValidationError::Malformed(
                    "schema v4 lambda parameter modes length does not match parameter kinds length".to_string(),
                ));
            }
            for (&kind_id, &mode) in lambda.parameter_kinds.iter().zip(modes.iter()) {
                let kind_node = &bundle.kinds[kind_id.0 as usize].node;
                let valid = pack_mode_accepts_kind(mode, kind_node);
                if !valid {
                    return Err(MetadataValidationError::Malformed(
                        "schema v4 lambda parameter mode does not match parameter kind".to_string(),
                    ));
                }
            }
        }
    }
    for entry in bundle.scoped_types.iter() {
        if let ScopedTypeNode::Lambda {
            parameter_kinds,
            parameter_modes,
            ..
        } = &entry.form
        {
            let Some(modes) = parameter_modes else {
                return Err(MetadataValidationError::Malformed(
                    "schema v4 requires explicit parameter modes for scoped lambdas".to_string(),
                ));
            };
            if modes.len() != parameter_kinds.len() {
                return Err(MetadataValidationError::Malformed(
                    "schema v4 scoped lambda parameter modes length does not match parameter kinds length".to_string(),
                ));
            }
            for (&kind_id, &mode) in parameter_kinds.iter().zip(modes.iter()) {
                let kind_node = &bundle.kinds[kind_id.0 as usize].node;
                let valid = pack_mode_accepts_kind(mode, kind_node);
                if !valid {
                    return Err(MetadataValidationError::Malformed(
                        "schema v4 scoped lambda parameter mode does not match parameter kind".to_string(),
                    ));
                }
            }
        }
    }
    Ok(())
}

fn validate_pre_v5_static_domain_floor(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    if bundle.kinds.iter().any(|entry| matches!(entry.node, KindNode::StaticDomain(_)))
        || bundle
            .types
            .iter()
            .any(|entry| matches!(entry.form, TypeNode::ConstInt(_) | TypeNode::StaticData(_)))
    {
        return Err(MetadataValidationError::Malformed(
            "schema before v5 cannot contain static-domain or type-data nodes".to_string(),
        ));
    }
    Ok(())
}

fn validate_schema_v5_feature_floor(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    let has_static_nodes = bundle.kinds.iter().any(|entry| matches!(entry.node, KindNode::StaticDomain(_)))
        || bundle
            .types
            .iter()
            .any(|entry| matches!(entry.form, TypeNode::ConstInt(_) | TypeNode::StaticData(_)));
    if has_static_nodes && !bundle.header.features.static_domains {
        return Err(MetadataValidationError::Malformed(
            "schema v5 static-domain nodes require the static_domains feature".to_string(),
        ));
    }
    Ok(())
}

fn validate_pre_v8_catalog_floor(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    if !bundle.static_domains.is_empty() {
        return Err(MetadataValidationError::Malformed(
            "schema before v8 cannot contain a static-domain declaration catalog".to_string(),
        ));
    }
    Ok(())
}

/// Iteratively validates a [`SemanticMetadataBundle`].
/// Validate fixed Tuple topology uniformly for base and scoped graphs.
/// Sorting scratch labels checks uniqueness without reordering the declared lanes.
fn validate_tuple_elements<'a>(
    index: usize,
    owner_kind: &KindNode,
    elements: impl ExactSizeIterator<Item = (Option<&'a str>, u32, StructuralMemberPresenceRef)> + Clone,
    proper_child: impl Fn(u32) -> bool,
    budget: &mut crate::allocation::AllocationBudget,
) -> Result<(), MetadataValidationError> {
    if !matches!(owner_kind, KindNode::Type) {
        return Err(MetadataValidationError::Malformed("Tuple node must have kind Type".into()));
    }
    u32::try_from(elements.len()).map_err(|_| MetadataValidationError::Malformed("Tuple fixed arity exceeds coordinate capacity".into()))?;
    let labeled_count = elements.clone().filter(|(label, _, _)| label.is_some()).count();
    let mut labels = budget.vector::<&str>(labeled_count)?;
    let mut labeled = false;
    for (label, child, presence) in elements {
        if child as usize >= index {
            return Err(MetadataValidationError::TopologicalOrderViolation {
                index: index as u32,
                target: child,
            });
        }
        if presence != StructuralMemberPresenceRef::Required {
            return Err(MetadataValidationError::Malformed("tuple elements cannot be optional".into()));
        }
        if !proper_child(child) {
            return Err(MetadataValidationError::Malformed("tuple elements must have kind Type".into()));
        }
        match label {
            Some(label) => {
                labeled = true;
                labels.push(label);
            }
            None if labeled => return Err(MetadataValidationError::Malformed("positional Tuple element follows a labeled element".into())),
            None => {}
        }
    }
    labels.sort_unstable();
    if labels.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(MetadataValidationError::Malformed("duplicate Tuple label".into()));
    }
    Ok(())
}

/// Validate binder coordinates against the actual lexical kind environment,
/// not the topological order of unrelated lambda nodes.
fn validate_scoped_binder_contexts(
    bundle: &SemanticMetadataBundle,
    limits: &ValidationLimits,
    budget: &mut crate::allocation::AllocationBudget,
) -> Result<(), MetadataValidationError> {
    use crate::scoped_type::{ScopedTypeMemberArgumentRef as A, ScopedTypeNodeId as S};
    struct Context<'a> {
        parent: Option<usize>,
        kinds: &'a [KindNodeId],
        depth: u32,
    }
    fn push<T>(v: &mut Vec<T>, item: T, budget: &mut crate::allocation::AllocationBudget) -> Result<(), MetadataValidationError> {
        if v.len() == v.capacity() {
            budget.grow_vector_exact(v, v.len().max(8))?;
        }
        v.push(item);
        Ok(())
    }
    fn binder_kind(contexts: &[Context<'_>], mut context: usize, depth: u32, index: u32) -> Result<KindNodeId, MetadataValidationError> {
        let invalid = || MetadataValidationError::LambdaScopeViolation { depth, index };
        for _ in 0..depth {
            context = contexts[context].parent.ok_or_else(invalid)?;
        }
        contexts[context].kinds.get(index as usize).copied().ok_or_else(invalid)
    }
    let mut contexts = Vec::new();
    let mut pending = Vec::<(usize, S)>::new();
    // Sorted memo retains the full lexical context, even when a scoped
    // node is shared by roots of identical binder width but different kinds.
    let mut seen = Vec::<(usize, S)>::new();
    for entry in bundle.types.iter() {
        if let TypeNode::TypeLambda(lambda) = &entry.form {
            let context = contexts.len();
            push(
                &mut contexts,
                Context {
                    parent: None,
                    kinds: &lambda.parameter_kinds,
                    depth: 1,
                },
                budget,
            )?;
            push(&mut pending, (context, lambda.body), budget)?;
        }
    }
    while let Some((context, id)) = pending.pop() {
        let Err(position) = seen.binary_search(&(context, id)) else { continue };
        if seen.len() == seen.capacity() {
            let additional = seen.len().max(8);
            budget.grow_vector_exact(&mut seen, additional)?;
        }
        seen.insert(position, (context, id));
        let entry = &bundle.scoped_types[id.0 as usize];
        let check_row = |depth, index| {
            let kind = binder_kind(&contexts, context, depth, index)?;
            if !is_record_row_kind(&bundle.kinds[kind.0 as usize].node) {
                return Err(MetadataValidationError::ScopedRecordTailKindMismatch { node: id.0, depth, index });
            }
            Ok(())
        };
        if let ScopedTypeNode::Bound { depth, index } = entry.form {
            let kind = binder_kind(&contexts, context, depth, index)?;
            if kind != entry.kind {
                return Err(MetadataValidationError::Malformed("scoped Bound kind differs from its lexical binder".into()));
            }
        }
        if let ScopedTypeNode::Lambda { parameter_kinds, body, .. } = &entry.form {
            let depth = contexts[context]
                .depth
                .checked_add(1)
                .ok_or(MetadataValidationError::LambdaScopeViolation { depth: u32::MAX, index: 0 })?;
            if depth > limits.max_lambda_depth {
                return Err(MetadataValidationError::LambdaScopeViolation { depth, index: 0 });
            }
            let nested = contexts.len();
            push(
                &mut contexts,
                Context {
                    parent: Some(context),
                    kinds: parameter_kinds,
                    depth,
                },
                budget,
            )?;
            push(&mut pending, (nested, *body), budget)?;
            continue;
        }
        let mut child = |id| push(&mut pending, (context, id), budget);
        macro_rules! fields {
            ($fields:expr) => {
                for field in $fields.iter() {
                    child(field.ty)?;
                }
            };
        }
        macro_rules! record_remainder {
            ($tail:expr) => {
                match $tail {
                    ScopedAnonymousRecordRemainderRef::Unconstrained => {}
                    ScopedAnonymousRecordRemainderRef::Typed(ty) => child(ty)?,
                    ScopedAnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => child(key_type)?,
                    ScopedAnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                        child(key_type)?;
                        child(value_type)?;
                    }
                }
            };
        }
        macro_rules! tuple_tails {
            ($tuple:expr) => {
                for tail in [$tuple.positional_remainder, $tuple.labeled_remainder] {
                    if let ScopedAnonymousTupleRemainderRef::Typed(ty) = tail {
                        child(ty)?;
                    }
                }
            };
        }
        match &entry.form {
            ScopedTypeNode::Bound { .. } | ScopedTypeNode::Free(_) => {}
            ScopedTypeNode::Lambda { .. } => unreachable!("handled above"),
            ScopedTypeNode::Applied { origin, arguments } => {
                child(*origin)?;
                for arg in arguments.iter() {
                    child(*arg)?;
                }
            }
            ScopedTypeNode::Union(nodes)
            | ScopedTypeNode::TypePack(nodes)
            | ScopedTypeNode::TypePackConcat(nodes)
            | ScopedTypeNode::LabeledTypePackConcat(nodes) => {
                for node in nodes.iter() {
                    child(*node)?;
                }
            }
            ScopedTypeNode::OpenTypePack { fixed, remainder } => {
                for node in fixed.iter() {
                    child(*node)?;
                }
                if let ScopedAnonymousTupleRemainderRef::Typed(ty) = remainder {
                    child(*ty)?;
                }
            }
            ScopedTypeNode::Tuple(elements) => {
                fields!(elements);
            }
            ScopedTypeNode::OpenTuple(tuple) => {
                fields!(tuple.elements);
                tuple_tails!(tuple);
            }
            ScopedTypeNode::Pack(tuple) => {
                fields!(tuple.elements);
                tuple_tails!(tuple);
            }
            ScopedTypeNode::Record(fields) => {
                fields!(fields);
            }
            ScopedTypeNode::OpenRecord(row) => {
                fields!(row.fields);
                match &row.tail {
                    ScopedRecordTailRef::Bound { depth, index } => check_row(*depth, *index)?,
                    ScopedRecordTailRef::Anonymous(tail) => {
                        record_remainder!(*tail);
                    }
                    ScopedRecordTailRef::FreeParameter(_) => {}
                }
            }
            ScopedTypeNode::RecordRow(row) => {
                fields!(row.fields);
                match &row.tail {
                    ScopedRecordRowTailRef::Bound { depth, index } => check_row(*depth, *index)?,
                    ScopedRecordRowTailRef::Anonymous(tail) => {
                        record_remainder!(*tail);
                    }
                    _ => {}
                }
            }
            ScopedTypeNode::AnonymousRecord(row) => {
                fields!(row.fields);
                record_remainder!(row.remainder);
            }
            ScopedTypeNode::Callable(callable) => {
                fields!(callable.parameters);
                child(callable.return_type)?;
            }
            ScopedTypeNode::LabeledTypePack(nodes) => {
                for node in nodes.iter() {
                    child(node.element)?;
                }
            }
            ScopedTypeNode::OpenLabeledTypePack { fixed, remainder } => {
                for node in fixed.iter() {
                    child(node.element)?;
                }
                if let ScopedAnonymousTupleRemainderRef::Typed(ty) = remainder {
                    child(*ty)?;
                }
            }
            ScopedTypeNode::CompleteTypePack { positionals, labeled }
            | ScopedTypeNode::TupleFromPacks { positionals, labeled }
            | ScopedTypeNode::PackFromPacks { positionals, labeled } => {
                child(*positionals)?;
                child(*labeled)?;
            }
            ScopedTypeNode::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                child(*positionals)?;
                child(*labeled)?;
                child(*return_type)?;
            }
            ScopedTypeNode::PackProjection { subject, .. } => child(*subject)?,
            ScopedTypeNode::StaticApplication(application) => {
                for arg in application.arguments.iter() {
                    child(*arg)?;
                }
            }
            ScopedTypeNode::TypeMemberProjection(projection) => {
                child(projection.subject)?;
                for argument in projection.arguments.iter() {
                    if let A::Type(ty) = argument {
                        child(*ty)?;
                    }
                }
            }
            ScopedTypeNode::ExactCase { enum_type, .. } => child(*enum_type)?,
        }
    }
    Ok(())
}

fn validate_projection_selector<'a>(
    schema: u32,
    selector: &crate::type_node::TypeMemberSelectorRef,
    mut patterns: impl Iterator<Item = &'a crate::type_node::SelectorPatternRef>,
) -> Result<(), MetadataValidationError> {
    use crate::type_node::{SelectorKindPatternRef, TypeMemberSelectorRef};

    if matches!(selector, TypeMemberSelectorRef::Any) {
        return Err(MetadataValidationError::Malformed("type-member projection requires a concrete selector".into()));
    }
    if schema < 32 && patterns.any(|p| matches!(p.base, TypeMemberSelectorRef::Any) || matches!(p.kind, SelectorKindPatternRef::Any)) {
        return Err(MetadataValidationError::Malformed(
            "wildcard selector patterns require metadata schema 32 or newer".into(),
        ));
    }
    Ok(())
}

pub fn validate_metadata_bundle(bundle: &SemanticMetadataBundle, limits: &ValidationLimits) -> Result<(), MetadataValidationError> {
    validate_metadata_bundle_with_budget(bundle, limits, &mut crate::allocation::AllocationBudget::new(usize::MAX))
}

pub fn validate_metadata_bundle_with_budget(
    bundle: &SemanticMetadataBundle,
    limits: &ValidationLimits,
    budget: &mut crate::allocation::AllocationBudget,
) -> Result<(), MetadataValidationError> {
    if !supports_type_metadata_schema(bundle.header.schema_version) {
        return Err(MetadataValidationError::UnsupportedSchemaVersion {
            found: bundle.header.schema_version,
            minimum: MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION,
            maximum: TYPE_METADATA_SCHEMA_VERSION,
        });
    }
    if bundle.header.semantic_model_version != SEMANTIC_MODEL_VERSION {
        return Err(MetadataValidationError::UnsupportedSemanticModelVersion(bundle.header.semantic_model_version));
    }
    if bundle.header.schema_version < 17
        && (bundle.types.iter().any(|entry| matches!(entry.form, TypeNode::StaticApplication(_)))
            || bundle
                .scoped_types
                .iter()
                .any(|entry| matches!(entry.form, ScopedTypeNode::StaticApplication(_))))
    {
        return Err(MetadataValidationError::Malformed(
            "static type applications require metadata schema 17 or newer".to_string(),
        ));
    }
    if bundle.header.schema_version < 19
        && bundle
            .scoped_types
            .iter()
            .any(|entry| matches!(entry.form, ScopedTypeNode::TypeMemberProjection(_)))
    {
        return Err(MetadataValidationError::Malformed(
            "scoped type-member projections require metadata schema 19 or newer".to_string(),
        ));
    }
    if bundle.header.schema_version < 21
        && (bundle.types.iter().any(|entry| matches!(&entry.form, TypeNode::TypeMemberProjection(projection) if projection.arguments.iter().any(|argument| matches!(argument, crate::type_node::TypeMemberArgumentRef::SelectorPattern(_)))))
            || bundle.scoped_types.iter().any(|entry| matches!(&entry.form, ScopedTypeNode::TypeMemberProjection(projection) if projection.arguments.iter().any(|argument| matches!(argument, crate::scoped_type::ScopedTypeMemberArgumentRef::SelectorPattern(_))))) )
    {
        return Err(MetadataValidationError::Malformed("selector-pattern arguments require metadata schema 21 or newer".to_string()));
    }
    if bundle.header.schema_version < 29
        && bundle
            .static_values
            .iter()
            .any(|entry| matches!(entry.node, crate::static_value::StaticValueNode::Range(_)))
    {
        return Err(MetadataValidationError::Malformed(
            "static Range values require metadata schema 29 or newer".to_string(),
        ));
    }
    if bundle.header.schema_version < 18
        && bundle.callables.iter().any(|callable| {
            callable.declared_return_type.is_some()
                || callable.static_call_contract.is_some()
                || callable.is_final.is_some()
                || callable.is_intrinsic.is_some()
                || callable
                    .parameters
                    .iter()
                    .any(|parameter| parameter.rest.requires_schema_18() || parameter.role.is_some())
        })
    {
        return Err(MetadataValidationError::Malformed(
            "exact callable parameter roles, rest contracts, declared returns, static-call contracts and callable modifiers require metadata schema 18 or newer".to_string(),
        ));
    }
    if bundle.header.schema_version >= 18
        && bundle.callables.iter().any(|callable| {
            callable.declared_return_type.is_none()
                || callable.static_call_contract.is_none()
                || callable.is_final.is_none()
                || callable.is_intrinsic.is_none()
                || callable.parameters.iter().any(|parameter| parameter.role.is_none())
        })
    {
        return Err(MetadataValidationError::Malformed(
            "schema 18 callable records require parameter roles, declared returns, static-call contracts and callable modifiers".to_string(),
        ));
    }
    if bundle.header.schema_version < 13 && pre_v13_has_heterogeneous_record_key(bundle) {
        return Err(MetadataValidationError::Malformed(
            "schema before v13 cannot contain heterogeneous Record field keys".into(),
        ));
    }

    match bundle.header.schema_version {
        1 => {
            validate_schema_v1_feature_floor(bundle)?;
            validate_pre_v3_pack_floor(bundle)?;
            validate_pre_v4_scoped_pack_floor(bundle)?;
            validate_pre_v5_static_domain_floor(bundle)?;
        }
        2 => {
            validate_schema_v2_feature_floor(bundle)?;
            validate_pre_v4_scoped_pack_floor(bundle)?;
            validate_pre_v5_static_domain_floor(bundle)?;
        }
        3 => {
            validate_schema_v3_feature_floor(bundle)?;
            validate_pre_v4_scoped_pack_floor(bundle)?;
            validate_pre_v5_static_domain_floor(bundle)?;
        }
        4 => {
            validate_schema_v4_feature_floor(bundle)?;
            validate_pre_v5_static_domain_floor(bundle)?;
        }
        5..=7 => {
            validate_schema_v5_feature_floor(bundle)?;
            validate_pre_v8_catalog_floor(bundle)?;
        }
        // The supported-range check above is authoritative. All later
        // feature floors are individually gated by introduction version.
        _ => validate_schema_v5_feature_floor(bundle)?,
    }

    if bundle.header.schema_version < 13 && (!bundle.static_values.is_empty() || !bundle.static_constants.is_empty() || !bundle.static_definitions.is_empty()) {
        return Err(MetadataValidationError::Malformed(
            "schema before v13 cannot contain static values, constants, or definitions".to_string(),
        ));
    }
    if bundle.static_values.len() > limits.max_static_values {
        return Err(MetadataValidationError::Malformed(format!(
            "static_values count {} exceeds limit {}",
            bundle.static_values.len(),
            limits.max_static_values
        )));
    }
    if bundle.static_constants.len() > limits.max_static_constants {
        return Err(MetadataValidationError::Malformed(format!(
            "static_constants count {} exceeds limit {}",
            bundle.static_constants.len(),
            limits.max_static_constants
        )));
    }
    if bundle.static_definitions.len() > limits.max_static_definitions {
        return Err(MetadataValidationError::Malformed(format!(
            "static_definitions count {} exceeds limit {}",
            bundle.static_definitions.len(),
            limits.max_static_definitions
        )));
    }

    if bundle.header.schema_version < 9 && bundle.scoped_types.iter().any(|entry| matches!(entry.form, ScopedTypeNode::RecordRow(_))) {
        return Err(MetadataValidationError::Malformed(
            "schema before v9 cannot contain ScopedTypeNode::RecordRow".to_string(),
        ));
    }
    if bundle.scoped_types.iter().any(|entry| matches!(entry.form, ScopedTypeNode::RecordRow(_))) && !bundle.header.features.record_rows {
        return Err(MetadataValidationError::RecordRowFeatureRequired);
    }

    if bundle.header.schema_version < 10
        && (bundle.types.iter().any(|entry| {
            matches!(entry.form, TypeNode::OpenTuple(_) | TypeNode::AnonymousRecord(_))
                || match &entry.form {
                    TypeNode::Tuple(elements) => elements.iter().any(|el| el.presence == StructuralMemberPresenceRef::Optional),
                    TypeNode::Record(fields) => fields.iter().any(|f| f.presence == StructuralMemberPresenceRef::Optional),
                    TypeNode::OpenRecord(open_rec) => open_rec.fields.iter().any(|f| f.presence == StructuralMemberPresenceRef::Optional),
                    _ => false,
                }
        }) || bundle.scoped_types.iter().any(|entry| {
            matches!(entry.form, ScopedTypeNode::OpenTuple(_) | ScopedTypeNode::AnonymousRecord(_))
                || match &entry.form {
                    ScopedTypeNode::Tuple(elements) => elements.iter().any(|el| el.presence == StructuralMemberPresenceRef::Optional),
                    ScopedTypeNode::Record(fields) => fields.iter().any(|f| f.presence == StructuralMemberPresenceRef::Optional),
                    ScopedTypeNode::OpenRecord(open_rec) => {
                        open_rec.fields.iter().any(|f| f.presence == StructuralMemberPresenceRef::Optional)
                            || matches!(open_rec.tail, ScopedRecordTailRef::Anonymous(_))
                    }
                    ScopedTypeNode::RecordRow(row) => {
                        row.fields.iter().any(|f| f.presence == StructuralMemberPresenceRef::Optional)
                            || matches!(row.tail, ScopedRecordRowTailRef::Anonymous(_))
                    }
                    _ => false,
                }
        }))
    {
        return Err(MetadataValidationError::Malformed(
            "schema before v10 cannot contain structural member presence, open tuples, or anonymous remainders".to_string(),
        ));
    }

    if bundle.kinds.len() > limits.max_kind_nodes {
        return Err(MetadataValidationError::BudgetExceeded {
            resource: "kinds",
            count: bundle.kinds.len(),
            limit: limits.max_kind_nodes,
        });
    }
    if bundle.types.len() > limits.max_type_nodes {
        return Err(MetadataValidationError::BudgetExceeded {
            resource: "types",
            count: bundle.types.len(),
            limit: limits.max_type_nodes,
        });
    }
    if bundle.scoped_types.len() > limits.max_scoped_nodes {
        return Err(MetadataValidationError::BudgetExceeded {
            resource: "scoped_types",
            count: bundle.scoped_types.len(),
            limit: limits.max_scoped_nodes,
        });
    }

    // Validate kinds graph (strictly topologically sorted)
    for (i, entry) in bundle.kinds.iter().enumerate() {
        match &entry.node {
            KindNode::Type
            | KindNode::RecordRow
            | KindNode::TypePack
            | KindNode::LabeledTypePack
            | KindNode::CompleteTypePack
            | KindNode::StaticDomain(_)
            | KindNode::Bound { .. } => {}
            KindNode::Row { field } => {
                if field.0 as usize >= bundle.types.len() {
                    return Err(MetadataValidationError::Malformed("invalid TypeNodeId in Row".to_string()));
                }
            }
            KindNode::PackRepr { lane: _, element } => {
                if element.0 as usize >= bundle.types.len() {
                    return Err(MetadataValidationError::Malformed("invalid TypeNodeId in PackRepr".to_string()));
                }
            }
            KindNode::Arrow { parameters, result } => {
                for (param_idx, p) in parameters.iter().enumerate() {
                    if p.element.0 as usize >= bundle.types.len() {
                        return Err(MetadataValidationError::Malformed("invalid TypeNodeId in Arrow parameter".to_string()));
                    }
                    let elem_entry = &bundle.types[p.element.0 as usize];
                    if let TypeNode::TypeForm(k) = elem_entry.form {
                        if k.0 as usize >= bundle.kinds.len() {
                            return Err(MetadataValidationError::InvalidKindIndex {
                                index: k.0,
                                total: bundle.kinds.len(),
                            });
                        }
                        if matches!(bundle.kinds[k.0 as usize].node, KindNode::PackRepr { .. }) {
                            return Err(MetadataValidationError::Malformed(
                                "PackRepr is not allowed inside an arrow parameter".to_string(),
                            ));
                        }
                        if let KindNode::Bound { level } = bundle.kinds[k.0 as usize].node {
                            if level >= param_idx as u32 {
                                return Err(MetadataValidationError::Malformed(format!(
                                    "DOM-BOUND-CLOSED violation: Bound({level}) in parameter {param_idx}"
                                )));
                            }
                        }
                    } else if let TypeNode::BoundType(level) = elem_entry.form {
                        if level >= param_idx as u32 {
                            return Err(MetadataValidationError::Malformed(format!(
                                "DOM-BOUND-CLOSED violation: BoundType({level}) in parameter {param_idx}"
                            )));
                        }
                    }
                }
                if result.0 as usize >= bundle.types.len() {
                    return Err(MetadataValidationError::Malformed("invalid TypeNodeId in Arrow result".to_string()));
                }
                let res_entry = &bundle.types[result.0 as usize];
                if let TypeNode::TypeForm(k) = res_entry.form {
                    if k.0 as usize >= bundle.kinds.len() {
                        return Err(MetadataValidationError::InvalidKindIndex {
                            index: k.0,
                            total: bundle.kinds.len(),
                        });
                    }
                    if matches!(bundle.kinds[k.0 as usize].node, KindNode::PackRepr { .. }) {
                        return Err(MetadataValidationError::Malformed("PackRepr is not allowed inside an arrow result".to_string()));
                    }
                    if let KindNode::Bound { level } = bundle.kinds[k.0 as usize].node {
                        if level >= parameters.len() as u32 {
                            return Err(MetadataValidationError::Malformed(format!(
                                "DOM-BOUND-CLOSED violation: Bound({level}) in result"
                            )));
                        }
                    }
                } else if let TypeNode::BoundType(level) = res_entry.form {
                    if level >= parameters.len() as u32 {
                        return Err(MetadataValidationError::Malformed(format!(
                            "DOM-BOUND-CLOSED violation: BoundType({level}) in result"
                        )));
                    }
                }
            }
            KindNode::LegacyArrow { parameters, result } => {
                for &p in parameters.iter() {
                    if p.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: p.0 });
                    }
                }
                if result.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: result.0,
                    });
                }
            }
        }
    }

    let max_application_arguments = bundle
        .types
        .iter()
        .filter_map(|e| match &e.form {
            TypeNode::Applied { arguments, .. } => Some(arguments.len()),
            TypeNode::StaticApplication(application) => Some(application.arguments.len()),
            _ => None,
        })
        .chain(bundle.scoped_types.iter().filter_map(|e| match &e.form {
            ScopedTypeNode::Applied { arguments, .. } => Some(arguments.len()),
            ScopedTypeNode::StaticApplication(application) => Some(application.arguments.len()),
            _ => None,
        }))
        .max()
        .unwrap_or(0);
    let mut actual_kinds_scratch = budget.vector::<KindNodeId>(max_application_arguments)?;
    let value_type_bounds = compute_value_type_bounds(bundle, budget)?;

    // Index parameters by (owner, index) -> param_entry for fast tail lookup
    let mut param_map =
        budget.vector::<((&crate::generic::StableTypeParameterOwnerRef, u32), &crate::generic::TypeParameterRecord)>(bundle.parameters.len())?;
    for param in bundle.parameters.iter() {
        if param.kind.0 as usize >= bundle.kinds.len() {
            return Err(MetadataValidationError::InvalidKindIndex {
                index: param.kind.0,
                total: bundle.kinds.len(),
            });
        }
        let kind = &bundle.kinds[param.kind.0 as usize].node;
        let mode_is_valid = pack_mode_accepts_kind(param.mode, kind);
        if param.mode != GenericParameterModeRef::Single {
            if !mode_is_valid {
                return Err(MetadataValidationError::Malformed(
                    "generic parameter mode does not match parameter kind".to_string(),
                ));
            }
            if param.variance != VarianceRef::Invariant {
                return Err(MetadataValidationError::Malformed("pack generic parameters must be invariant".to_string()));
            }
        }
        param_map.push(((&param.id.owner, param.id.index), param));
    }
    // Stability is irrelevant because duplicate owner/index pairs are invalid.
    // `sort_unstable_by` is in-place and therefore needs no unaccounted scratch.
    param_map.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    for window in param_map.windows(2) {
        if window[0].0 == window[1].0 {
            return Err(MetadataValidationError::DuplicateParameterOwner(format!("{:?}", window[0].0.0), window[0].0.1));
        }
    }

    let static_domain_catalog = if bundle.header.schema_version >= 8 {
        validate_static_domain_catalog(bundle, budget)?
    } else {
        Vec::new()
    };
    if bundle.header.schema_version >= 8 {
        for entry in bundle.kinds.iter() {
            if let KindNode::StaticDomain(domain) = &entry.node {
                validate_static_domain_instance(domain, &static_domain_catalog, bundle, &param_map, &value_type_bounds, None)?;
            }
        }
    }

    // Validate global types graph (strictly topologically sorted)
    for (i, entry) in bundle.types.iter().enumerate() {
        if entry.kind.0 as usize >= bundle.kinds.len() {
            return Err(MetadataValidationError::InvalidKindIndex {
                index: entry.kind.0,
                total: bundle.kinds.len(),
            });
        }
        match &entry.form {
            TypeNode::Never | TypeNode::Unit | TypeNode::Nominal { .. } | TypeNode::Parameter(_) | TypeNode::SelfType(_) | TypeNode::BoundType(_) => {}
            TypeNode::Any => {
                if bundle.header.schema_version < 15 {
                    return Err(MetadataValidationError::Malformed("TypeNode::Any requires schema 15+".to_string()));
                }
            }
            TypeNode::Exact(value) => {
                validate_value_argument(bundle, *value, i as u32, &value_type_bounds)?;
                if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type) {
                    return Err(MetadataValidationError::Malformed(format!("exact type node {i} must have proper kind Type")));
                }
            }
            TypeNode::TypeForm(kind) => {
                if kind.0 as usize >= bundle.kinds.len() {
                    return Err(MetadataValidationError::InvalidKindIndex {
                        index: kind.0,
                        total: bundle.kinds.len(),
                    });
                }
            }
            TypeNode::ConstInt(_) => {
                if !matches!(
                    &bundle.kinds[entry.kind.0 as usize].node,
                    KindNode::StaticDomain(crate::kind::StaticDomainRef::ConstInt)
                ) {
                    return Err(MetadataValidationError::Malformed(
                        "const-int node must have the built-in const-int static domain kind".to_string(),
                    ));
                }
            }
            TypeNode::StaticData(static_data) => {
                match &static_data.domain {
                    crate::kind::StaticDomainRef::ConstInt => {
                        return Err(MetadataValidationError::Malformed(
                            "static-data node cannot use the built-in const-int domain".to_string(),
                        ));
                    }
                    crate::kind::StaticDomainRef::Nominal { declaration } => {
                        if &static_data.constructor.declaration != declaration {
                            return Err(MetadataValidationError::Malformed(
                                "static-data constructor owner does not match its nominal domain".to_string(),
                            ));
                        }
                    }
                    crate::kind::StaticDomainRef::Associated { declaration, .. } => {
                        if static_data.constructor.declaration != declaration.owner {
                            return Err(MetadataValidationError::Malformed(
                                "static-data constructor owner does not match its associated domain owner".to_string(),
                            ));
                        }
                    }
                }
                if bundle.header.schema_version >= 8 {
                    validate_static_domain_instance(
                        &static_data.domain,
                        &static_domain_catalog,
                        bundle,
                        &param_map,
                        &value_type_bounds,
                        Some(i as u32),
                    )?;
                    if let Some(decl) = borrowed_static_domain_declaration(&static_data.domain) {
                        let record = lookup_static_domain(&static_domain_catalog, decl).ok_or_else(|| {
                            let owned_decl = match decl {
                                BorrowedStaticDomainDecl::Nominal(d) => StableStaticDomainDeclarationRef::Nominal(d.clone()),
                                BorrowedStaticDomainDecl::Associated(d) => StableStaticDomainDeclarationRef::Associated(d.clone()),
                            };
                            MetadataValidationError::MissingStaticDomainCatalogEntry(owned_decl)
                        })?;
                        let case = record.cases.iter().find(|case| case.name == static_data.constructor.case_name).ok_or_else(|| {
                            let owned_decl = match decl {
                                BorrowedStaticDomainDecl::Nominal(d) => StableStaticDomainDeclarationRef::Nominal(d.clone()),
                                BorrowedStaticDomainDecl::Associated(d) => StableStaticDomainDeclarationRef::Associated(d.clone()),
                            };
                            MetadataValidationError::MissingStaticDomainCase {
                                declaration: owned_decl,
                                case: static_data.constructor.case_name.clone(),
                            }
                        })?;
                        if case.parameter_kinds.len() != static_data.arguments.len() {
                            let owned_decl = match decl {
                                BorrowedStaticDomainDecl::Nominal(d) => StableStaticDomainDeclarationRef::Nominal(d.clone()),
                                BorrowedStaticDomainDecl::Associated(d) => StableStaticDomainDeclarationRef::Associated(d.clone()),
                            };
                            return Err(MetadataValidationError::StaticDomainCaseArityMismatch {
                                declaration: Box::new(owned_decl),
                                case: case.name.clone(),
                                expected: case.parameter_kinds.len(),
                                actual: static_data.arguments.len(),
                            });
                        }
                        for (index, (argument, &expected_kind)) in static_data.arguments.iter().zip(case.parameter_kinds.iter()).enumerate() {
                            let actual_kind = argument_matches_kind(argument, expected_kind, bundle)?;
                            if actual_kind != Some(expected_kind) {
                                let owned_decl = match decl {
                                    BorrowedStaticDomainDecl::Nominal(d) => StableStaticDomainDeclarationRef::Nominal(d.clone()),
                                    BorrowedStaticDomainDecl::Associated(d) => StableStaticDomainDeclarationRef::Associated(d.clone()),
                                };
                                return Err(MetadataValidationError::StaticDomainCaseKindMismatch {
                                    declaration: Box::new(owned_decl),
                                    case: case.name.clone(),
                                    index,
                                    expected_kind: expected_kind.0,
                                    actual_kind: actual_kind.map_or(u32::MAX, |kind| kind.0),
                                });
                            }
                        }
                    }
                }
                if !matches!(
                    &bundle.kinds[entry.kind.0 as usize].node,
                    KindNode::StaticDomain(domain) if domain == &static_data.domain
                ) {
                    return Err(MetadataValidationError::Malformed(
                        "static-data node kind does not match its domain".to_string(),
                    ));
                }
                for argument in static_data.arguments.iter() {
                    if bundle.header.schema_version >= 8 {
                        validate_static_argument_row(argument, Some(i as u32), bundle, &param_map)?;
                    }
                    match argument {
                        StaticArgumentRef::Term(term) => {
                            if term.0 as usize >= i {
                                return Err(MetadataValidationError::TopologicalOrderViolation {
                                    index: i as u32,
                                    target: term.0,
                                });
                            }
                        }
                        StaticArgumentRef::RecordRow(row) => {
                            for field in row.fields.iter() {
                                if field.ty.0 as usize >= i {
                                    return Err(MetadataValidationError::TopologicalOrderViolation {
                                        index: i as u32,
                                        target: field.ty.0,
                                    });
                                }
                            }
                        }
                        StaticArgumentRef::GeneralRecordRow(_) => {
                            return Err(MetadataValidationError::Malformed(
                                "query-only RecordRow argument cannot be published in a versioned bundle".to_string(),
                            ));
                        }
                        StaticArgumentRef::DynamicType => {}
                        StaticArgumentRef::Value(value) => validate_value_argument(bundle, *value, i as u32, &value_type_bounds)?,
                    }
                }
            }
            TypeNode::Applied { origin, arguments } => {
                if origin.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: origin.0,
                    });
                }
                for arg in arguments.iter() {
                    if bundle.header.schema_version >= 8 {
                        validate_static_argument_row(arg, Some(i as u32), bundle, &param_map)?;
                    }
                    match arg {
                        StaticArgumentRef::Term(arg) if arg.0 as usize >= i => {
                            return Err(MetadataValidationError::TopologicalOrderViolation {
                                index: i as u32,
                                target: arg.0,
                            });
                        }
                        StaticArgumentRef::RecordRow(row) => {
                            for field in row.fields.iter() {
                                if field.ty.0 as usize >= i {
                                    return Err(MetadataValidationError::TopologicalOrderViolation {
                                        index: i as u32,
                                        target: field.ty.0,
                                    });
                                }
                            }
                        }
                        StaticArgumentRef::Value(value) => validate_value_argument(bundle, *value, i as u32, &value_type_bounds)?,
                        _ => {}
                    }
                }
                if bundle.header.schema_version >= 8 {
                    let callee_kind = bundle.types[origin.0 as usize].kind;
                    actual_kinds_scratch.clear();
                    for (index, argument) in arguments.iter().enumerate() {
                        let Some(actual) = argument_kind_id(argument, bundle)? else {
                            return Err(MetadataValidationError::TypeApplicationArgumentKindMismatch {
                                node: i as u32,
                                index,
                                expected_kind: u32::MAX,
                                actual_kind: u32::MAX,
                            });
                        };
                        actual_kinds_scratch.push(actual);
                    }
                    validate_application_kinds(i as u32, callee_kind, &actual_kinds_scratch, entry.kind, bundle)?;
                }
            }
            TypeNode::StaticApplication(application) => {
                for argument in application.arguments.iter() {
                    if argument.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: argument.0,
                        });
                    }
                }
                actual_kinds_scratch.clear();
                actual_kinds_scratch.extend(application.arguments.iter().map(|argument| bundle.types[argument.0 as usize].kind));
                validate_static_type_application(bundle, &application.definition, &actual_kinds_scratch, entry.kind)?;
            }
            TypeNode::Surface(row) | TypeNode::RecursiveSurface(row) => {
                for surface_entry in row.entries.iter() {
                    for arm in surface_entry.arms.iter() {
                        if arm.signature.0 as usize >= i {
                            return Err(MetadataValidationError::TopologicalOrderViolation {
                                index: i as u32,
                                target: arm.signature.0,
                            });
                        }
                    }
                }
                for rest_entry in row.rest_entries.iter() {
                    use telos_common::selector::{RestParameterShape as S, SurfaceRestDomain};
                    if rest_entry.pattern.starts_with(SurfaceRestDomain::DECLARED_PREFIX) {
                        let Ok(SurfaceRestDomain::Declared(domain)) = SurfaceRestDomain::try_decode(&rest_entry.pattern) else {
                            return Err(MetadataValidationError::Malformed("invalid declared structural rest domain".into()));
                        };
                        if bundle.header.schema_version < 26 || rest_entry.arms.is_empty() {
                            return Err(MetadataValidationError::Malformed(
                                "declared structural rest domain requires schema 26 and callable arms".into(),
                            ));
                        }
                        for arm in &rest_entry.arms {
                            let Some(TypeNode::Callable(call)) = bundle.types.get(arm.signature.0 as usize).map(|entry| &entry.form) else {
                                return Err(MetadataValidationError::Malformed(
                                    "declared structural rest domain requires a callable arm".into(),
                                ));
                            };
                            use crate::declaration::RestModeRef as R;
                            if !domain.matches_parameter_layout(call.parameters.iter().map(|p| {
                                let shape = match (p.exact_rest_mode(), p.rest_value) {
                                    (Some(R::None), None) => Some(S::Fixed),
                                    (Some(R::Positional), Some(_)) => Some(S::Positional),
                                    (Some(R::Labeled), Some(_)) => Some(S::Labeled),
                                    (Some(R::Complete), Some(_)) => Some(S::Complete),
                                    _ => None,
                                };
                                (p.label.as_deref(), shape)
                            })) {
                                return Err(MetadataValidationError::Malformed(
                                    "declared structural rest domain disagrees with callable layout or rest role".into(),
                                ));
                            }
                        }
                    }
                    for arm in rest_entry.arms.iter() {
                        if arm.signature.0 as usize >= i {
                            return Err(MetadataValidationError::TopologicalOrderViolation {
                                index: i as u32,
                                target: arm.signature.0,
                            });
                        }
                    }
                }
                if let crate::type_node::SurfaceRowTailRef::Projection(proj) = row.tail
                    && proj.0 as usize >= i
                {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: proj.0,
                    });
                }
            }
            TypeNode::SurfaceSelf(_) => {}
            TypeNode::ExactCase { enum_type, .. } => {
                if enum_type.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: enum_type.0,
                    });
                }
            }
            TypeNode::Union(members) | TypeNode::Intersection(members) => {
                for &m in members.iter() {
                    if m.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: m.0 });
                    }
                }
            }
            TypeNode::Tuple(elements) => {
                if elements.is_empty() {
                    return Err(MetadataValidationError::Malformed("noncanonical empty Tuple; rebuild metadata".into()));
                }
                validate_tuple_elements(
                    i,
                    &bundle.kinds[entry.kind.0 as usize].node,
                    elements.iter().map(|el| (el.label.as_deref(), el.ty.0, el.presence)),
                    |child| matches!(bundle.kinds[bundle.types[child as usize].kind.0 as usize].node, KindNode::Type),
                    budget,
                )?;
            }
            TypeNode::Record(fields) => {
                let mut prev_key: Option<&crate::field_key::FieldKeyRef> = None;
                for f in fields.iter() {
                    if f.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: f.ty.0,
                        });
                    }
                    if let Some(prev) = prev_key {
                        if &f.key < prev {
                            return Err(MetadataValidationError::RecordFieldOrderInvalid { node: i as u32 });
                        } else if &f.key == prev {
                            return Err(MetadataValidationError::RecordDuplicateField {
                                node: i as u32,
                                field: f.key.to_string().into_boxed_str(),
                            });
                        }
                    }
                    prev_key = Some(&f.key);
                }
            }
            TypeNode::GeneralRecord(_) => {
                return Err(MetadataValidationError::Malformed(
                    "query-only generalized Record node cannot be published in a versioned bundle".to_string(),
                ));
            }
            TypeNode::OpenRecord(open_rec) => {
                let mut prev_key: Option<&crate::field_key::FieldKeyRef> = None;
                for f in open_rec.fields.iter() {
                    if f.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: f.ty.0,
                        });
                    }
                    if let Some(prev) = prev_key {
                        if &f.key < prev {
                            return Err(MetadataValidationError::RecordFieldOrderInvalid { node: i as u32 });
                        } else if &f.key == prev {
                            return Err(MetadataValidationError::RecordDuplicateField {
                                node: i as u32,
                                field: f.key.to_string().into_boxed_str(),
                            });
                        }
                    }
                    prev_key = Some(&f.key);
                }
                let tail_param = lookup_parameter(&param_map, &open_rec.tail.owner, open_rec.tail.index).ok_or_else(|| {
                    MetadataValidationError::RecordTailParameterMissing {
                        owner: format!("{:?}", open_rec.tail.owner),
                        index: open_rec.tail.index,
                    }
                })?;
                let tail_kind_entry = &bundle.kinds[tail_param.kind.0 as usize];
                if !is_record_row_kind(&tail_kind_entry.node) {
                    return Err(MetadataValidationError::RecordTailKindMismatch {
                        actual_kind: tail_param.kind.0,
                    });
                }
            }
            TypeNode::Callable(call) => {
                for p in call.parameters.iter() {
                    if p.rest_value.is_some() && (bundle.header.schema_version < 25 || !p.rest || p.exact_rest_mode().is_none()) {
                        return Err(MetadataValidationError::Malformed(
                            "structural rest value role requires schema 25 and an exact rest lane".into(),
                        ));
                    }
                    if (bundle.header.schema_version < 23 && p.rest_mode.is_some()) || (bundle.header.schema_version >= 23 && p.exact_rest_mode().is_none()) {
                        return Err(MetadataValidationError::Malformed(
                            "canonical callable rest mode does not match its schema or rest flag".into(),
                        ));
                    }
                    if p.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: p.ty.0,
                        });
                    }
                    if p.rest_value == Some(crate::declaration::RestValueKindRef::Unconstrained)
                        && !matches!(bundle.types.get(p.ty.0 as usize).map(|entry| &entry.form), Some(TypeNode::Any))
                    {
                        return Err(MetadataValidationError::Malformed(
                            "unconstrained rest value role requires canonical Any".into(),
                        ));
                    }
                }
                if call.return_type.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: call.return_type.0,
                    });
                }
            }
            TypeNode::TypeLambda(lambda) => {
                for &pk in lambda.parameter_kinds.iter() {
                    if pk.0 as usize >= bundle.kinds.len() {
                        return Err(MetadataValidationError::InvalidKindIndex {
                            index: pk.0,
                            total: bundle.kinds.len(),
                        });
                    }
                }
                if lambda.body.0 as usize >= bundle.scoped_types.len() {
                    return Err(MetadataValidationError::InvalidScopedTypeIndex {
                        index: lambda.body.0,
                        total: bundle.scoped_types.len(),
                    });
                }
            }
            TypeNode::Existential { trait_application, associated } => {
                if bundle.header.schema_version < 31 {
                    return Err(MetadataValidationError::Malformed("existential types require metadata schema 31+".into()));
                }
                if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type)
                    || trait_application.declaration.path.is_empty()
                    || trait_application.declaration.path.iter().any(|part| part.is_empty())
                    || trait_application.declaration.module.path.iter().any(|part| part.is_empty())
                {
                    return Err(MetadataValidationError::Malformed("invalid existential type or trait identity".into()));
                }
                for child in trait_application.arguments.iter().copied().chain(associated.iter().map(|binding| binding.ty)) {
                    if child.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: child.0,
                        });
                    }
                }
                if associated.iter().any(|binding| binding.requirement.owner != trait_application.declaration)
                    || associated.windows(2).any(|pair| pair[0].requirement >= pair[1].requirement)
                {
                    return Err(MetadataValidationError::Malformed(
                        "invalid existential associated requirement owner or order".into(),
                    ));
                }
            }
            TypeNode::AssociatedProjection {
                subject,
                trait_application,
                requirement,
            } => {
                if subject.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: subject.0,
                    });
                }
                for &arg in trait_application.arguments.iter() {
                    if arg.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: arg.0,
                        });
                    }
                }
                if requirement.owner != trait_application.declaration {
                    return Err(MetadataValidationError::Malformed(format!(
                        "associated type requirement owner {:?} does not match trait application declaration {:?}",
                        requirement.owner, trait_application.declaration
                    )));
                }
            }
            TypeNode::TypePack(elements) => {
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed("TypePack node has wrong entry kind".to_string()));
                }
                for &el in elements.iter() {
                    if el.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: el.0 });
                    }
                }
            }
            TypeNode::OpenTypePack { fixed, remainder } => {
                if bundle.header.schema_version < 27 {
                    return Err(MetadataValidationError::Malformed(
                        "open kinded lanes require metadata schema 27 or newer".to_string(),
                    ));
                }
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed("OpenTypePack node has wrong entry kind".to_string()));
                }
                if matches!(remainder, AnonymousTupleRemainderRef::None) {
                    return Err(MetadataValidationError::Malformed("noncanonical closed OpenTypePack".to_string()));
                }
                for &el in fixed.iter() {
                    if el.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: el.0 });
                    }
                    if !matches!(bundle.kinds[bundle.types[el.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("OpenTypePack element must have kind Type".to_string()));
                    }
                }
                if let AnonymousTupleRemainderRef::Typed(ty) = remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("OpenTypePack remainder must have kind Type".to_string()));
                    }
                    if matches!(bundle.types[ty.0 as usize].form, TypeNode::Never) {
                        return Err(MetadataValidationError::Malformed("noncanonical Never OpenTypePack remainder".to_string()));
                    }
                }
            }
            TypeNode::LabeledTypePack(elements) => {
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed("LabeledTypePack node has wrong entry kind".to_string()));
                }
                for el in elements.iter() {
                    if el.element.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: el.element.0,
                        });
                    }
                }
            }
            TypeNode::OpenLabeledTypePack { fixed, remainder } => {
                if bundle.header.schema_version < 27 {
                    return Err(MetadataValidationError::Malformed(
                        "open kinded lanes require metadata schema 27 or newer".to_string(),
                    ));
                }
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed("OpenLabeledTypePack node has wrong entry kind".to_string()));
                }
                if matches!(remainder, AnonymousTupleRemainderRef::None) {
                    return Err(MetadataValidationError::Malformed("noncanonical closed OpenLabeledTypePack".to_string()));
                }
                for el in fixed.iter() {
                    if el.element.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: el.element.0,
                        });
                    }
                    if !matches!(bundle.kinds[bundle.types[el.element.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "OpenLabeledTypePack element must have kind Type".to_string(),
                        ));
                    }
                }
                if let AnonymousTupleRemainderRef::Typed(ty) = remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "OpenLabeledTypePack remainder must have kind Type".to_string(),
                        ));
                    }
                    if matches!(bundle.types[ty.0 as usize].form, TypeNode::Never) {
                        return Err(MetadataValidationError::Malformed(
                            "noncanonical Never OpenLabeledTypePack remainder".to_string(),
                        ));
                    }
                }
            }
            TypeNode::CompleteTypePack { positionals, labeled } => {
                for child in [positionals, labeled] {
                    if child.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: child.0,
                        });
                    }
                }
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Complete) {
                    return Err(MetadataValidationError::Malformed("complete type pack node has wrong entry kind".to_string()));
                }
                if !is_pack_kind_for_lane(
                    &bundle.kinds[bundle.types[positionals.0 as usize].kind.0 as usize].node,
                    PackLaneRef::Positional,
                ) || !is_pack_kind_for_lane(&bundle.kinds[bundle.types[labeled.0 as usize].kind.0 as usize].node, PackLaneRef::Labeled)
                {
                    return Err(MetadataValidationError::Malformed("complete type pack children have wrong kinds".to_string()));
                }
            }
            TypeNode::TypePackConcat(children) | TypeNode::LabeledTypePackConcat(children) => {
                let positional = matches!(&entry.form, TypeNode::TypePackConcat(_));
                let lane = if positional { PackLaneRef::Positional } else { PackLaneRef::Labeled };
                let valid_entry_kind = is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, lane);
                if !valid_entry_kind {
                    return Err(MetadataValidationError::Malformed("pack concat node has wrong entry kind".to_string()));
                }
                for child in children.iter() {
                    if child.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: child.0,
                        });
                    }
                    let kind = &bundle.kinds[bundle.types[child.0 as usize].kind.0 as usize].node;
                    if !is_pack_kind_for_lane(kind, lane) {
                        return Err(MetadataValidationError::Malformed("pack concat child has wrong kind".to_string()));
                    }
                }
            }
            TypeNode::TupleFromPacks { positionals, labeled } => {
                if positionals.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: positionals.0,
                    });
                }
                if labeled.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: labeled.0,
                    });
                }
                let pos_kind = &bundle.kinds[bundle.types[positionals.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(pos_kind, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed(
                        "TupleFromPacks positionals must have positional pack kind".to_string(),
                    ));
                }
                let lab_kind = &bundle.kinds[bundle.types[labeled.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(lab_kind, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed(
                        "TupleFromPacks labeled must have labeled pack kind".to_string(),
                    ));
                }
            }
            TypeNode::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                if positionals.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: positionals.0,
                    });
                }
                if labeled.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: labeled.0,
                    });
                }
                if return_type.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: return_type.0,
                    });
                }
                let pos_kind = &bundle.kinds[bundle.types[positionals.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(pos_kind, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed(
                        "CallableFromPacks positionals must have positional pack kind".to_string(),
                    ));
                }
                let lab_kind = &bundle.kinds[bundle.types[labeled.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(lab_kind, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed(
                        "CallableFromPacks labeled must have labeled pack kind".to_string(),
                    ));
                }
            }
            TypeNode::TypeMemberProjection(proj) => {
                validate_projection_selector(
                    bundle.header.schema_version,
                    &proj.selector,
                    proj.arguments.iter().filter_map(|arg| match arg {
                        crate::type_node::TypeMemberArgumentRef::SelectorPattern(pattern) => Some(pattern),
                        _ => None,
                    }),
                )?;
                if proj.subject.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: proj.subject.0,
                    });
                }
                for arg in proj.arguments.iter() {
                    if let crate::type_node::TypeMemberArgumentRef::Type(ty) = arg {
                        if ty.0 as usize >= i {
                            return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                        }
                    }
                }
            }
            TypeNode::OpenTuple(open_tuple) => {
                if open_tuple.positional_remainder == AnonymousTupleRemainderRef::None && open_tuple.labeled_remainder == AnonymousTupleRemainderRef::None {
                    return Err(MetadataValidationError::Malformed("noncanonical closed OpenTuple; rebuild metadata".into()));
                }
                validate_tuple_elements(
                    i,
                    &bundle.kinds[entry.kind.0 as usize].node,
                    open_tuple.elements.iter().map(|el| (el.label.as_deref(), el.ty.0, el.presence)),
                    |child| matches!(bundle.kinds[bundle.types[child as usize].kind.0 as usize].node, KindNode::Type),
                    budget,
                )?;
                if let AnonymousTupleRemainderRef::Typed(ty) = open_tuple.positional_remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("tuple positional remainder must have kind Type".to_string()));
                    }
                    if matches!(bundle.types[ty.0 as usize].form, TypeNode::Never) {
                        return Err(MetadataValidationError::Malformed("noncanonical bottom Tuple tail; rebuild metadata".into()));
                    }
                }
                if let AnonymousTupleRemainderRef::Typed(ty) = open_tuple.labeled_remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("tuple labeled remainder must have kind Type".to_string()));
                    }
                    if matches!(bundle.types[ty.0 as usize].form, TypeNode::Never) {
                        return Err(MetadataValidationError::Malformed("noncanonical bottom Tuple tail; rebuild metadata".into()));
                    }
                }
            }
            TypeNode::AnonymousRecord(anon_rec) => {
                if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type) {
                    return Err(MetadataValidationError::Malformed("AnonymousRecord node must have kind Type".to_string()));
                }
                let mut prev_key: Option<&crate::field_key::FieldKeyRef> = None;
                for f in anon_rec.fields.iter() {
                    if f.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: f.ty.0,
                        });
                    }
                    if !matches!(bundle.kinds[bundle.types[f.ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("record field values must have kind Type".to_string()));
                    }
                    if let Some(prev) = prev_key {
                        if &f.key < prev {
                            return Err(MetadataValidationError::RecordFieldOrderInvalid { node: i as u32 });
                        } else if &f.key == prev {
                            return Err(MetadataValidationError::RecordDuplicateField {
                                node: i as u32,
                                field: f.key.to_string().into_boxed_str(),
                            });
                        }
                    }
                    prev_key = Some(&f.key);
                }
                validate_record_remainder(&anon_rec.remainder, Some(i as u32), bundle)?;
            }
            TypeNode::Pack(pack) => {
                if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type) {
                    return Err(MetadataValidationError::Malformed("Pack node must have kind Type".to_string()));
                }
                for el in pack.elements.iter() {
                    if el.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: el.ty.0,
                        });
                    }
                    if el.presence == StructuralMemberPresenceRef::Optional {
                        return Err(MetadataValidationError::Malformed("pack elements cannot be optional".to_string()));
                    }
                    if !matches!(bundle.kinds[bundle.types[el.ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("pack elements must have kind Type".to_string()));
                    }
                }
                if let AnonymousTupleRemainderRef::Typed(ty) = pack.positional_remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("pack positional remainder must have kind Type".to_string()));
                    }
                }
                if let AnonymousTupleRemainderRef::Typed(ty) = pack.labeled_remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("pack labeled remainder must have kind Type".to_string()));
                    }
                }
            }
            TypeNode::PackFromPacks { positionals, labeled } => {
                if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type) {
                    return Err(MetadataValidationError::Malformed("PackFromPacks node must have kind Type".to_string()));
                }
                if positionals.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: positionals.0,
                    });
                }
                if labeled.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: labeled.0,
                    });
                }
                let pos_kind = &bundle.kinds[bundle.types[positionals.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(pos_kind, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed(
                        "PackFromPacks positionals must have kind TypePack".to_string(),
                    ));
                }
                let lab_kind = &bundle.kinds[bundle.types[labeled.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(lab_kind, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed(
                        "PackFromPacks labeled must have kind LabeledTypePack".to_string(),
                    ));
                }
            }
        }
    }

    // Validate scoped lambda graph (strictly topologically sorted)
    for (i, entry) in bundle.scoped_types.iter().enumerate() {
        if entry.kind.0 as usize >= bundle.kinds.len() {
            return Err(MetadataValidationError::InvalidKindIndex {
                index: entry.kind.0,
                total: bundle.kinds.len(),
            });
        }
        match &entry.form {
            ScopedTypeNode::Bound { depth, index } => {
                if *depth > limits.max_lambda_depth {
                    return Err(MetadataValidationError::LambdaScopeViolation { depth: *depth, index: *index });
                }
            }
            ScopedTypeNode::Free(t) => {
                if t.0 as usize >= bundle.types.len() {
                    return Err(MetadataValidationError::InvalidTypeIndex {
                        index: t.0,
                        total: bundle.types.len(),
                    });
                }
            }
            ScopedTypeNode::Applied { origin, arguments } => {
                if origin.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: origin.0,
                    });
                }
                for &arg in arguments.iter() {
                    if arg.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: arg.0,
                        });
                    }
                }
                if bundle.header.schema_version >= 8 {
                    let callee_kind = bundle.scoped_types[origin.0 as usize].kind;
                    actual_kinds_scratch.clear();
                    actual_kinds_scratch.extend(arguments.iter().map(|argument| bundle.scoped_types[argument.0 as usize].kind));
                    let actual_kinds = &actual_kinds_scratch;
                    validate_application_kinds(i as u32, callee_kind, actual_kinds, entry.kind, bundle)?;
                }
            }
            ScopedTypeNode::StaticApplication(application) => {
                for argument in application.arguments.iter() {
                    if argument.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: argument.0,
                        });
                    }
                }
                actual_kinds_scratch.clear();
                actual_kinds_scratch.extend(application.arguments.iter().map(|argument| bundle.scoped_types[argument.0 as usize].kind));
                validate_static_type_application(bundle, &application.definition, &actual_kinds_scratch, entry.kind)?;
            }
            ScopedTypeNode::TypeMemberProjection(projection) => {
                validate_projection_selector(
                    bundle.header.schema_version,
                    &projection.selector,
                    projection.arguments.iter().filter_map(|arg| match arg {
                        crate::scoped_type::ScopedTypeMemberArgumentRef::SelectorPattern(pattern) => Some(pattern),
                        _ => None,
                    }),
                )?;
                if projection.subject.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: projection.subject.0,
                    });
                }
                for argument in projection.arguments.iter() {
                    if let crate::scoped_type::ScopedTypeMemberArgumentRef::Type(ty) = argument
                        && ty.0 as usize >= i
                    {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                }
            }
            ScopedTypeNode::Union(members) => {
                for &m in members.iter() {
                    if m.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: m.0 });
                    }
                }
            }
            ScopedTypeNode::Tuple(elements) => {
                if elements.is_empty() {
                    return Err(MetadataValidationError::Malformed("noncanonical empty scoped Tuple; rebuild metadata".into()));
                }
                validate_tuple_elements(
                    i,
                    &bundle.kinds[entry.kind.0 as usize].node,
                    elements.iter().map(|el| (el.label.as_deref(), el.ty.0, el.presence)),
                    |child| matches!(bundle.kinds[bundle.scoped_types[child as usize].kind.0 as usize].node, KindNode::Type),
                    budget,
                )?;
            }
            ScopedTypeNode::Record(fields) => {
                let mut prev_key: Option<&crate::field_key::FieldKeyRef> = None;
                for f in fields.iter() {
                    if f.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: f.ty.0,
                        });
                    }
                    if let Some(prev) = prev_key {
                        if &f.key < prev {
                            return Err(MetadataValidationError::RecordFieldOrderInvalid { node: i as u32 });
                        } else if &f.key == prev {
                            return Err(MetadataValidationError::RecordDuplicateField {
                                node: i as u32,
                                field: f.key.to_string().into_boxed_str(),
                            });
                        }
                    }
                    prev_key = Some(&f.key);
                }
            }
            ScopedTypeNode::OpenRecord(open_rec) => {
                let mut prev_key: Option<&crate::field_key::FieldKeyRef> = None;
                for f in open_rec.fields.iter() {
                    if f.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: f.ty.0,
                        });
                    }
                    if let Some(prev) = prev_key {
                        if &f.key < prev {
                            return Err(MetadataValidationError::RecordFieldOrderInvalid { node: i as u32 });
                        } else if &f.key == prev {
                            return Err(MetadataValidationError::RecordDuplicateField {
                                node: i as u32,
                                field: f.key.to_string().into_boxed_str(),
                            });
                        }
                    }
                    prev_key = Some(&f.key);
                }
                match &open_rec.tail {
                    ScopedRecordTailRef::Bound { depth, index } => {
                        if *depth > limits.max_lambda_depth {
                            return Err(MetadataValidationError::LambdaScopeViolation { depth: *depth, index: *index });
                        }
                    }
                    ScopedRecordTailRef::FreeParameter(param_ref) => {
                        let tail_param = lookup_parameter(&param_map, &param_ref.owner, param_ref.index).ok_or_else(|| {
                            MetadataValidationError::RecordTailParameterMissing {
                                owner: format!("{:?}", param_ref.owner),
                                index: param_ref.index,
                            }
                        })?;
                        let tail_kind_entry = &bundle.kinds[tail_param.kind.0 as usize];
                        if !is_record_row_kind(&tail_kind_entry.node) {
                            return Err(MetadataValidationError::RecordTailKindMismatch {
                                actual_kind: tail_param.kind.0,
                            });
                        }
                    }
                    ScopedRecordTailRef::Anonymous(remainder) => {
                        validate_scoped_record_remainder(remainder, i as u32, bundle)?;
                    }
                }
            }
            ScopedTypeNode::RecordRow(row) => {
                if !is_record_row_kind(&bundle.kinds[entry.kind.0 as usize].node) {
                    return Err(MetadataValidationError::Malformed(format!(
                        "scoped RecordRow node {i} must have kind RecordRow"
                    )));
                }
                let mut previous_key: Option<&crate::field_key::FieldKeyRef> = None;
                for field in row.fields.iter() {
                    if field.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: field.ty.0,
                        });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[field.ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(format!(
                            "scoped RecordRow field '{}' at node {i} must have kind Type",
                            field.key
                        )));
                    }
                    if let Some(previous) = previous_key {
                        if &field.key < previous {
                            return Err(MetadataValidationError::RecordFieldOrderInvalid { node: i as u32 });
                        }
                        if &field.key == previous {
                            return Err(MetadataValidationError::RecordDuplicateField {
                                node: i as u32,
                                field: field.key.to_string().into_boxed_str(),
                            });
                        }
                    }
                    previous_key = Some(&field.key);
                }
                match &row.tail {
                    ScopedRecordRowTailRef::Closed => {}
                    ScopedRecordRowTailRef::Bound { depth, index } => {
                        if *depth > limits.max_lambda_depth {
                            return Err(MetadataValidationError::LambdaScopeViolation { depth: *depth, index: *index });
                        }
                    }
                    ScopedRecordRowTailRef::FreeParameter(parameter) => {
                        let record_parameter = lookup_parameter(&param_map, &parameter.owner, parameter.index).ok_or_else(|| {
                            MetadataValidationError::RecordTailParameterMissing {
                                owner: format!("{:?}", parameter.owner),
                                index: parameter.index,
                            }
                        })?;
                        if !is_record_row_kind(&bundle.kinds[record_parameter.kind.0 as usize].node) {
                            return Err(MetadataValidationError::RecordTailKindMismatch {
                                actual_kind: record_parameter.kind.0,
                            });
                        }
                    }
                    ScopedRecordRowTailRef::Projection(projection) => {
                        let Some(projected_type) = bundle.types.get(projection.0 as usize) else {
                            return Err(MetadataValidationError::InvalidTypeIndex {
                                index: projection.0,
                                total: bundle.types.len(),
                            });
                        };
                        if !is_record_row_kind(&bundle.kinds[projected_type.kind.0 as usize].node) {
                            return Err(MetadataValidationError::Malformed(format!(
                                "scoped RecordRow projection tail at node {i} must have kind RecordRow"
                            )));
                        }
                    }
                    ScopedRecordRowTailRef::Anonymous(remainder) => {
                        validate_scoped_record_remainder(remainder, i as u32, bundle)?;
                    }
                }
            }
            ScopedTypeNode::Callable(call) => {
                for p in call.parameters.iter() {
                    if p.rest_value.is_some() && (bundle.header.schema_version < 25 || !p.rest || p.exact_rest_mode().is_none()) {
                        return Err(MetadataValidationError::Malformed(
                            "structural rest value role requires schema 25 and an exact rest lane".into(),
                        ));
                    }
                    if (bundle.header.schema_version < 24 && p.rest_mode.is_some()) || (bundle.header.schema_version >= 24 && p.exact_rest_mode().is_none()) {
                        return Err(MetadataValidationError::Malformed(
                            "scoped callable rest mode does not match its schema or rest flag".into(),
                        ));
                    }
                    if p.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: p.ty.0,
                        });
                    }
                    if p.rest_value == Some(crate::declaration::RestValueKindRef::Unconstrained)
                        && !matches!(bundle.scoped_types.get(p.ty.0 as usize).map(|entry| &entry.form), Some(ScopedTypeNode::Free(ty)) if matches!(bundle.types.get(ty.0 as usize).map(|entry| &entry.form), Some(TypeNode::Any)))
                    {
                        return Err(MetadataValidationError::Malformed(
                            "unconstrained rest value role requires canonical Any".into(),
                        ));
                    }
                }
                if call.return_type.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: call.return_type.0,
                    });
                }
            }
            ScopedTypeNode::Lambda {
                parameter_kinds,
                parameter_modes: _,
                body,
            } => {
                for &pk in parameter_kinds.iter() {
                    if pk.0 as usize >= bundle.kinds.len() {
                        return Err(MetadataValidationError::InvalidKindIndex {
                            index: pk.0,
                            total: bundle.kinds.len(),
                        });
                    }
                }
                if body.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: body.0,
                    });
                }
            }
            ScopedTypeNode::TypePack(elements) => {
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed("Scoped TypePack node has wrong entry kind".to_string()));
                }
                for &el in elements.iter() {
                    if el.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: el.0 });
                    }
                    let el_kind = &bundle.kinds[bundle.scoped_types[el.0 as usize].kind.0 as usize].node;
                    if !matches!(el_kind, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("Scoped TypePack element must have kind Type".to_string()));
                    }
                }
            }
            ScopedTypeNode::OpenTypePack { fixed, remainder } => {
                if bundle.header.schema_version < 27 {
                    return Err(MetadataValidationError::Malformed(
                        "scoped open kinded lanes require metadata schema 27 or newer".to_string(),
                    ));
                }
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed("Scoped OpenTypePack node has wrong entry kind".to_string()));
                }
                if matches!(remainder, ScopedAnonymousTupleRemainderRef::None) {
                    return Err(MetadataValidationError::Malformed("noncanonical closed Scoped OpenTypePack".to_string()));
                }
                for &el in fixed.iter() {
                    if el.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: el.0 });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[el.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "Scoped OpenTypePack element must have kind Type".to_string(),
                        ));
                    }
                }
                if let ScopedAnonymousTupleRemainderRef::Typed(ty) = remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "Scoped OpenTypePack remainder must have kind Type".to_string(),
                        ));
                    }
                }
            }
            ScopedTypeNode::LabeledTypePack(elements) => {
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped LabeledTypePack node has wrong entry kind".to_string(),
                    ));
                }
                for el in elements.iter() {
                    if el.element.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: el.element.0,
                        });
                    }
                    let el_kind = &bundle.kinds[bundle.scoped_types[el.element.0 as usize].kind.0 as usize].node;
                    if !matches!(el_kind, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "Scoped LabeledTypePack element must have kind Type".to_string(),
                        ));
                    }
                }
            }
            ScopedTypeNode::OpenLabeledTypePack { fixed, remainder } => {
                if bundle.header.schema_version < 27 {
                    return Err(MetadataValidationError::Malformed(
                        "scoped open kinded lanes require metadata schema 27 or newer".to_string(),
                    ));
                }
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped OpenLabeledTypePack node has wrong entry kind".to_string(),
                    ));
                }
                if matches!(remainder, ScopedAnonymousTupleRemainderRef::None) {
                    return Err(MetadataValidationError::Malformed("noncanonical closed Scoped OpenLabeledTypePack".to_string()));
                }
                for el in fixed.iter() {
                    if el.element.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: el.element.0,
                        });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[el.element.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "Scoped OpenLabeledTypePack element must have kind Type".to_string(),
                        ));
                    }
                }
                if let ScopedAnonymousTupleRemainderRef::Typed(ty) = remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "Scoped OpenLabeledTypePack remainder must have kind Type".to_string(),
                        ));
                    }
                }
            }
            ScopedTypeNode::CompleteTypePack { positionals, labeled } => {
                if positionals.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: positionals.0,
                    });
                }
                if labeled.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: labeled.0,
                    });
                }
                if !is_pack_kind_for_lane(&bundle.kinds[entry.kind.0 as usize].node, PackLaneRef::Complete) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped CompleteTypePack node has wrong entry kind".to_string(),
                    ));
                }
                let pos_kind = &bundle.kinds[bundle.scoped_types[positionals.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(pos_kind, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped CompleteTypePack positionals must have kind TypePack".to_string(),
                    ));
                }
                let lab_kind = &bundle.kinds[bundle.scoped_types[labeled.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(lab_kind, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped CompleteTypePack labeled must have kind LabeledTypePack".to_string(),
                    ));
                }
            }
            ScopedTypeNode::TypePackConcat(segments) => {
                for &seg in segments.iter() {
                    if seg.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: seg.0,
                        });
                    }
                    let seg_kind = &bundle.kinds[bundle.scoped_types[seg.0 as usize].kind.0 as usize].node;
                    if !is_pack_kind_for_lane(seg_kind, PackLaneRef::Positional) {
                        return Err(MetadataValidationError::Malformed(
                            "Scoped TypePackConcat segment must have kind TypePack".to_string(),
                        ));
                    }
                }
            }
            ScopedTypeNode::LabeledTypePackConcat(segments) => {
                for &seg in segments.iter() {
                    if seg.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: seg.0,
                        });
                    }
                    let seg_kind = &bundle.kinds[bundle.scoped_types[seg.0 as usize].kind.0 as usize].node;
                    if !is_pack_kind_for_lane(seg_kind, PackLaneRef::Labeled) {
                        return Err(MetadataValidationError::Malformed(
                            "Scoped LabeledTypePackConcat segment must have kind LabeledTypePack".to_string(),
                        ));
                    }
                }
            }
            ScopedTypeNode::TupleFromPacks { positionals, labeled } => {
                if positionals.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: positionals.0,
                    });
                }
                if labeled.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: labeled.0,
                    });
                }
                let pos_kind = &bundle.kinds[bundle.scoped_types[positionals.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(pos_kind, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped TupleFromPacks positionals must have kind TypePack".to_string(),
                    ));
                }
                let lab_kind = &bundle.kinds[bundle.scoped_types[labeled.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(lab_kind, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped TupleFromPacks labeled must have kind LabeledTypePack".to_string(),
                    ));
                }
            }
            ScopedTypeNode::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                if positionals.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: positionals.0,
                    });
                }
                if labeled.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: labeled.0,
                    });
                }
                if return_type.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: return_type.0,
                    });
                }
                let pos_kind = &bundle.kinds[bundle.scoped_types[positionals.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(pos_kind, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped CallableFromPacks positionals must have kind TypePack".to_string(),
                    ));
                }
                let lab_kind = &bundle.kinds[bundle.scoped_types[labeled.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(lab_kind, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped CallableFromPacks labeled must have kind LabeledTypePack".to_string(),
                    ));
                }
                let ret_kind = &bundle.kinds[bundle.scoped_types[return_type.0 as usize].kind.0 as usize].node;
                if !matches!(ret_kind, KindNode::Type) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped CallableFromPacks return_type must have kind Type".to_string(),
                    ));
                }
            }
            ScopedTypeNode::PackProjection { subject, lane } => {
                if subject.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: subject.0,
                    });
                }
                let subj_kind = &bundle.kinds[bundle.scoped_types[subject.0 as usize].kind.0 as usize].node;
                let res_kind = &bundle.kinds[entry.kind.0 as usize].node;
                match lane {
                    crate::scoped_type::ScopedPackProjectionLaneRef::Positionals => {
                        if !is_pack_kind_for_lane(subj_kind, PackLaneRef::Complete) || !is_pack_kind_for_lane(res_kind, PackLaneRef::Positional) {
                            return Err(MetadataValidationError::Malformed(
                                "Invalid scoped PackProjection Positionals lane kinds".to_string(),
                            ));
                        }
                    }
                    crate::scoped_type::ScopedPackProjectionLaneRef::Labeled => {
                        if !is_pack_kind_for_lane(subj_kind, PackLaneRef::Complete) || !is_pack_kind_for_lane(res_kind, PackLaneRef::Labeled) {
                            return Err(MetadataValidationError::Malformed(
                                "Invalid scoped PackProjection Labeled lane kinds".to_string(),
                            ));
                        }
                    }
                    crate::scoped_type::ScopedPackProjectionLaneRef::Complete => {
                        if !is_pack_kind_for_lane(subj_kind, PackLaneRef::Complete) || !is_pack_kind_for_lane(res_kind, PackLaneRef::Complete) {
                            return Err(MetadataValidationError::Malformed(
                                "Invalid scoped PackProjection Complete lane kinds".to_string(),
                            ));
                        }
                    }
                }
            }
            ScopedTypeNode::OpenTuple(open_tuple) => {
                if open_tuple.positional_remainder == ScopedAnonymousTupleRemainderRef::None
                    && open_tuple.labeled_remainder == ScopedAnonymousTupleRemainderRef::None
                {
                    return Err(MetadataValidationError::Malformed(
                        "noncanonical closed scoped OpenTuple; rebuild metadata".into(),
                    ));
                }
                validate_tuple_elements(
                    i,
                    &bundle.kinds[entry.kind.0 as usize].node,
                    open_tuple.elements.iter().map(|el| (el.label.as_deref(), el.ty.0, el.presence)),
                    |child| matches!(bundle.kinds[bundle.scoped_types[child as usize].kind.0 as usize].node, KindNode::Type),
                    budget,
                )?;
                if let ScopedAnonymousTupleRemainderRef::Typed(ty) = open_tuple.positional_remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "scoped tuple positional remainder must have kind Type".to_string(),
                        ));
                    }
                    if let ScopedTypeNode::Free(free) = bundle.scoped_types[ty.0 as usize].form
                        && matches!(bundle.types[free.0 as usize].form, TypeNode::Never)
                    {
                        return Err(MetadataValidationError::Malformed(
                            "noncanonical bottom scoped Tuple tail; rebuild metadata".into(),
                        ));
                    }
                }
                if let ScopedAnonymousTupleRemainderRef::Typed(ty) = open_tuple.labeled_remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "scoped tuple labeled remainder must have kind Type".to_string(),
                        ));
                    }
                    if let ScopedTypeNode::Free(free) = bundle.scoped_types[ty.0 as usize].form
                        && matches!(bundle.types[free.0 as usize].form, TypeNode::Never)
                    {
                        return Err(MetadataValidationError::Malformed(
                            "noncanonical bottom scoped Tuple tail; rebuild metadata".into(),
                        ));
                    }
                }
            }
            ScopedTypeNode::AnonymousRecord(anon_rec) => {
                if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type) {
                    return Err(MetadataValidationError::Malformed(
                        "scoped AnonymousRecord node must have kind Type".to_string(),
                    ));
                }
                let mut prev_key: Option<&crate::field_key::FieldKeyRef> = None;
                for f in anon_rec.fields.iter() {
                    if f.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: f.ty.0,
                        });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[f.ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("scoped record field values must have kind Type".to_string()));
                    }
                    if let Some(prev) = prev_key {
                        if &f.key < prev {
                            return Err(MetadataValidationError::RecordFieldOrderInvalid { node: i as u32 });
                        } else if &f.key == prev {
                            return Err(MetadataValidationError::RecordDuplicateField {
                                node: i as u32,
                                field: f.key.to_string().into_boxed_str(),
                            });
                        }
                    }
                    prev_key = Some(&f.key);
                }
                validate_scoped_record_remainder(&anon_rec.remainder, i as u32, bundle)?;
            }
            ScopedTypeNode::Pack(pack) => {
                if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type) {
                    return Err(MetadataValidationError::Malformed("scoped Pack node must have kind Type".to_string()));
                }
                for el in pack.elements.iter() {
                    if el.ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: el.ty.0,
                        });
                    }
                    if el.presence == StructuralMemberPresenceRef::Optional {
                        return Err(MetadataValidationError::Malformed("scoped pack elements cannot be optional".to_string()));
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[el.ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed("scoped pack elements must have kind Type".to_string()));
                    }
                }
                if let ScopedAnonymousTupleRemainderRef::Typed(ty) = pack.positional_remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "scoped pack positional remainder must have kind Type".to_string(),
                        ));
                    }
                }
                if let ScopedAnonymousTupleRemainderRef::Typed(ty) = pack.labeled_remainder {
                    if ty.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation { index: i as u32, target: ty.0 });
                    }
                    if !matches!(bundle.kinds[bundle.scoped_types[ty.0 as usize].kind.0 as usize].node, KindNode::Type) {
                        return Err(MetadataValidationError::Malformed(
                            "scoped pack labeled remainder must have kind Type".to_string(),
                        ));
                    }
                }
            }
            ScopedTypeNode::PackFromPacks { positionals, labeled } => {
                if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type) {
                    return Err(MetadataValidationError::Malformed("scoped PackFromPacks node must have kind Type".to_string()));
                }
                if positionals.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: positionals.0,
                    });
                }
                if labeled.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: labeled.0,
                    });
                }
                let pos_kind = &bundle.kinds[bundle.scoped_types[positionals.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(pos_kind, PackLaneRef::Positional) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped PackFromPacks positionals must have kind TypePack".to_string(),
                    ));
                }
                let lab_kind = &bundle.kinds[bundle.scoped_types[labeled.0 as usize].kind.0 as usize].node;
                if !is_pack_kind_for_lane(lab_kind, PackLaneRef::Labeled) {
                    return Err(MetadataValidationError::Malformed(
                        "Scoped PackFromPacks labeled must have kind LabeledTypePack".to_string(),
                    ));
                }
            }
            ScopedTypeNode::ExactCase { enum_type, .. } => {
                if !matches!(bundle.kinds[entry.kind.0 as usize].node, KindNode::Type) {
                    return Err(MetadataValidationError::Malformed("scoped ExactCase node must have kind Type".to_string()));
                }
                if enum_type.0 as usize >= i {
                    return Err(MetadataValidationError::TopologicalOrderViolation {
                        index: i as u32,
                        target: enum_type.0,
                    });
                }
            }
        }
    }

    for entry in bundle.scoped_types.iter() {
        if let ScopedTypeNode::Free(t) = entry.form
            && entry.kind != bundle.types[t.0 as usize].kind
        {
            return Err(MetadataValidationError::Malformed("scoped Free kind differs from its global term".into()));
        }
    }
    validate_scoped_binder_contexts(bundle, limits, budget)?;

    // Parameter kind bounds and owner uniqueness were established by param_map.

    // Validate generic signatures & constraints
    for sig in bundle.generic_signatures.iter() {
        for c in sig.constraints.iter() {
            match c {
                crate::generic::GenericConstraintRef::Subtype { lower, upper } => {
                    if lower.0 as usize >= bundle.types.len() {
                        return Err(MetadataValidationError::InvalidTypeIndex {
                            index: lower.0,
                            total: bundle.types.len(),
                        });
                    }
                    if upper.0 as usize >= bundle.types.len() {
                        return Err(MetadataValidationError::InvalidTypeIndex {
                            index: upper.0,
                            total: bundle.types.len(),
                        });
                    }
                }
                crate::generic::GenericConstraintRef::Equivalent { left, right } => {
                    if left.0 as usize >= bundle.types.len() {
                        return Err(MetadataValidationError::InvalidTypeIndex {
                            index: left.0,
                            total: bundle.types.len(),
                        });
                    }
                    if right.0 as usize >= bundle.types.len() {
                        return Err(MetadataValidationError::InvalidTypeIndex {
                            index: right.0,
                            total: bundle.types.len(),
                        });
                    }
                }
                crate::generic::GenericConstraintRef::Conforms { subject, trait_application } => {
                    if subject.0 as usize >= bundle.types.len() {
                        return Err(MetadataValidationError::InvalidTypeIndex {
                            index: subject.0,
                            total: bundle.types.len(),
                        });
                    }
                    for argument in trait_application.arguments.iter() {
                        if argument.0 as usize >= bundle.types.len() {
                            return Err(MetadataValidationError::InvalidTypeIndex {
                                index: argument.0,
                                total: bundle.types.len(),
                            });
                        }
                    }
                    if trait_application.declaration.path.is_empty() {
                        return Err(MetadataValidationError::Malformed("conformance trait declaration path is empty".to_string()));
                    }
                }
            }
        }
    }

    // Validate declarations
    for decl in bundle.declarations.iter() {
        if decl.form.0 as usize >= bundle.types.len() {
            return Err(MetadataValidationError::InvalidTypeIndex {
                index: decl.form.0,
                total: bundle.types.len(),
            });
        }
        if decl.kind.0 as usize >= bundle.kinds.len() {
            return Err(MetadataValidationError::InvalidKindIndex {
                index: decl.kind.0,
                total: bundle.kinds.len(),
            });
        }
        if let Some(sig_id) = decl.generic_signature {
            if sig_id.0 as usize >= bundle.generic_signatures.len() {
                return Err(MetadataValidationError::InvalidSignatureIndex {
                    index: sig_id.0,
                    total: bundle.generic_signatures.len(),
                });
            }
        }
        if let Some(sup) = decl.superclass_template {
            if sup.0 as usize >= bundle.types.len() {
                return Err(MetadataValidationError::InvalidTypeIndex {
                    index: sup.0,
                    total: bundle.types.len(),
                });
            }
        }
    }

    // Validate callables
    for call in bundle.callables.iter() {
        for p in call.parameters.iter() {
            let validate_slot = |slot: &PublishedTypeSlot| -> Result<(), MetadataValidationError> {
                if let PublishedTypeSlot::Known { form, .. } = slot
                    && form.0 as usize >= bundle.types.len()
                {
                    return Err(MetadataValidationError::InvalidTypeIndex {
                        index: form.0,
                        total: bundle.types.len(),
                    });
                }
                Ok(())
            };
            validate_slot(&p.ty)?;

            if let Some(role) = p.role.as_ref() {
                match role {
                    CallableParameterRoleRef::Rest { mode, contract } => {
                        if *mode == RestModeRef::None || *mode != p.rest {
                            return Err(MetadataValidationError::Malformed(format!(
                                "callable parameter {} has inconsistent rest role/mode",
                                p.index
                            )));
                        }
                        match contract {
                            RestContractRef::Unconstrained | RestContractRef::Invalid => {}
                            RestContractRef::Element(slot) => validate_slot(slot)?,
                            RestContractRef::Lane(form) => {
                                if form.0 as usize >= bundle.types.len() {
                                    return Err(MetadataValidationError::InvalidTypeIndex {
                                        index: form.0,
                                        total: bundle.types.len(),
                                    });
                                }
                            }
                        }
                    }
                    CallableParameterRoleRef::Positional | CallableParameterRoleRef::Labeled | CallableParameterRoleRef::Assigned => {
                        if p.rest != RestModeRef::None {
                            return Err(MetadataValidationError::Malformed(format!(
                                "callable parameter {} carries a fixed role with a rest mode",
                                p.index
                            )));
                        }
                    }
                }
            }
        }
        if let PublishedTypeSlot::Known { form, .. } = call.return_type
            && form.0 as usize >= bundle.types.len()
        {
            return Err(MetadataValidationError::InvalidTypeIndex {
                index: form.0,
                total: bundle.types.len(),
            });
        }
        if let Some(PublishedTypeSlot::Known { form, .. }) = call.declared_return_type.as_ref()
            && form.0 as usize >= bundle.types.len()
        {
            return Err(MetadataValidationError::InvalidTypeIndex {
                index: form.0,
                total: bundle.types.len(),
            });
        }
    }

    validate_static_values(bundle)?;
    validate_static_constants(bundle)?;
    validate_static_definitions(bundle)?;

    Ok(())
}

/// For each value node, one past the highest type index it references, directly or through
/// its children (`0` when it references no type). A Range-containing value uses
/// the reserved maximum marker: it is representable as metadata, but is not
/// admitted as an exact type or generic value argument. Malformed child
/// indices contribute nothing: `validate_static_values` rejects them.
fn compute_value_type_bounds(bundle: &SemanticMetadataBundle, budget: &mut crate::allocation::AllocationBudget) -> Result<Vec<u32>, MetadataValidationError> {
    use crate::static_value::StaticValueNode;
    let mut bounds = budget.vector::<u32>(bundle.static_values.len())?;
    for (i, entry) in bundle.static_values.iter().enumerate() {
        let child = |id: &crate::static_value::StaticValueNodeId, bounds: &[u32]| if (id.0 as usize) < i { bounds[id.0 as usize] } else { 0 };
        let own = |ty: &crate::type_node::TypeNodeId| ty.0.saturating_add(1);
        let bound = match &entry.node {
            StaticValueNode::Type(ty) | StaticValueNode::StaticTerm(ty) => own(ty),
            StaticValueNode::Range(_) => u32::MAX,
            StaticValueNode::Tuple(elements) => elements.iter().map(|id| child(id, &bounds)).max().unwrap_or(0),
            StaticValueNode::Sequence { result_type, elements, .. } => elements.iter().map(|id| child(id, &bounds)).fold(own(result_type), u32::max),
            StaticValueNode::Record(fields) => fields.iter().map(|(_, id)| child(id, &bounds)).max().unwrap_or(0),
            StaticValueNode::Pack { positionals, labeled } | StaticValueNode::LabeledTuple { positionals, labeled } => positionals
                .iter()
                .chain(labeled.iter().map(|(_, id)| id))
                .map(|id| child(id, &bounds))
                .max()
                .unwrap_or(0),
            StaticValueNode::Data { result_type, components, .. } => components.iter().map(|(_, id)| child(id, &bounds)).fold(own(result_type), u32::max),
            StaticValueNode::Variant { result_type, fields, .. } => fields.iter().map(|(_, id)| child(id, &bounds)).fold(own(result_type), u32::max),
            _ => 0,
        };
        bounds.push(bound);
    }
    Ok(bounds)
}

/// A value argument of type node `type_index` must name a value whose type references all precede
/// `type_index`, so the type graph and the value graph stay jointly acyclic.
fn validate_value_argument(
    bundle: &SemanticMetadataBundle,
    value: crate::static_value::StaticValueNodeId,
    type_index: u32,
    value_type_bounds: &[u32],
) -> Result<(), MetadataValidationError> {
    if bundle.header.schema_version < 16 {
        return Err(MetadataValidationError::Malformed(
            "value static arguments require metadata schema 16 or newer".to_string(),
        ));
    }
    let Some(&bound) = value_type_bounds.get(value.0 as usize) else {
        return Err(MetadataValidationError::Malformed(format!(
            "type node {type_index} value argument {} out of bounds",
            value.0
        )));
    };
    if bound == u32::MAX {
        return Err(MetadataValidationError::Malformed(
            "static Range values are not admitted as exact types or generic value arguments".to_string(),
        ));
    }
    if bound > type_index {
        return Err(MetadataValidationError::TopologicalOrderViolation {
            index: type_index,
            target: bound - 1,
        });
    }
    Ok(())
}

fn validate_static_values(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    for (i, entry) in bundle.static_values.iter().enumerate() {
        let node = &entry.node;
        match node {
            crate::static_value::StaticValueNode::Tuple(elements) => {
                for elem in elements.iter() {
                    if elem.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: elem.0,
                        });
                    }
                }
            }
            crate::static_value::StaticValueNode::Sequence { result_type, elements, .. } => {
                if result_type.0 as usize >= bundle.types.len() {
                    return Err(MetadataValidationError::InvalidTypeIndex {
                        index: result_type.0,
                        total: bundle.types.len(),
                    });
                }
                for elem in elements.iter() {
                    if elem.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: elem.0,
                        });
                    }
                }
            }
            crate::static_value::StaticValueNode::Record(fields) => {
                for (_, val) in fields.iter() {
                    if val.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: val.0,
                        });
                    }
                }
            }
            crate::static_value::StaticValueNode::Pack { positionals, labeled }
            | crate::static_value::StaticValueNode::LabeledTuple { positionals, labeled } => {
                for pos in positionals.iter() {
                    if pos.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: pos.0,
                        });
                    }
                }
                for (_, val) in labeled.iter() {
                    if val.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: val.0,
                        });
                    }
                }
            }
            crate::static_value::StaticValueNode::Data { result_type, components, .. } => {
                if result_type.0 as usize >= bundle.types.len() {
                    return Err(MetadataValidationError::InvalidTypeIndex {
                        index: result_type.0,
                        total: bundle.types.len(),
                    });
                }
                for (_, val) in components.iter() {
                    if val.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: val.0,
                        });
                    }
                }
            }
            crate::static_value::StaticValueNode::Variant { result_type, fields, .. } => {
                if result_type.0 as usize >= bundle.types.len() {
                    return Err(MetadataValidationError::InvalidTypeIndex {
                        index: result_type.0,
                        total: bundle.types.len(),
                    });
                }
                for (_, val) in fields.iter() {
                    if val.0 as usize >= i {
                        return Err(MetadataValidationError::TopologicalOrderViolation {
                            index: i as u32,
                            target: val.0,
                        });
                    }
                }
            }
            crate::static_value::StaticValueNode::Type(ty) | crate::static_value::StaticValueNode::StaticTerm(ty) if ty.0 as usize >= bundle.types.len() => {
                return Err(MetadataValidationError::InvalidTypeIndex {
                    index: ty.0,
                    total: bundle.types.len(),
                });
            }
            _ => {}
        }

        let computed = crate::static_value::compute_static_value_fingerprint(
            node,
            |child| bundle.static_values[child.0 as usize].structural_fingerprint,
            |t| bundle.types[t.0 as usize].structural_fingerprint,
        );
        if computed != entry.structural_fingerprint {
            return Err(MetadataValidationError::Malformed(format!(
                "static value node {i} structural fingerprint mismatch"
            )));
        }
    }
    Ok(())
}

fn validate_static_constants(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    for (i, constant) in bundle.static_constants.iter().enumerate() {
        if constant.value.0 as usize >= bundle.static_values.len() {
            return Err(MetadataValidationError::Malformed(format!(
                "static constant {i} value index {} out of bounds",
                constant.value.0
            )));
        }
        let value_fp = bundle.static_values[constant.value.0 as usize].structural_fingerprint;
        if constant.value_fingerprint != value_fp {
            return Err(MetadataValidationError::Malformed(format!("static constant {i} value fingerprint mismatch")));
        }
        match constant.domain {
            crate::static_value::StaticValueDomainRef::Kind(k) => {
                if k.0 as usize >= bundle.kinds.len() {
                    return Err(MetadataValidationError::Malformed(format!(
                        "static constant {i} kind domain index {} out of bounds",
                        k.0
                    )));
                }
            }
            crate::static_value::StaticValueDomainRef::ValueType(t) => {
                if t.0 as usize >= bundle.types.len() {
                    return Err(MetadataValidationError::InvalidTypeIndex {
                        index: t.0,
                        total: bundle.types.len(),
                    });
                }
            }
        }
    }
    Ok(())
}

fn validate_static_definitions(bundle: &SemanticMetadataBundle) -> Result<(), MetadataValidationError> {
    for (i, def) in bundle.static_definitions.iter().enumerate() {
        for (p_idx, param) in def.parameters.iter().enumerate() {
            if param.index != p_idx as u32 {
                return Err(MetadataValidationError::Malformed(format!(
                    "static definition {i} parameter {p_idx} index mismatch"
                )));
            }
            match param.domain {
                crate::static_value::StaticValueDomainRef::Kind(k) => {
                    if k.0 as usize >= bundle.kinds.len() {
                        return Err(MetadataValidationError::Malformed(format!(
                            "static definition {i} parameter {p_idx} kind domain index {} out of bounds",
                            k.0
                        )));
                    }
                }
                crate::static_value::StaticValueDomainRef::ValueType(t) => {
                    if t.0 as usize >= bundle.types.len() {
                        return Err(MetadataValidationError::InvalidTypeIndex {
                            index: t.0,
                            total: bundle.types.len(),
                        });
                    }
                }
            }
        }
        match def.result_domain {
            crate::static_value::StaticValueDomainRef::Kind(k) => {
                if k.0 as usize >= bundle.kinds.len() {
                    return Err(MetadataValidationError::Malformed(format!(
                        "static definition {i} result kind domain index {} out of bounds",
                        k.0
                    )));
                }
            }
            crate::static_value::StaticValueDomainRef::ValueType(t) => {
                if t.0 as usize >= bundle.types.len() {
                    return Err(MetadataValidationError::InvalidTypeIndex {
                        index: t.0,
                        total: bundle.types.len(),
                    });
                }
            }
        }
    }
    Ok(())
}

fn validate_static_type_application(
    bundle: &SemanticMetadataBundle,
    declaration: &crate::identity::StableDeclarationRef,
    actual_argument_kinds: &[KindNodeId],
    result_kind: KindNodeId,
) -> Result<(), MetadataValidationError> {
    let is_type_kind = |kind: KindNodeId| matches!(bundle.kinds.get(kind.0 as usize).map(|entry| &entry.node), Some(KindNode::Type));
    if !is_type_kind(result_kind) {
        return Err(MetadataValidationError::Malformed("static type application must have kind Type".to_string()));
    }
    let definition = bundle
        .static_definitions
        .iter()
        .find(|definition| &definition.id == declaration)
        .ok_or_else(|| MetadataValidationError::Malformed("static type application references an unpublished definition".to_string()))?;
    let returns_type = match &definition.result_domain {
        crate::static_value::StaticValueDomainRef::Kind(kind) => is_type_kind(*kind),
        crate::static_value::StaticValueDomainRef::ValueType(_) => false,
    };
    if !returns_type {
        return Err(MetadataValidationError::Malformed(
            "static type application references a definition that does not return Type".to_string(),
        ));
    }
    if definition.parameters.len() != actual_argument_kinds.len() {
        return Err(MetadataValidationError::Malformed(
            "static type application argument count does not match its definition".to_string(),
        ));
    }
    for (parameter, &actual_kind) in definition.parameters.iter().zip(actual_argument_kinds) {
        let expected_is_type = matches!(
            &parameter.domain,
            crate::static_value::StaticValueDomainRef::Kind(kind) if is_type_kind(*kind)
        );
        if parameter.mode != GenericParameterModeRef::Single || !expected_is_type {
            return Err(MetadataValidationError::Malformed(
                "static type application requires fixed Type parameters".to_string(),
            ));
        }
        if !is_type_kind(actual_kind) {
            return Err(MetadataValidationError::Malformed(
                "static type application argument must have kind Type".to_string(),
            ));
        }
    }
    Ok(())
}

/// Computes the exact scratch memory required by validation indexes:
/// `param_map` and `static_domain_catalog`.
pub fn compute_validator_scratch_bytes(param_count: usize, static_domain_count: usize) -> usize {
    std::mem::size_of::<((&crate::generic::StableTypeParameterOwnerRef, u32), &crate::generic::TypeParameterRecord)>()
        .saturating_mul(param_count)
        .saturating_add(
            std::mem::size_of::<(BorrowedStaticDomainDecl<'_>, &crate::declaration::StaticDomainDeclarationRecord)>().saturating_mul(static_domain_count),
        )
}
