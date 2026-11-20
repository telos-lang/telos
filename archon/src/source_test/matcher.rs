use super::fixture::{ExpectedAnchor, ExpectedSeverity, FixtureMode, ResolvedExpectation, ValidatedFixture};
use super::marker::MarkerPosition;

/// Diagnostic severity extracted from `SemanticDiagnostic`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActualSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

impl ActualSeverity {
    pub fn matches_expected(self, expected: ExpectedSeverity) -> bool {
        matches!(
            (self, expected),
            (ActualSeverity::Error, ExpectedSeverity::Error) | (ActualSeverity::Warning, ExpectedSeverity::Warning)
        )
    }
}

/// Primary or related diagnostic location in fixture-relative coordinates.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct ActualLocation {
    pub file: String,
    pub start: MarkerPosition,
    pub end: MarkerPosition,
}

/// Structured diagnostic extracted from `ProgramSemanticDiagnostics` (no wording).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActualDiagnostic {
    pub code: String,
    pub severity: ActualSeverity,
    pub primary: ActualLocation,
    pub labels: Vec<ActualLocation>,
}

/// Outcome of compiling a materialized fixture.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ActualResult {
    Success,
    Failure(Vec<ActualDiagnostic>),
    ToolFailure(String),
}

/// Typed mismatch produced by matching expectations against `ActualResult`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Mismatch {
    UnexpectedCompileSuccess,
    UnexpectedCompileFailure {
        code: String,
        file: String,
        line: u32,
        col: u32,
    },
    MissingDiagnostic {
        expected_index: usize,
        code: String,
        file: String,
        line: u32,
        col: u32,
    },
    UnexpectedDiagnostic {
        code: String,
        file: String,
        line: u32,
        col: u32,
    },
    WrongCode {
        expected_index: usize,
        expected: String,
        found: String,
        file: String,
        line: u32,
        col: u32,
    },
    WrongSpan {
        expected_index: usize,
        code: String,
        expected_file: String,
        expected_line: u32,
        expected_col: u32,
        found_file: String,
        found_line: u32,
        found_col: u32,
    },
    MissingRelated {
        expected_index: usize,
        file: String,
        line: u32,
        col: u32,
    },
    WrongRelatedSite {
        expected_index: usize,
        expected_file: String,
        expected_line: u32,
        expected_col: u32,
        found_file: String,
        found_line: u32,
        found_col: u32,
    },
    SemanticAssertion(String),
    FixtureInvalid(String),
    ToolFailure(String),
}

impl Mismatch {
    pub fn describe(&self) -> String {
        match self {
            Mismatch::UnexpectedCompileSuccess => "expected compilation to fail, but it succeeded".to_string(),
            Mismatch::UnexpectedCompileFailure { code, file, line, col } => {
                format!("unexpected compile failure `{code}` at {file}:{}:{}", line + 1, col + 1)
            }
            Mismatch::MissingDiagnostic { code, file, line, col, .. } => {
                format!("missing expected diagnostic `{code}` at {file}:{}:{}", line + 1, col + 1)
            }
            Mismatch::UnexpectedDiagnostic { code, file, line, col } => {
                format!("unexpected diagnostic `{code}` at {file}:{}:{}", line + 1, col + 1)
            }
            Mismatch::WrongCode {
                expected,
                found,
                file,
                line,
                col,
                ..
            } => {
                format!(
                    "wrong diagnostic code at {file}:{}:{}: expected `{expected}`, found `{found}`",
                    line + 1,
                    col + 1
                )
            }
            Mismatch::WrongSpan {
                code,
                expected_file,
                expected_line,
                expected_col,
                found_file,
                found_line,
                found_col,
                ..
            } => {
                format!(
                    "wrong span for `{code}`: expected {expected_file}:{}:{}, found {found_file}:{}:{}",
                    expected_line + 1,
                    expected_col + 1,
                    found_line + 1,
                    found_col + 1
                )
            }
            Mismatch::MissingRelated { file, line, col, .. } => {
                format!("missing related evidence label at {file}:{}:{}", line + 1, col + 1)
            }
            Mismatch::WrongRelatedSite {
                expected_file,
                expected_line,
                expected_col,
                found_file,
                found_line,
                found_col,
                ..
            } => {
                format!(
                    "wrong related label site: expected {expected_file}:{}:{}, found {found_file}:{}:{}",
                    expected_line + 1,
                    expected_col + 1,
                    found_line + 1,
                    found_col + 1
                )
            }
            Mismatch::SemanticAssertion(msg) => format!("semantic assertion failed: {msg}"),
            Mismatch::FixtureInvalid(msg) => format!("invalid fixture: {msg}"),
            Mismatch::ToolFailure(msg) => format!("tool failure: {msg}"),
        }
    }
}

