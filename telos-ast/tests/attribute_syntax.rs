//! Attribute and derivation-clause syntax (`docs/spec/next/attributes/`).
//!
//! Covers the parser-owned invariants: trailing-only `deriving`
//! (syntax-and-migration.md "Derivation clause position"), ATTR-DERIVATION-SET,
//! ATTR-ARGS-CALL-PACK, ATTR-SUFFIX-ORDINARY, and data-component attribute
//! retention (syntax-and-migration.md §2).

use telos_ast::{
    ast::{AlgebraicDef, AttrKind, ClassDef, ClassMember, Expr, PackItem, PackLabel, Statement},
    error::SyntaxErrorKind,
    parse_source,
    parser::parse,
};

fn data(source: &str) -> AlgebraicDef {
    let program = parse_source(source, 0).unwrap_or_else(|error| panic!("{source:?} parses: {error}"));
    match program.statements.into_iter().next() {
        Some(Statement::Data(definition)) => definition,
        other => panic!("expected data, got {other:?}"),
    }
}

fn class(source: &str) -> ClassDef {
    let program = parse_source(source, 0).unwrap_or_else(|error| panic!("{source:?} parses: {error}"));
    match program.statements.into_iter().next() {
        Some(Statement::Class(definition)) => definition,
        other => panic!("expected class, got {other:?}"),
    }
}

fn derivation_names(derivations: &[telos_ast::ast::DerivationSyntax]) -> Vec<String> {
    derivations.iter().map(|derivation| derivation.target.leaf_name().to_string()).collect()
}

fn error_kinds(source: &str) -> Vec<SyntaxErrorKind> {
    parse(source, 0).errors.into_iter().map(|error| error.kind).collect()
}

#[test]
fn trailing_deriving_on_tuple_data() {
    let source = "data point(\n  x: Int,\n  y: Int,\n) deriving (Eq, Hash)\n";
    let definition = data(source);
    assert_eq!(derivation_names(&definition.derivations), ["Eq", "Hash"]);
    let range = definition.deriving_range.expect("deriving keyword range");
    assert_eq!(&source[range.start..range.end], "deriving");
    assert!(definition.range.end >= source.find(')').unwrap(), "declaration range covers the clause");
    assert_eq!(&source[definition.range.start..definition.range.end], source.trim_end());
}

#[test]
fn trailing_single_deriving_on_sum_and_record_data() {
    let sum = data("data direction {\n  North\n  South\n} deriving Enum\n");
    assert_eq!(derivation_names(&sum.derivations), ["Enum"]);
    let record = data("data user {\n  id: Int\n} deriving Eq\n");
    assert_eq!(derivation_names(&record.derivations), ["Eq"]);
}

#[test]
fn trailing_deriving_follows_generic_where_before_body() {
    let definition = data("data box<T> where T |= Eq (_ value: T) deriving Eq\n");
    assert!(definition.where_clause.is_some());
    assert_eq!(derivation_names(&definition.derivations), ["Eq"]);
}

#[test]
fn trailing_deriving_on_class() {
    let definition = class("class Point {\n  _x: Int\n} deriving Init\n");
    assert_eq!(derivation_names(&definition.derivations), ["Init"]);
    let definition = class("class Point is Object {\n  _x: Int\n} deriving (Init, Eq)\n");
    assert_eq!(derivation_names(&definition.derivations), ["Init", "Eq"]);
}

#[test]
fn parenthesized_deriving_list_breaks_lines_and_allows_trailing_comma() {
    let definition = data("data point(_ x: Int) deriving (\n  Eq,\n  Hash,\n)\n");
    assert_eq!(derivation_names(&definition.derivations), ["Eq", "Hash"]);
}

#[test]
fn qualified_derivation_path_is_retained() {
    let definition = data("data point(_ x: Int) deriving (traits.Eq, Hash)\n");
    assert_eq!(definition.derivations[0].target.root, "traits");
    assert_eq!(definition.derivations[0].target.leaf_name(), "Eq");
}

#[test]
fn deriving_on_next_line_is_not_a_clause() {
    // The clause must start on the line that closes the body, so a following
    // statement is never captured; `deriving` on its own line is an ordinary
    // expression statement here.
    let parsed = parse("data point(_ x: Int)\nderiving\n", 0);
    let Some(Statement::Data(definition)) = parsed.program.statements.first() else {
        panic!("expected data");
    };
    assert!(definition.derivations.is_empty());
}

#[test]
fn header_position_deriving_is_not_accepted() {
    // Hard-retired: no dedicated diagnostic, an ordinary parse error.
    for source in [
        "data point deriving (Eq, Hash) (x: Int, y: Int)\n",
        "data point deriving Eq (_ x: Int)\n",
        "class Point deriving Init {\n  _x: Int\n}\n",
    ] {
        let kinds = error_kinds(source);
        assert!(!kinds.is_empty(), "{source:?} must be rejected");
        assert!(
            kinds.iter().all(|kind| !kind.code().starts_with("attr.deriving")),
            "{source:?}: header form gets no migration diagnostic: {kinds:?}"
        );
    }
}

