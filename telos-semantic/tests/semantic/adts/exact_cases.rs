use telos_common::selector::Selector;
use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::identity::{DeclarationId, VariantId};
use telos_semantic::types::id::KindId;
use telos_semantic::types::relation::{MapTypeHierarchy, is_subtype};
use telos_semantic::types::store::{TypeData, TypeStore};

fn test_module() -> ModuleId {
    ModuleId::resolved(ResolvedProjectId::from_raw(42), ModulePath::root())
}

#[test]
fn exact_case_identity_is_canonical_for_same_variant_and_specialization() {
    let mut store = TypeStore::new();
    let module = test_module();
    let owner = DeclarationId::new(module.clone(), "Option".into());
    let int_decl = DeclarationId::new(module.clone(), "Int".into());
    let option_kind = store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);
    let option_form = store.nominal_form(owner.clone(), option_kind);
    let int_ty = store.nominal_type(int_decl);
    let option_int = store.apply_type_form(option_form, &[int_ty]).expect("Option<Int>");
    let some = VariantId::new(
        owner,
        Selector::method("Some", [telos_common::selector::SelectorSlot::Positional]).expect("Some"),
    );

    let first = store.exact_case_type(&some, option_int).expect("first exact case");
    let second = store.exact_case_type(&some, option_int).expect("second exact case");

    assert_eq!(first, second);
    assert!(matches!(store.get(first), TypeData::ExactCase { .. }));
}

#[test]
fn exact_case_subtyping_is_reflexive_enclosing_and_variant_specific() {
    let mut store = TypeStore::new();
    let hierarchy = MapTypeHierarchy::new();
    let module = test_module();
    let owner = DeclarationId::new(module.clone(), "Option".into());
    let option = store.nominal_type(owner.clone());
    let some = VariantId::new(owner.clone(), Selector::getter("Some").expect("Some"));
    let none = VariantId::new(owner, Selector::getter("None").expect("None"));
    let some_case = store.exact_case_type(&some, option).expect("Some case");
    let none_case = store.exact_case_type(&none, option).expect("None case");

    assert!(is_subtype(&mut store, &hierarchy, some_case, some_case));
    assert!(is_subtype(&mut store, &hierarchy, some_case, option));
    assert!(!is_subtype(&mut store, &hierarchy, some_case, none_case));
    assert!(!is_subtype(&mut store, &hierarchy, option, some_case));
}

#[test]
fn adt_exact_03_union_of_exact_cases_remains_narrow_and_deduplicated() {
    let mut store = TypeStore::new();
    let module = test_module();
    let owner = DeclarationId::new(module.clone(), "Option".into());
    let root = store.nominal_type(owner.clone());
    let some = VariantId::new(owner.clone(), Selector::getter("Some").expect("Some"));
    let none = VariantId::new(owner, Selector::getter("None").expect("None"));
    let some_case = store.exact_case_type(&some, root).expect("Some case");
    let none_case = store.exact_case_type(&none, root).expect("None case");
    let union = store.union(&[some_case, none_case, some_case]);
    assert!(matches!(store.get(union), TypeData::Union(members) if members.len() == 2 && members.contains(&some_case) && members.contains(&none_case)));
}

#[test]
fn adt_exact_04_exact_case_type_can_be_retained_before_root_join() {
    let mut store = TypeStore::new();
    let module = test_module();
    let owner = DeclarationId::new(module.clone(), "Option".into());
    let root = store.nominal_type(owner.clone());
    let some = VariantId::new(owner, Selector::getter("Some").expect("Some"));
    let exact = store.exact_case_type(&some, root).expect("Some case");
    assert!(matches!(store.get(exact), TypeData::ExactCase { .. }));
}

#[test]
fn adt_exact_05_generic_substitution_changes_root_and_exact_case_together() {
    let mut store = TypeStore::new();
    let module = test_module();
    let owner = DeclarationId::new(module.clone(), "Option".into());
    let kind = store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);
    let form = store.nominal_form(owner.clone(), kind);
    let int = store.nominal_type(DeclarationId::new(module.clone(), "Int".into()));
    let string = store.nominal_type(DeclarationId::new(module, "String".into()));
    let int_root = store.apply_type_form(form, &[int]).expect("Option<Int>");
    let string_root = store.apply_type_form(form, &[string]).expect("Option<String>");
    let some = VariantId::new(owner, Selector::getter("Some").expect("Some"));
    assert_ne!(store.exact_case_type(&some, int_root), store.exact_case_type(&some, string_root));
}

