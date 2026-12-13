//! Typed testing registrations and transitional source-marker diagnostics.
//!
//! Runtime/catalog registration is derived from the typed key published by a
//! library-owned `RegistrationDerive` hook, not from the spelling of the
//! attribute that triggered the hook. Common policy attributes (`@tag`,
//! `@timeout`, `@isolate`, `@skip`) publish typed policy contributions that are
//! folded deterministically per primary registration.
//!
//! Registration authority is the resolved framework project plus the typed
//! publication; result shape is checked against the published callable signature.
//! Exact artifact imports reconstruct the same product without replaying hooks.

use crate::attribute_analysis::{AttributeAnalysisContext, AttributeArgumentSite, AttributedMemberKind};
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{CallableId, DeclarationId, ModuleId};
use crate::static_value::StaticValueRef;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Reconstructs catalog-only registrations against the canonical imported
/// callable-signature table and persisted privileged attribute policies.
/// When private `TEST_ENTRIES` bindings (`entry_bindings`) are present, each
/// row resolves directly through its exact `TestEntryId -> CallableId` binding
/// and cross-checks descriptive catalog fields rather than searching by text.
/// Catalog rows deliberately do not manufacture executable attribute values or
/// source ranges, and never replay attribute hooks.
#[allow(clippy::too_many_arguments)]
pub fn import_catalog_product(
    catalog: &telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2,
    entry_bindings: Option<&BTreeMap<telos_compiler_artifact::test_catalog_v2::TestEntryId, CallableId>>,
    signatures: &crate::signature::CallableSignatureTable,
    store: &crate::types::store::TypeStore,
    authority: &TestingPackageAuthority,
    privileged: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_staging::PrivilegedAttributeApplication>>,
    values: &crate::static_value::StaticValueStore,
    limits: &telos_compiler_artifact::limits::ValidationLimits,
) -> Result<TestRegistrationProduct, telos_compiler_artifact::error::ArtifactError> {
    catalog.validate(limits)?;
    let invalid = |message: String| {
        telos_compiler_artifact::error::ArtifactError::Validation(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity(message))
    };
    // Exact private entries prove callable identity, not that the compiler
    // actually admitted a typed registration. Reconstruct the registration
    // product from persisted hook publications, without replaying a hook.
    let canonical = if let Some(bindings) = entry_bindings {
        if bindings.len() != catalog.registrations.len() || bindings.values().collect::<BTreeSet<_>>().len() != bindings.len() {
            return Err(invalid("private test entries must bind each registration to a distinct callable".into()));
        }
        let product = fold_registration_applications(
            authority,
            privileged.iter().map(|(id, app)| (id, app.range, app.as_ref())),
            signatures,
            values,
            store,
        );
        if let Some(issue) = product.issues.first() {
            return Err(invalid(format!("imported testing publication is invalid: {}", issue.message)));
        }
        if product.entries.len() != catalog.registrations.len() {
            return Err(invalid("test catalog does not cover the canonical typed registration product".into()));
        }
        Some(product)
    } else {
        None
    };
    let canonical_by_callable = canonical
        .as_ref()
        .map(|product| product.entries.iter().map(|entry| (entry.callable.clone(), entry)).collect::<BTreeMap<_, _>>());
    let mut entries = Vec::with_capacity(catalog.registrations.len());
    for row in &catalog.registrations {
        let (selector_text, local) = crate::identity::split_source_callable_selector(&row.selector).ok_or_else(|| {
            telos_compiler_artifact::error::ArtifactError::Validation(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                "test catalog v2 callable selector has malformed local identity".into(),
            ))
        })?;
        let (callable, signature) = if let Some(bindings) = entry_bindings {
            let callable = bindings.get(&row.entry_id).ok_or_else(|| {
                telos_compiler_artifact::error::ArtifactError::Validation(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                    "test catalog v2 entry is missing its private callable authority binding".into(),
                ))
            })?;
            let signature = signatures.get(callable).ok_or_else(|| {
                telos_compiler_artifact::error::ArtifactError::Validation(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                    "test entry authority callable does not exist in imported signature table".into(),
                ))
            })?;
            let rendered_module = callable.module().path.components().iter().map(|c| c.as_str()).collect::<Vec<_>>().join("/");
            if callable.local != local
                || callable.selector.encode() != selector_text
                || rendered_module != row.module
                || signature.owner.name.as_ref() != row.owner
                || signature.parameters.len() != row.parameter_count as usize
            {
                return Err(telos_compiler_artifact::error::ArtifactError::Validation(
                    telos_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                        "test catalog v2 descriptive row disagrees with its exact private callable authority".into(),
                    ),
                ));
            }
            (callable, signature)
        } else {
            let mut matches = signatures.iter().filter(|(callable, signature)| {
                callable.local == local
                    && callable.selector.encode() == selector_text
                    && callable.module().path.components().iter().map(|c| c.as_str()).collect::<Vec<_>>().join("/") == row.module
                    && signature.owner.name.as_ref() == row.owner
                    && signature.parameters.len() == row.parameter_count as usize
            });
            let Some((callable, signature)) = matches.next() else {
                return Err(telos_compiler_artifact::error::ArtifactError::Validation(
                    telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("test catalog v2 callable does not resolve canonically".into()),
                ));
            };
            if matches.next().is_some() {
                return Err(telos_compiler_artifact::error::ArtifactError::Validation(
                    telos_compiler_artifact::error::ValidationError::ReferentialIntegrity("test catalog v2 callable identity is ambiguous".into()),
                ));
            }
            (callable, signature)
        };
        let kind = match row.kind {
            telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test => TestRegistrationKind::Test,
            telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Example => TestRegistrationKind::Example,
            telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property => TestRegistrationKind::Property,
            telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Bench => TestRegistrationKind::Bench,
        };
        if let Err((_code, message)) = validate_primary_registration_shape(kind, callable, signature, store) {
            return Err(telos_compiler_artifact::error::ArtifactError::Validation(
                telos_compiler_artifact::error::ValidationError::ReferentialIntegrity(format!(
                    "test catalog v2 registration violates callable shape contract: {message}"
                )),
            ));
        }
        let policy = EffectiveTestPolicy {
            tags: row.tags.iter().cloned().map(Into::into).collect::<Vec<Box<str>>>().into(),
            timeout_nanoseconds: row.timeout_nanoseconds,
            isolation: row.isolation.map(|isolation| match isolation {
                telos_compiler_artifact::test_catalog_v2::TestIsolationV2::InProcess => TestIsolation::InProcess,
                telos_compiler_artifact::test_catalog_v2::TestIsolationV2::VirtualMachine => TestIsolation::VirtualMachine,
                telos_compiler_artifact::test_catalog_v2::TestIsolationV2::Subprocess => TestIsolation::Subprocess,
            }),
            skip_reason: row.skip_reason.as_deref().map(Into::into),
        };
        let property_policy = if let Some(canonical) = &canonical_by_callable {
            let entry = canonical
                .get(callable)
                .ok_or_else(|| invalid("private test entry has no authorized typed registration publication".into()))?;
            if entry.kind != kind || entry.occurrence != row.occurrence || entry.parameter_count != row.parameter_count as usize || entry.policy != policy {
                return Err(invalid("public test catalog disagrees with canonical typed registration or policy".into()));
            }
            entry.property_policy.clone()
        } else if kind == TestRegistrationKind::Property {
            // Explicit catalog-only compatibility. Modern private entries
            // always use the complete registration fold above.
            let policy = extract_property_policy_for_callable_strict(authority, privileged, values, callable).map_err(&invalid)?;
            if policy.parameter_strategies.keys().any(|&index| index >= row.parameter_count) {
                return Err(invalid("imported property strategy index exceeds callable parameter count".into()));
            }
            if row.parameter_count > 1
                && policy.explicit_examples.iter().any(|&example| {
                    !matches!(
                        values.get(example),
                        Ok(crate::static_value::StaticValueData::Tuple(tuple_id))
                            if values.get_tuple(*tuple_id).is_ok_and(|items| items.len() == row.parameter_count as usize)
                    )
                })
            {
                return Err(invalid("imported property example has incorrect tuple arity".into()));
            }
            policy
        } else {
            EffectivePropertyPolicy::default()
        };
        entries.push(TestRegistration {
            kind,
            callable: callable.clone(),
            module: callable.module().clone(),
            owner: signature.owner.clone(),
            source: None,
            occurrence: row.occurrence,
            key: None,
            metadata: None,
            parameter_count: row.parameter_count as usize,
            policy,
            property_policy,
        });
    }
    Ok(TestRegistrationProduct {
        entries: entries.into(),
        issues: Arc::from([]),
    })
}

#[cfg(test)]
mod import_tests {
    use super::*;

