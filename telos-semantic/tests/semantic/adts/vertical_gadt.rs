use super::support::*;
use telos_common::selector::Selector;
use telos_semantic::enum_semantics::VariantShape;
use telos_semantic::identity::{DeclarationId, DispatchSide, ModuleId, VariantId};
use telos_semantic::reflection::{EnumReflection, ExactCaseTypeReflection, VariantReflection};
use telos_semantic::tooling::GeneratedMatchPlan;

#[test]
fn test_vertical_gadt_architecture_proof() {
    let source = r#"
data Expr<T> {
    Int(_ value: Int) -> Expr<Int>
    Bool(_ value: Bool) -> Expr<Bool>
}

class Evaluator {
    eval_int(_ expr: Expr<Int>) -> Int {
        match expr {
            Expr::Int(value) => value
        }
    }
}
"#;
    let case = analyze_adt(source);
    case.assert_no_diagnostics();

    // 1. Declarations & EnumInfo
    let expr_decl = DeclarationId::new(ModuleId::universe_root(), "Expr".into());
    let enum_info = case.analysis.snapshot.enum_semantics.enum_info(&expr_decl).expect("Expr enum info");
    assert_eq!(enum_info.variants.len(), 2);
    assert_eq!(enum_info.variant_families.len(), 2);

    // 2. Variants and GADT result types
    let int_sel = Selector::method("Int", vec![telos_common::selector::SelectorSlot::Positional]).unwrap();
    let int_id = VariantId::new(expr_decl.clone(), int_sel.clone());
    let int_variant = case.analysis.snapshot.enum_semantics.variant_info(&int_id).expect("Int variant");
    assert_eq!(int_variant.shape, VariantShape::Constructor);
    assert_eq!(int_variant.fields.len(), 1);

    let bool_sel = Selector::method("Bool", vec![telos_common::selector::SelectorSlot::Positional]).unwrap();
    let bool_id = VariantId::new(expr_decl.clone(), bool_sel.clone());
    let bool_variant = case.analysis.snapshot.enum_semantics.variant_info(&bool_id).expect("Bool variant");
    assert_eq!(bool_variant.shape, VariantShape::Constructor);

    // 3. Match analysis & GADT proof
    let callable_analysis = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .find(|c| !c.match_resolutions.is_empty())
        .expect("Evaluator method analysis");
    assert!(!callable_analysis.match_resolutions.is_empty(), "match analysis produced formal resolution");

    // 4. Protocol-neutral reflection projection
    let enum_refl = EnumReflection::from_enum_info(enum_info, false);
    assert_eq!(enum_refl.declaration.name.as_ref(), "Expr");
    assert_eq!(enum_refl.variants.len(), 2);

    let int_refl = VariantReflection::from_variant_info(int_variant);
    assert_eq!(int_refl.shape, VariantShape::Constructor);

    let mut store = (*case.analysis.snapshot.store).clone();
    let exact_int_refl = ExactCaseTypeReflection::from_exact_case(int_variant.exact_case_template, int_variant, int_variant.result_type_template, &mut store);
    assert_eq!(exact_int_refl.variant, int_id);
    assert_eq!(exact_int_refl.fields.len(), 1);

    // 5. Tooling generation plan
    let gen_plan = GeneratedMatchPlan::from_enum_info(enum_info, &[int_variant, bool_variant], "expr");
    assert_eq!(gen_plan.arms.len(), 2);
    assert_eq!(gen_plan.arms[0].pattern_syntax.as_ref(), "Int(value)");
    assert_eq!(gen_plan.arms[1].pattern_syntax.as_ref(), "Bool(value)");
}

