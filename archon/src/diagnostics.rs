//! Rich diagnostic reporting for Archon commands using `phalcom-diagnostics`.

use phalcom_diagnostics::{Label, LabelKind, RenderConfig, ReportNote, ReportSection, ReportSectionKind, Severity, SourceSnippet, format_diagnostic};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// A structured Archon diagnostic report.
#[derive(Clone, Debug)]
pub struct ArchonDiagnostic {
    pub code: &'static str,
    pub message: String,
    pub manifest_path: Option<PathBuf>,
    pub manifest_source: Option<String>,
    pub package_name: Option<String>,
    pub span: Option<Range<usize>>,
    pub notes: Vec<ReportNote>,
    pub sections: Vec<ReportSection>,
}

impl ArchonDiagnostic {
    /// Creates a new diagnostic with the given stable `ARCHON-*` code and message.
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            manifest_path: None,
            manifest_source: None,
            package_name: None,
            span: None,
            notes: Vec::new(),
            sections: Vec::new(),
        }
    }

    /// Attaches the manifest path (and reads its contents for source snippet extraction if possible).
    pub fn with_manifest(mut self, path: impl AsRef<Path>) -> Self {
        let p = path.as_ref().to_path_buf();
        if let Ok(source) = std::fs::read_to_string(&p) {
            self.manifest_source = Some(source);
        }
        self.manifest_path = Some(p);
        self
    }

    /// Attaches the manifest source directly.
    pub fn with_manifest_source(mut self, source: impl Into<String>) -> Self {
        self.manifest_source = Some(source.into());
        self
    }

    /// Attaches a source span in the manifest.
    pub fn with_span(mut self, span: Range<usize>) -> Self {
        self.span = Some(span);
        self
    }

    /// Attaches the package name for context.
    pub fn with_package(mut self, name: impl Into<String>) -> Self {
        self.package_name = Some(name.into());
        self
    }

    /// Attaches a `help:` note.
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.notes.push(ReportNote {
            message: help.into(),
            is_help: true,
        });
        self
    }

    /// Attaches a `note:` note.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(ReportNote {
            message: note.into(),
            is_help: false,
        });
        self
    }

    /// Attaches a report section.
    pub fn with_section(mut self, section: ReportSection) -> Self {
        self.sections.push(section);
        self
    }

    /// Renders the diagnostic according to `config` and format (Text or JSON).
    pub fn render(&self, json: bool, config: &RenderConfig) -> String {
        if json {
            let mut context_lines = Vec::new();
            if let Some(pkg) = &self.package_name {
                context_lines.push(format!("package: {pkg}"));
            }
            if let Some(path) = &self.manifest_path {
                context_lines.push(format!("manifest: {}", path.display()));
            }
            for sec in &self.sections {
                for line in &sec.lines {
                    context_lines.push(line.clone());
                }
            }

            let notes_json: Vec<serde_json::Value> = self
                .notes
                .iter()
                .map(|n| {
                    serde_json::json!({
                        "kind": if n.is_help { "help" } else { "note" },
                        "message": n.message,
                    })
                })
                .collect();

            let payload = serde_json::json!({
                "severity": "error",
                "code": self.code,
                "message": self.message,
                "family": "archon",
                "package": self.package_name,
                "manifest": self.manifest_path.as_ref().map(|p| p.display().to_string()),
                "notes": notes_json,
                "context": context_lines,
            });
            return format!("{}\n", payload);
        }

        // Text mode
        let mut sections = self.sections.clone();
        if !sections.iter().any(|s| s.kind == ReportSectionKind::Context) && (self.package_name.is_some() || self.manifest_path.is_some()) {
            let mut lines = Vec::new();
            if let Some(pkg) = &self.package_name {
                lines.push(format!("package: {pkg}"));
            }
            if let Some(path) = &self.manifest_path {
                lines.push(format!("manifest: {}", path.display()));
            }
            sections.push(ReportSection {
                kind: ReportSectionKind::Context,
                lines,
            });
        }

        let mut snippets = Vec::new();
        if let (Some(source), Some(span)) = (&self.manifest_source, &self.span) {
            let file_str = self.manifest_path.as_ref().map(|p| p.display().to_string());
            let label = Label {
                span: span.clone().into(),
                text: "",
                kind: LabelKind::Primary,
            };
            snippets.push(SourceSnippet {
                file: file_str,
                source,
                labels: vec![label],
            });
        }

        format_diagnostic(Some(self.code), Severity::Error, &self.message, &snippets, &self.notes, &sections, config)
    }
}

