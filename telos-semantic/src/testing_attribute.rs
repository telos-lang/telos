//! Typed testing registrations and transitional source-marker diagnostics.
//!
//! Runtime/catalog registration is derived from the typed key published by a
//! library-owned `RegistrationDerive` hook, not from the spelling of the
//! attribute that triggered the hook. Common policy attributes (`@tag`,
//! `@timeout`, `@isolate`, `@skip`) publish typed policy contributions that are
//! folded deterministically per primary registration.
//!
//! Remaining prototype limits: source-shape diagnostics still identify the
//! canonical marker declarations by project-relative module path because a
//! module identity does not carry the package name at that site; the `Unit`
//! result check is syntactic.

use crate::attribute_analysis::{AttributeAnalysisContext, AttributeArgumentSite, AttributedMemberKind};
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{CallableId, DeclarationId, ModuleId};
use crate::static_value::StaticValueRef;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Reconstructs catalog-only registrations against the canonical imported
/// callable-signature table. Catalog rows deliberately do not manufacture
/// executable attribute values or source ranges.
pub fn import_catalog_product(
    catalog: &telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2,
    signatures: &crate::signature::CallableSignatureTable,
    limits: &telos_compiler_artifact::limits::ValidationLimits,
) -> Result<TestRegistrationProduct, telos_compiler_artifact::error::ArtifactError> {
    catalog.validate(limits)?;
    let mut entries = Vec::with_capacity(catalog.registrations.len());
    for row in &catalog.registrations {
        let (selector_text, local) = crate::identity::split_source_callable_selector(&row.selector).ok_or_else(|| {
            telos_compiler_artifact::error::ArtifactError::Validation(telos_compiler_artifact::error::ValidationError::ReferentialIntegrity(
                "test catalog v2 callable selector has malformed local identity".into(),
            ))
        })?;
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
        entries.push(TestRegistration {
            kind: match row.kind {
                telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test => TestRegistrationKind::Test,
                telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property => TestRegistrationKind::Property,
            },
            callable: callable.clone(),
            module: callable.module().clone(),
            owner: signature.owner.clone(),
            source: None,
            occurrence: row.occurrence,
            key: None,
            metadata: None,
            parameter_count: row.parameter_count as usize,
            policy: EffectiveTestPolicy {
                tags: row.tags.iter().cloned().map(Into::into).collect::<Vec<Box<str>>>().into(),
                timeout_nanoseconds: row.timeout_nanoseconds,
                isolation: row.isolation.map(|isolation| match isolation {
                    telos_compiler_artifact::test_catalog_v2::TestIsolationV2::InProcess => TestIsolation::InProcess,
                    telos_compiler_artifact::test_catalog_v2::TestIsolationV2::VirtualMachine => TestIsolation::VirtualMachine,
                    telos_compiler_artifact::test_catalog_v2::TestIsolationV2::Subprocess => TestIsolation::Subprocess,
                }),
                skip_reason: row.skip_reason.as_deref().map(Into::into),
            },
        });
    }
    Ok(TestRegistrationProduct { entries: entries.into(), issues: Arc::from([]) })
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
        let result = import_catalog_product(&catalog, &signatures, &telos_compiler_artifact::limits::ValidationLimits::default());
        assert!(result.is_err());
    }
}

/// Attribute name the compiler recognizes.
pub const TEST_ATTRIBUTE_NAME: &str = "test";
pub const PROPERTY_ATTRIBUTE_NAME: &str = "property";

/// Project-relative module of testkit that declares the `test` marker.
const TEST_MARKER_MODULE: &str = "registration";
const PROPERTY_MARKER_MODULE: &str = "property/property";

/// Whether `declaration` is testkit's `@test` marker type.
pub fn is_test_marker(declaration: &DeclarationId) -> bool {
    let components = declaration.module.path.components();
    declaration.name.as_ref() == TEST_ATTRIBUTE_NAME && components.len() == 1 && components[0].as_str() == TEST_MARKER_MODULE
}

/// Whether `declaration` is Hypothesis' library-defined `@property` marker.
pub fn is_property_marker(declaration: &DeclarationId) -> bool {
    let components = declaration.module.path.components();
    declaration.name.as_ref() == "property" && components.iter().map(|component| component.as_str()).collect::<Vec<_>>().join("/") == PROPERTY_MARKER_MODULE
}

const TEST_REGISTRATION_KEY_NAME: &str = "TestRegistrationKey";
const PROPERTY_REGISTRATION_KEY_NAME: &str = "PropertyRegistrationKey";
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
}

fn registration_key_kind(values: &crate::static_value::StaticValueStore, key: StaticValueRef) -> Option<TestingRegistrationKeyKind> {
    let owner = registration_key_owner(values, key)?;
    match (declaration_path(owner).as_str(), owner.name.as_ref()) {
        (TEST_MARKER_MODULE, TEST_REGISTRATION_KEY_NAME) => Some(TestingRegistrationKeyKind::Primary(TestRegistrationKind::Test)),
        (PROPERTY_MARKER_MODULE, PROPERTY_REGISTRATION_KEY_NAME) => Some(TestingRegistrationKeyKind::Primary(TestRegistrationKind::Property)),
        (TEST_MARKER_MODULE, TEST_TAG_KEY_NAME) => Some(TestingRegistrationKeyKind::Tag),
        (TEST_MARKER_MODULE, TEST_TIMEOUT_KEY_NAME) => Some(TestingRegistrationKeyKind::Timeout),
        (TEST_MARKER_MODULE, TEST_ISOLATION_KEY_NAME) => Some(TestingRegistrationKeyKind::Isolation),
        (TEST_MARKER_MODULE, TEST_SKIP_KEY_NAME) => Some(TestingRegistrationKeyKind::Skip),
        _ => None,
    }
}