#[test]
fn generated_match_coalesces_projected_overloads_without_leaking_hidden_labels() {
    use telos_semantic::match_semantics::CoverageWitness;
    use telos_semantic::tooling::MissingCaseEditPlan;

    let case = analyze_adt(
        r#"
data Event {
    Created(_ id: Int, _secret: String)
    Created(_ id: Int, _timestamp: Int)
    Empty(_ _hidden: Int)
}
"#,
    );
    case.assert_no_diagnostics();
    let info = case.enum_info("Event");
    let variants = info
        .variants
        .iter()
        .map(|id| case.analysis.snapshot.enum_semantics.variant_info(id).unwrap())
        .collect::<Vec<_>>();
    let plan = GeneratedMatchPlan::from_enum_info(info, &variants, "event");
    let spellings = plan.arms.iter().map(|arm| arm.pattern_syntax.as_ref()).collect::<Vec<_>>();
    assert_eq!(spellings, ["Created(id)", "Empty()"]);

    let witnesses = variants
        .iter()
        .map(|variant| CoverageWitness::Variant {
            variant: variant.id.clone(),
            exact_case: variant.exact_case_template,
            fields: Box::new([]),
        })
        .collect::<Vec<_>>();
    let plan = MissingCaseEditPlan::from_witnesses(&witnesses, &variants);
    assert_eq!(plan.missing_arms.len(), 2);
    assert!(plan.missing_arms.iter().all(|arm| arm.variant.is_none()));
    assert_eq!(plan.missing_arms[0].pattern_syntax.as_ref(), "Created(id)");
    assert_eq!(plan.missing_arms[1].pattern_syntax.as_ref(), "Empty()");

    let no_metadata = MissingCaseEditPlan::from_witnesses(&witnesses, &[]);
    assert_eq!(no_metadata.missing_arms.len(), 1);
    assert_eq!(no_metadata.missing_arms[0].pattern_syntax.as_ref(), "_");
    assert!(no_metadata.missing_arms[0].variant.is_none());
}

#[test]
fn variant_constructor_publishes_selected_and_forwarded_witnesses() {
    use telos_semantic::checker::analysis::GenericCallConformanceSource;
    use telos_semantic::identity::CallableId;

    let case = analyze_adt(
        r#"
trait Marker { marked -> Int }
data Marked(_ value: Int)
impl Marker for Marked { marked -> Int = self.value }
data Packed {
    Pack<X>(_ value: X) -> Packed
        where X |= Marker
}
class Build {
    exact() -> Packed { Packed::Pack(Marked(3)) }
    forwarded<X>(_ value: X) -> Packed where X |= Marker { Packed::Pack(value) }
}
"#,
    );
    case.assert_no_diagnostics();
    let selector = Selector::decode("Pack(_)");
    let variant = case.variant_id("Packed", selector);
    let constructor = CallableId::variant_constructor(variant);
    let mut kinds = Vec::new();
    for analysis in case.analysis.snapshot.callable_analyses.values() {
        for expression in analysis.expressions.values() {
            if let Some(specialization) = &expression.call_specialization
                && specialization.callable == constructor
            {
                assert_eq!(specialization.conformances.len(), 1);
                match &specialization.conformances[0].source {
                    GenericCallConformanceSource::Exact { .. } => kinds.push("exact"),
                    GenericCallConformanceSource::Forwarded { .. } => kinds.push("forwarded"),
                    other => panic!("unexpected constructor witness: {other:?}"),
                }
            }
        }
    }
    kinds.sort_unstable();
    assert_eq!(kinds, ["exact", "forwarded"]);
}

#[test]
fn comparison_on_opened_case_uses_its_bound_and_has_closed_result() {
    let source = r#"
trait OrdLike { >(_ other: Self) -> Bool }
data Comparison {
    Greater<X>(_ left: X, _ right: X) -> Comparison where X |= OrdLike
}
class Compare {
    greater(_ comparison: Comparison) -> Bool {
        match comparison {
            Comparison::Greater(left, right) => left > right
        }
    }
}
"#;
    let case = analyze_adt(source);
    case.assert_no_diagnostics();
    let callable = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .find(|analysis| analysis.expressions.values().any(|expression| expression.case_trait_dispatch.is_some()))
        .expect("Compare.greater analysis");
    let operation = callable
        .expressions
        .values()
        .find(|expression| expression.case_trait_dispatch.is_some())
        .expect("publish the case-owned requirement, not an ordinary operator send");
    let selected = operation.case_trait_dispatch.as_ref().unwrap();
    assert_eq!(selected.operator, telos_semantic::checker::analysis::CaseTraitOperator::GreaterThan);
    assert_eq!(selected.requirement.selector, Selector::decode(">(_)"));
    assert_eq!(selected.variant, case.variant_id("Comparison", Selector::decode("Greater(_,_)")));
    assert_eq!(selected.arm_index, 0);
    assert_eq!(source.get(operation.range.start..operation.range.end), Some("left > right"));
    assert_ne!(selected.left_expression, selected.right_expression);
    let left = callable
        .expressions
        .values()
        .find(|expression| expression.id == selected.left_expression)
        .expect("left operand row");
    let right = callable
        .expressions
        .values()
        .find(|expression| expression.id == selected.right_expression)
        .expect("right operand row");
    assert_eq!(source.get(left.range.start..left.range.end), Some("left"));
    assert_eq!(source.get(right.range.start..right.range.end), Some("right"));
    let match_expression = callable
        .expressions
        .values()
        .find(|expression| expression.id == selected.match_expression)
        .expect("enclosing match row");
    assert!(
        source
            .get(match_expression.range.start..match_expression.range.end)
            .unwrap()
            .starts_with("match comparison")
    );

    let expected_trait = DeclarationId::new(selected.variant.owner.module.clone(), "OrdLike".into());
    assert_eq!(selected.trait_declaration, expected_trait);
    assert_eq!(selected.requirement.owner, expected_trait);
    assert_eq!(selected.requirement.side, DispatchSide::Instance);
    let variant = case.analysis.snapshot.enum_semantics.variant_info(&selected.variant).unwrap();
    let constructor = variant.constructor.as_ref().expect("variant constructor");
    let signature = constructor.generic_signature.as_ref().expect("constructor generic signature");
    assert!(signature.parameters.contains(&selected.constructor_parameter));
    assert_eq!(case.analysis.snapshot.store.type_parameter(selected.constructor_parameter).name.as_ref(), "X");
    let layout = telos_semantic::generic_evidence::GenericEvidenceLayout::build(&signature.constraints, &case.analysis.snapshot.trait_surfaces).unwrap();
    let expected_slot = layout
        .slots
        .iter()
        .find_map(|(key, slot)| (key.requirement == selected.requirement).then_some(*slot))
        .expect("selected requirement has a deterministic constructor evidence slot");
    assert_eq!(selected.slot, expected_slot);
}