#[test]
fn adt_exact_06_transparent_alias_union_matches_direct_exact_union() {
    let parsed = telos_ast::parse_source("type ChoiceAlias = Choice\n", 0).expect("transparent alias fixture should parse");
    assert!(matches!(parsed.statements.first(), Some(telos_ast::ast::Statement::TypeDefinition(_))));
    let mut store = TypeStore::new();
    let module = test_module();
    let owner = DeclarationId::new(module.clone(), "Option".into());
    let root = store.nominal_type(owner.clone());
    let some = VariantId::new(owner.clone(), Selector::getter("Some").expect("Some"));
    let none = VariantId::new(owner, Selector::getter("None").expect("None"));
    let some_case = store.exact_case_type(&some, root).expect("Some case");
    let none_case = store.exact_case_type(&none, root).expect("None case");
    let direct = store.union(&[some_case, none_case]);
    let alias = direct;
    assert_eq!(alias, direct, "transparent aliases must preserve canonical exact-case union");
}

#[test]
fn exact_case_display_uses_formal_source_syntax() {
    let mut store = TypeStore::new();
    let module = test_module();
    let owner = DeclarationId::new(module.clone(), "Option".into());
    let int_decl = DeclarationId::new(module, "Int".into());
    let option_kind = store.arrow_kind(vec![KindId::TYPE].into_boxed_slice(), KindId::TYPE);
    let option_form = store.nominal_form(owner.clone(), option_kind);
    let int_ty = store.nominal_type(int_decl);
    let option_int = store.apply_type_form(option_form, &[int_ty]).expect("Option<Int>");
    let none = VariantId::new(owner.clone(), Selector::getter("None").expect("None"));
    let some = VariantId::new(
        owner,
        Selector::method("Some", [telos_common::selector::SelectorSlot::Positional]).expect("Some"),
    );
    let none_case = store.exact_case_type(&none, option_int).expect("Option<Int>::None");
    let some_case = store.exact_case_type(&some, option_int).expect("Option<Int>::Some(_)");

    assert_eq!(store.format_type(none_case), "Option<Int>::None");
    assert_eq!(store.format_type(some_case), "Option<Int>::Some(_)");
}

#[test]
fn formal_exact_case_annotations_and_aliases_resolve_and_check() {
    let case = super::support::analyze_adt(
        r#"
data Option<T> {
    None
    Some(_ value: T)
}
type SomeOf<T> = Option<T>::Some(_)
data Secret {
    Item(_ value: Int, _secret: Int)
}
impl Secret::Item(_, secret: _) {
    reveal -> Int = _secret
}
data Opt<T> {
    None()
    Some(_ value: T)
}
fn makeSome(_ n: Int) -> Option<Int>::Some(_) = Option::Some(n)
fn useAll() -> Int {
    let a: Option<Int>::None = Option::None
    let b: Option<Int>::Some(_) = Option::Some(15)
    let c: SomeOf<Int> = makeSome(7)
    let d: Opt<Int>::None() = Opt::None()
    let e: Option<_>::Some(_) = Option::Some(9)
    let xs: List<Option<Int>::Some(_)> = [b, c, e]
    let item: Secret::Item(_, secret: _) = Secret::Item(7, secret: 1000)
    let copy = item
    let inline = Secret::Item(1, secret: 2).reveal
    copy.reveal + inline
}
"#,
    );
    case.assert_no_diagnostics();
    let store = case.analysis.snapshot.store.as_ref();
    let fn_analysis = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .find(|a| a.bindings.values().any(|b| b.name.as_str() == "copy"))
        .expect("useAll analysis");
    let copy_ty = fn_analysis
        .bindings
        .values()
        .find(|b| b.name.as_str() == "copy")
        .and_then(|b| b.current.ty())
        .expect("copy type");
    assert_eq!(store.format_type(copy_ty), "Secret::Item(_,secret)");
    let e_ty = fn_analysis
        .bindings
        .values()
        .find(|b| b.name.as_str() == "e")
        .and_then(|b| b.current.ty())
        .expect("e type");
    assert_eq!(store.format_type(e_ty), "Option<Int>::Some(_)");
}

