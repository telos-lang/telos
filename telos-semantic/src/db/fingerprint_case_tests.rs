use super::*;
use crate::match_semantics::{BranchProofEnvironment, PatternResolution, ResolvedVariantCandidate, ResolvedVariantPattern, VariantSelectorConstraint};
use crate::types::proof::{FrozenPatternResolution, ProofScopeOrdinal};
use crate::types::rigid::LocalType;

fn declaration(name: &str) -> DeclarationId {
    DeclarationId::new(ModuleId::universe_root(), name.into())
}

fn case(store: &mut TypeStore, pad: bool, delta: bool) -> FrozenPatternResolution {
    if pad {
        store.nominal_type(declaration("Unrelated"));
    }
    let ty = store.nominal_type(declaration(if delta { "String" } else { "Int" }));
    let variant = crate::identity::VariantId::new(declaration("Choice"), telos_common::selector::Selector::getter("some").unwrap());
    PatternResolution::Variant(ResolvedVariantPattern {
        owner: Some(variant.owner.clone()),
        family: None,
        owner_candidates: Box::new([]),
        selector: VariantSelectorConstraint::WholeFamily,
        blocked: None,
        candidates: Box::new([ResolvedVariantCandidate {
            variant: variant.clone(),
            exact_case: store.unit(),
            fields: Box::new([]),
            proof: BranchProofEnvironment::default(),
            case_instantiation: Some(crate::types::CaseInstantiation {
                variant,
                scope: ProofScopeOrdinal(0),
                local_rigids: Default::default(),
                payload_types: Box::new([LocalType::Canonical(ty)]),
                result_type: LocalType::Canonical(ty),
                constraints: Box::new([]),
            }),
        }]),
    })
}

#[test]
fn case_instantiation_hash_uses_semantic_payload_and_selected_case() {
    let mut a = TypeStore::new();
    let mut b = TypeStore::new();
    let left = case(&mut a, false, false);
    let right = case(&mut b, true, false);
    let digest = |pattern: &FrozenPatternResolution, store: &TypeStore| {
        let mut hasher = StableHasher::new();
        hash_pattern_resolution(pattern, &PortableIdentity::new(store), &mut hasher);
        hasher.finish()
    };
    assert_eq!(digest(&left, &a), digest(&right, &b));
    let changed = case(&mut b, false, true);
    assert_ne!(digest(&left, &a), digest(&changed, &b));
    let mut selected = left.clone();
    let PatternResolution::Variant(pattern) = &mut selected else { unreachable!() };
    pattern.candidates[0].case_instantiation.as_mut().unwrap().variant.selector = telos_common::selector::Selector::getter("other").unwrap();
    assert_ne!(digest(&left, &a), digest(&selected, &a));
}

fn case_trait_dispatch_fixture(parameter: crate::types::id::TypeParameterId) -> crate::checker::analysis::CaseTraitDispatch {
    use crate::checker::analysis::CaseTraitOperator;
    use crate::identity::{BodyId, DispatchSide, ExpressionId, LocalExpressionId, VariantId};
    use crate::traits::TraitRequirementId;
    use telos_common::selector::Selector;

    let body = BodyId(19);
    crate::checker::analysis::CaseTraitDispatch {
        operator: CaseTraitOperator::GreaterThan,
        match_expression: ExpressionId::new(body, LocalExpressionId(3)),
        arm_index: 2,
        variant: VariantId::new(declaration("Choice"), Selector::getter("greater").unwrap()),
        constructor_parameter: parameter,
        trait_declaration: declaration("OrdLike"),
        requirement: TraitRequirementId {
            owner: declaration("OrdLike"),
            selector: Selector::getter("compare").unwrap(),
            side: DispatchSide::Instance,
        },
        slot: 1,
        left_expression: ExpressionId::new(body, LocalExpressionId(7)),
        right_expression: ExpressionId::new(body, LocalExpressionId(8)),
    }
}