#[test]
fn generic_inequality_is_dynamic_while_bottom_receiver_stays_missing() {
    let source = r#"
data InequalityCase {
    Values<X>(_ first: X, _ second: X) -> InequalityCase
}
class Compare {
    generic<T>(_ left: T, _ right: T) -> Bool { left != right }
    matched(_ pair: InequalityCase) -> Bool {
        match pair {
            InequalityCase::Values(first, second) => first != second
        }
    }
    bottom(_ lhs: Never, _ rhs: Never) -> Bool { lhs != rhs }
}
"#;
    let case = analyze_adt(source);
    case.assert_no_diagnostics();
    let operations = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .flat_map(|analysis| analysis.expressions.values())
        .filter_map(|expression| {
            source
                .get(expression.range.start..expression.range.end)
                .map(|text| (text, expression))
        })
        .collect::<Vec<_>>();
    let (_, generic) = operations
        .iter()
        .find(|(text, _)| *text == "left != right")
        .expect("generic inequality operation");
    assert_eq!(
        generic.status,
        telos_semantic::checker::analysis::AnalysisStatus::DynamicBoundary(
            telos_semantic::types::evidence::DynamicReason::RuntimeReflection
        )
    );
    assert_eq!(
        generic.knowledge,
        telos_semantic::types::evidence::TypeKnowledge::Dynamic(
            telos_semantic::types::evidence::DynamicReason::RuntimeReflection
        )
    );
    assert!(generic.case_trait_dispatch.is_none(), "inequality is not Eq-certified");
    assert!(generic.bilateral_dispatch.is_none(), "inequality remains a direct normal selector send");

    let (_, matched) = operations
        .iter()
        .find(|(text, _)| *text == "first != second")
        .expect("case-local inequality operation");
    assert_eq!(
        matched.status,
        telos_semantic::checker::analysis::AnalysisStatus::DynamicBoundary(
            telos_semantic::types::evidence::DynamicReason::RuntimeReflection
        )
    );
    assert_eq!(
        matched.knowledge,
        telos_semantic::types::evidence::TypeKnowledge::Dynamic(
            telos_semantic::types::evidence::DynamicReason::RuntimeReflection
        )
    );
    assert!(matched.case_trait_dispatch.is_none(), "case-local inequality is not Eq-certified");
    assert!(matched.bilateral_dispatch.is_none(), "case-local inequality remains an ordinary selector send");

    let match_expression = operations
        .iter()
        .find_map(|(_, expression)| {
            source
                .get(expression.range.start..expression.range.end)
                .is_some_and(|text| text.starts_with("match pair"))
                .then_some(*expression)
        })
        .expect("matched inequality expression");
    assert_eq!(
        match_expression.status,
        telos_semantic::checker::analysis::AnalysisStatus::DynamicBoundary(
            telos_semantic::types::evidence::DynamicReason::RuntimeReflection
        )
    );

    let (_, bottom) = operations
        .iter()
        .find(|(text, _)| *text == "lhs != rhs")
        .expect("bottom-typed inequality operation");
    assert_eq!(
        bottom.knowledge,
        telos_semantic::types::evidence::TypeKnowledge::Unknown(
            telos_semantic::types::evidence::UnknownReason::DynamicMessageSend
        )
    );
    assert!(bottom.case_trait_dispatch.is_none());
}