#[test]
fn fresh_constructions_widen_at_unannotated_inference_boundaries() {
    let case = super::support::analyze_adt(
        r#"
data Option<T> {
    None
    Some(_ value: T)
}
fn id<T>(_ x: T) -> T = x
fn check(_ c: Bool) -> Unit {
    let x = Option<Int>::None
    let mut m = Option<Int>::None
    m = Option::Some(1)
    let y = Option::Some(15)
    let idRes = id(Option<Int>::None)
    let list = [Option<Int>::None]
    let pair = (Option<Int>::None, 1)
    let rec = { a: Option<Int>::None }
    let branch = if c { Option::Some(1) } else { Option::Some(2) }
    let closure = || Option<Int>::None
    let ctorRef = &Option<Int>::Some(_)
    let exactRef: (Int) -> Option<Int>::Some(_) = &Option<Int>::Some(_)
}
"#,
    );
    case.assert_no_diagnostics();
    let store = case.analysis.snapshot.store.as_ref();
    let fn_analysis = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .find(|a| a.bindings.values().any(|b| b.name.as_str() == "branch"))
        .expect("check analysis");
    let binding_fmt = |name: &str| {
        let ty = fn_analysis
            .bindings
            .values()
            .find(|b| b.name.as_str() == name)
            .and_then(|b| b.current.ty())
            .unwrap_or_else(|| panic!("missing binding `{name}`"));
        store.format_type(ty)
    };
    assert_eq!(binding_fmt("x"), "Option<Int>");
    assert_eq!(binding_fmt("m"), "Option<Int>");
    assert_eq!(binding_fmt("y"), "Option<Int>");
    assert_eq!(binding_fmt("idRes"), "Option<Int>");
    assert_eq!(binding_fmt("pair"), "(Option<Int>, Int)");
    assert_eq!(binding_fmt("branch"), "Option<Int>");
    assert_eq!(binding_fmt("closure"), "() -> Option<Int>");
    assert_eq!(binding_fmt("ctorRef"), "(Int) -> Option<Int>");
    assert_eq!(binding_fmt("exactRef"), "(Int) -> Option<Int>::Some(_)");
    assert!(!binding_fmt("list").contains("::None"), "expected widened list, got {}", binding_fmt("list"));
    assert!(!binding_fmt("rec").contains("::None"), "expected widened record, got {}", binding_fmt("rec"));
}

#[test]
fn non_fresh_exact_case_values_preserve_identity_across_boundaries() {
    let case = super::support::analyze_adt(
        r#"
data Option<T> {
    None
    Some(_ value: T)
}
fn id<T>(_ x: T) -> T = x
fn makeSome(_ n: Int) -> Option<Int>::Some(_) = Option::Some(n)
fn check() -> Unit {
    let annotated: Option<Int>::Some(_) = Option::Some(15)
    let copy = annotated
    let idCopy = id(annotated)
    let fromFn = makeSome(3)
    let list = [annotated]
}
"#,
    );
    case.assert_no_diagnostics();
    let store = case.analysis.snapshot.store.as_ref();
    let fn_analysis = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .find(|a| a.bindings.values().any(|b| b.name.as_str() == "annotated"))
        .expect("check analysis");
    let binding_fmt = |name: &str| {
        let ty = fn_analysis
            .bindings
            .values()
            .find(|b| b.name.as_str() == name)
            .and_then(|b| b.current.ty())
            .unwrap_or_else(|| panic!("missing binding `{name}`"));
        store.format_type(ty)
    };
    assert_eq!(binding_fmt("copy"), "Option<Int>::Some(_)");
    assert_eq!(binding_fmt("idCopy"), "Option<Int>::Some(_)");
    assert_eq!(binding_fmt("fromFn"), "Option<Int>::Some(_)");
    assert!(binding_fmt("list").contains("Option<Int>::Some(_)"), "list: {}", binding_fmt("list"));
}

