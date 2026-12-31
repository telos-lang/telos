//! Source-only decoding of a requested module-test policy.
//!
//! This is deliberately NOT policy authority. A decoded request must be
//! bound to an admitted test world, immutable source revision, and verified
//! canonical framework policy before a compiler/build plan consumes it.
//! The ordinary interface builder still rejects unevaluated constructions.

use std::collections::BTreeSet;
use telos_ast::ModuleHeaderParse;
use telos_ast::ast::{ImaginaryCoefficient, MetadataLiteral, ModuleHeaderArgument, ModuleHeaderConstruction, ModuleMetadataAttribute};
use telos_common::range::SourceRange;

use crate::identity::{ModuleId, SourceId};
use crate::session::SourceRevision;
use std::sync::Arc;
use telos_compiler_artifact::digest::ArtifactDigest;

const SOURCE_DOMAIN: &str = "telos.testing.header-source.v1";
const HEADER_DOMAIN: &str = "telos.testing.header-prefix.v1";
const APPLICATION_DOMAIN: &str = "telos.testing.header-application.v1";

/// Source identity for a recovered request, not a proof that the caller owns
/// the module, that its source provider is admitted, or that the policy is
/// authentic. Session-local identities must not be persisted as stable IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveredTestSourceIdentity {
    module: ModuleId,
    source: SourceId,
    revision: SourceRevision,
    digest: ArtifactDigest,
}

impl RecoveredTestSourceIdentity {
    pub fn module(&self) -> &ModuleId {
        &self.module
    }

    pub fn source(&self) -> &SourceId {
        &self.source
    }

    pub fn revision(&self) -> SourceRevision {
        self.revision
    }

    pub fn digest(&self) -> ArtifactDigest {
        self.digest
    }
}

/// An occurrence in the recovered header, including inert metadata.
/// Neither the ordinal nor digest establishes canonical policy binding.
#[derive(Clone, Copy, Debug)]
pub struct RecoveredHeaderApplication<'a> {
    pub ordinal: usize,
    pub attribute: &'a ModuleMetadataAttribute,
    pub syntax_digest: ArtifactDigest,
}

/// Immutable source-only recovery product. Retain the original syntax and
/// source bytes alongside the normalized request; do not reconstruct syntax
/// or occurrence identity from the deduplicated tags/allowed-error sets.
/// Canonical source/world and framework admission remain a higher-layer duty.
#[derive(Debug)]
pub struct RecoveredModuleTestPolicyRequest {
    identity: RecoveredTestSourceIdentity,
    text: Arc<str>,
    header: ModuleHeaderParse,
    header_digest: ArtifactDigest,
    application_digests: Box<[ArtifactDigest]>,
    request: ModuleTestPolicyRequest,
}

impl RecoveredModuleTestPolicyRequest {
    /// Parse exactly the supplied bytes with module-relative byte spans.
    /// Invalid headers and invalid requests never produce a partial product.
    /// A malformed body is deliberately not parsed here.
    pub fn recover(module: ModuleId, source: SourceId, revision: SourceRevision, text: Arc<str>) -> Result<Self, TestHeaderRequestError> {
        let header = telos_ast::parse_module_header(&text, 0);
        let request = decode_module_test_policy_request(&header)?;
        let prefix = text.get(..header.body_start).ok_or(TestHeaderRequestError {
            range: SourceRange::default(),
            reason: "invalid recovered header boundary",
        })?;
        let header_digest = ArtifactDigest::digest_domain(HEADER_DOMAIN, prefix.as_bytes());

        let mut application_digests = Vec::with_capacity(header.metadata.len());
        let mut previous_end = 0;
        for attribute in &header.metadata {
            let range = attribute.range;
            let spelling = prefix
                .get(range.start..range.end)
                .filter(|_| range.start >= previous_end && range.start < range.end)
                .ok_or(TestHeaderRequestError {
                    range,
                    reason: "invalid recovered header application range",
                })?;
            application_digests.push(ArtifactDigest::digest_domain(APPLICATION_DOMAIN, spelling.as_bytes()));
            previous_end = range.end;
        }
        let identity = RecoveredTestSourceIdentity {
            module,
            source,
            revision,
            digest: ArtifactDigest::digest_domain(SOURCE_DOMAIN, text.as_bytes()),
        };
        Ok(Self {
            identity,
            text,
            header,
            header_digest,
            application_digests: application_digests.into_boxed_slice(),
            request,
        })
    }

