use crate::semantic::support::analyze_universe_client;
use telos_semantic::error_recipe::{Component, Segment};
use telos_semantic::identity::{DeclarationId, SemanticTargetId};

#[test]
fn error_recipe_resolves_overloaded_cases_and_bound_component_references() {
    let source = r#"from universe.diagnostic.attributes import error as problem
from universe.diagnostic.protocol import (AnyError, MessageError)
from universe.text.format import Display
from universe.attribute import Attribute
data error()
impl Attribute for error {}
@error()
data Ordinary()
const WIRE_CODE: String = "E_WIRE"
export data Wire {
  @problem("bad \(magic:#010x)", code: WIRE_CODE)
  Bad(magic: Int)
  @problem("bad \(kind)", cause: #reason)
  Bad(kind: String, reason: AnyError)
  @problem("failed")
  Bad
}
@problem("failed \(detail)", cause: #inner)
data Wrapper<T>(detail: T, inner: Option<MessageError>) where T |= Display
"#;
    let (analysis, module) = analyze_universe_client(source);
    let s = &analysis.snapshot;
    let diagnostics = s.diagnostics.get(&module);
    assert!(diagnostics.is_none_or(|d| d.is_empty()), "{diagnostics:#?}");
    let id = |name: &str| DeclarationId::new(module.clone(), name.into());
    let wire = &s.error_recipes[&id("Wire")];
    assert_eq!(wire.sites.len(), 3);
    use telos_semantic::error_recipe::{DescriptionPart, HostPart};
    let first = wire.sites[0].variant.as_ref();
    let description = s.public_error_description(&id("Wire"), first).expect("public error case");
    assert_eq!(description.message, [DescriptionPart::Literal("bad "), DescriptionPart::Placeholder]);
    let host = s.host_error_description(&id("Wire"), first).unwrap();
    assert_eq!(host.code, Some("E_WIRE"));
    assert!(matches!(
        host.message.as_deref(),
        Some([HostPart::Literal("bad "), HostPart::Int { index: 0, .. }])
    ));
    let string_case = s.host_error_description(&id("Wire"), wire.sites[1].variant.as_ref()).unwrap();
    assert_eq!(string_case.message, None);
    assert!(s.public_error_description(&id("Wrapper"), None).is_none());
    assert!(s.host_error_description(&id("Wrapper"), None).is_none());
    assert_eq!(wire.sites[0].code.as_ref().unwrap().0, "E_WIRE");
    assert!(!s.error_recipes.contains_key(&id("Ordinary")));
    assert!(s.attribute_publications.contains_key(&id("Ordinary")));
    assert_ne!(wire.sites[0].variant, wire.sites[1].variant);
    for recipe in [wire, &s.error_recipes[&id("Wrapper")]] {
        for head in [&recipe.error, &recipe.display] {
            use telos_semantic::impls::RequirementSelectionTemplate;
            let plan = s.conformance_witness_plans.get(head).unwrap();
            assert_eq!(&plan.head_id, head);
            let selection = |name: &str| {
                let (requirement, selected) = plan
                    .requirements
                    .iter()
                    .find(|(requirement, _)| requirement.selector.encode() == name)
                    .expect("checked requirement");
                assert_eq!(requirement.owner, plan.trait_ref_template.declaration);
                assert!(plan.requirement_views.get(requirement).is_some());
                selected
            };
            let generated = if head == &recipe.display { "format(_)" } else { "cause" };
            let RequirementSelectionTemplate::ConformanceCallable { callable } = selection(generated) else {
                panic!("missing generated {generated}")
            };
            assert_eq!(callable.selector.encode(), generated);
            assert!(s.callable_signatures.get(callable).is_some());
            if head == &recipe.error {
                assert!(matches!(selection("message"), RequirementSelectionTemplate::TraitDefault { .. }));
                if recipe.sites.iter().any(|site| site.code.is_some()) {
                    assert!(matches!(selection("diagnosticCode"), RequirementSelectionTemplate::ConformanceCallable { .. }));
                }
            }
        }
        for site in &recipe.sites {
            assert!(s.callable_signatures.get(&site.constructor).is_some());
            let check = |offset, component: &Component| {
                let source_site = s.source_index.source_site_at(&module, offset).expect("reference");
                let target = match component {
                    Component::Product(id) => SemanticTargetId::DataComponent(id.clone()),
                    Component::Case(id) => {
                        assert_eq!(site.variant.as_ref(), Some(&id.variant));
                        SemanticTargetId::VariantField(id.clone())
                    }
                };
                assert_eq!(s.source_index.target_for(&source_site.id), Some(&target));
            };
            for segment in &site.message {
                if let Segment::Field {
                    component,
                    name_range,
                    spec_range,
                    formatter,
                    ..
                } = segment
                {
                    check(name_range.start, component);
                    if let Some(range) = spec_range {
                        assert_eq!(&source[range.start..range.end], "#010x");
                        assert_eq!(formatter.name.as_ref(), "LowerHex");
                    }
                }
            }
            if let Some(cause) = &site.cause {
                check(cause.range.start + 1, &cause.component);
                assert_eq!(cause.optional, site.variant.is_none());
            }
        }
    }
}

#[test]
fn error_recipe_invalid_inputs_are_diagnosed_at_the_authored_fragment_without_publication() {
    let source = r#"from universe.diagnostic.attributes import error
from universe.diagnostic.protocol import AnyError
@error()
data Empty()
@error(*items)
data Spread()
@error.forward
data Maybe(inner: Option<AnyError>)
@error("wrong", cause: #number)
data NonError(number: Int)
@error("bad", cause: #generic)
data Unbound<T>(generic: T)
@error("bad", convert: true)
data OptionalConversion(underlying: Option<AnyError>)
@error("bad", code: "bad")
data BadCode()
@error("bad \(absent)")
data Missing(value: String)
@error("bad \(value:?)")
data DebugHole(value: Int)
@error("bad \(value.foo)")
data Path(value: Int)
@error("bad \(value.f())")
data Call(value: Int)
@error("bad \(value + 1)")
data Addition(value: Int)
@error("a" + "b")
data Concat()
@error("bad", help: "one\ntwo")
data Controls()
@error("bad", typo: "X")
data Label()
@error("bad", code: "E_A", code: "E_B")
data Repeated()
@error("bad \(inner)", cause: #inner)
data Twice(inner: AnyError)
@error("bad", cause: #nested)
data Nested(nested: Option<Option<AnyError>>)
@error.forward(code: "E_BAD")
data Override(inner: AnyError)
@error("bad \(parameter)")
data Free<T>(parameter: T)
@error("one")
@error("two")
data Stacked()
@error("bad \(name:#08x)")
data NotHex(name: String)
@error("conflict")
data Stored(message: String)
data Partial {
  @error("one")
  One
  Two
}
@error("first", code: "E_DUP")
data First()
@error("second", code: "E_DUP")
data Second()
"#;
    let (analysis, module) = analyze_universe_client(source);
    let s = &analysis.snapshot;
    let errors = &s.diagnostics[&module];
    let fragments = errors
        .iter()
        .map(|d| (&source[d.primary_range.start..d.primary_range.end], d.message.as_str()))
        .collect::<Vec<_>>();
    for token in [
        "()",
        "*items",
        "#number",
        "#generic",
        "@error.forward",
        r#""bad""#,
        "absent",
        "?",
        "value.foo",
        "value.f()",
        "value + 1",
        r#""a" + "b""#,
        r#""one\ntwo""#,
        "typo",
        "code",
        "inner",
        "#nested",
        "parameter",
        r#"@error("two")"#,
        "#08x",
        "message",
        "Two",
    ] {
        assert!(fragments.iter().any(|(span, _)| *span == token), "missing {token} in {fragments:?}");
    }
    assert_eq!(
        errors
            .iter()
            .filter(|d| d.message.contains("duplicate error code") && !d.labels.is_empty())
            .count(),
        2
    );
    assert!(!s.error_recipes.keys().any(|id| id.module == module));
    assert!(
        !s.conformance_index
            .iter()
            .any(|(_, c)| c.source_module == module && c.trait_ref.declaration.name.as_ref() == "Error")
    );
}

#[test]
fn error_recipe_accepts_imported_code_constants_and_transitive_supertrait_bounds() {
    use crate::semantic::support::analyze_universe_client_modules;

    let codes = r#"
export const REMOTE_CODE: String = "E_REMOTE"
"#;
    let main = r#"
from universe.diagnostic.attributes import error
from universe.diagnostic.protocol import Error
from .codes import REMOTE_CODE as ALIASED_CODE

trait DomainError where Self |= Error {}
trait RetryableDomainError |= DomainError {}

@error("domain failure: \(detail)", code: ALIASED_CODE, cause: #inner)
export data WrappedDomain<D, E>(detail: D, inner: E) where D |= RetryableDomainError, E |= DomainError
"#;
    let (analysis, module) = analyze_universe_client_modules(&[("codes.telos", codes), ("main.telos", main)], "main.telos");
    let s = &analysis.snapshot;
    let diagnostics = s.diagnostics.get(&module);
    assert!(diagnostics.is_none_or(|d| d.is_empty()), "{diagnostics:#?}");
    let id = DeclarationId::new(module.clone(), "WrappedDomain".into());
    let recipe = &s.error_recipes[&id];
    assert_eq!(recipe.sites.len(), 1);
    assert_eq!(recipe.sites[0].code.as_ref().map(|(c, _)| c.as_str()), Some("E_REMOTE"));
    assert!(recipe.sites[0].cause.is_some());
}
