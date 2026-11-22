//! Source-owned callable type contexts for combined conformance blocks (LANG011 B0.5).

use crate::semantic::support::Fixture;
use telos_semantic::checker::CallableAnalysisStatus;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::CallableOwnerId;
use telos_semantic::types::evidence::EvidenceStatus;
use telos_semantic::types::store::TypeData;

fn source_with_heads(heads: &str) -> String {
    format!(
        r#"
trait InputContract {{
    type Item
    convert(_ input: Self::Item, _ output: Self::Item) -> Self::Item
}}
trait OutputContract {{ type Element }}
class Pair {{}}
impl {heads} for Pair {{
    type Item = Int
    type Element = Int
    convert(_ input: Self::Item, _ output: Self::Element) -> Self::Element {{ output }}
}}
"#
    )
}

fn source_callable<'a>(
    fixture: &'a Fixture,
    selector: &str,
) -> (
    &'a telos_semantic::signature::CallableSemanticSignature,
    &'a telos_semantic::checker::CallableAnalysis,
) {
    let source_impl = fixture
        .analysis
        .snapshot
        .conformance_index
        .iter()
        .map(|(head_id, _)| head_id.source_impl.clone())
        .next()
        .expect("combined conformance head");
    let owner = CallableOwnerId::Conformance(source_impl);
    let (callable, signature) = fixture
        .analysis
        .snapshot
        .callable_signatures
        .iter_owner(&owner)
        .find(|(callable, _)| callable.selector.encode() == selector)
        .unwrap_or_else(|| panic!("missing source callable `{selector}` for {owner:?}"));
    let analysis = fixture
        .analysis
        .snapshot
        .callable_analyses
        .get(callable)
        .unwrap_or_else(|| panic!("missing body analysis for {callable:?}"));
    (signature, analysis)
}

fn signature_types(fixture: &Fixture, signature: &telos_semantic::signature::CallableSemanticSignature) -> Vec<String> {
    signature
        .parameters
        .iter()
        .map(|parameter| {
            let ty = parameter
                .declared_type
                .canonical_type()
                .unwrap_or_else(|| panic!("parameter `{}` has no canonical declared type: {parameter:#?}", parameter.local_name));
            fixture.analysis.snapshot.store.format_type(ty)
        })
        .chain(std::iter::once(
            fixture
                .analysis
                .snapshot
                .store
                .format_type(signature.declared_return.canonical_type().expect("canonical declared return type")),
        ))
        .collect()
}

#[test]
fn shared_callable_signature_and_body_use_all_associated_contexts_independent_of_head_order() {
    let first_then_second = Fixture::new(&source_with_heads("InputContract + OutputContract"));
    let second_then_first = Fixture::new(&source_with_heads("OutputContract + InputContract"));

    for fixture in [&first_then_second, &second_then_first] {
        let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
        assert!(diagnostics.is_empty(), "valid shared source callable diagnostics: {diagnostics:#?}");

        let (signature, body) = source_callable(fixture, "convert(_,_)");
        assert_eq!(signature.parameters.len(), 2);
        assert_eq!(signature_types(fixture, signature), vec!["Int".to_owned(), "Int".to_owned(), "Int".to_owned()]);
        assert_eq!(body.status, CallableAnalysisStatus::Complete);
        assert_eq!(
            body.return_validation,
            telos_semantic::ReturnContractValidation::Satisfied(EvidenceStatus::Assumed),
            "the shared body must be checked against its source-owned return signature"
        );
        let output = fixture.expression(body, "output");
        assert_eq!(output.knowledge.ty(), Some(fixture.ty("Int")));
        assert_eq!(output.knowledge.status(), Some(EvidenceStatus::Assumed));
    }

    let (forward_signature, _) = source_callable(&first_then_second, "convert(_,_)");
    let (reverse_signature, _) = source_callable(&second_then_first, "convert(_,_)");
    assert_eq!(
        signature_types(&first_then_second, forward_signature),
        signature_types(&second_then_first, reverse_signature)
    );
}

fn same_name_source(member_type: &str) -> String {
    format!(
        r#"
trait LeftType {{
    type Item
    choose(_ item: Int) -> Int
}}
trait RightType {{ type Item }}
class Target {{}}
impl LeftType + RightType for Target {{
    choose(_ item: {member_type}) -> {member_type} {{ item }}
}}
"#
    )
}

#[test]
fn same_name_contextual_associated_type_is_rejected_as_ambiguous() {
    let source = same_name_source("Self::Item");
    let fixture = Fixture::new(&source);
    let ambiguous = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::AnnotationUnresolved && diagnostic.message.contains("ambiguous type member `Item`"))
        .collect::<Vec<_>>();
    assert_eq!(ambiguous.len(), 2, "each unqualified annotation must report ambiguity: {ambiguous:#?}");

    let uses = source
        .match_indices("Self::Item")
        .map(|(start, text)| start..start + text.len())
        .collect::<Vec<_>>();
    assert_eq!(uses.len(), 2);
    for use_range in uses {
        assert!(
            ambiguous
                .iter()
                .any(|diagnostic| { use_range.start <= diagnostic.primary_range.start && diagnostic.primary_range.end <= use_range.end }),
            "expected ambiguity diagnostic within `Self::Item` at {use_range:?}: {ambiguous:#?}"
        );
    }
}

#[test]
fn explicit_trait_qualification_selects_one_same_name_associated_type() {
    let source = same_name_source("<Self as LeftType>::Item");
    let fixture = Fixture::new(&source);
    let unresolved = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::AnnotationUnresolved)
        .collect::<Vec<_>>();
    assert!(
        unresolved.is_empty(),
        "explicit trait qualification should resolve without ambiguity: {unresolved:#?}"
    );

    let (signature, _) = source_callable(&fixture, "choose(_)");
    let left_type = fixture.decl("LeftType");
    for ty in signature
        .parameters
        .iter()
        .map(|parameter| parameter.declared_type.canonical_type().expect("qualified parameter type"))
        .chain(std::iter::once(signature.declared_return.canonical_type().expect("qualified return type")))
    {
        match fixture.analysis.snapshot.store.get(ty) {
            TypeData::AssociatedProjection(projection) => assert_eq!(
                projection.trait_ref.declaration, left_type,
                "explicit qualification must retain the selected trait-owned member"
            ),
            other => panic!("qualified associated type should remain a projection without a binding, got {other:?}"),
        }
    }
}