    #[test]
    fn imported_catalog_rejects_unknown_callable_before_publication() {
        let catalog = telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2::from_entries(
            [0; 32],
            [(
                telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test,
                "pkg/mod".into(),
                "Missing".into(),
                "run()".into(),
                0,
                0,
            )],
        );
        let signatures = crate::signature::CallableSignatureTable::new();
        let store = crate::types::store::TypeStore::new();
        let authority = TestingPackageAuthority::default();
        let privileged = BTreeMap::new();
        let values = crate::static_value::StaticValueStore::default();
        let result = import_catalog_product(
            &catalog,
            None,
            &signatures,
            &store,
            &authority,
            &privileged,
            &values,
            &telos_compiler_artifact::limits::ValidationLimits::default(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn imported_catalog_rejects_illegal_callable_shape_on_corrupt_artifact() {
        let store = crate::types::store::TypeStore::new();
        let module = ModuleId::universe_root();
        let owner = DeclarationId::new(module.clone(), "Suite".into());
        let selector = telos_common::selector::Selector::method("badReturn", []).unwrap();
        let callable = CallableId::new(
            crate::identity::CallableOwnerId::Declaration(owner.clone()),
            selector.clone(),
            crate::identity::DispatchSide::Instance,
        );
        let signature = crate::signature::CallableSemanticSignature {
            callable: callable.clone(),
            owner,
            side: crate::identity::DispatchSide::Instance,
            selector: selector.clone(),
            generics: None,
            parameters: Box::new([]),
            declared_return: crate::declaration_type::DeclaredTypeFact::known(
                crate::types::parameter::TypeTerm::Canonical(store.any()),
                crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
            ),
            return_validation: crate::signature::ReturnContractValidation::Unchecked,
            inferred_return: None,
            source: None,
            implementation: telos_common::modifier::ImplementationKind::Native,
            native_id: None,
            effects: telos_native_meta::EffectSpec::Unknown,
            raises: telos_native_meta::RaisesSpec::Unknown,
            flow: telos_native_meta::ReturnFlowSpec::Value,
            lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
            is_final: false,
            is_intrinsic: false,
            static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
        };
        let mut signatures = crate::signature::CallableSignatureTable::new();
        signatures.insert(signature);

        let catalog = telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2::from_entries(
            [0; 32],
            [(
                telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test,
                "".into(),
                "Suite".into(),
                selector.encode(),
                0,
                0,
            )],
        );
        let authority = TestingPackageAuthority::default();
        let privileged = BTreeMap::new();
        let values = crate::static_value::StaticValueStore::default();
        let result = import_catalog_product(
            &catalog,
            None,
            &signatures,
            &store,
            &authority,
            &privileged,
            &values,
            &telos_compiler_artifact::limits::ValidationLimits::default(),
        );
        assert!(result.is_err(), "corrupt catalog row returning non-Unit must be rejected on import");
    }
}

/// Attribute name the compiler recognizes.
pub const TEST_ATTRIBUTE_NAME: &str = "test";
pub const EXAMPLE_ATTRIBUTE_NAME: &str = "example";
pub const BENCH_ATTRIBUTE_NAME: &str = "bench";
pub const PROPERTY_ATTRIBUTE_NAME: &str = "property";

/// Project identities authorized to supply compiler-known testing registrations.
///
/// The declaration path is not authority by itself: source packages can legally
/// contain modules and declarations with the same spelling as testkit or
/// Hypothesis. Source semantic analysis resolves the actual package projects
/// once and requires both that project identity and the expected declaration
/// path/name.
#[derive(Clone, Debug, Default)]
pub struct TestingPackageAuthority {
    testkit_projects: BTreeSet<telos_modules::ProjectIdentity>,
    hypothesis_projects: BTreeSet<telos_modules::ProjectIdentity>,
}

impl TestingPackageAuthority {
    pub fn from_projects(projects: &telos_modules::ProjectUniverse) -> Self {
        let mut authority = Self::default();
        for project_id in projects.testing_framework_projects(telos_modules::TestingFrameworkPackage::Testkit) {
            authority.testkit_projects.insert(telos_modules::ProjectIdentity::Resolved(project_id));
        }
        for project_id in projects.testing_framework_projects(telos_modules::TestingFrameworkPackage::Hypothesis) {
            authority.hypothesis_projects.insert(telos_modules::ProjectIdentity::Resolved(project_id));
        }
        authority
    }

    fn owns_testkit(&self, declaration: &DeclarationId) -> bool {
        self.testkit_projects.contains(&declaration.module.project)
    }

    fn owns_hypothesis(&self, declaration: &DeclarationId) -> bool {
        self.hypothesis_projects.contains(&declaration.module.project)
    }

    fn testkit_declaration(&self, declaration: &DeclarationId, module: &str, name: &str) -> bool {
        self.owns_testkit(declaration) && declaration_path(declaration) == module && declaration.name.as_ref() == name
    }

    fn hypothesis_declaration(&self, declaration: &DeclarationId, module: &str, name: &str) -> bool {
        self.owns_hypothesis(declaration) && declaration_path(declaration) == module && declaration.name.as_ref() == name
    }
}

/// Project-relative module of testkit that declares the `test` marker.
const TEST_MARKER_MODULE: &str = "registration";
const PROPERTY_MARKER_MODULE: &str = "property/property";

/// Whether `declaration` is testkit's `@test` marker type.
pub fn is_test_marker(declaration: &DeclarationId) -> bool {
    let components = declaration.module.path.components();
    declaration.name.as_ref() == TEST_ATTRIBUTE_NAME && components.len() == 1 && components[0].as_str() == TEST_MARKER_MODULE
}

/// Whether `declaration` is testkit's standalone `@example` marker type.
pub fn is_example_marker(declaration: &DeclarationId) -> bool {
    let components = declaration.module.path.components();
    declaration.name.as_ref() == EXAMPLE_ATTRIBUTE_NAME && components.len() == 1 && components[0].as_str() == TEST_MARKER_MODULE
}

/// Whether `declaration` is testkit's `@bench` marker type.
pub fn is_bench_marker(declaration: &DeclarationId) -> bool {
    let components = declaration.module.path.components();
    declaration.name.as_ref() == BENCH_ATTRIBUTE_NAME && components.len() == 1 && components[0].as_str() == TEST_MARKER_MODULE
}

/// Whether `declaration` is Hypothesis' library-defined `@property` marker.
pub fn is_property_marker(declaration: &DeclarationId) -> bool {
    let components = declaration.module.path.components();
    declaration.name.as_ref() == "property" && components.iter().map(|component| component.as_str()).collect::<Vec<_>>().join("/") == PROPERTY_MARKER_MODULE
}

pub fn is_test_marker_authorized(authority: &TestingPackageAuthority, declaration: &DeclarationId) -> bool {
    authority.testkit_declaration(declaration, TEST_MARKER_MODULE, TEST_ATTRIBUTE_NAME)
}

pub fn is_example_marker_authorized(authority: &TestingPackageAuthority, declaration: &DeclarationId) -> bool {
    authority.testkit_declaration(declaration, TEST_MARKER_MODULE, EXAMPLE_ATTRIBUTE_NAME)
}

pub fn is_bench_marker_authorized(authority: &TestingPackageAuthority, declaration: &DeclarationId) -> bool {
    authority.testkit_declaration(declaration, TEST_MARKER_MODULE, BENCH_ATTRIBUTE_NAME)
}

pub fn is_property_marker_authorized(authority: &TestingPackageAuthority, declaration: &DeclarationId) -> bool {
    authority.hypothesis_declaration(declaration, PROPERTY_MARKER_MODULE, PROPERTY_ATTRIBUTE_NAME)
}

#[cfg(test)]
mod testing_authority_tests {
    use super::*;
    use telos_modules::{ModuleComponent, ModulePath, ProjectIdentity, ResolvedProjectId};

    fn declaration(project: ProjectIdentity, module: &str, name: &str) -> DeclarationId {
        let path = ModulePath::from_components(
            module
                .split('/')
                .map(|component| ModuleComponent::from_identifier(component).expect("valid test component"))
                .collect::<Vec<_>>(),
        );
        DeclarationId::new(ModuleId { project, path }, name.into())
    }

    #[test]
    fn project_identity_is_required_for_testing_marker_authority() {
        let trusted = ProjectIdentity::Resolved(ResolvedProjectId::from_raw(101));
        let shadow = ProjectIdentity::Resolved(ResolvedProjectId::from_raw(102));
        let authority = TestingPackageAuthority {
            testkit_projects: [trusted].into_iter().collect(),
            hypothesis_projects: BTreeSet::new(),
        };

        let canonical = declaration(trusted, TEST_MARKER_MODULE, TEST_ATTRIBUTE_NAME);
        let spoof = declaration(shadow, TEST_MARKER_MODULE, TEST_ATTRIBUTE_NAME);

        assert!(
            is_test_marker(&spoof),
            "compatibility spelling recognizer demonstrates why project authority is required"
        );
        assert!(is_test_marker_authorized(&authority, &canonical));
        assert!(!is_test_marker_authorized(&authority, &spoof));
    }

    #[test]
    fn project_identity_is_required_for_hypothesis_authority() {
        let trusted = ProjectIdentity::Resolved(ResolvedProjectId::from_raw(201));
        let shadow = ProjectIdentity::Resolved(ResolvedProjectId::from_raw(202));
        let authority = TestingPackageAuthority {
            testkit_projects: BTreeSet::new(),
            hypothesis_projects: [trusted].into_iter().collect(),
        };

        let canonical = declaration(trusted, PROPERTY_MARKER_MODULE, PROPERTY_ATTRIBUTE_NAME);
        let spoof = declaration(shadow, PROPERTY_MARKER_MODULE, PROPERTY_ATTRIBUTE_NAME);

        assert!(
            is_property_marker(&spoof),
            "compatibility spelling recognizer demonstrates why project authority is required"
        );
        assert!(is_property_marker_authorized(&authority, &canonical));
        assert!(!is_property_marker_authorized(&authority, &spoof));
    }
}

const TEST_REGISTRATION_KEY_NAME: &str = "TestRegistrationKey";
const EXAMPLE_REGISTRATION_KEY_NAME: &str = "ExampleRegistrationKey";
const BENCH_REGISTRATION_KEY_NAME: &str = "BenchRegistrationKey";
const PROPERTY_REGISTRATION_KEY_NAME: &str = "PropertyRegistrationKey";
const PROPERTY_OPTIONS_KEY_NAME: &str = "PropertyOptionsKey";
const PROPERTY_OPTIONS_METADATA_NAME: &str = "PropertyOptionsMetadata";
const PROPERTY_EXAMPLE_KEY_NAME: &str = "PropertyExampleKey";
const PROPERTY_EXAMPLE_METADATA_NAME: &str = "PropertyExampleMetadata";
const PROPERTY_STRATEGY_KEY_NAME: &str = "PropertyStrategyKey";
const PROPERTY_STRATEGY_METADATA_NAME: &str = "PropertyStrategyMetadata";
const SETTINGS_MODULE: &str = "core/settings";
const SETTINGS_NAME: &str = "Settings";
const TEST_TAG_KEY_NAME: &str = "TestTagKey";
const TEST_TAG_METADATA_NAME: &str = "TestTagMetadata";
const TEST_TIMEOUT_KEY_NAME: &str = "TestTimeoutKey";
const TEST_TIMEOUT_METADATA_NAME: &str = "TestTimeoutMetadata";
const TEST_ISOLATION_KEY_NAME: &str = "TestIsolationKey";
const TEST_ISOLATION_METADATA_NAME: &str = "TestIsolationMetadata";
const TEST_ISOLATION_NAME: &str = "TestIsolation";
const TEST_SKIP_KEY_NAME: &str = "TestSkipKey";
const TEST_SKIP_METADATA_NAME: &str = "TestSkipMetadata";
const DURATION_MODULE: &str = "time/duration";
const DURATION_NAME: &str = "Duration";
const ARBITRARY_MODULE: &str = "strategies/arbitrary";
const ARBITRARY_TRAIT_NAME: &str = "Arbitrary";
const STRATEGY_MODULE: &str = "strategies/strategy";
const STRATEGY_TRAIT_NAME: &str = "Strategy";

fn declaration_path(declaration: &DeclarationId) -> String {
    declaration
        .module
        .path
        .components()
        .iter()
        .map(|component| component.as_str())
        .collect::<Vec<_>>()
        .join("/")
}

fn registration_key_owner(values: &crate::static_value::StaticValueStore, key: StaticValueRef) -> Option<&DeclarationId> {
    let crate::static_value::StaticValueData::Data(data) = values.get(key).ok()? else {
        return None;
    };
    values.get_data(*data).ok().map(|value| &value.owner)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TestingRegistrationKeyKind {
    Primary(TestRegistrationKind),
    Tag,
    Timeout,
    Isolation,
    Skip,
    PropertyOptions,
    PropertyExample,
    PropertyStrategy,
}

fn registration_key_kind_authorized(
    authority: &TestingPackageAuthority,
    values: &crate::static_value::StaticValueStore,
    key: StaticValueRef,
) -> Option<TestingRegistrationKeyKind> {
    let owner = registration_key_owner(values, key)?;
    if authority.testkit_declaration(owner, TEST_MARKER_MODULE, TEST_REGISTRATION_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::Primary(TestRegistrationKind::Test));
    }
    if authority.testkit_declaration(owner, TEST_MARKER_MODULE, EXAMPLE_REGISTRATION_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::Primary(TestRegistrationKind::Example));
    }
    if authority.testkit_declaration(owner, TEST_MARKER_MODULE, BENCH_REGISTRATION_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::Primary(TestRegistrationKind::Bench));
    }
    if authority.hypothesis_declaration(owner, PROPERTY_MARKER_MODULE, PROPERTY_REGISTRATION_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::Primary(TestRegistrationKind::Property));
    }
    if authority.hypothesis_declaration(owner, PROPERTY_MARKER_MODULE, PROPERTY_OPTIONS_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::PropertyOptions);
    }
    if authority.hypothesis_declaration(owner, PROPERTY_MARKER_MODULE, PROPERTY_EXAMPLE_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::PropertyExample);
    }
    if authority.hypothesis_declaration(owner, PROPERTY_MARKER_MODULE, PROPERTY_STRATEGY_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::PropertyStrategy);
    }
    if authority.testkit_declaration(owner, TEST_MARKER_MODULE, TEST_TAG_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::Tag);
    }
    if authority.testkit_declaration(owner, TEST_MARKER_MODULE, TEST_TIMEOUT_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::Timeout);
    }
    if authority.testkit_declaration(owner, TEST_MARKER_MODULE, TEST_ISOLATION_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::Isolation);
    }
    if authority.testkit_declaration(owner, TEST_MARKER_MODULE, TEST_SKIP_KEY_NAME) {
        return Some(TestingRegistrationKeyKind::Skip);
    }
    None
}