fn case_trait_dispatch_digest(
    expression_id: crate::identity::ExpressionId,
    dispatch: crate::checker::analysis::CaseTraitDispatch,
    store: &TypeStore,
    range: telos_common::range::SourceRange,
) -> u64 {
    use crate::checker::analysis::ExpressionAnalysis;
    use crate::types::evidence::{TypeKnowledge, UnknownReason};
    use telos_common::range::SourceRange;

    let mut expression = ExpressionAnalysis::ready(expression_id, range, TypeKnowledge::Unknown(UnknownReason::SyntaxError));
    expression.case_trait_dispatch = Some(Box::new(dispatch));
    let mut hasher = StableHasher::new();
    hash_expression_analysis(
        &expression_id,
        &expression,
        &[],
        &PortableIdentity::new(store),
        BodyCoordinateFingerprint::CallableRelative(SourceRange::new(range.start, range.end + 80)),
        &mut hasher,
    );
    hasher.finish()
}

#[test]
fn case_trait_dispatch_changes_expression_analysis_fingerprint_for_every_field() {
    use crate::identity::{BodyId, LocalExpressionId};
    use crate::types::id::KindId;
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_common::range::SourceRange;
    use telos_common::selector::Selector;

    let mut store = TypeStore::new();
    let parameter_owner = declaration("Choice");
    let parameter = store.intern_type_parameter(TypeParameterData::new(
        TypeParameterOwner::Declaration(parameter_owner.clone()),
        0,
        "T",
        KindId::TYPE,
    ));
    let other_parameter = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(parameter_owner), 1, "U", KindId::TYPE));
    let expression_id = crate::identity::ExpressionId::new(BodyId(19), LocalExpressionId(11));
    let base = case_trait_dispatch_fixture(parameter);
    let digest = |dispatch| case_trait_dispatch_digest(expression_id, dispatch, &store, SourceRange::new(100, 120));
    let baseline = digest(base.clone());

    let mut changed = base.clone();
    changed.operator = crate::checker::analysis::CaseTraitOperator::LessThan;
    assert_ne!(baseline, digest(changed), "operator kind must be fingerprinted");

    let mut changed = base.clone();
    changed.operator = crate::checker::analysis::CaseTraitOperator::Equal;
    assert_ne!(baseline, digest(changed), "the case-local equality operator tag must be fingerprinted");

    let mut changed = base.clone();
    changed.match_expression.local = LocalExpressionId(4);
    assert_ne!(baseline, digest(changed), "match expression coordinate must be fingerprinted");

    let mut changed = base.clone();
    changed.arm_index += 1;
    assert_ne!(baseline, digest(changed), "arm index must be fingerprinted");

    let mut changed = base.clone();
    changed.variant.selector = Selector::getter("less").unwrap();
    assert_ne!(baseline, digest(changed), "variant identity must be fingerprinted");

    let mut changed = base.clone();
    changed.constructor_parameter = other_parameter;
    assert_ne!(baseline, digest(changed), "constructor parameter identity must be fingerprinted");

    let mut changed = base.clone();
    changed.trait_declaration = declaration("OtherTrait");
    assert_ne!(baseline, digest(changed), "trait declaration identity must be fingerprinted");

    let mut changed = base.clone();
    changed.requirement.selector = Selector::getter("compareTo").unwrap();
    assert_ne!(baseline, digest(changed), "requirement identity must be fingerprinted");

    let mut changed = base.clone();
    changed.slot += 1;
    assert_ne!(baseline, digest(changed), "generic evidence slot must be fingerprinted");

    let mut changed = base.clone();
    changed.left_expression.local = LocalExpressionId(9);
    assert_ne!(baseline, digest(changed), "left expression coordinate must be fingerprinted");

    let mut changed = base.clone();
    changed.right_expression.local = LocalExpressionId(10);
    assert_ne!(baseline, digest(changed), "right expression coordinate must be fingerprinted");

    let moved_source = case_trait_dispatch_digest(expression_id, base, &store, SourceRange::new(500, 520));
    assert_eq!(baseline, moved_source, "source ranges must not replace callable-local expression coordinates");
}