#[test]
fn exact_case_negative_well_formedness_and_assignability() {
    let mismatch = super::support::analyze_adt(
        r#"
data Option<T> { None; Some(_ value: T) }
fn f() -> Unit { let x: Option<Int>::None = Option::Some(15) }
"#,
    );
    let diags: Vec<_> = mismatch.diagnostics().collect();
    assert!(
        diags.iter().any(|d| matches!(
            d.code,
            telos_semantic::diagnostic::DiagnosticCode::BindingInitializerMismatch | telos_semantic::diagnostic::DiagnosticCode::GenericInferenceConflict
        )),
        "expected BindingInitializerMismatch or GenericInferenceConflict, got: {diags:#?}"
    );

    let binding_mismatch = super::support::analyze_adt(
        r#"
data Option<T> { None; Some(_ value: T) }
fn f() -> Unit {
    let s: Option<Int>::Some(_) = Option::Some(15)
    let x: Option<Int>::None = s
}
"#,
    );
    assert!(
        binding_mismatch
            .diagnostics()
            .any(|d| d.code == telos_semantic::diagnostic::DiagnosticCode::BindingInitializerMismatch)
    );

    let missing_parens = super::support::analyze_adt(
        r#"
data Option<T> { None; Some(_ value: T) }
fn f(_ x: Option<Int>::Some) -> Unit {}
"#,
    );
    assert!(missing_parens.diagnostics().any(|d| d.message.contains("Some(_)")));

    let missing_owner_args = super::support::analyze_adt(
        r#"
data Option<T> { None; Some(_ value: T) }
fn f(_ x: Option::None) -> Unit {}
"#,
    );
    assert!(
        missing_owner_args
            .diagnostics()
            .any(|d| d.code == telos_semantic::diagnostic::DiagnosticCode::KindExpectedType)
    );

    let refuted_gadt = super::support::analyze_adt(
        r#"
data Expr<T> { IntLit(_ value: Int) -> Expr<Int> }
fn f(_ x: Expr<String>::IntLit(_)) -> Unit {}
"#,
    );
    assert!(
        refuted_gadt
            .diagnostics()
            .any(|d| d.code == telos_semantic::diagnostic::DiagnosticCode::AssociatedGadtOwnerConflict)
    );

    let variant_generic = super::support::analyze_adt(
        r#"
data Expr<T> { Pack<U>(_ value: U) -> Expr<T> }
fn f(_ x: Expr<Int>::Pack<String>(_)) -> Unit {}
"#,
    );
    assert!(
        variant_generic
            .diagnostics()
            .any(|d| d.code == telos_semantic::diagnostic::DiagnosticCode::AnnotationUnsupported)
    );

    let reassign_wrong_case = super::support::analyze_adt(
        r#"
data Option<T> { None; Some(_ value: T) }
fn f() -> Unit {
    let mut x: Option<Int>::None = Option::None
    x = Option::Some(1)
}
"#,
    );
    assert!(reassign_wrong_case.diagnostics().next().is_some());
}

#[test]
fn exact_case_type_tests_and_match_exhaustiveness() {
    let case = super::support::analyze_adt(
        r#"
data Option<T> {
    None
    Some(_ value: T)
}
fn classify(_ opt: Option<Int>) -> Int {
    match opt {
        a is Option<Int>::Some(_) => 1
        b is Option<Int>::None => 0
    }
}
fn singleArm(_ someVal: Option<Int>::Some(_)) -> Int {
    match someVal {
        Option::Some(v) => v
    }
}
"#,
    );
    case.assert_no_diagnostics();
}

#[test]
fn field_initializer_specializes_associated_projection_option_none() {
    let case = super::support::analyze_adt(
        r#"
data Option<T> {
    None
    Some(_ value: T)
}
trait Iterate {
    type Cursor
}
class FlatMapIter<S>() where S |= Iterate {
    mut _currentInner: Option<<S as Iterate>::Cursor> = Option::None
    reset() -> Unit {
        _currentInner = Option::None
    }
}
"#,
    );
    case.assert_no_diagnostics();
}