fn static_data(values: &crate::static_value::StaticValueStore, value: StaticValueRef) -> Option<&crate::static_value::StaticDataValue> {
    let crate::static_value::StaticValueData::Data(id) = values.get(value).ok()? else {
        return None;
    };
    values.get_data(*id).ok()
}

fn data_component(data: &crate::static_value::StaticDataValue, index: u32) -> Option<StaticValueRef> {
    data.components
        .iter()
        .find_map(|(component, value)| (component.index == index).then_some(*value))
}

fn metadata_data<'a>(
    values: &'a crate::static_value::StaticValueStore,
    metadata: StaticValueRef,
    module: &str,
    name: &str,
) -> Option<&'a crate::static_value::StaticDataValue> {
    let data = static_data(values, metadata)?;
    (declaration_path(&data.owner) == module && data.owner.name.as_ref() == name).then_some(data)
}

fn tag_from_metadata(values: &crate::static_value::StaticValueStore, metadata: StaticValueRef) -> Option<Box<str>> {
    let data = metadata_data(values, metadata, TEST_MARKER_MODULE, TEST_TAG_METADATA_NAME)?;
    let value = data_component(data, 0)?;
    let crate::static_value::StaticValueData::Symbol(symbol) = values.get(value).ok()? else {
        return None;
    };
    values.get_symbol(*symbol).map(Into::into)
}

fn timeout_from_metadata(values: &crate::static_value::StaticValueStore, metadata: StaticValueRef) -> Option<u64> {
    let policy = metadata_data(values, metadata, TEST_MARKER_MODULE, TEST_TIMEOUT_METADATA_NAME)?;
    let duration = static_data(values, data_component(policy, 0)?)?;
    if declaration_path(&duration.owner) != DURATION_MODULE || duration.owner.name.as_ref() != DURATION_NAME {
        return None;
    }
    let nanos = data_component(duration, 0)?;
    let crate::static_value::StaticValueData::Int(nanos) = values.get(nanos).ok()? else {
        return None;
    };
    let nanos = nanos.try_to_u64()?;
    (nanos > 0).then_some(nanos)
}

fn isolation_from_metadata(values: &crate::static_value::StaticValueStore, metadata: StaticValueRef) -> Option<TestIsolation> {
    let policy = metadata_data(values, metadata, TEST_MARKER_MODULE, TEST_ISOLATION_METADATA_NAME)?;
    let value = data_component(policy, 0)?;
    let crate::static_value::StaticValueData::Variant(variant_id) = values.get(value).ok()? else {
        return None;
    };
    let variant = values.get_variant(*variant_id).ok()?;
    if declaration_path(&variant.variant.owner) != TEST_MARKER_MODULE || variant.variant.owner.name.as_ref() != TEST_ISOLATION_NAME {
        return None;
    }
    if !variant.fields.is_empty() {
        return None;
    }
    match &variant.variant.selector.base {
        telos_common::selector::SelectorBase::Named(name) => match name.as_ref() {
            "InProcess" => Some(TestIsolation::InProcess),
            "VirtualMachine" => Some(TestIsolation::VirtualMachine),
            "Subprocess" => Some(TestIsolation::Subprocess),
            _ => None,
        },
        telos_common::selector::SelectorBase::Subscript => None,
    }
}

fn skip_from_metadata(values: &crate::static_value::StaticValueStore, metadata: StaticValueRef) -> Option<Box<str>> {
    let policy = metadata_data(values, metadata, TEST_MARKER_MODULE, TEST_SKIP_METADATA_NAME)?;
    let value = data_component(policy, 0)?;
    let crate::static_value::StaticValueData::String(string_id) = values.get(value).ok()? else {
        return None;
    };
    let reason = values.get_string(*string_id)?;
    (!reason.is_empty()).then(|| reason.into())
}

fn static_int_component(values: &crate::static_value::StaticValueStore, data: &crate::static_value::StaticDataValue, index: u32) -> Option<i64> {
    let value = data_component(data, index)?;
    let crate::static_value::StaticValueData::Int(int_val) = values.get(value).ok()? else {
        return None;
    };
    int_val.try_to_i64()
}

fn property_options_from_metadata(values: &crate::static_value::StaticValueStore, metadata: StaticValueRef) -> Option<PropertySettingsPolicy> {
    let policy = metadata_data(values, metadata, PROPERTY_MARKER_MODULE, PROPERTY_OPTIONS_METADATA_NAME)?;
    let settings = static_data(values, data_component(policy, 0)?)?;
    if declaration_path(&settings.owner) != SETTINGS_MODULE || settings.owner.name.as_ref() != SETTINGS_NAME {
        return None;
    }
    let max_examples = static_int_component(values, settings, 0)?;
    let max_discards = static_int_component(values, settings, 1)?;
    let max_attempts = static_int_component(values, settings, 2)?;
    let max_shrink_evaluations = static_int_component(values, settings, 3)?;
    let max_accepted_shrinks = static_int_component(values, settings, 4)?;
    if max_examples <= 0 || max_discards < 0 || max_attempts <= 0 || max_shrink_evaluations < 0 || max_accepted_shrinks < 0 {
        return None;
    }
    Some(PropertySettingsPolicy {
        max_examples: max_examples as u64,
        max_discards: max_discards as u64,
        max_attempts: max_attempts as u64,
        max_shrink_evaluations: max_shrink_evaluations as u64,
        max_accepted_shrinks: max_accepted_shrinks as u64,
    })
}

fn property_example_from_metadata(values: &crate::static_value::StaticValueStore, metadata: StaticValueRef) -> Option<StaticValueRef> {
    let policy = metadata_data(values, metadata, PROPERTY_MARKER_MODULE, PROPERTY_EXAMPLE_METADATA_NAME)?;
    data_component(policy, 0)
}

fn property_strategy_from_metadata(values: &crate::static_value::StaticValueStore, metadata: StaticValueRef) -> Option<StaticValueRef> {
    let policy = metadata_data(values, metadata, PROPERTY_MARKER_MODULE, PROPERTY_STRATEGY_METADATA_NAME)?;
    data_component(policy, 0)
}

fn metadata_owner_matches(
    authority: &TestingPackageAuthority,
    values: &crate::static_value::StaticValueStore,
    metadata: StaticValueRef,
    hypothesis: bool,
    module: &str,
    name: &str,
) -> bool {
    let Some(data) = static_data(values, metadata) else {
        return false;
    };
    if hypothesis {
        authority.hypothesis_declaration(&data.owner, module, name)
    } else {
        authority.testkit_declaration(&data.owner, module, name)
    }
}

fn tag_from_metadata_authorized(
    authority: &TestingPackageAuthority,
    values: &crate::static_value::StaticValueStore,
    metadata: StaticValueRef,
) -> Option<Box<str>> {
    metadata_owner_matches(authority, values, metadata, false, TEST_MARKER_MODULE, TEST_TAG_METADATA_NAME)
        .then(|| tag_from_metadata(values, metadata))
        .flatten()
}

fn timeout_from_metadata_authorized(
    authority: &TestingPackageAuthority,
    values: &crate::static_value::StaticValueStore,
    metadata: StaticValueRef,
) -> Option<u64> {
    if !metadata_owner_matches(authority, values, metadata, false, TEST_MARKER_MODULE, TEST_TIMEOUT_METADATA_NAME) {
        return None;
    }
    let policy = metadata_data(values, metadata, TEST_MARKER_MODULE, TEST_TIMEOUT_METADATA_NAME)?;
    let duration = static_data(values, data_component(policy, 0)?)?;
    if !duration.owner.module.project.is_universe() || declaration_path(&duration.owner) != DURATION_MODULE || duration.owner.name.as_ref() != DURATION_NAME {
        return None;
    }
    timeout_from_metadata(values, metadata)
}

fn isolation_from_metadata_authorized(
    authority: &TestingPackageAuthority,
    values: &crate::static_value::StaticValueStore,
    metadata: StaticValueRef,
) -> Option<TestIsolation> {
    if !metadata_owner_matches(authority, values, metadata, false, TEST_MARKER_MODULE, TEST_ISOLATION_METADATA_NAME) {
        return None;
    }
    let policy = metadata_data(values, metadata, TEST_MARKER_MODULE, TEST_ISOLATION_METADATA_NAME)?;
    let value = data_component(policy, 0)?;
    let crate::static_value::StaticValueData::Variant(variant_id) = values.get(value).ok()? else {
        return None;
    };
    let variant = values.get_variant(*variant_id).ok()?;
    authority
        .testkit_declaration(&variant.variant.owner, TEST_MARKER_MODULE, TEST_ISOLATION_NAME)
        .then(|| isolation_from_metadata(values, metadata))
        .flatten()
}

fn skip_from_metadata_authorized(
    authority: &TestingPackageAuthority,
    values: &crate::static_value::StaticValueStore,
    metadata: StaticValueRef,
) -> Option<Box<str>> {
    metadata_owner_matches(authority, values, metadata, false, TEST_MARKER_MODULE, TEST_SKIP_METADATA_NAME)
        .then(|| skip_from_metadata(values, metadata))
        .flatten()
}

fn property_options_from_metadata_authorized(
    authority: &TestingPackageAuthority,
    values: &crate::static_value::StaticValueStore,
    metadata: StaticValueRef,
) -> Option<PropertySettingsPolicy> {
    if !metadata_owner_matches(authority, values, metadata, true, PROPERTY_MARKER_MODULE, PROPERTY_OPTIONS_METADATA_NAME) {
        return None;
    }
    let policy = metadata_data(values, metadata, PROPERTY_MARKER_MODULE, PROPERTY_OPTIONS_METADATA_NAME)?;
    let settings = static_data(values, data_component(policy, 0)?)?;
    authority
        .hypothesis_declaration(&settings.owner, SETTINGS_MODULE, SETTINGS_NAME)
        .then(|| property_options_from_metadata(values, metadata))
        .flatten()
}

fn property_example_from_metadata_authorized(
    authority: &TestingPackageAuthority,
    values: &crate::static_value::StaticValueStore,
    metadata: StaticValueRef,
) -> Option<StaticValueRef> {
    metadata_owner_matches(authority, values, metadata, true, PROPERTY_MARKER_MODULE, PROPERTY_EXAMPLE_METADATA_NAME)
        .then(|| property_example_from_metadata(values, metadata))
        .flatten()
}