#[test]
fn case_trait_dispatch_constructor_parameter_hash_is_portable_across_type_store_slots() {
    use crate::identity::{BodyId, LocalExpressionId};
    use crate::types::id::KindId;
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_common::range::SourceRange;

    let make = |pad: bool| {
        let mut store = TypeStore::new();
        if pad {
            store.intern_type_parameter(TypeParameterData::new(
                TypeParameterOwner::Declaration(declaration("AllocationDecoy")),
                0,
                "X",
                KindId::TYPE,
            ));
        }
        let parameter = store.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(declaration("Choice")),
            0,
            "T",
            KindId::TYPE,
        ));
        let expression_id = crate::identity::ExpressionId::new(BodyId(19), LocalExpressionId(11));
        let dispatch = case_trait_dispatch_fixture(parameter);
        let raw_parameter = parameter;
        let fingerprint = case_trait_dispatch_digest(expression_id, dispatch, &store, SourceRange::new(100, 120));
        (raw_parameter, fingerprint)
    };

    let (left_parameter, left) = make(false);
    let (right_parameter, right) = make(true);
    assert_ne!(left_parameter, right_parameter, "fixture must shift the raw type-parameter slot");
    assert_eq!(left, right, "portable constructor parameter identity must ignore its arena slot");
}

/// One operational program over `Int`: a constant, a type form, and a typed
/// sequence. `pad` shifts every `TypeId` and `StaticValueRef` slot;
/// `value` and `ty_name` are the semantic knobs a negative control turns.
fn operational_program(
    types: &mut TypeStore,
    values: &mut crate::static_value::StaticValueStore,
    pad: bool,
    value: i64,
    ty_name: &str,
) -> crate::static_definition::CanonicalStaticProgram {
    use crate::static_definition::{CanonicalStaticProgram, OperationalNode as N, StaticBodyId};
    if pad {
        types.nominal_type(declaration("Unrelated"));
        values.intern_string("unrelated");
        values.intern_int(99);
    }
    let ty = types.nominal_type(declaration(ty_name));
    let constant = values.intern_int(value);
    CanonicalStaticProgram {
        owner: StaticBodyId(declaration("answer")),
        parameter_count: 0,
        local_count: 0,
        root: N::Sequence {
            result_type: ty,
            elements: vec![N::Constant(constant), N::TypeForm(ty)],
        },
        applications: Arc::new([]),
        patterns: Arc::new([]),
        local_proof_graph: Arc::default(),
        kinded_parameters: Arc::new([]),
        static_constant_reads: Arc::new([]),
        dependencies: Arc::new([]),
        result: crate::static_domain::StaticValueDomain::ValueType(ty),
        input_fingerprint: InputFingerprint::new(0),
        module_binding_fingerprint: None,
    }
}

fn operational_digest(pad: bool, value: i64, ty_name: &str) -> u64 {
    let mut types = TypeStore::new();
    let mut values = crate::static_value::StaticValueStore::new();
    let program = operational_program(&mut types, &mut values, pad, value, ty_name);
    let mut hasher = StableHasher::new();
    hash_canonical_static_program(&program, &types, &values, &Default::default(), &mut hasher).expect("program fingerprints");
    hasher.finish()
}

/// Ledger L2: the operational program hash must not see arena or store slots.
#[test]
fn canonical_static_program_hash_survives_type_and_value_allocation_shift() {
    let raw = |pad| {
        let (mut types, mut values) = (TypeStore::new(), crate::static_value::StaticValueStore::new());
        format!("{:?}", operational_program(&mut types, &mut values, pad, 1, "Int").root)
    };
    assert_ne!(raw(false), raw(true), "fixture must move the raw type and value slots");
    assert_eq!(operational_digest(false, 1, "Int"), operational_digest(true, 1, "Int"));
    assert_ne!(
        operational_digest(true, 1, "Int"),
        operational_digest(true, 2, "Int"),
        "a changed constant must change the hash"
    );
    assert_ne!(
        operational_digest(true, 1, "Int"),
        operational_digest(true, 1, "String"),
        "a changed type must change the hash"
    );
}