fn assert_case_ordering_has_no_certificate(source: &str, reason: &str) {
    let case = analyze_adt(source);
    let certificates = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .flat_map(|analysis| analysis.expressions.values())
        .filter(|expression| expression.case_trait_dispatch.is_some())
        .count();
    assert_eq!(certificates, 0, "case ordering must fail closed when {reason}");
}

#[test]
fn case_local_ordering_authority_fails_closed_outside_its_proven_profile() {
    assert_case_ordering_has_no_certificate(
        r#"
trait OrdLike { >(_ other: Self) -> Bool }
data Comparison { Greater<X, Y>(_ left: X, _ right: Y) -> Comparison where X |= OrdLike, Y |= OrdLike }
fn greater(_ comparison: Comparison) -> Bool {
    match comparison { Comparison::Greater(left, right) => left > right }
}
"#,
        "the operands come from different opened rigids",
    );

    assert_case_ordering_has_no_certificate(
        r#"
trait OrdLike { >(_ other: Self) -> Bool }
data Comparison { Greater<X>(_ left: X, _ right: X) -> Comparison where X |= OrdLike }
fn greater(_ comparison: Comparison) -> Bool {
    match comparison {
        Comparison::Greater(left, right) => {
            let delayed = || { left > right }
            delayed()
        }
    }
}
"#,
        "the operation crosses a closure boundary",
    );

    assert_case_ordering_has_no_certificate(
        r#"
trait OrdLike { >(_ other: Self) -> Bool }
data Comparison { Greater<X>(_ left: X, _ right: X) -> Comparison }
fn greater(_ comparison: Comparison) -> Bool {
    match comparison { Comparison::Greater(left, right) => left > right }
}
"#,
        "the case rigid has no local conformance",
    );

    assert_case_ordering_has_no_certificate(
        r#"
trait FirstOrder { >(_ other: Self) -> Bool }
trait SecondOrder { >(_ other: Self) -> Bool }
data Comparison { Greater<X>(_ left: X, _ right: X) -> Comparison where X |= FirstOrder, X |= SecondOrder }
fn greater(_ comparison: Comparison) -> Bool {
    match comparison { Comparison::Greater(left, right) => left > right }
}
"#,
        "multiple trait requirements apply",
    );

    assert_case_ordering_has_no_certificate(
        r#"
trait WrongOrder { >(_ other: Int) -> Bool }
data Comparison { Greater<X>(_ left: X, _ right: X) -> Comparison where X |= WrongOrder }
fn greater(_ comparison: Comparison) -> Bool {
    match comparison { Comparison::Greater(left, right) => left > right }
}
"#,
        "the requirement argument is not Self",
    );

    assert_case_ordering_has_no_certificate(
        r#"
trait GenericOrder { ><T: Type>(_ other: T) -> Bool }
data Comparison { Greater<X>(_ left: X, _ right: X) -> Comparison where X |= GenericOrder }
fn greater(_ comparison: Comparison) -> Bool {
    match comparison { Comparison::Greater(left, right) => left > right }
}
"#,
        "the requirement is generic",
    );

    assert_case_ordering_has_no_certificate(
        r#"
trait WrongResult { >(_ other: Self) -> Int }
data Comparison { Greater<X>(_ left: X, _ right: X) -> Comparison where X |= WrongResult }
fn greater(_ comparison: Comparison) -> Bool {
    match comparison { Comparison::Greater(left, right) => left > right }
}
"#,
        "the requirement result is not Bool",
    );
}


#[test]
fn comparison_recovers_the_case_subject_through_a_generic_call() {
    let case = analyze_adt(r#"
trait OrdLike { >(_ other: Self) -> Bool }
data Operand<X> { Literal(_ value: X) }
fn evaluate<X>(_ operand: Operand<X>) -> X {
    match operand { Operand::Literal(value) => value }
}
data Comparison {
    Greater<X>(_ left: Operand<X>, _ right: Operand<X>) -> Comparison where X |= OrdLike
}
class Compare {
    greater(_ comparison: Comparison) -> Bool {
        match comparison {
            Comparison::Greater(left, right) => evaluate(left) > evaluate(right)
        }
    }
}
"#);
    case.assert_no_diagnostics();
    assert!(case.analysis.snapshot.callable_analyses.values()
        .flat_map(|analysis| analysis.expressions.values())
        .any(|expression| expression.case_trait_dispatch.is_some()),
        "generic evaluate must preserve the constructor-opened subject, not erase it");
}