fn is_tolerated(code: &str, allow_extra_errors: &[String]) -> bool {
    allow_extra_errors.iter().any(|allowed| allowed == "*" || allowed == code)
}

fn anchor_matches_location(anchor: &ExpectedAnchor, loc: &ActualLocation) -> bool {
    if anchor.file != loc.file {
        return false;
    }
    if anchor.start.line != loc.start.line || anchor.start.utf16_character != loc.start.utf16_character {
        return false;
    }
    if let Some(end) = anchor.end {
        if end.line != loc.end.line || end.utf16_character != loc.end.utf16_character {
            return false;
        }
    }
    true
}

fn anchor_matches_start(anchor: &ExpectedAnchor, loc: &ActualLocation) -> bool {
    anchor.file == loc.file && anchor.start.line == loc.start.line && anchor.start.utf16_character == loc.start.utf16_character
}

/// Pure matcher over a validated fixture and structured compiler result.
pub fn match_fixture(fixture: &ValidatedFixture, actual: &ActualResult) -> Vec<Mismatch> {
    match (fixture.mode, actual) {
        (_, ActualResult::ToolFailure(msg)) => vec![Mismatch::ToolFailure(msg.clone())],
        (FixtureMode::Pass, ActualResult::Success) => Vec::new(),
        (FixtureMode::Pass, ActualResult::Failure(diags)) => {
            let mut mismatches = Vec::new();
            for diag in diags {
                let is_fatal = match diag.severity {
                    ActualSeverity::Error => !is_tolerated(&diag.code, &fixture.allow_extra_errors),
                    ActualSeverity::Warning => fixture.forbid_warnings && !is_tolerated(&diag.code, &fixture.allow_extra_errors),
                    ActualSeverity::Information | ActualSeverity::Hint => false,
                };
                if is_fatal {
                    mismatches.push(Mismatch::UnexpectedCompileFailure {
                        code: diag.code.clone(),
                        file: diag.primary.file.clone(),
                        line: diag.primary.start.line,
                        col: diag.primary.start.utf16_character,
                    });
                }
            }
            mismatches
        }
        (FixtureMode::Fail, ActualResult::Success) => vec![Mismatch::UnexpectedCompileSuccess],
        (FixtureMode::Fail, ActualResult::Failure(diags)) => {
            match_fail_diagnostics(&fixture.expect, &fixture.allow_extra_errors, fixture.forbid_warnings, diags)
        }
    }
}