#[test]
fn duplicate_derivation_request_is_rejected() {
    // ATTR-DERIVATION-SET: duplicate-free set.
    let kinds = error_kinds("data invalid(_ value: Int) deriving (Eq, Eq)\n");
    assert_eq!(kinds, [SyntaxErrorKind::DuplicateDerivation { name: "Eq".to_string() }]);
    assert_eq!(kinds[0].code(), "attr.deriving.duplicate");
    let kinds = error_kinds("data invalid(_ value: Int) deriving (traits.Eq, Hash, traits.Eq)\n");
    assert_eq!(kinds, [SyntaxErrorKind::DuplicateDerivation { name: "traits.Eq".to_string() }]);
}

#[test]
fn derivation_set_order_is_not_semantic_syntax() {
    // ATTR-DERIVATION-SET: `(Eq, Hash)` and `(Hash, Eq)` both parse to the same request set.
    let left = data("data point(_ x: Int) deriving (Eq, Hash)\n");
    let right = data("data point(_ x: Int) deriving (Hash, Eq)\n");
    let mut left = derivation_names(&left.derivations);
    let mut right = derivation_names(&right.derivations);
    left.sort();
    right.sort();
    assert_eq!(left, right);
}

#[test]
fn unparenthesized_derivation_list_is_rejected() {
    let kinds = error_kinds("data point(_ x: Int) deriving Eq, Hash\n");
    assert_eq!(kinds.first(), Some(&SyntaxErrorKind::UnparenthesizedDerivationList));
}

#[test]
fn repeated_deriving_clause_is_rejected() {
    let kinds = error_kinds("data point(_ x: Int) deriving Eq deriving Hash\n");
    assert_eq!(kinds.first(), Some(&SyntaxErrorKind::RepeatedDerivingClause));
}

#[test]
fn tuple_data_components_retain_attributes() {
    let definition = data("data packet(\n  @bits(3)\n  flags: Int,\n\n  @bits(5)\n  mode: Int,\n  plain: Int,\n)\n");
    let components = definition.components().expect("product");
    assert_eq!(components.len(), 3);
    assert_eq!(components[0].attributes.len(), 1);
    assert_eq!(components[0].attributes[0].name, "bits");
    assert_eq!(components[0].attributes[0].args.len(), 1);
    assert_eq!(components[1].attributes[0].name, "bits");
    assert!(components[2].attributes.is_empty());
}

#[test]
fn record_data_components_retain_attributes_in_order() {
    let definition = data("data user {\n  @jsonName(\"user_id\") @column(\"id\")\n  id: Int\n  name: String\n}\n");
    let components = definition.components().expect("product");
    let names: Vec<_> = components[0].attributes.iter().map(|attribute| attribute.name.as_str()).collect();
    assert_eq!(names, ["jsonName", "column"]);
    assert!(components[1].attributes.is_empty());
}

#[test]
fn component_attributes_combine_with_trailing_deriving() {
    let definition = data("data packet(\n  @bits(3)\n  flags: Int,\n) deriving (Eq, Hash)\n");
    assert_eq!(definition.components().unwrap()[0].attributes[0].name, "bits");
    assert_eq!(derivation_names(&definition.derivations), ["Eq", "Hash"]);
}

#[test]
fn attribute_on_expansion_is_rejected() {
    let kinds = error_kinds("data wide(\n  @bits(3)\n  *Base,\n)\n");
    assert_eq!(kinds.first(), Some(&SyntaxErrorKind::AttributeOnExpansion));
    let kinds = error_kinds("data wide {\n  @bits(3)\n  **Base\n}\n");
    assert_eq!(kinds.first(), Some(&SyntaxErrorKind::AttributeOnExpansion));
}

#[test]
fn component_attributes_contribute_to_structural_hash() {
    use std::hash::Hasher;
    use telos_ast::structural_hash::StructuralHash;
    use telos_type_meta::stable_hash::StableHasher;
    let fingerprint = |source: &str| {
        let definition = data(source);
        let mut hasher = StableHasher::new();
        definition.hash_structure(&mut hasher);
        hasher.finish()
    };
    assert_ne!(fingerprint("data p(@bits(3) flags: Int)\n"), fingerprint("data p(@bits(5) flags: Int)\n"));
    assert_ne!(fingerprint("data p(@bits(3) flags: Int)\n"), fingerprint("data p(flags: Int)\n"));
    assert_eq!(
        fingerprint("data p(@bits(3) flags: Int)\n"),
        fingerprint("data p(\n  @bits(3)\n  flags: Int\n)\n")
    );
}