/// Finds the closest candidate name within Damerau-Levenshtein edit distance <= 2.
pub fn suggest_closest_name<'a>(target: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let mut best_candidate: Option<(&'a str, usize)> = None;

    for candidate in candidates {
        if candidate == target {
            continue;
        }
        let distance = damerau_levenshtein_distance(target, candidate);
        if distance <= 2 {
            match best_candidate {
                Some((_, best_dist)) if distance < best_dist => {
                    best_candidate = Some((candidate, distance));
                }
                None => {
                    best_candidate = Some((candidate, distance));
                }
                _ => {}
            }
        }
    }

    best_candidate.map(|(c, _)| c.to_string())
}

fn damerau_levenshtein_distance(s1: &str, s2: &str) -> usize {
    let s1_chars: Vec<char> = s1.chars().collect();
    let s2_chars: Vec<char> = s2.chars().collect();
    let l1 = s1_chars.len();
    let l2 = s2_chars.len();

    if l1 == 0 {
        return l2;
    }
    if l2 == 0 {
        return l1;
    }

    let mut matrix = vec![vec![0usize; l2 + 1]; l1 + 1];

    for (i, row) in matrix.iter_mut().enumerate().take(l1 + 1) {
        row[0] = i;
    }
    for (j, cell) in matrix[0].iter_mut().enumerate().take(l2 + 1) {
        *cell = j;
    }

    for i in 1..=l1 {
        for j in 1..=l2 {
            let cost = if s1_chars[i - 1] == s2_chars[j - 1] { 0 } else { 1 };

            let mut d = std::cmp::min(
                std::cmp::min(
                    matrix[i - 1][j] + 1, // deletion
                    matrix[i][j - 1] + 1, // insertion
                ),
                matrix[i - 1][j - 1] + cost, // substitution
            );

            // Transposition
            if i > 1 && j > 1 && s1_chars[i - 1] == s2_chars[j - 2] && s1_chars[i - 2] == s2_chars[j - 1] {
                d = std::cmp::min(d, matrix[i - 2][j - 2] + 1);
            }

            matrix[i][j] = d;
        }
    }

    matrix[l1][l2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_damerau_levenshtein_transposition() {
        assert_eq!(damerau_levenshtein_distance("collectinos", "collections"), 1);
        assert_eq!(damerau_levenshtein_distance("geometyr", "geometry"), 1);
        assert_eq!(damerau_levenshtein_distance("abc", "def"), 3);
    }

    #[test]
    fn test_suggest_closest_name() {
        let candidates = ["collections", "geometry", "testkit"];
        assert_eq!(suggest_closest_name("collectinos", candidates.iter().copied()), Some("collections".into()));
        assert_eq!(suggest_closest_name("geometyr", candidates.iter().copied()), Some("geometry".into()));
        assert_eq!(suggest_closest_name("completely_different", candidates.iter().copied()), None);
    }

    #[test]
    fn test_render_text_diagnostic() {
        let diag = ArchonDiagnostic::new("ARCHON-DEP-NOT-FOUND", "package `geometyr` was not found")
            .with_package("hello")
            .with_help("did you mean `geometry`?");
        let config = RenderConfig {
            color: phalcom_diagnostics::ColorMode::Never,
            glyphs: phalcom_diagnostics::GlyphSet::Ascii,
            width: 80,
        };
        let out = diag.render(false, &config);
        assert!(out.contains("error[ARCHON-DEP-NOT-FOUND]: package `geometyr` was not found"), "{out}");
        assert!(out.contains("help: did you mean `geometry`?"), "{out}");
        assert!(out.contains("package: hello"), "{out}");
    }
}