fn property_strategy_from_metadata_authorized(
    authority: &TestingPackageAuthority,
    values: &crate::static_value::StaticValueStore,
    metadata: StaticValueRef,
) -> Option<StaticValueRef> {
    metadata_owner_matches(authority, values, metadata, true, PROPERTY_MARKER_MODULE, PROPERTY_STRATEGY_METADATA_NAME)
        .then(|| property_strategy_from_metadata(values, metadata))
        .flatten()
}

/// Primary testing registration kind emitted by a library-owned attribute.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TestRegistrationKind {
    Test,
    Example,
    Property,
    Bench,
}

/// Execution isolation policy for one static test registration.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TestIsolation {
    InProcess,
    VirtualMachine,
    Subprocess,
}

/// Effective common testing policy folded from typed policy contributions.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EffectiveTestPolicy {
    pub tags: Arc<[Box<str>]>,
    pub timeout_nanoseconds: Option<u64>,
    pub isolation: Option<TestIsolation>,
    pub skip_reason: Option<Box<str>>,
}

/// Folded Hypothesis search/shrink settings from `@propertyOptions(...)`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PropertySettingsPolicy {
    pub max_examples: u64,
    pub max_discards: u64,
    pub max_attempts: u64,
    pub max_shrink_evaluations: u64,
    pub max_accepted_shrinks: u64,
}

/// Effective Hypothesis property-specific semantic policy.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EffectivePropertyPolicy {
    pub settings: Option<PropertySettingsPolicy>,
    pub explicit_examples: Vec<StaticValueRef>,
    pub parameter_strategies: BTreeMap<u32, StaticValueRef>,
}

/// One completed typed registration publication, keyed by canonical callable identity.
#[derive(Clone, Debug)]
pub struct TestRegistration {
    pub kind: TestRegistrationKind,
    pub callable: CallableId,
    pub module: ModuleId,
    pub owner: DeclarationId,
    /// None for catalog-only registrations imported without source spans.
    pub source: Option<telos_common::range::SourceRange>,
    pub occurrence: u32,
    /// Imported catalog rows do not carry executable attribute values.
    pub key: Option<StaticValueRef>,
    pub metadata: Option<StaticValueRef>,
    pub parameter_count: usize,
    pub policy: EffectiveTestPolicy,
    pub property_policy: EffectivePropertyPolicy,
}

/// One declaration-level failure produced while folding typed test registrations.
#[derive(Clone, Debug)]
pub struct TestRegistrationIssue {
    pub module: ModuleId,
    pub primary_range: telos_common::range::SourceRange,
    pub first_range: Option<telos_common::range::SourceRange>,
    pub first_label: Option<String>,
    pub code: DiagnosticCode,
    pub message: String,
}

impl TestRegistrationIssue {
    /// Projects this semantic fold failure into the ordinary compiler diagnostic stream.
    pub fn diagnostic(&self) -> SemanticDiagnostic {
        let diagnostic = SemanticDiagnostic::error_in(self.module.clone(), self.code, self.message.clone(), self.primary_range);
        match (self.first_range, self.first_label.as_deref()) {
            (Some(first), Some(label)) => diagnostic.with_label(first, label),
            (Some(first), None) => diagnostic.with_label(first, "first conflicting testing contribution is here"),
            (None, _) => diagnostic,
        }
    }
}