    pub fn identity(&self) -> &RecoveredTestSourceIdentity {
        &self.identity
    }

    pub fn source_text(&self) -> &str {
        &self.text
    }

    pub fn header(&self) -> &ModuleHeaderParse {
        &self.header
    }

    /// Digest of the original lexical prefix up to the first body token or
    /// body lexical failure, not a digest of the normalized policy.
    pub fn header_digest(&self) -> ArtifactDigest {
        self.header_digest
    }

    pub fn request(&self) -> &ModuleTestPolicyRequest {
        &self.request
    }

    pub fn applications(&self) -> impl ExactSizeIterator<Item = RecoveredHeaderApplication<'_>> + '_ {
        self.header
            .metadata
            .iter()
            .zip(self.application_digests.iter())
            .enumerate()
            .map(|(ordinal, (attribute, syntax_digest))| RecoveredHeaderApplication {
                ordinal,
                attribute,
                syntax_digest: *syntax_digest,
            })
    }

    /// Checks a subsequent acquisition against the exact recovered input.
    /// This is a coherence check only, not source-provider authentication.
    pub fn matches_source(&self, module: &ModuleId, source: &SourceId, revision: SourceRevision, text: &str) -> bool {
        self.identity.module() == module && self.identity.source() == source && self.identity.revision() == revision && self.source_text() == text
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RequestedRegistration {
    #[default]
    ImplicitSuite,
    ExplicitSuite,
    ModuleTest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestedMode {
    Debug,
    Release,
    Unchecked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestedPhase {
    Auto,
    Parse,
    Check,
    Compile,
    Run,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestedIsolation {
    InProcess,
    VirtualMachine,
    Subprocess,
}

/// The normalized requested settings, without defaults inherited from the
/// runner or any claim of authenticated framework identity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModuleTestPolicyRequest {
    pub registration: RequestedRegistration,
    pub suite_name: Option<Box<str>>,
    pub mode: Option<RequestedMode>,
    pub phase: Option<RequestedPhase>,
    pub retain_contract_metadata: Option<bool>,
    pub forbid_warnings: Option<bool>,
    pub allow_errors: BTreeSet<String>,
    pub tags: BTreeSet<String>,
    pub group: Option<Box<str>>,
    pub timeout_nanoseconds: Option<u64>,
    pub isolation: Option<RequestedIsolation>,
    pub skip_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestHeaderRequestError {
    pub range: SourceRange,
    pub reason: &'static str,
}

fn invalid(attr: &ModuleMetadataAttribute, reason: &'static str) -> TestHeaderRequestError {
    TestHeaderRequestError { range: attr.range, reason }
}

fn set_once<T>(slot: &mut Option<T>, value: T, attr: &ModuleMetadataAttribute) -> Result<(), TestHeaderRequestError> {
    if slot.is_some() {
        return Err(invalid(attr, "duplicate singleton testing policy"));
    }
    *slot = Some(value);
    Ok(())
}

fn plain_arguments(attr: &ModuleMetadataAttribute) -> Result<&[MetadataLiteral], TestHeaderRequestError> {
    if attr.construction.is_some() {
        return Err(invalid(attr, "expected unqualified literal policy arguments"));
    }
    Ok(&attr.arguments)
}

fn member(attr: &ModuleMetadataAttribute) -> Result<(&str, &ModuleHeaderConstruction), TestHeaderRequestError> {
    let Some(construction) = attr.construction.as_ref() else {
        return Err(invalid(attr, "expected policy family member"));
    };
    if construction.root.name != attr.name || construction.members.len() != 1 || !attr.arguments.is_empty() {
        return Err(invalid(attr, "invalid policy family path"));
    }
    Ok((&construction.members[0].name, construction))
}

fn getter(attr: &ModuleMetadataAttribute) -> Result<&str, TestHeaderRequestError> {
    let (name, construction) = member(attr)?;
    if construction.arguments.is_some() {
        return Err(invalid(attr, "policy member is a getter, not a call"));
    }
    Ok(name)
}

fn parse_positive_duration(arg: &ModuleHeaderArgument) -> Option<u64> {
    fn convert(digits: &str, radix: u32, factor: u64) -> Option<u64> {
        if !matches!(radix, 2 | 8 | 10 | 16) {
            return None;
        }
        let value = u64::from_str_radix(digits, radix).ok()?.checked_mul(factor)?;
        (value > 0).then_some(value)
    }
    fn suffix_factor(name: &str) -> Option<u64> {
        match name {
            "s" => Some(1_000_000_000),
            "ms" => Some(1_000_000),
            _ => None,
        }
    }
    match arg {
        ModuleHeaderArgument::NumericSuffix {
            coefficient: ImaginaryCoefficient::Int { digits, radix },
            suffix,
            ..
        } => convert(digits, *radix, suffix_factor(&suffix.name)?),
        ModuleHeaderArgument::Call { construction, .. } => {
            let factor = match (construction.root.name.as_str(), construction.members.as_slice()) {
                (name, []) => suffix_factor(name)?,
                ("Duration", [member]) => match member.name.as_str() {
                    "nanoseconds" => 1,
                    "microseconds" => 1_000,
                    "milliseconds" => 1_000_000,
                    "seconds" => 1_000_000_000,
                    "minutes" => 60_000_000_000,
                    "hours" => 3_600_000_000_000,
                    _ => return None,
                },
                _ => return None,
            };
            let [ModuleHeaderArgument::Integer { digits, radix, .. }] = construction.arguments.as_deref()? else {
                return None;
            };
            convert(digits, *radix, factor)
        }
        _ => None,
    }
}

/// Whether a corpus namespace consists of lowercase ASCII identifier segments.
pub fn is_valid_group_namespace(value: &str) -> bool {
    value.split('.').all(|segment| {
        let mut bytes = segment.bytes();
        bytes.next().is_some_and(|b| b.is_ascii_lowercase()) && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    })
}

/// Returns `true` when `value` is a valid `@!suite("name")` identifier.
///
/// Suite names must be non-empty, at most 128 bytes, trimmed, free of control
/// characters, and must not contain the `::` report/filter separator.
pub fn is_valid_suite_name(value: &str) -> bool {
    !value.is_empty() && value.len() <= 128 && value.trim() == value && !value.contains("::") && !value.chars().any(char::is_control)
}

/// Returns `true` when `name` is a recognized module-test header attribute family.
pub fn is_recognized_testing_attribute(name: &str) -> bool {
    matches!(
        name,
        "test" | "suite" | "mode" | "phase" | "contractMetadata" | "diagnostics" | "group" | "tag" | "timeout" | "isolate" | "skip"
    )
}

/// Decode only the approved syntactic profile, without executing any authored
/// getter or function. Unknown ordinary inert metadata is left to its current
/// consumer. Unknown constructions and invalid reserved names are rejected.
/// This function is for an explicitly admitted testing context; do not call
/// it as a substitute for framework authentication or module discovery.
pub fn decode_module_test_policy_request(header: &ModuleHeaderParse) -> Result<ModuleTestPolicyRequest, TestHeaderRequestError> {
    if let Some(error) = header.errors.first() {
        return Err(TestHeaderRequestError {
            range: error.range.clone().into(),
            reason: "malformed module header",
        });
    }
    let mut request = ModuleTestPolicyRequest::default();
    let mut registration = None;
    let mut module_only_range = None;
    for attr in &header.metadata {
        match attr.name.as_str() {
            "test" | "suite" => match (attr.name.as_str(), plain_arguments(attr)?) {
                ("test", []) => set_once(&mut registration, RequestedRegistration::ModuleTest, attr)?,
                ("suite", []) => set_once(&mut registration, RequestedRegistration::ExplicitSuite, attr)?,
                ("suite", [MetadataLiteral::String(name)]) => {
                    if !is_valid_suite_name(name) {
                        return Err(invalid(attr, "invalid suite name"));
                    }
                    set_once(&mut registration, RequestedRegistration::ExplicitSuite, attr)?;
                    set_once(&mut request.suite_name, name.clone().into_boxed_str(), attr)?;
                }
                ("test", _) => return Err(invalid(attr, "registration takes no policy arguments")),
                _ => return Err(invalid(attr, "suite takes at most one String name")),
            },
            "mode" => {
                let value = match getter(attr)? {
                    "debug" => RequestedMode::Debug,
                    "release" => RequestedMode::Release,
                    "unchecked" => RequestedMode::Unchecked,
                    _ => return Err(invalid(attr, "unknown compilation mode getter")),
                };
                set_once(&mut request.mode, value, attr)?;
            }
            "phase" => {
                let value = match getter(attr)? {
                    "auto" => RequestedPhase::Auto,
                    "parse" => RequestedPhase::Parse,
                    "check" => RequestedPhase::Check,
                    "compile" => RequestedPhase::Compile,
                    "run" => RequestedPhase::Run,
                    _ => return Err(invalid(attr, "unknown processing phase getter")),
                };
                set_once(&mut request.phase, value, attr)?;
                module_only_range = Some(attr.range);
            }
            "contractMetadata" => {
                let value = match getter(attr)? {
                    "retain" => true,
                    "strip" => false,
                    _ => return Err(invalid(attr, "unknown contract metadata getter")),
                };
                set_once(&mut request.retain_contract_metadata, value, attr)?;
            }
            "diagnostics" => {
                let (name, construction) = member(attr)?;
                match name {
                    "strict" | "allowWarnings" => set_once(&mut request.forbid_warnings, getter(attr)? == "strict", attr)?,
                    "allowErrors" => {
                        let Some(args) = construction.arguments.as_ref().filter(|args| !args.is_empty()) else {
                            return Err(invalid(attr, "allowErrors requires diagnostic code strings"));
                        };
                        for arg in args {
                            let ModuleHeaderArgument::Literal {
                                value: MetadataLiteral::String(code),
                                ..
                            } = arg
                            else {
                                return Err(invalid(attr, "allowErrors requires diagnostic code strings"));
                            };
                            if code.trim().is_empty() {
                                return Err(invalid(attr, "empty diagnostic code"));
                            }
                            request.allow_errors.insert(code.clone());
                        }
                        module_only_range = Some(attr.range);
                    }
                    _ => return Err(invalid(attr, "unknown diagnostic policy member")),
                }
            }
            "group" => {
                let [MetadataLiteral::String(value)] = plain_arguments(attr)? else {
                    return Err(invalid(attr, "group requires one namespace String"));
                };
                if !is_valid_group_namespace(value) {
                    return Err(invalid(attr, "invalid group namespace"));
                }
                set_once(&mut request.group, value.clone().into_boxed_str(), attr)?;
                module_only_range = Some(attr.range);
            }
            "tag" => {
                let args = plain_arguments(attr)?;
                if args.is_empty() {
                    return Err(invalid(attr, "tag requires at least one Symbol"));
                }
                for arg in args {
                    let MetadataLiteral::Symbol(tag) = arg else {
                        return Err(invalid(attr, "tag requires Symbol arguments"));
                    };
                    request.tags.insert(tag.clone());
                }
            }
            "timeout" => {
                let Some(construction) = attr.construction.as_ref() else {
                    return Err(invalid(attr, "timeout requires a canonical duration expression"));
                };
                if construction.root.name != "timeout" || !construction.members.is_empty() || !attr.arguments.is_empty() {
                    return Err(invalid(attr, "invalid timeout construction"));
                }
                let Some([arg]) = construction.arguments.as_deref() else {
                    return Err(invalid(attr, "timeout requires exactly one duration"));
                };
                let value = parse_positive_duration(arg).ok_or_else(|| invalid(attr, "unsupported, nonpositive or overflowing duration"))?;
                set_once(&mut request.timeout_nanoseconds, value, attr)?;
            }
            "isolate" => {
                let value = match getter(attr)? {
                    "inProcess" => RequestedIsolation::InProcess,
                    "virtualMachine" => RequestedIsolation::VirtualMachine,
                    "subprocess" => RequestedIsolation::Subprocess,
                    _ => return Err(invalid(attr, "unknown isolation getter")),
                };
                set_once(&mut request.isolation, value, attr)?;
            }
            "skip" => {
                let [MetadataLiteral::String(reason)] = plain_arguments(attr)? else {
                    return Err(invalid(attr, "skip requires one reason String"));
                };
                if reason.trim().is_empty() {
                    return Err(invalid(attr, "skip reason must not be blank"));
                }
                set_once(&mut request.skip_reason, reason.clone(), attr)?;
            }
            _ if attr.construction.is_some() => return Err(invalid(attr, "unadmitted header construction")),
            _ => {}
        }
    }
    request.registration = registration.unwrap_or_default();
    if let Some(range) = module_only_range.filter(|_| request.registration != RequestedRegistration::ModuleTest) {
        return Err(TestHeaderRequestError {
            range,
            reason: "policy applies only to an independent module test",
        });
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(source: &str) -> Result<ModuleTestPolicyRequest, TestHeaderRequestError> {
        decode_module_test_policy_request(&telos_ast::parse_module_header(source, 0))
    }

    fn recover(source: &str) -> Result<RecoveredModuleTestPolicyRequest, TestHeaderRequestError> {
        RecoveredModuleTestPolicyRequest::recover(ModuleId::universe_root(), SourceId("test-source".into()), SourceRevision(7), Arc::from(source))
    }

    #[test]
    fn recovered_request_retains_original_occurrences_and_exact_spelling() {
        let source =
            "//! \u{03bb} header\n@!documentation(\"doc\")\n@!test\n@!tag(#stress)\n@!tag(#stress)\n@!timeout(Duration.seconds(0x10))\nlet x = \"unterminated";
        let recovered = recover(source).unwrap();
        assert_eq!(recovered.request().tags, BTreeSet::from(["stress".into()]));
        assert_eq!(recovered.request().timeout_nanoseconds, Some(16_000_000_000));
        assert_eq!(recovered.header().documentation.len(), 1);
        assert!(recovered.header().errors.is_empty());
        let applications: Vec<_> = recovered.applications().collect();
        assert_eq!(applications.len(), 5);
        assert_eq!(applications[0].attribute.name, "documentation");
        assert_eq!(applications[2].ordinal, 2);
        assert_eq!(applications[3].ordinal, 3);
        assert_ne!(applications[2].attribute.range, applications[3].attribute.range);
        assert_eq!(applications[2].syntax_digest, applications[3].syntax_digest);
        let timeout = applications[4].attribute;
        assert_eq!(&source[timeout.range.start..timeout.range.end], "@!timeout(Duration.seconds(0x10))");
        let outer = timeout.construction.as_ref().unwrap();
        let [ModuleHeaderArgument::Call { construction, .. }] = outer.arguments.as_deref().unwrap() else {
            panic!("expected duration call")
        };
        let [ModuleHeaderArgument::Integer { digits, radix, .. }] = construction.arguments.as_deref().unwrap() else {
            panic!("expected radix-bearing integer")
        };
        assert_eq!(*radix, 16);
        assert_eq!(digits, "10");
        assert_eq!(recovered.source_text(), source);
    }

    #[test]
    fn recovered_request_distinguishes_equivalent_requests_and_body_revisions() {
        let first = recover("@!test\n@!timeout(16s)\nlet x = 1").unwrap();
        let equivalent = recover("@!test\n@!timeout(Duration.seconds(0x10))\nlet x = 1").unwrap();
        let edited_body = recover("@!test\n@!timeout(16s)\nlet x = 2").unwrap();
        assert_eq!(first.request(), equivalent.request());
        assert_ne!(first.header_digest(), equivalent.header_digest());
        assert_ne!(
            first.applications().nth(1).unwrap().syntax_digest,
            equivalent.applications().nth(1).unwrap().syntax_digest
        );
        assert_eq!(first.request(), edited_body.request());
        assert_eq!(first.header_digest(), edited_body.header_digest());
        assert_ne!(first.identity().digest(), edited_body.identity().digest());
        let identity = first.identity();
        assert!(first.matches_source(identity.module(), identity.source(), identity.revision(), first.source_text()));
        assert!(!first.matches_source(identity.module(), identity.source(), identity.revision(), edited_body.source_text()));
        assert!(!first.matches_source(identity.module(), identity.source(), SourceRevision(8), first.source_text()));
        assert!(!first.matches_source(identity.module(), &SourceId("other-source".into()), identity.revision(), first.source_text()));
        let other_module = ModuleId::universe(crate::ModulePath::from_components(vec![
            crate::ModuleComponent::from_identifier("other").unwrap(),
        ]));
        assert!(!first.matches_source(&other_module, identity.source(), identity.revision(), first.source_text()));
    }

    #[test]
    fn recovered_request_rejects_malformed_header_without_partial_policy() {
        for source in ["@!test\n@!phase.", "@!test\n@!test", "@!test\n@!timeout(0s)"] {
            assert!(recover(source).is_err(), "{source}");
        }
        let recovered = recover("@!test\n@!phase.parse\nlet x = \"unterminated").unwrap();
        assert_eq!(recovered.request().phase, Some(RequestedPhase::Parse));
        assert!(!telos_ast::parse(recovered.source_text(), 0).errors.is_empty());
    }

    #[test]
    fn complete_module_request_survives_malformed_body() {
        let request = decode("//! negative\n@!test\n@!mode.release\n@!phase.parse\n@!contractMetadata.strip\n@!diagnostics.strict\n@!diagnostics.allowErrors(\"extra\" )\n@!tag(#stress, #memoization, #stress)\n@!timeout(900s)\n@!isolate.subprocess\n@!skip(\"reason\")\nlet x = \"unterminated").unwrap();
        assert_eq!(request.registration, RequestedRegistration::ModuleTest);
        assert_eq!(request.mode, Some(RequestedMode::Release));
        assert_eq!(request.phase, Some(RequestedPhase::Parse));
        assert_eq!(request.retain_contract_metadata, Some(false));
        assert_eq!(request.forbid_warnings, Some(true));
        assert_eq!(request.allow_errors, BTreeSet::from(["extra".into()]));
        assert_eq!(request.tags, BTreeSet::from(["stress".into(), "memoization".into()]));
        assert_eq!(request.timeout_nanoseconds, Some(900_000_000_000));
        assert_eq!(request.isolation, Some(RequestedIsolation::Subprocess));
        assert_eq!(request.skip_reason.as_deref(), Some("reason"));
    }

    #[test]
    fn duration_requests_are_exact_and_preserve_radix() {
        for (expression, expected) in [
            ("900s", 900_000_000_000),
            ("500ms", 500_000_000),
            ("s(900)", 900_000_000_000),
            ("Duration.seconds(0x10)", 16_000_000_000),
            ("Duration.nanoseconds(18446744073709551615)", u64::MAX),
        ] {
            assert_eq!(
                decode(&format!("@!timeout({expression})")).unwrap().timeout_nanoseconds,
                Some(expected),
                "{expression}"
            );
        }
    }

    #[test]
    fn duplicate_and_inapplicable_requests_fail() {
        for source in [
            "@!test\n@!suite",
            "@!test\n@!test",
            "@!mode.release\n@!mode.release",
            "@!mode.release()",
            "@!mode.unknown",
            "@!phase.run",
            "@!suite\n@!diagnostics.allowErrors(\"x\")",
            "@!diagnostics.strict\n@!diagnostics.allowWarnings",
            "@!test\n@!diagnostics.allowErrors()",
            "@!test\n@!diagnostics.allowErrors(#code)",
            "@!tag()",
            "@!tag(\"stress\")",
            "@!skip(\"  \")",
            "@!timeout(0s)",
            "@!timeout(1.5s)",
            "@!timeout(1fortnight)",
            "@!timeout(18446744073709551615s)",
            "@!timeout(Duration.nanoseconds(18446744073709551616))",
            "@!timeout(User.seconds(5))",
            "@!timeout(900)",
            "@!timeout(-1s)",
            "@!unknown.getter",
            "@!test\n@!mode.",
        ] {
            assert!(decode(source).is_err(), "{source}: accepted invalid policy");
        }
    }

    #[test]
    fn ordinary_metadata_is_not_operational_and_defaults_remain_unspecified() {
        let request = decode("@!documentation(\"doc\")\n@!tag(#a)\n@!tag(#b, #a)\nlet x = 1").unwrap();
        assert_eq!(request.registration, RequestedRegistration::ImplicitSuite);
        assert_eq!(request.suite_name, None);
        assert_eq!(request.tags, BTreeSet::from(["a".into(), "b".into()]));
        assert_eq!(request.mode, None);
        assert_eq!(request.phase, None);
        assert_eq!(request.timeout_nanoseconds, None);
    }

    #[test]
    fn suite_header_accepts_optional_valid_name_and_rejects_invalid_forms() {
        let bare = decode("@!suite\nlet x = 1").unwrap();
        assert_eq!(bare.registration, RequestedRegistration::ExplicitSuite);
        assert_eq!(bare.suite_name, None);

        let named = decode("@!suite(\"math\")\nlet x = 1").unwrap();
        assert_eq!(named.registration, RequestedRegistration::ExplicitSuite);
        assert_eq!(named.suite_name.as_deref(), Some("math"));

        for invalid in [
            "@!suite(\"\")",
            "@!suite(\"  \")",
            "@!suite(\" leading\")",
            "@!suite(\"a::b\")",
            "@!suite(\"a\", \"b\")",
            "@!suite(1)",
            "@!suite(\"a\")\n@!suite(\"b\")",
            "@!suite(\"a\")\n@!suite",
            "@!test\n@!suite(\"a\")",
            "@!test(\"a\")",
        ] {
            assert!(decode(invalid).is_err(), "{invalid}: accepted invalid suite header");
        }
    }
}