fn record_key_checked(value: bool, at: usize) -> Arc<crate::static_constant::CheckedStaticExpression> {
    Arc::new(crate::static_constant::CheckedStaticExpression {
        root: telos_ast::ast::Expr::Boolean {
            value,
            range: telos_common::range::SourceRange::new(at, at + 4),
        },
        expressions: Default::default(),
        bindings: Default::default(),
        static_operations: Default::default(),
        static_applications: Arc::from([]),
        static_constructions: Default::default(),
        associated_resolutions: Default::default(),
        callable_reference_resolutions: Default::default(),
        family_applications: Default::default(),
        sequence_literals: Default::default(),
        tuple_constructions: Default::default(),
        type_tests: Default::default(),
        match_resolutions: Default::default(),
        pattern_site_resolutions: Default::default(),
        match_test_resolutions: Default::default(),
        local_proof_graph: Default::default(),
        proof_predicates: Default::default(),
        local_slots: Default::default(),
        static_constant_bindings: Default::default(),
        static_constant_reads: Arc::from([]),
        dependencies: Arc::from([]),
        result_type: None,
        diagnostics: Arc::from([]),
    })
}

fn projection_digest(value: bool, at: usize, key: &str) -> InputFingerprint {
    use crate::static_key::{ProjectedRecordKeySet, StaticKeyProjection};
    let syntax = telos_ast::ast::RecordKeySyntax::Computed {
        expr: Box::new(telos_ast::ast::Expr::Boolean {
            value,
            range: telos_common::range::SourceRange::new(at, at + 4),
        }),
        range: telos_common::range::SourceRange::new(at, at + 6),
    };
    let mut set = ProjectedRecordKeySet::new(crate::db::key::QueryKey::DeclarationShell(declaration("Owner")));
    set.insert(
        &syntax,
        0,
        record_key_checked(value, at),
        StaticKeyProjection::Concrete(crate::field_key::FieldKey::symbol(key)),
    )
    .expect("computed key inserts");
    signature_projection_input_fingerprint(InputFingerprint::new(7), Some(&set), &TypeStore::new())
}

/// Ledger L4: computed record-key facts hash structure, not `Debug` text, so
/// moving the key in the source leaves the signature input unchanged.
#[test]
fn signature_projection_input_ignores_source_movement_but_tracks_key_semantics() {
    assert_ne!(
        format!("{:?}", record_key_checked(true, 10).root),
        format!("{:?}", record_key_checked(true, 200).root),
        "fixture must move the raw source range"
    );
    assert_eq!(projection_digest(true, 10, "a"), projection_digest(true, 200, "a"));
    assert_ne!(
        projection_digest(true, 10, "a"),
        projection_digest(false, 10, "a"),
        "a changed key expression must change the input"
    );
    assert_ne!(
        projection_digest(true, 10, "a"),
        projection_digest(true, 10, "b"),
        "a changed projected key must change the input"
    );
}

fn guided_diagnostic(store: &mut TypeStore, pad: bool, cause: u32, message: &str, ty_name: &str) -> SemanticDiagnostic {
    if pad {
        store.nominal_type(declaration("Unrelated"));
    }
    let ty = store.nominal_type(declaration(ty_name));
    let mut diagnostic = SemanticDiagnostic::error_in(
        ModuleId::universe_root(),
        crate::diagnostic::DiagnosticCode::AnalysisInternalFailure,
        message,
        telos_common::range::SourceRange::new(3, 9),
    );
    diagnostic.root_cause = Some(crate::identity::DiagnosticCauseId(cause));
    diagnostic
        .guidance
        .push(crate::diagnostic::DiagnosticGuidance::SupplyAssignableValue { expected: ty });
    diagnostic
}