fn first_member_attribute(source: &str) -> telos_ast::ast::Attribute {
    let definition = class(source);
    let ClassMember::Method(method) = &definition.members[0] else {
        panic!("expected method");
    };
    method.attributes[0].clone()
}

#[test]
fn labeled_attribute_arguments_use_the_call_pack() {
    // ATTR-ARGS-CALL-PACK.
    let attribute = first_member_attribute("class Job {\n  @retry(every: 13s, maximum: 5)\n  run() -> Int { 1 }\n}\n");
    assert_eq!(attribute.kind, AttrKind::User("retry".to_string()));
    assert_eq!(attribute.arguments.len(), 2);
    let labels: Vec<_> = attribute
        .arguments
        .iter()
        .map(|item| match item {
            PackItem::Labeled {
                label: PackLabel::Static { text, .. },
                ..
            } => text.clone(),
            other => panic!("expected labeled item, got {other:?}"),
        })
        .collect();
    assert_eq!(labels, ["every", "maximum"]);
    assert!(attribute.args.is_empty(), "positional projection excludes labeled items");
}

#[test]
fn attribute_arguments_mix_positional_then_labeled_across_lines() {
    let attribute = first_member_attribute("class Job {\n  @cache(\n    \"key\",\n    expiresAfter: 5m,\n  )\n  run() -> Int { 1 }\n}\n");
    assert_eq!(attribute.arguments.len(), 2);
    assert!(matches!(attribute.arguments[0], PackItem::Positional { .. }));
    assert!(matches!(attribute.arguments[1], PackItem::Labeled { .. }));
    assert_eq!(attribute.args.len(), 1);
}

#[test]
fn positional_after_labeled_attribute_argument_is_rejected() {
    assert!(!error_kinds("class Job {\n  @retry(every: 1, 2)\n  run() -> Int { 1 }\n}\n").is_empty());
}

#[test]
fn numeric_suffix_in_attribute_is_ordinary_call_sugar() {
    // ATTR-SUFFIX-ORDINARY: `13s ≡ s(13)`, resolved lexically like any call.
    let attribute = first_member_attribute("class Job {\n  @retry(every: 13s)\n  run() -> Int { 1 }\n}\n");
    let PackItem::Labeled { value, .. } = &attribute.arguments[0] else {
        panic!("expected labeled item");
    };
    let Expr::UnqualifiedCall(call) = value else {
        panic!("suffix desugars to an unqualified call, got {value:?}");
    };
    assert_eq!(call.name, "s");
    assert!(matches!(&call.args[..], [PackItem::Positional { expr: Expr::Int { digits, .. }, .. }] if digits == "13"));
}

#[test]
fn builtin_attributes_are_positional_only() {
    let kinds = error_kinds("class Account {\n  @requires(condition: true)\n  run() -> Int { 1 }\n}\n");
    assert_eq!(kinds, [SyntaxErrorKind::BuiltinAttributePositionalOnly { name: "requires".to_string() }]);
}

#[test]
fn retired_construct_attribute_is_an_ordinary_parse_error() {
    let kinds = error_kinds("@construct\nclass Point {\n  _x: Int\n}\n");
    assert!(!kinds.is_empty());
    assert!(
        kinds
            .iter()
            .all(|kind| !matches!(kind, SyntaxErrorKind::Message(message) if message.contains("attr.retired")))
    );
}

fn generated_impls(source: &str) -> Vec<telos_ast::ast::ImplDef> {
    let program = parse_source(source, 0).unwrap_or_else(|error| panic!("{source:?} parses: {error}"));
    program
        .statements
        .into_iter()
        .filter_map(|statement| match statement {
            Statement::Impl(definition) => Some(definition),
            _ => None,
        })
        .collect()
}

fn implemented_trait(definition: &telos_ast::ast::ImplDef) -> String {
    let telos_ast::ast::ImplKind::Conformance { trait_refs, .. } = &definition.kind else {
        panic!("expected a conformance");
    };
    trait_refs[0].origin_symbol_ref().expect("trait path").leaf_name().to_string()
}