/// Deterministic semantic registration product. Invalid or non-published
/// applications are intentionally absent. Fold failures are retained separately
/// so callers can publish diagnostics without accepting a partial registration.
#[derive(Clone, Debug, Default)]
pub struct TestRegistrationProduct {
    pub entries: Arc<[TestRegistration]>,
    pub issues: Arc<[TestRegistrationIssue]>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum PolicyContributionKind {
    Tag(Box<str>),
    Timeout(u64),
    Isolation(TestIsolation),
    Skip(Box<str>),
    PropertyOptions(PropertySettingsPolicy),
    PropertyExample(StaticValueRef),
    PropertyStrategy { index: u32, strategy: StaticValueRef },
}

#[derive(Clone, Debug)]
struct PolicyContribution {
    callable: CallableId,
    module: ModuleId,
    source: telos_common::range::SourceRange,
    kind: PolicyContributionKind,
}

fn push_invalid_policy(
    invalid_policy_callables: &mut BTreeSet<CallableId>,
    issues: &mut Vec<TestRegistrationIssue>,
    callable: CallableId,
    module: ModuleId,
    primary_range: telos_common::range::SourceRange,
    message: &str,
) {
    invalid_policy_callables.insert(callable);
    issues.push(TestRegistrationIssue {
        module,
        primary_range,
        first_range: None,
        first_label: None,
        code: DiagnosticCode::TestingInvalidPolicy,
        message: message.to_string(),
    });
}

fn record_singleton_policy<T>(
    seen: &mut BTreeMap<CallableId, telos_common::range::SourceRange>,
    invalid_policy_callables: &mut BTreeSet<CallableId>,
    issues: &mut Vec<TestRegistrationIssue>,
    callable: &CallableId,
    module: &ModuleId,
    source: telos_common::range::SourceRange,
    policy_name: &str,
    slot: &mut Option<T>,
    value: T,
) {
    if let Some(&first) = seen.get(callable) {
        invalid_policy_callables.insert(callable.clone());
        issues.push(TestRegistrationIssue {
            module: module.clone(),
            primary_range: source,
            first_range: Some(first),
            first_label: Some(format!("first {policy_name} contribution is here")),
            code: DiagnosticCode::TestingDuplicatePolicy,
            message: format!("testing {policy_name} is a singleton policy and may be contributed only once"),
        });
    } else {
        seen.insert(callable.clone(), source);
        *slot = Some(value);
    }
}

fn push_non_callable_owner_issue(
    issues: &mut Vec<TestRegistrationIssue>,
    key_kind: TestingRegistrationKeyKind,
    module: ModuleId,
    primary_range: telos_common::range::SourceRange,
    owner_noun: &str,
) {
    let (code, message) = match key_kind {
        TestingRegistrationKeyKind::Primary(TestRegistrationKind::Property) => (
            DiagnosticCode::TestingIllegalPropertyTarget,
            format!("property registration applies to callables with generated parameters returning `Unit`, not {owner_noun}"),
        ),
        TestingRegistrationKeyKind::Primary(TestRegistrationKind::Test | TestRegistrationKind::Example | TestRegistrationKind::Bench) => (
            DiagnosticCode::TestingIllegalTestTarget,
            format!("testing registration applies to callables, not {owner_noun}"),
        ),
        TestingRegistrationKeyKind::PropertyStrategy => (
            DiagnosticCode::TestingInvalidPolicy,
            "property parameter `@strategy` may only be applied to a callable parameter".to_string(),
        ),
        TestingRegistrationKeyKind::Tag
        | TestingRegistrationKeyKind::Timeout
        | TestingRegistrationKeyKind::Isolation
        | TestingRegistrationKeyKind::Skip
        | TestingRegistrationKeyKind::PropertyOptions
        | TestingRegistrationKeyKind::PropertyExample => (
            DiagnosticCode::TestingOrphanPolicy,
            "testing policy requires exactly one primary test registration on the same declaration".to_string(),
        ),
    };
    issues.push(TestRegistrationIssue {
        module,
        primary_range,
        first_range: None,
        first_label: None,
        code,
        message,
    });
}

pub fn build_registration_product(
    authority: &TestingPackageAuthority,
    analyses: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_analysis::AttributeArgumentAnalysis>>,
    privileged: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_staging::PrivilegedAttributeApplication>>,
    signatures: &crate::signature::CallableSignatureTable,
    values: &crate::static_value::StaticValueStore,
    store: &crate::types::store::TypeStore,
) -> TestRegistrationProduct {
    fold_registration_applications(
        authority,
        analyses.iter().filter_map(|(id, analysis)| {
            let app = privileged.get(id)?;
            Some((id, analysis.analysis.body_range, app.as_ref()))
        }),
        signatures,
        values,
        store,
    )
}

/// The one typed registration fold, shared by source checking and exact
/// artifact admission. Diagnostic spans are presentation-only; the application
/// identities and ordered hook publications are the semantic input.
fn fold_registration_applications<'a>(
    authority: &TestingPackageAuthority,
    applications: impl IntoIterator<
        Item = (
            &'a crate::attribute_analysis::AttributeArgumentId,
            telos_common::range::SourceRange,
            &'a crate::attribute_staging::PrivilegedAttributeApplication,
        ),
    >,
    signatures: &crate::signature::CallableSignatureTable,
    values: &crate::static_value::StaticValueStore,
    store: &crate::types::store::TypeStore,
) -> TestRegistrationProduct {
    use crate::attribute_analysis::AttributeOwnerId;
    use crate::attribute_context::{HookOutcome, StagedHookEffect};

    let mut entries = Vec::new();
    let mut policies = Vec::new();
    let mut issues = Vec::new();
    let mut invalid_policy_callables = BTreeSet::new();

    for (id, source, app) in applications {
        if !id.is_construction() || id.context != AttributeAnalysisContext::ModuleInitialization {
            continue;
        }
        let publications = app
            .hooks
            .iter()
            .flat_map(|hook| {
                let effects: &[StagedHookEffect] = match &hook.outcome {
                    HookOutcome::Completed(effects) => effects,
                    _ => &[],
                };
                effects.iter()
            })
            .filter_map(|effect| match effect {
                StagedHookEffect::Publish { key, metadata, .. } => Some((*key, *metadata)),
                _ => None,
            });
        for (key, metadata) in publications {
            let Some(key_kind) = registration_key_kind_authorized(authority, values, key) else {
                continue;
            };
            match &id.owner {
                AttributeOwnerId::Parameter { callable, index } => {
                    let Some(owner) = callable.try_declaration_owner().cloned() else {
                        push_non_callable_owner_issue(&mut issues, key_kind, callable.module().clone(), source, "a conformance witness");
                        continue;
                    };
                    if key_kind == TestingRegistrationKeyKind::PropertyStrategy {
                        match property_strategy_from_metadata_authorized(authority, values, metadata) {
                            Some(strategy) => policies.push(PolicyContribution {
                                callable: callable.clone(),
                                module: owner.module,
                                source,
                                kind: PolicyContributionKind::PropertyStrategy { index: *index, strategy },
                            }),
                            None => push_invalid_policy(
                                &mut invalid_policy_callables,
                                &mut issues,
                                callable.clone(),
                                owner.module,
                                source,
                                "property parameter `@strategy` metadata is malformed",
                            ),
                        }
                    } else if let TestingRegistrationKeyKind::Primary(kind) = key_kind {
                        let code = match kind {
                            TestRegistrationKind::Property => DiagnosticCode::TestingIllegalPropertyTarget,
                            TestRegistrationKind::Test | TestRegistrationKind::Example | TestRegistrationKind::Bench => {
                                DiagnosticCode::TestingIllegalTestTarget
                            }
                        };
                        issues.push(TestRegistrationIssue {
                            module: owner.module,
                            primary_range: source,
                            first_range: None,
                            first_label: None,
                            code,
                            message: "testing registration applies to callables, not a callable parameter".to_string(),
                        });
                    } else {
                        push_invalid_policy(
                            &mut invalid_policy_callables,
                            &mut issues,
                            callable.clone(),
                            owner.module,
                            source,
                            "only `@strategy(...)` may be published on a callable parameter",
                        );
                    }
                }
                AttributeOwnerId::Callable(callable) => {
                    let Some(owner) = callable.try_declaration_owner().cloned() else {
                        push_non_callable_owner_issue(&mut issues, key_kind, callable.module().clone(), source, "a conformance witness");
                        continue;
                    };
                    match key_kind {
                        TestingRegistrationKeyKind::Primary(kind) => {
                            let Some(signature) = signatures.get(callable) else { continue };
                            if let Err((code, message)) = validate_primary_registration_shape(kind, callable, signature, store) {
                                issues.push(TestRegistrationIssue {
                                    module: owner.module.clone(),
                                    primary_range: source,
                                    first_range: None,
                                    first_label: None,
                                    code,
                                    message,
                                });
                                continue;
                            }
                            entries.push(TestRegistration {
                                kind,
                                callable: callable.clone(),
                                module: owner.module.clone(),
                                owner,
                                source: Some(source),
                                occurrence: id.occurrence,
                                key: Some(key),
                                metadata: Some(metadata),
                                parameter_count: signature.parameters.len(),
                                policy: EffectiveTestPolicy::default(),
                                property_policy: EffectivePropertyPolicy::default(),
                            });
                        }
                        TestingRegistrationKeyKind::Tag => match tag_from_metadata_authorized(authority, values, metadata) {
                            Some(tag) => policies.push(PolicyContribution {
                                callable: callable.clone(),
                                module: owner.module,
                                source,
                                kind: PolicyContributionKind::Tag(tag),
                            }),
                            None => push_invalid_policy(
                                &mut invalid_policy_callables,
                                &mut issues,
                                callable.clone(),
                                owner.module,
                                source,
                                "test tag metadata is not a closed static Symbol",
                            ),
                        },
                        TestingRegistrationKeyKind::Timeout => match timeout_from_metadata_authorized(authority, values, metadata) {
                            Some(timeout) => policies.push(PolicyContribution {
                                callable: callable.clone(),
                                module: owner.module,
                                source,
                                kind: PolicyContributionKind::Timeout(timeout),
                            }),
                            None => push_invalid_policy(
                                &mut invalid_policy_callables,
                                &mut issues,
                                callable.clone(),
                                owner.module,
                                source,
                                "test timeout must be a positive Duration that fits the host nanosecond range",
                            ),
                        },
                        TestingRegistrationKeyKind::Isolation => match isolation_from_metadata_authorized(authority, values, metadata) {
                            Some(isolation) => policies.push(PolicyContribution {
                                callable: callable.clone(),
                                module: owner.module,
                                source,
                                kind: PolicyContributionKind::Isolation(isolation),
                            }),
                            None => push_invalid_policy(
                                &mut invalid_policy_callables,
                                &mut issues,
                                callable.clone(),
                                owner.module,
                                source,
                                "test isolation metadata must be a TestIsolation variant",
                            ),
                        },
                        TestingRegistrationKeyKind::Skip => match skip_from_metadata_authorized(authority, values, metadata) {
                            Some(reason) => policies.push(PolicyContribution {
                                callable: callable.clone(),
                                module: owner.module,
                                source,
                                kind: PolicyContributionKind::Skip(reason),
                            }),
                            None => push_invalid_policy(
                                &mut invalid_policy_callables,
                                &mut issues,
                                callable.clone(),
                                owner.module,
                                source,
                                "test skip reason must be a non-empty static String",
                            ),
                        },
                        TestingRegistrationKeyKind::PropertyOptions => match property_options_from_metadata_authorized(authority, values, metadata) {
                            Some(settings) => policies.push(PolicyContribution {
                                callable: callable.clone(),
                                module: owner.module,
                                source,
                                kind: PolicyContributionKind::PropertyOptions(settings),
                            }),
                            None => push_invalid_policy(
                                &mut invalid_policy_callables,
                                &mut issues,
                                callable.clone(),
                                owner.module,
                                source,
                                "`@propertyOptions` requires valid non-negative `Settings` bounds with `maxExamples > 0` and `maxAttempts > 0`",
                            ),
                        },
                        TestingRegistrationKeyKind::PropertyExample => match property_example_from_metadata_authorized(authority, values, metadata) {
                            Some(example) => policies.push(PolicyContribution {
                                callable: callable.clone(),
                                module: owner.module,
                                source,
                                kind: PolicyContributionKind::PropertyExample(example),
                            }),
                            None => push_invalid_policy(
                                &mut invalid_policy_callables,
                                &mut issues,
                                callable.clone(),
                                owner.module,
                                source,
                                "`hypothesis.@example(...)` metadata is malformed",
                            ),
                        },
                        TestingRegistrationKeyKind::PropertyStrategy => {
                            push_invalid_policy(
                                &mut invalid_policy_callables,
                                &mut issues,
                                callable.clone(),
                                owner.module,
                                source,
                                "property parameter `@strategy` may only be applied to a callable parameter",
                            );
                        }
                    }
                }
                AttributeOwnerId::Module(module) => {
                    push_non_callable_owner_issue(&mut issues, key_kind, module.clone(), source, "a module");
                }
                AttributeOwnerId::Declaration(declaration) => {
                    push_non_callable_owner_issue(&mut issues, key_kind, declaration.module.clone(), source, "a type declaration");
                }
                AttributeOwnerId::Field(field) => {
                    push_non_callable_owner_issue(&mut issues, key_kind, field.owner.module.clone(), source, "a field");
                }
                AttributeOwnerId::StoredProperty(callable) => {
                    push_non_callable_owner_issue(&mut issues, key_kind, callable.module().clone(), source, "a stored property");
                }
                AttributeOwnerId::DataComponent(component) => {
                    push_non_callable_owner_issue(&mut issues, key_kind, component.owner.module.clone(), source, "a data component");
                }
            }
        }
    }

    entries.sort_by_key(|left| (left.callable.clone(), left.kind, left.occurrence));
    let primary_callables = entries.iter().map(|entry| entry.callable.clone()).collect::<BTreeSet<_>>();
    let mut accepted = Vec::new();
    let mut index = 0;
    while index < entries.len() {
        let mut end = index + 1;
        while end < entries.len() && entries[end].callable == entries[index].callable {
            end += 1;
        }
        if end - index == 1 {
            accepted.push(entries[index].clone());
        } else {
            let group = &entries[index..end];
            let kinds = group.iter().map(|entry| entry.kind).collect::<BTreeSet<_>>();
            let mut source_ranges = group.iter().filter_map(|entry| entry.source).collect::<Vec<_>>();
            source_ranges.sort();
            let primary_range = source_ranges.get(1).copied().or_else(|| source_ranges.first().copied());
            if let Some(primary_range) = primary_range {
                issues.push(TestRegistrationIssue {
                    module: group[0].module.clone(),
                    primary_range,
                    first_range: source_ranges.first().copied().filter(|range| *range != primary_range),
                    first_label: Some("first primary testing registration is here".to_string()),
                    code: DiagnosticCode::TestingRegistrationKeyConflict,
                    message: if kinds.len() > 1 {
                        "this declaration publishes more than one primary testing kind; choose exactly one primary testing attribute".to_string()
                    } else {
                        "this declaration publishes the same primary testing registration more than once".to_string()
                    },
                });
            }
        }
        index = end;
    }

    let accepted_index = accepted
        .iter()
        .enumerate()
        .map(|(index, entry)| (entry.callable.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let mut tags = BTreeMap::<CallableId, BTreeSet<Box<str>>>::new();
    let mut first_timeout = BTreeMap::<CallableId, telos_common::range::SourceRange>::new();
    let mut first_isolation = BTreeMap::<CallableId, telos_common::range::SourceRange>::new();
    let mut first_skip = BTreeMap::<CallableId, telos_common::range::SourceRange>::new();
    let mut first_property_options = BTreeMap::<CallableId, telos_common::range::SourceRange>::new();
    let mut first_parameter_strategy = BTreeMap::<(CallableId, u32), telos_common::range::SourceRange>::new();

    // The inputs are traversed in canonical AttributeArgumentId order, with
    // each application's hook effects in issue order. In particular, examples
    // must not be reordered by process-local StaticValueRef allocation ids or
    // source spans that are absent in an imported artifact.
    for policy in policies {
        if !primary_callables.contains(&policy.callable) {
            issues.push(TestRegistrationIssue {
                module: policy.module,
                primary_range: policy.source,
                first_range: None,
                first_label: None,
                code: DiagnosticCode::TestingOrphanPolicy,
                message: "testing policy requires exactly one primary test registration on the same declaration".to_string(),
            });
            continue;
        }
        let Some(&entry_index) = accepted_index.get(&policy.callable) else {
            continue;
        };
        match policy.kind {
            PolicyContributionKind::Tag(tag) => {
                tags.entry(policy.callable).or_default().insert(tag);
            }
            PolicyContributionKind::Timeout(timeout) => record_singleton_policy(
                &mut first_timeout,
                &mut invalid_policy_callables,
                &mut issues,
                &policy.callable,
                &policy.module,
                policy.source,
                "timeout",
                &mut accepted[entry_index].policy.timeout_nanoseconds,
                timeout,
            ),
            PolicyContributionKind::Isolation(isolation) => record_singleton_policy(
                &mut first_isolation,
                &mut invalid_policy_callables,
                &mut issues,
                &policy.callable,
                &policy.module,
                policy.source,
                "isolation",
                &mut accepted[entry_index].policy.isolation,
                isolation,
            ),
            PolicyContributionKind::Skip(reason) => record_singleton_policy(
                &mut first_skip,
                &mut invalid_policy_callables,
                &mut issues,
                &policy.callable,
                &policy.module,
                policy.source,
                "skip",
                &mut accepted[entry_index].policy.skip_reason,
                reason,
            ),
            PolicyContributionKind::PropertyOptions(settings) => {
                if accepted[entry_index].kind != TestRegistrationKind::Property {
                    invalid_policy_callables.insert(policy.callable.clone());
                    issues.push(TestRegistrationIssue {
                        module: policy.module,
                        primary_range: policy.source,
                        first_range: None,
                        first_label: None,
                        code: DiagnosticCode::TestingIllegalPropertyTarget,
                        message: "`@propertyOptions` may only be attached to a `@property` declaration".to_string(),
                    });
                } else {
                    record_singleton_policy(
                        &mut first_property_options,
                        &mut invalid_policy_callables,
                        &mut issues,
                        &policy.callable,
                        &policy.module,
                        policy.source,
                        "propertyOptions",
                        &mut accepted[entry_index].property_policy.settings,
                        settings,
                    );
                }
            }
            PolicyContributionKind::PropertyExample(example) => {
                if accepted[entry_index].kind != TestRegistrationKind::Property {
                    invalid_policy_callables.insert(policy.callable.clone());
                    issues.push(TestRegistrationIssue {
                        module: policy.module,
                        primary_range: policy.source,
                        first_range: None,
                        first_label: None,
                        code: DiagnosticCode::TestingIllegalPropertyTarget,
                        message: "`hypothesis.@example(...)` may only be attached to a `@property` declaration".to_string(),
                    });
                } else if accepted[entry_index].parameter_count > 1 {
                    let valid_tuple = matches!(
                        values.get(example),
                        Ok(crate::static_value::StaticValueData::Tuple(tuple_id))
                            if values.get_tuple(*tuple_id).is_ok_and(|items| items.len() == accepted[entry_index].parameter_count)
                    );
                    if valid_tuple {
                        accepted[entry_index].property_policy.explicit_examples.push(example);
                    } else {
                        push_invalid_policy(
                            &mut invalid_policy_callables,
                            &mut issues,
                            policy.callable,
                            policy.module,
                            policy.source,
                            &format!(
                                "`hypothesis.@example(...)` for a {}-parameter `@property` must provide a tuple of {} elements",
                                accepted[entry_index].parameter_count, accepted[entry_index].parameter_count
                            ),
                        );
                    }
                } else {
                    accepted[entry_index].property_policy.explicit_examples.push(example);
                }
            }
            PolicyContributionKind::PropertyStrategy { index, strategy } => {
                if accepted[entry_index].kind != TestRegistrationKind::Property {
                    invalid_policy_callables.insert(policy.callable.clone());
                    issues.push(TestRegistrationIssue {
                        module: policy.module,
                        primary_range: policy.source,
                        first_range: None,
                        first_label: None,
                        code: DiagnosticCode::TestingIllegalPropertyTarget,
                        message: "`@strategy` may only be attached to a `@property` parameter".to_string(),
                    });
                } else if (index as usize) >= accepted[entry_index].parameter_count {
                    push_invalid_policy(
                        &mut invalid_policy_callables,
                        &mut issues,
                        policy.callable,
                        policy.module,
                        policy.source,
                        "parameter `@strategy` index exceeds callable parameter count",
                    );
                } else if let Some(&first) = first_parameter_strategy.get(&(policy.callable.clone(), index)) {
                    invalid_policy_callables.insert(policy.callable.clone());
                    issues.push(TestRegistrationIssue {
                        module: policy.module,
                        primary_range: policy.source,
                        first_range: Some(first),
                        first_label: Some("first `@strategy` contribution for this parameter is here".to_string()),
                        code: DiagnosticCode::TestingDuplicatePolicy,
                        message: "property parameter `@strategy` is a singleton policy per parameter".to_string(),
                    });
                } else {
                    first_parameter_strategy.insert((policy.callable.clone(), index), policy.source);
                    accepted[entry_index].property_policy.parameter_strategies.insert(index, strategy);
                }
            }
        }
    }

    for entry in &mut accepted {
        if let Some(values) = tags.remove(&entry.callable) {
            entry.policy.tags = values.into_iter().collect::<Vec<_>>().into();
        }
    }
    accepted.retain(|entry| !invalid_policy_callables.contains(&entry.callable));
    accepted.sort_by(|left, right| (left.kind, &left.module, &left.callable).cmp(&(right.kind, &right.module, &right.callable)));
    issues.sort_by(|left, right| {
        (&left.module, left.primary_range, left.code.as_str(), &left.message).cmp(&(&right.module, right.primary_range, right.code.as_str(), &right.message))
    });
    TestRegistrationProduct {
        entries: accepted.into(),
        issues: issues.into(),
    }
}

/// Strictly extracts `@propertyOptions`, `@example`, and parameter `@strategy`
/// policies for `callable` during artifact import. Unlike the lenient helper,
/// rejects duplicate `@propertyOptions`, duplicate parameter `@strategy`,
/// malformed metadata, or Hypothesis-shaped property policy metadata whose
/// framework authority is missing (preventing silent fallback to defaults).
pub fn extract_property_policy_for_callable_strict(
    authority: &TestingPackageAuthority,
    privileged: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_staging::PrivilegedAttributeApplication>>,
    values: &crate::static_value::StaticValueStore,
    callable: &CallableId,
) -> Result<EffectivePropertyPolicy, String> {
    use crate::attribute_analysis::AttributeOwnerId;
    use crate::attribute_context::{HookOutcome, StagedHookEffect};

    let mut policy = EffectivePropertyPolicy::default();
    for (id, app) in privileged {
        if !id.is_construction() || id.context != AttributeAnalysisContext::ModuleInitialization {
            continue;
        }
        let belongs_to_callable = match &id.owner {
            AttributeOwnerId::Callable(owner_callable) | AttributeOwnerId::Parameter { callable: owner_callable, .. } => owner_callable == callable,
            _ => false,
        };
        if !belongs_to_callable {
            continue;
        }
        for hook in &app.hooks {
            let HookOutcome::Completed(effects) = &hook.outcome else { continue };
            for effect in effects {
                let StagedHookEffect::Publish { key, metadata, .. } = effect else { continue };
                let Some(key_kind) = registration_key_kind_authorized(authority, values, *key) else {
                    if let Some(owner) = registration_key_owner(values, *key)
                        && declaration_path(owner) == PROPERTY_MARKER_MODULE
                        && matches!(
                            owner.name.as_ref(),
                            PROPERTY_OPTIONS_KEY_NAME | PROPERTY_EXAMPLE_KEY_NAME | PROPERTY_STRATEGY_KEY_NAME
                        )
                    {
                        return Err(format!(
                            "imported property policy key `{}` requires authorized Hypothesis framework authority",
                            owner.name
                        ));
                    }
                    continue;
                };
                match (&id.owner, key_kind) {
                    (AttributeOwnerId::Callable(_), TestingRegistrationKeyKind::PropertyOptions) => {
                        let Some(settings) = property_options_from_metadata_authorized(authority, values, *metadata) else {
                            return Err("imported property `@propertyOptions` metadata is malformed".to_string());
                        };
                        if policy.settings.is_some() {
                            return Err("imported property declares duplicate `@propertyOptions`".to_string());
                        }
                        policy.settings = Some(settings);
                    }
                    (AttributeOwnerId::Callable(_), TestingRegistrationKeyKind::PropertyExample) => {
                        let Some(example) = property_example_from_metadata_authorized(authority, values, *metadata) else {
                            return Err("imported property `@example` metadata is malformed".to_string());
                        };
                        policy.explicit_examples.push(example);
                    }
                    (AttributeOwnerId::Parameter { index, .. }, TestingRegistrationKeyKind::PropertyStrategy) => {
                        let Some(strategy) = property_strategy_from_metadata_authorized(authority, values, *metadata) else {
                            return Err(format!("imported property parameter {index} `@strategy` metadata is malformed"));
                        };
                        if policy.parameter_strategies.insert(*index, strategy).is_some() {
                            return Err(format!("imported property parameter {index} declares duplicate `@strategy`"));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(policy)
}

/// Extracts `@propertyOptions`, `@example`, and parameter `@strategy` policies
/// directly from staged `PrivilegedAttributeApplication` hooks for `callable`.
/// Works identically for freshly checked snapshots and source-free imported `.telosc`
/// snapshots where `privileged_attributes` and `static_values` are preserved.
pub fn extract_property_policy_for_callable(
    authority: &TestingPackageAuthority,
    privileged: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_staging::PrivilegedAttributeApplication>>,
    values: &crate::static_value::StaticValueStore,
    callable: &CallableId,
) -> EffectivePropertyPolicy {
    use crate::attribute_analysis::AttributeOwnerId;
    use crate::attribute_context::{HookOutcome, StagedHookEffect};

    let mut policy = EffectivePropertyPolicy::default();
    for (id, app) in privileged {
        if !id.is_construction() || id.context != AttributeAnalysisContext::ModuleInitialization {
            continue;
        }
        let Some((key, metadata)) = app.hooks.iter().find_map(|hook| {
            let HookOutcome::Completed(effects) = &hook.outcome else { return None };
            effects.iter().find_map(|effect| match effect {
                StagedHookEffect::Publish { key, metadata, .. } => Some((*key, *metadata)),
                _ => None,
            })
        }) else {
            continue;
        };
        let Some(key_kind) = registration_key_kind_authorized(authority, values, key) else {
            continue;
        };
        match (&id.owner, key_kind) {
            (AttributeOwnerId::Callable(owner_callable), TestingRegistrationKeyKind::PropertyOptions) if owner_callable == callable => {
                if let Some(settings) = property_options_from_metadata_authorized(authority, values, metadata) {
                    policy.settings = Some(settings);
                }
            }
            (AttributeOwnerId::Callable(owner_callable), TestingRegistrationKeyKind::PropertyExample) if owner_callable == callable => {
                if let Some(example) = property_example_from_metadata_authorized(authority, values, metadata) {
                    policy.explicit_examples.push(example);
                }
            }
            (
                AttributeOwnerId::Parameter {
                    callable: owner_callable,
                    index,
                },
                TestingRegistrationKeyKind::PropertyStrategy,
            ) if owner_callable == callable => {
                if let Some(strategy) = property_strategy_from_metadata_authorized(authority, values, metadata) {
                    policy.parameter_strategies.insert(*index, strategy);
                }
            }
            _ => {}
        }
    }
    policy
}

/// Validates static Hypothesis property generation obligations (`@strategy(...)`
/// conformance to `Strategy<T>` or `Arbitrary` conformance for parameters
/// without `@strategy`) against the published conformance surfaces.
#[allow(clippy::too_many_arguments)]
pub fn validate_property_registrations(
    authority: &TestingPackageAuthority,
    product: &mut TestRegistrationProduct,
    trait_surfaces: &crate::traits::TraitSurfaceTable,
    conformance_index: &crate::impls::ConformanceIndex,
    witness_plans: &crate::impls::ConformanceWitnessPlans,
    declarations: &crate::declarations::DeclarationTypeTable,
    store: &crate::types::store::TypeStore,
    hierarchy: &crate::types::relation::MapTypeHierarchy,
    signatures: &crate::signature::CallableSignatureTable,
    values: &crate::static_value::StaticValueStore,
) {
    let arbitrary_trait = trait_surfaces
        .iter()
        .find(|(decl, _)| authority.hypothesis_declaration(decl, ARBITRARY_MODULE, ARBITRARY_TRAIT_NAME))
        .map(|(decl, _)| decl.clone());
    let strategy_trait = trait_surfaces
        .iter()
        .find(|(decl, _)| authority.hypothesis_declaration(decl, STRATEGY_MODULE, STRATEGY_TRAIT_NAME))
        .map(|(decl, _)| decl.clone());
    if arbitrary_trait.is_none() && strategy_trait.is_none() {
        return;
    }

    let mut store = store.clone();
    let mut invalid_callables = BTreeSet::new();
    let mut new_issues = product.issues.to_vec();

    for entry in product.entries.iter().filter(|entry| entry.kind == TestRegistrationKind::Property) {
        let Some(signature) = signatures.get(&entry.callable) else {
            continue;
        };
        for (idx, param) in signature.parameters.iter().enumerate() {
            let crate::declaration_type::DeclaredTypeState::Known(crate::types::parameter::TypeTerm::Canonical(param_ty)) = &param.declared_type.state else {
                continue;
            };
            let range = param.source.as_ref().map(|span| span.range).or(entry.source).unwrap_or_default();
            if let Some(&strategy_ref) = entry.property_policy.parameter_strategies.get(&(idx as u32)) {
                if let Some(strategy_decl) = &strategy_trait {
                    let strategy_ty = match values.get(strategy_ref) {
                        Ok(crate::static_value::StaticValueData::Data(id)) => values.get_data(*id).ok().map(|d| d.result_type),
                        Ok(crate::static_value::StaticValueData::Variant(id)) => values.get_variant(*id).ok().map(|v| v.result_type),
                        _ => None,
                    };
                    let conforms = strategy_ty.is_some_and(|ty| {
                        let trait_ref = crate::traits::TraitRef {
                            declaration: strategy_decl.clone(),
                            arguments: Box::new([*param_ty]),
                        };
                        matches!(
                            crate::impls::resolve_conformance_evidence_with_surfaces(
                                conformance_index,
                                witness_plans,
                                trait_surfaces,
                                declarations,
                                &mut store,
                                hierarchy,
                                ty,
                                &trait_ref,
                            ),
                            crate::impls::ConformanceResolution::Proven(_)
                        )
                    });
                    if !conforms {
                        invalid_callables.insert(entry.callable.clone());
                        new_issues.push(TestRegistrationIssue {
                            module: entry.module.clone(),
                            primary_range: range,
                            first_range: None,
                            first_label: None,
                            code: DiagnosticCode::TestingInvalidPolicy,
                            message: format!(
                                "explicit `@strategy(...)` for `@property` parameter `{}` must implement `Strategy` for `{}`",
                                param.local_name,
                                store.format_type(*param_ty),
                            ),
                        });
                    }
                }
            } else if let Some(arbitrary_decl) = &arbitrary_trait {
                let conforms = type_supports_default_arbitrary(
                    arbitrary_decl,
                    conformance_index,
                    witness_plans,
                    trait_surfaces,
                    declarations,
                    &mut store,
                    hierarchy,
                    *param_ty,
                );
                if !conforms {
                    invalid_callables.insert(entry.callable.clone());
                    new_issues.push(TestRegistrationIssue {
                        module: entry.module.clone(),
                        primary_range: range,
                        first_range: None,
                        first_label: None,
                        code: DiagnosticCode::TestingIllegalPropertyTarget,
                        message: format!(
                            "`@property` parameter `{}` has type `{}` which does not implement `Arbitrary` and has no explicit `@strategy(...)`",
                            param.local_name,
                            store.format_type(*param_ty),
                        ),
                    });
                }
            }
        }
    }

    if invalid_callables.is_empty() {
        return;
    }
    let retained = product
        .entries
        .iter()
        .filter(|entry| !invalid_callables.contains(&entry.callable))
        .cloned()
        .collect::<Vec<_>>();
    new_issues.sort_by(|left, right| {
        (&left.module, left.primary_range, left.code.as_str(), &left.message).cmp(&(&right.module, right.primary_range, right.code.as_str(), &right.message))
    });
    product.entries = retained.into();
    product.issues = new_issues.into();
}

#[allow(clippy::too_many_arguments)]
fn type_supports_default_arbitrary(
    arbitrary_decl: &DeclarationId,
    conformance_index: &crate::impls::ConformanceIndex,
    witness_plans: &crate::impls::ConformanceWitnessPlans,
    trait_surfaces: &crate::traits::TraitSurfaceTable,
    declarations: &crate::declarations::DeclarationTypeTable,
    store: &mut crate::types::store::TypeStore,
    hierarchy: &crate::types::relation::MapTypeHierarchy,
    ty: crate::types::id::TypeId,
) -> bool {
    let core = crate::core_surface::CoreDeclarationIds::default();
    let ty_data = store.get(ty).clone();
    match ty_data {
        crate::types::store::TypeData::Nominal { declaration } if declaration == core.bool_ => return true,
        crate::types::store::TypeData::Applied { origin, arguments } if arguments.len() == 1 => {
            if let crate::types::store::TypeData::Nominal { declaration } = store.get(origin).clone()
                && (declaration == core.option || declaration == core.list)
                && let Some(inner) = arguments[0].as_type_id()
            {
                return type_supports_default_arbitrary(
                    arbitrary_decl,
                    conformance_index,
                    witness_plans,
                    trait_surfaces,
                    declarations,
                    store,
                    hierarchy,
                    inner,
                );
            }
        }
        _ => {}
    }
    let trait_ref = crate::traits::TraitRef {
        declaration: arbitrary_decl.clone(),
        arguments: Box::new([]),
    };
    matches!(
        crate::impls::resolve_conformance_evidence_with_surfaces(
            conformance_index,
            witness_plans,
            trait_surfaces,
            declarations,
            store,
            hierarchy,
            ty,
            &trait_ref,
        ),
        crate::impls::ConformanceResolution::Proven(_)
    )
}

/// Enforces primary testing registration shape semantically, independent of
/// which user-facing attribute spelled the registration key.
fn validate_primary_registration_shape(
    kind: TestRegistrationKind,
    callable: &CallableId,
    signature: &crate::signature::CallableSemanticSignature,
    store: &crate::types::store::TypeStore,
) -> Result<(), (DiagnosticCode, String)> {
    let illegal_code = match kind {
        TestRegistrationKind::Property => DiagnosticCode::TestingIllegalPropertyTarget,
        TestRegistrationKind::Test | TestRegistrationKind::Example | TestRegistrationKind::Bench => DiagnosticCode::TestingIllegalTestTarget,
    };
    let name = callable.selector.to_string();
    if signature.side == crate::identity::DispatchSide::Class {
        return Err((illegal_code, format!("testing registration `{name}` is class-side; declare it without `Self.`")));
    }
    if !matches!(callable.selector.kind, telos_common::selector::SelectorKind::Method) {
        return Err((
            illegal_code,
            format!("testing registration `{name}` applies to methods or module functions, not initializers, getters, setters, or subscripts"),
        ));
    }
    if signature.generics.as_ref().is_some_and(|generics| !generics.parameters.is_empty()) {
        return Err((illegal_code, format!("testing registration `{name}` must not be generic")));
    }
    match kind {
        TestRegistrationKind::Test | TestRegistrationKind::Example | TestRegistrationKind::Bench => {
            if !signature.parameters.is_empty() {
                return Err((
                    illegal_code,
                    format!(
                        "testing registration `{name}` must take no parameters, but declares {}",
                        signature.parameters.len()
                    ),
                ));
            }
        }
        TestRegistrationKind::Property => {
            if signature.parameters.is_empty() {
                return Err((illegal_code, format!("property `{name}` must declare at least one parameter")));
            }
        }
    }
    if matches!(
        kind,
        TestRegistrationKind::Test | TestRegistrationKind::Example | TestRegistrationKind::Property
    ) {
        let published = signature.published_return_knowledge();
        if published.ty() != Some(store.unit()) {
            let reason = if published.is_unknown() {
                "must return `Unit` (its return type could not be verified as `Unit`)"
            } else {
                "must return `Unit`"
            };
            return Err((illegal_code, format!("testing registration `{name}` {reason}")));
        }
    }
    Ok(())
}

/// Diagnostics for one `@test` occurrence on `site`; empty when it is well formed.
///
/// `site.id.occurrence` counts earlier `@test` attributes on the same owner, so a
/// non-zero occurrence is a duplicate registration of the same declaration.
fn check_nullary_registration_site(site: &AttributeArgumentSite, attr_label: &str, noun: &str, require_unit: bool) -> Vec<SemanticDiagnostic> {
    let range = site.expression.range();
    let error = |code, message: String| SemanticDiagnostic::error_in(site.module.clone(), code, message, range);
    let Some(member) = site.member.as_ref() else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    match member.kind {
        AttributedMemberKind::Method => {
            if member.is_class_side {
                diagnostics.push(error(
                    DiagnosticCode::TestingIllegalTestTarget,
                    format!("`{attr_label}` method `{}` is class-side; declare it without `Self.`", member.name),
                ));
            }
            if member.parameter_count != 0 {
                diagnostics.push(error(
                    DiagnosticCode::TestingIllegalTestTarget,
                    format!(
                        "`{attr_label}` method `{}` must take no parameters, but declares {}",
                        member.name, member.parameter_count
                    ),
                ));
            }
            if member.generic_parameter_count != 0 {
                diagnostics.push(error(
                    DiagnosticCode::TestingIllegalTestTarget,
                    format!("`{attr_label}` method `{}` must not be generic", member.name),
                ));
            }
            if require_unit && !member.returns_unit {
                diagnostics.push(error(
                    DiagnosticCode::TestingIllegalTestTarget,
                    format!("`{attr_label}` method `{}` must return `Unit`", member.name),
                ));
            }
        }
        kind => {
            let what = match kind {
                AttributedMemberKind::Class => "a class",
                AttributedMemberKind::Field => "a field",
                AttributedMemberKind::Data => "a data declaration",
                AttributedMemberKind::DataComponent => "a data component",
                AttributedMemberKind::StoredProperty => "a stored property",
                _ => "an initializer, getter, setter or subscript",
            };
            let shape = if require_unit {
                "nullary methods returning `Unit`"
            } else {
                "nullary methods"
            };
            diagnostics.push(error(
                DiagnosticCode::TestingIllegalTestTarget,
                format!("`{attr_label}` applies to {shape}, not {what}"),
            ));
        }
    }
    if site.id.occurrence > 0 {
        diagnostics.push(error(
            DiagnosticCode::TestingRegistrationKeyConflict,
            format!("this declaration is already registered as a {noun}; remove the duplicate `{attr_label}`"),
        ));
    }
    diagnostics
}

pub fn check_test_site(site: &AttributeArgumentSite) -> Vec<SemanticDiagnostic> {
    check_nullary_registration_site(site, "@test", "test", true)
}

/// Diagnostics for one standalone `@example` occurrence on `site`; empty when well formed.
pub fn check_example_site(site: &AttributeArgumentSite) -> Vec<SemanticDiagnostic> {
    check_nullary_registration_site(site, "@example", "example", true)
}

/// Diagnostics for one `@bench` occurrence on `site`; empty when well formed.
pub fn check_bench_site(site: &AttributeArgumentSite) -> Vec<SemanticDiagnostic> {
    check_nullary_registration_site(site, "@bench", "benchmark", false)
}

/// Diagnostics for the baseline Hypothesis property callable contract.
pub fn check_property_site(site: &AttributeArgumentSite) -> Vec<SemanticDiagnostic> {
    let range = site.expression.range();
    let error = |message: String| SemanticDiagnostic::error_in(site.module.clone(), DiagnosticCode::TestingIllegalPropertyTarget, message, range);
    let Some(member) = site.member.as_ref() else { return Vec::new() };
    let mut diagnostics = Vec::new();
    if member.kind != AttributedMemberKind::Method {
        diagnostics.push(error("`@property` applies to callables with generated parameters returning `Unit`".to_string()));
    } else {
        if member.parameter_count == 0 {
            diagnostics.push(error(format!(
                "`@property` callable `{}` must declare at least one generated parameter",
                member.name
            )));
        }
        if member.generic_parameter_count != 0 {
            diagnostics.push(error(format!("`@property` callable `{}` must not be generic", member.name)));
        }
        if !member.returns_unit {
            diagnostics.push(error(format!("`@property` callable `{}` must return `Unit`", member.name)));
        }
    }
    if site.id.occurrence > 0 {
        diagnostics.push(error(
            "this declaration is already registered as a property; remove the duplicate `@property`".to_string(),
        ));
    }
    diagnostics
}

/// One `@test` registration found in a completed snapshot, named path-free.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct TestTarget {
    /// Project-relative module path, `/`-joined.
    pub module: String,
    /// Declaring class name.
    pub owner: String,
    /// Encoded selector of the test method.
    pub selector: String,
    /// Occurrence of the `@test` attribute on that method.
    pub occurrence: u32,
    /// Whether the registration belongs to a receiverless module callable.
    /// V1 artifact projection omits these entries because its wire shape is
    /// class-oriented; semantic registration retains them.
    pub is_module_function: bool,
}

/// Collects the `@test` registrations of the modules selected by `in_scope`.
///
/// Reads the attribute constructions the semantic session already analyzed and
/// recognizes the marker by the constructed type's declaration, exactly like the
/// static checks do, so the catalog and the diagnostics agree on what a test is.
/// Only instance-side methods are reported; other shapes were rejected earlier.
pub fn collect_test_targets(snapshot: &crate::snapshot::SemanticSnapshot, in_scope: impl Fn(&crate::identity::ModuleId) -> bool) -> Vec<TestTarget> {
    let mut targets = Vec::new();
    for registration in snapshot
        .testing_registrations
        .entries
        .iter()
        .filter(|registration| registration.kind == TestRegistrationKind::Test)
    {
        if !in_scope(&registration.module) {
            continue;
        }
        targets.push(TestTarget {
            module: registration
                .module
                .path
                .components()
                .iter()
                .map(|component| component.as_str())
                .collect::<Vec<_>>()
                .join("/"),
            owner: registration.owner.name.to_string(),
            selector: registration.callable.selector.encode(),
            occurrence: registration.occurrence,
            is_module_function: registration.callable.is_module_function(),
        });
    }
    targets.sort();
    targets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact};
    use crate::identity::{CallableOwnerId, CallableParameterId, DeclarationId, DispatchSide, ModuleId};
    use crate::signature::{CallableParameterSemantic, CallableSemanticSignature, ParameterContract, ReturnContractValidation, StaticCallContract};
    use crate::types::parameter::TypeTerm;
    use crate::types::store::TypeStore;
    use telos_common::modifier::ImplementationKind;
    use telos_common::selector::Selector;
    use telos_native_meta::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec};

    fn sample_callable_signature(
        store: &TypeStore,
        side: DispatchSide,
        param_count: usize,
        return_type: crate::types::id::TypeId,
    ) -> (CallableId, CallableSemanticSignature) {
        let module = ModuleId::universe_root();
        let owner = DeclarationId::new(module, "Suite".into());
        let selector = Selector::method("customTestMarkerTarget", []).unwrap();
        let callable = CallableId::new(CallableOwnerId::Declaration(owner.clone()), selector.clone(), side);
        let parameters = (0..param_count)
            .map(|index| {
                let param_fact = DeclaredTypeFact::known(TypeTerm::Canonical(store.any()), DeclaredTypeBasis::SourceAnnotation);
                CallableParameterSemantic {
                    id: CallableParameterId::new(callable.clone(), index as u32),
                    local_name: format!("arg{index}").into(),
                    external_label: None,
                    rest: telos_ast::ast::RestMode::None,
                    declared_type: param_fact.clone(),
                    contract: ParameterContract::Fixed(param_fact),
                    source: None,
                }
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let signature = CallableSemanticSignature {
            callable: callable.clone(),
            owner,
            side,
            selector,
            generics: None,
            parameters,
            declared_return: DeclaredTypeFact::known(TypeTerm::Canonical(return_type), DeclaredTypeBasis::SourceAnnotation),
            return_validation: ReturnContractValidation::Unchecked,
            inferred_return: None,
            source: None,
            implementation: ImplementationKind::Native,
            native_id: None,
            effects: EffectSpec::Unknown,
            raises: RaisesSpec::Unknown,
            flow: ReturnFlowSpec::Value,
            lifecycle: NativeLifecycleSpec::UNKNOWN,
            is_final: false,
            is_intrinsic: false,
            static_call_contract: StaticCallContract::RuntimeOrdinary,
        };
        (callable, signature)
    }

    #[test]
    fn timeout_metadata_accepts_full_positive_u64_range() {
        use crate::identity::{DataComponentId, DataConstructorId, ModuleComponent, ModulePath};
        use crate::static_value::StaticValueStore;
        let owner = |path: &[&str], name: &str| {
            DeclarationId::new(
                ModuleId {
                    project: ModuleId::universe_root().project,
                    path: ModulePath::from_components(path.iter().map(|name| ModuleComponent::from_identifier(name).unwrap()).collect::<Vec<_>>()),
                },
                name.into(),
            )
        };
        let duration_owner = owner(&["time", "duration"], "Duration");
        let metadata_owner = owner(&["registration"], "TestTimeoutMetadata");
        let mut types = TypeStore::new();
        let duration_type = types.nominal_type(duration_owner.clone());
        let metadata_type = types.nominal_type(metadata_owner.clone());
        let mut values = StaticValueStore::new();
        for (value, expected) in [
            ("-1", None),
            ("0", None),
            ("900000000000", Some(900_000_000_000)),
            ("9223372036854775808", Some(i64::MAX as u64 + 1)),
            ("18446744073709551615", Some(u64::MAX)),
            ("18446744073709551616", None),
        ] {
            let nanos = values.intern_int(value.parse::<num_bigint::BigInt>().unwrap());
            let duration = values
                .intern_data_reconstructed(
                    duration_owner.clone(),
                    DataConstructorId::new(duration_owner.clone()),
                    duration_type,
                    vec![(DataComponentId::new(duration_owner.clone(), 0), nanos)],
                )
                .unwrap();
            let metadata = values
                .intern_data_reconstructed(
                    metadata_owner.clone(),
                    DataConstructorId::new(metadata_owner.clone()),
                    metadata_type,
                    vec![(DataComponentId::new(metadata_owner.clone(), 0), duration)],
                )
                .unwrap();
            // Exercise conversion only; authorization remains the separate
            // existing timeout_from_metadata_authorized boundary.
            assert_eq!(timeout_from_metadata(&values, metadata), expected, "{value}");
        }
    }

    #[test]
    fn primary_registration_shape_rejects_invalid_targets_independent_of_attribute_spelling() {
        let store = TypeStore::new();
        let (bad_params_id, bad_params_sig) = sample_callable_signature(&store, DispatchSide::Instance, 1, store.unit());
        assert_eq!(
            validate_primary_registration_shape(TestRegistrationKind::Test, &bad_params_id, &bad_params_sig, &store)
                .unwrap_err()
                .0,
            DiagnosticCode::TestingIllegalTestTarget
        );

        let (bad_return_id, bad_return_sig) = sample_callable_signature(&store, DispatchSide::Instance, 0, store.any());
        assert_eq!(
            validate_primary_registration_shape(TestRegistrationKind::Test, &bad_return_id, &bad_return_sig, &store)
                .unwrap_err()
                .0,
            DiagnosticCode::TestingIllegalTestTarget
        );
        assert!(validate_primary_registration_shape(TestRegistrationKind::Bench, &bad_return_id, &bad_return_sig, &store).is_ok());

        let (bad_side_id, bad_side_sig) = sample_callable_signature(&store, DispatchSide::Class, 0, store.unit());
        assert_eq!(
            validate_primary_registration_shape(TestRegistrationKind::Example, &bad_side_id, &bad_side_sig, &store)
                .unwrap_err()
                .0,
            DiagnosticCode::TestingIllegalTestTarget
        );

        let (bad_prop_id, bad_prop_sig) = sample_callable_signature(&store, DispatchSide::Instance, 0, store.unit());
        assert_eq!(
            validate_primary_registration_shape(TestRegistrationKind::Property, &bad_prop_id, &bad_prop_sig, &store)
                .unwrap_err()
                .0,
            DiagnosticCode::TestingIllegalPropertyTarget
        );

        let (good_test_id, good_test_sig) = sample_callable_signature(&store, DispatchSide::Instance, 0, store.unit());
        assert!(validate_primary_registration_shape(TestRegistrationKind::Test, &good_test_id, &good_test_sig, &store).is_ok());

        let (unannotated_id, mut unannotated_sig) = sample_callable_signature(&store, DispatchSide::Instance, 0, store.unit());
        unannotated_sig.declared_return = DeclaredTypeFact::unknown(crate::types::evidence::UnknownReason::UnannotatedDeclaration);
        unannotated_sig.inferred_return = None;
        assert_eq!(
            validate_primary_registration_shape(TestRegistrationKind::Test, &unannotated_id, &unannotated_sig, &store)
                .unwrap_err()
                .0,
            DiagnosticCode::TestingIllegalTestTarget,
            "unknown/incomplete unannotated return must not enter testing_registrations"
        );

        unannotated_sig.inferred_return = Some(crate::types::evidence::TypeKnowledge::established(
            store.any(),
            crate::types::evidence::EvidenceOrigin::CallableSignature,
        ));
        assert_eq!(
            validate_primary_registration_shape(TestRegistrationKind::Test, &unannotated_id, &unannotated_sig, &store)
                .unwrap_err()
                .0,
            DiagnosticCode::TestingIllegalTestTarget,
            "unannotated callable inferring non-Unit must be rejected"
        );

        unannotated_sig.inferred_return = Some(crate::types::evidence::TypeKnowledge::established(
            store.unit(),
            crate::types::evidence::EvidenceOrigin::CallableSignature,
        ));
        assert_eq!(
            validate_primary_registration_shape(TestRegistrationKind::Test, &unannotated_id, &unannotated_sig, &store)
                .unwrap_err()
                .0,
            DiagnosticCode::TestingIllegalTestTarget,
            "body-inferred Unit must not substitute for an absent declared return contract"
        );

        unannotated_sig.declared_return = DeclaredTypeFact::unknown(crate::types::evidence::UnknownReason::SuppressedByInvalidCause);
        assert_eq!(
            validate_primary_registration_shape(TestRegistrationKind::Test, &unannotated_id, &unannotated_sig, &store)
                .unwrap_err()
                .0,
            DiagnosticCode::TestingIllegalTestTarget,
            "body-inferred Unit must not repair an invalid declared return contract"
        );
    }

    #[test]
    fn testing_package_authority_rejects_descriptive_spoofs_and_requires_canonical_identity() {
        let temp = tempfile::tempdir().unwrap();
        let spoof = temp.path().join("testkit");
        std::fs::create_dir_all(spoof.join("src")).unwrap();
        std::fs::write(
            spoof.join("Archon.toml"),
            "[package]\nname = \"testkit\"\nnamespace = \"testkit\"\nversion = \"0.1.0\"\n\n[lib]\n",
        )
        .unwrap();
        std::fs::write(spoof.join("src/.telos"), "").unwrap();

        let mut universe = telos_modules::ProjectUniverse::new();
        let spoof_id = universe.load_root(spoof.join("Archon.toml")).unwrap();
        let authority = TestingPackageAuthority::from_projects(&universe);
        let spoof_decl = DeclarationId::new(
            ModuleId::resolved(
                spoof_id,
                telos_modules::ModulePath::from_components(vec![telos_modules::ModuleComponent::from_identifier("registration").unwrap()]),
            ),
            TEST_ATTRIBUTE_NAME.into(),
        );
        assert!(
            !is_test_marker_authorized(&authority, &spoof_decl),
            "arbitrary manifest named testkit must not gain compiler testing authority"
        );

        let canonical_testkit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/testkit");
        if canonical_testkit.join("Archon.toml").is_file() {
            let mut canonical_universe = telos_modules::ProjectUniverse::new();
            let canonical_id = canonical_universe.load_root(canonical_testkit.join("Archon.toml")).unwrap();
            let canonical_authority = TestingPackageAuthority::from_projects(&canonical_universe);
            let canonical_decl = DeclarationId::new(
                ModuleId::resolved(
                    canonical_id,
                    telos_modules::ModulePath::from_components(vec![telos_modules::ModuleComponent::from_identifier("registration").unwrap()]),
                ),
                TEST_ATTRIBUTE_NAME.into(),
            );
            assert!(is_test_marker_authorized(&canonical_authority, &canonical_decl));
        }
    }
}