fn static_data<'a>(
    values: &'a crate::static_value::StaticValueStore,
    value: StaticValueRef,
) -> Option<&'a crate::static_value::StaticDataValue> {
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
    let nanos = nanos.try_to_i64()?;
    (nanos > 0).then_some(nanos as u64)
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

/// Primary testing registration kind emitted by a library-owned attribute.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TestRegistrationKind {
    Test,
    Property,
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

pub fn build_registration_product(
    analyses: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_analysis::AttributeArgumentAnalysis>>,
    privileged: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_staging::PrivilegedAttributeApplication>>,
    signatures: &crate::signature::CallableSignatureTable,
    values: &crate::static_value::StaticValueStore,
) -> TestRegistrationProduct {
    use crate::attribute_analysis::AttributeOwnerId;
    use crate::attribute_context::{HookOutcome, StagedHookEffect};

    let mut entries = Vec::new();
    let mut policies = Vec::new();
    let mut issues = Vec::new();
    let mut invalid_policy_callables = BTreeSet::new();

    for (id, analysis) in analyses {
        if !id.is_construction() || id.context != AttributeAnalysisContext::ModuleInitialization {
            continue;
        }
        let AttributeOwnerId::Callable(callable) = &id.owner else { continue };
        let Some(app) = privileged.get(id) else { continue };
        let Some((key, metadata)) = app.hooks.iter().find_map(|hook| {
            let HookOutcome::Completed(effects) = &hook.outcome else { return None };
            effects.iter().find_map(|effect| match effect {
                StagedHookEffect::Publish { key, metadata, .. } => Some((*key, *metadata)),
                _ => None,
            })
        }) else {
            continue;
        };
        let Some(key_kind) = registration_key_kind(values, key) else {
            continue;
        };

        let source = analysis.analysis.body_range;
        let owner = callable.owner.declaration().clone();
        match key_kind {
            TestingRegistrationKeyKind::Primary(kind) => {
                let Some(signature) = signatures.get(callable) else { continue };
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
                });
            }
            TestingRegistrationKeyKind::Tag => match tag_from_metadata(values, metadata) {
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
            TestingRegistrationKeyKind::Timeout => match timeout_from_metadata(values, metadata) {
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
            TestingRegistrationKeyKind::Isolation => match isolation_from_metadata(values, metadata) {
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
            TestingRegistrationKeyKind::Skip => match skip_from_metadata(values, metadata) {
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
        }
    }

    entries.sort_by(|left, right| (left.callable.clone(), left.kind, left.occurrence).cmp(&(right.callable.clone(), right.kind, right.occurrence)));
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

    policies.sort_by(|left, right| (left.callable.clone(), &left.kind, left.source).cmp(&(right.callable.clone(), &right.kind, right.source)));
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
        (&left.module, left.primary_range, left.code.as_str(), &left.message)
            .cmp(&(&right.module, right.primary_range, right.code.as_str(), &right.message))
    });
    TestRegistrationProduct {
        entries: accepted.into(),
        issues: issues.into(),
    }
}

/// Diagnostics for one `@test` occurrence on `site`; empty when it is well formed.
///
/// `site.id.occurrence` counts earlier `@test` attributes on the same owner, so a
/// non-zero occurrence is a duplicate registration of the same declaration.
pub fn check_test_site(site: &AttributeArgumentSite) -> Vec<SemanticDiagnostic> {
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
                    format!(
                        "`@test` method `{}` is class-side; tests are discovered on instances, so declare it without `Self.`",
                        member.name
                    ),
                ));
            }
            if member.parameter_count != 0 {
                diagnostics.push(error(
                    DiagnosticCode::TestingIllegalTestTarget,
                    format!(
                        "`@test` method `{}` must take no parameters, but declares {}",
                        member.name, member.parameter_count
                    ),
                ));
            }
            if member.generic_parameter_count != 0 {
                diagnostics.push(error(
                    DiagnosticCode::TestingIllegalTestTarget,
                    format!("`@test` method `{}` must not be generic", member.name),
                ));
            }
            if !member.returns_unit {
                diagnostics.push(error(
                    DiagnosticCode::TestingIllegalTestTarget,
                    format!("`@test` method `{}` must return `Unit`", member.name),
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
            diagnostics.push(error(
                DiagnosticCode::TestingIllegalTestTarget,
                format!("`@test` applies to nullary methods returning `Unit`, not {what}"),
            ));
        }
    }
    if site.id.occurrence > 0 {
        diagnostics.push(error(
            DiagnosticCode::TestingRegistrationKeyConflict,
            "this declaration is already registered as a test; remove the duplicate `@test`".to_string(),
        ));
    }
    diagnostics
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
