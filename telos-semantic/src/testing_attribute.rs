//! Static checks for testkit's `@test` marker (testing spec TEST-TEST-SHAPE).
//!
//! `@test` stays an ordinary user attribute (`data test()` with
//! `impl Attribute`), so reflection-based discovery keeps working. The compiler
//! additionally recognizes that one marker declaration and rejects `@test`
//! declarations the runner could never execute, instead of leaving the runner to
//! report them at run time.
//!
//! Limits of this prototype (migration plan T1): the marker is identified by its
//! project-relative module path (`registration`) and name (`test`), because a
//! module identity does not carry its package name at this site; the `Unit`
//! result check is syntactic; policy attributes (`@timeout`, `@tag`) and their
//! orphan diagnostics do not exist yet.

use crate::attribute_analysis::{AttributeArgumentSite, AttributedMemberKind};
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::DeclarationId;

/// Attribute name the compiler recognizes.
pub const TEST_ATTRIBUTE_NAME: &str = "test";

/// Project-relative module of testkit that declares the `test` marker.
const TEST_MARKER_MODULE: &str = "registration";

/// Whether `declaration` is testkit's `@test` marker type.
pub fn is_test_marker(declaration: &DeclarationId) -> bool {
    let components = declaration.module.path.components();
    declaration.name.as_ref() == TEST_ATTRIBUTE_NAME && components.len() == 1 && components[0].as_str() == TEST_MARKER_MODULE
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
                    format!("`@test` method `{}` is class-side; tests are discovered on instances, so declare it without `Self.`", member.name),
                ));
            }
            if member.parameter_count != 0 {
                diagnostics.push(error(
                    DiagnosticCode::TestingIllegalTestTarget,
                    format!("`@test` method `{}` must take no parameters, but declares {}", member.name, member.parameter_count),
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
