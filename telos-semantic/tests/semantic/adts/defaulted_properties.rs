//! Defaulted properties declared in a data body contribute to product identity.

use super::support::analyze_adt;
use telos_semantic::identity::DeclarationId;

#[test]
fn defaulted_data_body_property_is_published_as_a_value_component() {
    let case = analyze_adt(
        r#"
data Version(major: Int) {
    other: Int = 10
}
"#,
    );
    let owner = DeclarationId::new(case.module.clone(), "Version".into());
    let info = case
        .analysis
        .snapshot
        .data_semantics
        .data_info(&owner)
        .expect("Version data product")
        .as_ref();

    assert_eq!(info.components.len(), 2, "the defaulted property contributes to structural value identity");
    assert_eq!(info.components[0].local_name.as_ref(), "major");
    assert_eq!(info.components[0].id.index, 0);
    assert_eq!(info.components[1].local_name.as_ref(), "other");
    assert_eq!(info.components[1].id.index, 1);
}