fn conformance_subjects(definition: &telos_ast::ast::ImplDef) -> Vec<(String, String)> {
    definition
        .where_clause
        .iter()
        .flat_map(|clause| &clause.constraints)
        .filter_map(|constraint| match constraint {
            telos_ast::ast::GenericConstraintSyntax::Conforms { subject, bounds, .. } => Some((
                subject.origin_symbol_ref()?.leaf_name().to_string(),
                bounds[0].trait_type.origin_symbol_ref()?.leaf_name().to_string(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn deriving_eq_elaborates_one_conformance_with_component_evidence() {
    // ATTR-DERIVING-EXPLICIT + DERIVE-EQ: evidence per logical component.
    let impls = generated_impls("data point(x: Int, label: String) deriving Eq\n");
    assert_eq!(impls.len(), 1);
    assert_eq!(implemented_trait(&impls[0]), "Eq");
    assert!(impls[0].members.is_empty(), "Eq reuses the structural `==` route (EQ-LAW)");
    assert_eq!(conformance_subjects(&impls[0]), [("Int".into(), "Eq".into()), ("String".into(), "Eq".into())]);
}

#[test]
fn no_deriving_clause_means_no_conformance() {
    // ATTR-DERIVING-EXPLICIT: data shape alone never implies Eq/Hash.
    assert!(generated_impls("data point(x: Int, y: Int)\n").is_empty());
    assert!(generated_impls("class Point {\n  _x: Int\n} deriving Init\n").is_empty());
}

#[test]
fn hash_does_not_imply_eq() {
    // HASH-NO-EQ-SUPER.
    let impls = generated_impls("data key(id: Int) deriving Hash\n");
    assert_eq!(impls.len(), 1);
    assert_eq!(implemented_trait(&impls[0]), "Hash");
    assert_eq!(conformance_subjects(&impls[0]), [("Int".into(), "Hash".into())]);
    let [telos_ast::ast::ImplMember::Behavior(telos_ast::ast::BehaviorMember::Getter(getter))] = impls[0].members.as_slice() else {
        panic!("Hash derivation supplies one `hash` getter witness");
    };
    assert_eq!(getter.name, "hash");
}

#[test]
fn derivation_request_order_does_not_change_elaboration() {
    // ATTR-DERIVATION-SET.
    let mut left: Vec<_> = generated_impls("data p(_ x: Int) deriving (Eq, Hash)\n")
        .iter()
        .map(implemented_trait)
        .collect();
    let mut right: Vec<_> = generated_impls("data p(_ x: Int) deriving (Hash, Eq)\n")
        .iter()
        .map(implemented_trait)
        .collect();
    left.sort();
    right.sort();
    assert_eq!(left, ["Eq", "Hash"]);
    assert_eq!(left, right);
}

#[test]
fn generic_derivation_is_conditional_on_component_evidence() {
    let impls = generated_impls("data box<T> where T |= Clone (_ value: T) deriving Eq\n");
    assert_eq!(impls[0].generic_parameters.len(), 1);
    assert_eq!(
        conformance_subjects(&impls[0]),
        [("T".into(), "Clone".into()), ("T".into(), "Eq".into())],
        "declared where-clause is preserved and each component adds its evidence"
    );
}

#[test]
fn sum_eq_collects_every_case_component() {
    let impls = generated_impls("data shape {\n  Circle(_ radius: Float)\n  Rect { w: Int, h: Int }\n  Empty\n} deriving Eq\n");
    assert_eq!(
        conformance_subjects(&impls[0]),
        [("Float".into(), "Eq".into()), ("Int".into(), "Eq".into()), ("Int".into(), "Eq".into())]
    );
}

#[test]
fn component_attributes_never_originate_conformance() {
    // ATTR-DERIVING-AUTHORITY: `@bits` contributes no conformance.
    assert!(generated_impls("data packet(@bits(3) flags: Int)\n").is_empty());
    assert_eq!(generated_impls("data packet(@bits(3) flags: Int) deriving Eq\n").len(), 1);
}

#[test]
fn identity_class_derives_root_identity_witnesses() {
    let impls = generated_impls("class Session {\n  _id: Int\n} deriving (Init, Eq, Hash)\n");
    let names: Vec<_> = impls.iter().map(implemented_trait).collect();
    assert_eq!(names, ["Eq", "Hash"]);
    assert!(
        impls
            .iter()
            .all(|definition| definition.members.is_empty() && definition.where_clause.is_none())
    );
}

#[test]
fn class_with_custom_equality_cannot_derive_identity_evidence() {
    let source = "class Money {\n  _cents: Int\n  ==(_ other: Any) -> Bool = true\n} deriving (Eq, Hash)\n";
    let codes: Vec<_> = error_kinds(source).iter().map(|kind| kind.code()).collect();
    assert_eq!(codes, ["attr.deriving.inapplicable", "attr.deriving.inapplicable"]);
}

#[test]
fn unknown_and_inapplicable_derivations_are_rejected() {
    assert_eq!(
        error_kinds("data p(_ x: Int) deriving Ord\n"),
        [SyntaxErrorKind::UnknownDerivation { name: "Ord".into() }]
    );
    assert_eq!(error_kinds("data p(_ x: Int) deriving Init\n")[0].code(), "attr.deriving.inapplicable");
    assert_eq!(error_kinds("data p(*Base) deriving Eq\n")[0].code(), "attr.deriving.inapplicable");
    assert_eq!(error_kinds("data d {\n  A\n  B\n} deriving Hash\n")[0].code(), "attr.deriving.inapplicable");
}