fn match_fail_diagnostics(
    expectations: &[ResolvedExpectation],
    allow_extra_errors: &[String],
    forbid_warnings: bool,
    diags: &[ActualDiagnostic],
) -> Vec<Mismatch> {
    let mut used = vec![false; diags.len()];
    let mut assigned: Vec<Option<usize>> = vec![None; expectations.len()];

    // Pass 1: exact match on code + primary anchor + severity.
    for (ei, exp) in expectations.iter().enumerate() {
        if let Some(ai) = diags
            .iter()
            .enumerate()
            .position(|(i, d)| !used[i] && d.code == exp.code && d.severity.matches_expected(exp.severity) && anchor_matches_location(&exp.primary, &d.primary))
        {
            used[ai] = true;
            assigned[ei] = Some(ai);
        }
    }

    let mut mismatches = Vec::new();

    // Pass 2: classify unassigned expectations and check related labels for assigned ones.
    for (ei, exp) in expectations.iter().enumerate() {
        if let Some(ai) = assigned[ei] {
            let actual = &diags[ai];
            for rel in &exp.related {
                let exact = actual.labels.iter().any(|lbl| anchor_matches_start(rel, lbl));
                if !exact {
                    if let Some(first_lbl) = actual.labels.first() {
                        mismatches.push(Mismatch::WrongRelatedSite {
                            expected_index: ei,
                            expected_file: rel.file.clone(),
                            expected_line: rel.start.line,
                            expected_col: rel.start.utf16_character,
                            found_file: first_lbl.file.clone(),
                            found_line: first_lbl.start.line,
                            found_col: first_lbl.start.utf16_character,
                        });
                    } else {
                        mismatches.push(Mismatch::MissingRelated {
                            expected_index: ei,
                            file: rel.file.clone(),
                            line: rel.start.line,
                            col: rel.start.utf16_character,
                        });
                    }
                }
            }
            continue;
        }

        // Same anchor, different code?
        if let Some(ai) = diags
            .iter()
            .enumerate()
            .position(|(i, d)| !used[i] && d.severity.matches_expected(exp.severity) && anchor_matches_location(&exp.primary, &d.primary))
        {
            used[ai] = true;
            mismatches.push(Mismatch::WrongCode {
                expected_index: ei,
                expected: exp.code.clone(),
                found: diags[ai].code.clone(),
                file: exp.primary.file.clone(),
                line: exp.primary.start.line,
                col: exp.primary.start.utf16_character,
            });
            continue;
        }

        // Same code, different anchor?
        if let Some(ai) = diags
            .iter()
            .enumerate()
            .position(|(i, d)| !used[i] && d.severity.matches_expected(exp.severity) && d.code == exp.code)
        {
            used[ai] = true;
            mismatches.push(Mismatch::WrongSpan {
                expected_index: ei,
                code: exp.code.clone(),
                expected_file: exp.primary.file.clone(),
                expected_line: exp.primary.start.line,
                expected_col: exp.primary.start.utf16_character,
                found_file: diags[ai].primary.file.clone(),
                found_line: diags[ai].primary.start.line,
                found_col: diags[ai].primary.start.utf16_character,
            });
            continue;
        }

        mismatches.push(Mismatch::MissingDiagnostic {
            expected_index: ei,
            code: exp.code.clone(),
            file: exp.primary.file.clone(),
            line: exp.primary.start.line,
            col: exp.primary.start.utf16_character,
        });
    }

    // Pass 3: remaining unused diagnostics.
    for (i, d) in diags.iter().enumerate() {
        if used[i] {
            continue;
        }
        let is_unexpected = match d.severity {
            ActualSeverity::Error => !is_tolerated(&d.code, allow_extra_errors),
            ActualSeverity::Warning => forbid_warnings && !is_tolerated(&d.code, allow_extra_errors),
            ActualSeverity::Information | ActualSeverity::Hint => false,
        };
        if is_unexpected {
            mismatches.push(Mismatch::UnexpectedDiagnostic {
                code: d.code.clone(),
                file: d.primary.file.clone(),
                line: d.primary.start.line,
                col: d.primary.start.utf16_character,
            });
        }
    }

    mismatches
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn pos(line: u32, col: u32) -> MarkerPosition {
        MarkerPosition {
            byte_offset: 0,
            line,
            utf16_character: col,
        }
    }

    fn loc(file: &str, line: u32, col: u32) -> ActualLocation {
        ActualLocation {
            file: file.to_string(),
            start: pos(line, col),
            end: pos(line, col + 1),
        }
    }

    fn diag(code: &str, severity: ActualSeverity, file: &str, line: u32, col: u32, labels: Vec<ActualLocation>) -> ActualDiagnostic {
        ActualDiagnostic {
            code: code.to_string(),
            severity,
            primary: loc(file, line, col),
            labels,
        }
    }

    fn fail_fixture(expect: Vec<ResolvedExpectation>, allow_extra: Vec<&str>, forbid_warnings: bool) -> ValidatedFixture {
        ValidatedFixture {
            mode: FixtureMode::Fail,
            allow_extra_errors: allow_extra.into_iter().map(str::to_string).collect(),
            forbid_warnings,
            expect,
            stripped_sources: BTreeMap::new(),
            extra_files: BTreeMap::new(),
        }
    }

    #[test]
    fn classifies_wrong_code_wrong_span_and_missing() {
        let exp = ResolvedExpectation {
            code: "type.return.mismatch".to_string(),
            severity: ExpectedSeverity::Error,
            primary: ExpectedAnchor {
                file: "src/main.telos".to_string(),
                start: pos(2, 4),
                end: None,
            },
            related: vec![],
        };
        let fix = fail_fixture(vec![exp], vec![], false);

        // Wrong code at same site.
        let m_code = match_fixture(
            &fix,
            &ActualResult::Failure(vec![diag("type.other", ActualSeverity::Error, "src/main.telos", 2, 4, vec![])]),
        );
        assert!(matches!(m_code.as_slice(), [Mismatch::WrongCode { expected, found, .. }] if expected == "type.return.mismatch" && found == "type.other"));

        // Wrong span with same code.
        let m_span = match_fixture(
            &fix,
            &ActualResult::Failure(vec![diag("type.return.mismatch", ActualSeverity::Error, "src/main.telos", 9, 1, vec![])]),
        );
        assert!(matches!(m_span.as_slice(), [Mismatch::WrongSpan { found_line: 9, .. }]));

        // Missing completely.
        let m_missing = match_fixture(&fix, &ActualResult::Failure(vec![]));
        assert!(matches!(m_missing.as_slice(), [Mismatch::MissingDiagnostic { .. }]));
    }

    #[test]
    fn checks_related_labels_and_tolerances_and_warnings() {
        let exp = ResolvedExpectation {
            code: "type.binding.initializer_mismatch".to_string(),
            severity: ExpectedSeverity::Error,
            primary: ExpectedAnchor {
                file: "src/main.telos".to_string(),
                start: pos(1, 0),
                end: None,
            },
            related: vec![ExpectedAnchor {
                file: "src/main.telos".to_string(),
                start: pos(0, 5),
                end: None,
            }],
        };
        let fix = fail_fixture(vec![exp.clone()], vec![], false);

        // Related missing.
        let m_no_rel = match_fixture(
            &fix,
            &ActualResult::Failure(vec![diag(
                "type.binding.initializer_mismatch",
                ActualSeverity::Error,
                "src/main.telos",
                1,
                0,
                vec![],
            )]),
        );
        assert!(matches!(m_no_rel.as_slice(), [Mismatch::MissingRelated { .. }]));

        // Related at wrong site.
        let m_bad_rel = match_fixture(
            &fix,
            &ActualResult::Failure(vec![diag(
                "type.binding.initializer_mismatch",
                ActualSeverity::Error,
                "src/main.telos",
                1,
                0,
                vec![loc("src/main.telos", 0, 9)],
            )]),
        );
        assert!(matches!(m_bad_rel.as_slice(), [Mismatch::WrongRelatedSite { .. }]));

        // Related exact + extra warning (non-fatal by default) + extra error (fatal unless tolerated).
        let extra_err = diag("extra.err", ActualSeverity::Error, "src/main.telos", 4, 0, vec![]);
        let extra_warn = diag("warn.unused", ActualSeverity::Warning, "src/main.telos", 3, 0, vec![]);
        let exact_diag = diag(
            "type.binding.initializer_mismatch",
            ActualSeverity::Error,
            "src/main.telos",
            1,
            0,
            vec![loc("src/main.telos", 0, 5)],
        );

        let m_extra = match_fixture(&fix, &ActualResult::Failure(vec![exact_diag.clone(), extra_warn.clone(), extra_err.clone()]));
        assert!(matches!(m_extra.as_slice(), [Mismatch::UnexpectedDiagnostic { code, .. }] if code == "extra.err"));

        let fix_tol = fail_fixture(vec![exp], vec!["extra.err"], false);
        assert!(match_fixture(&fix_tol, &ActualResult::Failure(vec![exact_diag.clone(), extra_warn.clone(), extra_err])).is_empty());

        let fix_strict_warn = fail_fixture(vec![], vec![], true);
        let m_warn = match_fixture(&fix_strict_warn, &ActualResult::Failure(vec![extra_warn]));
        assert!(matches!(m_warn.as_slice(), [Mismatch::UnexpectedDiagnostic { code, .. }] if code == "warn.unused"));
    }
}