fn diagnostic_digest(pad: bool, cause: u32, message: &str, ty_name: &str) -> u64 {
    let mut store = TypeStore::new();
    let diagnostic = guided_diagnostic(&mut store, pad, cause, message, ty_name);
    let mut hasher = StableHasher::new();
    hash_portable_diagnostic(&diagnostic, &PortableIdentity::new(&store), &mut hasher);
    hasher.finish()
}

/// Trait-surface inputs and static-constant products used to hash diagnostic
/// `Debug` text, which prints the snapshot-local cause id and raw guidance
/// `TypeId`s.
#[test]
fn portable_diagnostic_hash_ignores_cause_ids_and_type_slots() {
    let raw = |pad, cause| format!("{:?}", guided_diagnostic(&mut TypeStore::new(), pad, cause, "m", "Int"));
    assert_ne!(raw(false, 1), raw(true, 2), "fixture must move the raw cause id and type slot");
    assert_eq!(diagnostic_digest(false, 1, "m", "Int"), diagnostic_digest(true, 2, "m", "Int"));
    assert_ne!(
        diagnostic_digest(true, 2, "m", "Int"),
        diagnostic_digest(true, 2, "other", "Int"),
        "a changed message must change the hash"
    );
    assert_ne!(
        diagnostic_digest(true, 2, "m", "Int"),
        diagnostic_digest(true, 2, "m", "String"),
        "a changed guidance type must change the hash"
    );
}

#[test]
fn canonical_static_program_pattern_and_proof_graph_mutate_fingerprint() {
    use crate::identity::BindingId;
    use crate::match_semantics::PatternResolution;
    use crate::static_definition::CanonicalStaticPattern;
    use crate::types::id::KindId;
    use crate::types::proof::{CallableProofGraph, CallableProofScope, CallableRigid, ProofScopeOrdinal};
    use crate::types::rigid::RigidOrigin;

    let digest = |program: &crate::static_definition::CanonicalStaticProgram, types: &TypeStore, values: &crate::static_value::StaticValueStore| {
        let mut hasher = StableHasher::new();
        hash_canonical_static_program(program, types, values, &Default::default(), &mut hasher).expect("program fingerprints");
        hasher.finish()
    };

    let mut types = TypeStore::new();
    let mut values = crate::static_value::StaticValueStore::new();
    let base = operational_program(&mut types, &mut values, false, 7, "Int");
    let base_digest = digest(&base, &types, &values);

    let mut with_pattern = base.clone();
    with_pattern.patterns = Arc::from([CanonicalStaticPattern {
        pattern: PatternResolution::Wildcard,
        arm_index: 0,
        bindings: Box::new([]),
    }]);
    let pattern_digest = digest(&with_pattern, &types, &values);
    assert_ne!(base_digest, pattern_digest, "adding a pattern row must change the fingerprint");

    let mut with_slot = base.clone();
    with_slot.patterns = Arc::from([CanonicalStaticPattern {
        pattern: PatternResolution::Binding {
            binding: BindingId(0),
            name: "x".into(),
            knowledge: crate::types::TypeKnowledge::Unknown(crate::types::UnknownReason::UncheckedExpression),
        },
        arm_index: 0,
        bindings: Box::new([(BindingId(0), 1)]),
    }]);
    assert_ne!(
        pattern_digest,
        digest(&with_slot, &types, &values),
        "changing pattern binding/slot must change the fingerprint"
    );

    let mut with_proof = base;
    with_proof.local_proof_graph = Arc::new(CallableProofGraph {
        scopes: vec![CallableProofScope { parent: None }],
        rigids: vec![CallableRigid {
            scope: ProofScopeOrdinal(0),
            kind: KindId::TYPE,
            origin: RigidOrigin::Synthetic,
        }],
    });
    assert_ne!(
        base_digest,
        digest(&with_proof, &types, &values),
        "changing local_proof_graph must change the fingerprint"
    );
}
