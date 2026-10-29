//! Comment-preserving, span-aware surgical editing for `Archon.toml`.
//!
//! Provides [`ManifestDocument`] to perform lossless table updates (`upsert_dependency`,
//! `remove_dependency`) while maintaining comments, formatting, and section order,
//! with in-memory round-trip validation against [`Manifest::parse`].

use crate::error::ProjectError;
use crate::manifest::{Manifest, ManifestError, PackageName, WorkspaceManifest};
use std::ops::Range;
use std::path::Path;

/// Outcome of mutating a manifest document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutationOutcome {
    /// A new key was added.
    Added { key: String, formatted_value: String },
    /// An existing key's value was updated.
    Updated { key: String, old_value: String, new_value: String },
    /// The key already exists with the same value; no change made.
    Unchanged { key: String },
    /// An existing key was removed.
    Removed { key: String },
}

/// A parsed manifest document with its original text representation.
#[derive(Clone, Debug)]
pub struct ManifestDocument {
    source: String,
    manifest: Manifest,
}

impl ManifestDocument {
    /// Parses a manifest document from source text, verifying semantic validity.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        let manifest = Manifest::parse(text)?;
        Ok(Self {
            source: text.to_string(),
            manifest,
        })
    }

    /// Loads and parses a manifest document from a file path.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, ProjectError> {
        let path = path.as_ref();
        let text =
            std::fs::read_to_string(path).map_err(|error| ProjectError::InvalidProjectManifest(format!("Failed to read {}: {error}", path.display())))?;
        let manifest = Manifest::parse(&text).map_err(|error| ProjectError::InvalidProjectManifest(format!("{}: {error}", path.display())))?;
        Ok(Self { source: text, manifest })
    }

    /// The validated manifest product.
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// The raw manifest source text.
    pub fn source(&self) -> &str {
        &self.source
    }
}

impl std::fmt::Display for ManifestDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.source)
    }
}

impl ManifestDocument {
    /// Adds or updates a dependency in the given table (`dependencies` or `dev-dependencies`).
    pub fn upsert_dependency(&mut self, table_name: &str, key: &str, formatted_value: &str) -> Result<MutationOutcome, ManifestError> {
        let doc_sections = parse_sections(&self.source);
        let target_sec = doc_sections.iter().find(|s| s.name == table_name);

        let (new_source, outcome) = match target_sec {
            Some(sec) => {
                // Table exists. Check for existing key in this table.
                if let Some(entry) = sec.entries.iter().find(|e| e.key == key) {
                    let old_val = self.source[entry.val_start..entry.val_end].trim().to_string();
                    let trimmed_new = formatted_value.trim();
                    if old_val == trimmed_new {
                        return Ok(MutationOutcome::Unchanged { key: key.to_string() });
                    }
                    let mut updated = self.source.clone();
                    updated.replace_range(entry.val_start..entry.val_end, trimmed_new);
                    (
                        updated,
                        MutationOutcome::Updated {
                            key: key.to_string(),
                            old_value: old_val,
                            new_value: trimmed_new.to_string(),
                        },
                    )
                } else {
                    // Key not found in existing table. Insert alphabetically among entries.
                    let insertion_offset = if let Some(first_after) = sec.entries.iter().find(|e| e.key.as_str() > key) {
                        first_after.line_start
                    } else if let Some(last_entry) = sec.entries.last() {
                        last_entry.line_end
                    } else {
                        // Table header line end
                        sec.header_end
                    };

                    let line_to_insert = format!("{key} = {formatted_value}\n");
                    let mut updated = self.source.clone();
                    updated.insert_str(insertion_offset, &line_to_insert);
                    (
                        updated,
                        MutationOutcome::Added {
                            key: key.to_string(),
                            formatted_value: formatted_value.to_string(),
                        },
                    )
                }
            }
            None => {
                // Table does not exist. We must insert `\n[{table_name}]\n{key} = {formatted_value}\n`
                let insert_offset = find_new_table_insert_offset(&self.source, &doc_sections, table_name);
                let mut block = String::new();
                if insert_offset > 0 && !self.source[..insert_offset].ends_with("\n\n") {
                    if !self.source[..insert_offset].ends_with('\n') {
                        block.push('\n');
                    }
                    block.push('\n');
                }
                block.push_str(&format!("[{table_name}]\n{key} = {formatted_value}\n"));
                if insert_offset < self.source.len() && !self.source[insert_offset..].starts_with('\n') {
                    block.push('\n');
                }

                let mut updated = self.source.clone();
                updated.insert_str(insert_offset, &block);
                (
                    updated,
                    MutationOutcome::Added {
                        key: key.to_string(),
                        formatted_value: formatted_value.to_string(),
                    },
                )
            }
        };

        // Round-trip validation
        let new_manifest = Manifest::parse(&new_source)?;
        self.source = new_source;
        self.manifest = new_manifest;
        Ok(outcome)
    }

    /// Removes a dependency from the given table (`dependencies` or `dev-dependencies`).
    pub fn remove_dependency(&mut self, table_name: &str, key: &str) -> Result<MutationOutcome, ManifestError> {
        let doc_sections = parse_sections(&self.source);
        let Some(sec) = doc_sections.iter().find(|s| s.name == table_name) else {
            return Ok(MutationOutcome::Unchanged { key: key.to_string() });
        };

        let Some(entry) = sec.entries.iter().find(|e| e.key == key) else {
            return Ok(MutationOutcome::Unchanged { key: key.to_string() });
        };

        let mut updated = self.source.clone();
        if sec.entries.len() == 1 && !sec.has_comments {
            // Remove the whole section: from header_start (or preceding newline) to entry.line_end
            let mut start = sec.header_start;
            // Eat preceding empty line if present
            if start > 0 && updated[..start].ends_with("\n\n") {
                start -= 1;
            }
            let mut end = entry.line_end;
            if end < updated.len() && updated[end..].starts_with('\n') {
                end += 1;
            }
            updated.replace_range(start..end, "");
        } else {
            // Remove just the entry line
            updated.replace_range(entry.line_start..entry.line_end, "");
        }

        // Validate
        let new_manifest = Manifest::parse(&updated)?;
        self.source = updated;
        self.manifest = new_manifest;
        Ok(MutationOutcome::Removed { key: key.to_string() })
    }
}

#[derive(Debug)]
struct DocSection {
    name: String,
    header_start: usize,
    header_end: usize,
    entries: Vec<DocEntry>,
    has_comments: bool,
}

#[derive(Debug)]
struct DocEntry {
    key: String,
    line_start: usize,
    line_end: usize,
    val_start: usize,
    val_end: usize,
}

fn parse_sections(source: &str) -> Vec<DocSection> {
    let mut sections: Vec<DocSection> = Vec::new();
    let mut current_sec: Option<DocSection> = None;
    let mut byte_offset = 0;

    for line in source.split_inclusive('\n') {
        let line_len = line.len();
        let line_start = byte_offset;
        let line_end = byte_offset + line_len;
        byte_offset = line_end;

        let trimmed = line.trim();
        if trimmed.starts_with('[') && !trimmed.starts_with("[[") && trimmed.ends_with(']') {
            let sec_name = trimmed[1..trimmed.len() - 1].trim().to_string();
            if let Some(sec) = current_sec.take() {
                sections.push(sec);
            }
            current_sec = Some(DocSection {
                name: sec_name,
                header_start: line_start,
                header_end: line_end,
                entries: Vec::new(),
                has_comments: false,
            });
            continue;
        }

        if trimmed.starts_with("[[") {
            if let Some(sec) = current_sec.take() {
                sections.push(sec);
            }
            // Array tables are not parsed as DocSection for dependencies
            continue;
        }

        if let Some(sec) = &mut current_sec {
            if trimmed.starts_with('#') {
                sec.has_comments = true;
                continue;
            }
            if trimmed.is_empty() {
                continue;
            }

            // Check for key = value
            if let Some(eq_idx) = line.find('=') {
                let key_part = line[..eq_idx].trim();
                let key = key_part.trim_matches('"').trim_matches('\'').to_string();
                let val_part_with_comment = &line[eq_idx + 1..];

                // Value start is after '=' and leading spaces
                let leading_val_spaces = val_part_with_comment.len() - val_part_with_comment.trim_start().len();
                let val_start = line_start + eq_idx + 1 + leading_val_spaces;

                // Value end: check if there is an inline comment
                let val_trimmed = val_part_with_comment.trim_start();
                let val_end = if val_trimmed.starts_with('{') {
                    // Inline table: ends at matching '}'
                    if let Some(rbrace) = val_trimmed.find('}') {
                        val_start + rbrace + 1
                    } else {
                        line_start + eq_idx + 1 + val_part_with_comment.trim_end().len()
                    }
                } else if let Some(stripped) = val_trimmed.strip_prefix('"') {
                    // String literal: ends at closing '"'
                    if let Some(closing) = stripped.find('"') {
                        val_start + 1 + closing + 1
                    } else {
                        line_start + eq_idx + 1 + val_part_with_comment.trim_end().len()
                    }
                } else if let Some(hash_idx) = val_trimmed.find('#') {
                    sec.has_comments = true;
                    val_start + val_trimmed[..hash_idx].trim_end().len()
                } else {
                    line_start + eq_idx + 1 + val_part_with_comment.trim_end().len()
                };

                sec.entries.push(DocEntry {
                    key,
                    line_start,
                    line_end,
                    val_start,
                    val_end,
                });
            }
        }
    }

    if let Some(sec) = current_sec {
        sections.push(sec);
    }

    sections
}

fn find_new_table_insert_offset(source: &str, sections: &[DocSection], new_table: &str) -> usize {
    // Determine target ordering
    let order_rank = |name: &str| -> usize {
        match name {
            "package" => 1,
            "lib" => 2,
            "bin" => 3,
            "dependencies" => 4,
            "dev-dependencies" => 5,
            "tests" => 6,
            "examples" => 7,
            "benches" => 8,
            _ => 9,
        }
    };

    let target_rank = order_rank(new_table);

    // Look for first section with rank > target_rank
    for sec in sections {
        if order_rank(&sec.name) > target_rank {
            return sec.header_start;
        }
    }

    // Also check for `[[test]]`, `[[example]]`, `[[bench]]` in source if not captured as DocSection
    let later_tags = if target_rank <= 5 {
        &["[[test]]", "[[example]]", "[[bench]]", "[tests]", "[examples]", "[benches]"][..]
    } else {
        &[][..]
    };

    for tag in later_tags {
        if let Some(pos) = source.find(tag) {
            return pos;
        }
    }

    source.len()
}

/// A parsed virtual workspace manifest document preserving comments and source formatting.
#[derive(Clone, Debug)]
pub struct WorkspaceManifestDocument {
    source: String,
    manifest: WorkspaceManifest,
}

impl WorkspaceManifestDocument {
    /// Parses a virtual workspace manifest document from source text.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        let manifest = WorkspaceManifest::parse(text)?;
        Ok(Self {
            source: text.to_string(),
            manifest,
        })
    }

    /// Loads and parses a virtual workspace manifest document from a file path.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, ProjectError> {
        let path = path.as_ref();
        let text =
            std::fs::read_to_string(path).map_err(|error| ProjectError::InvalidProjectManifest(format!("Failed to read {}: {error}", path.display())))?;
        let manifest = WorkspaceManifest::parse(&text).map_err(|error| ProjectError::InvalidProjectManifest(format!("{}: {error}", path.display())))?;
        Ok(Self { source: text, manifest })
    }

    /// The validated workspace manifest product.
    pub fn manifest(&self) -> &WorkspaceManifest {
        &self.manifest
    }

    /// The raw workspace manifest source text.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Adds a pattern to `[workspace].members` in alphabetical order if not already present.
    pub fn add_member_pattern(&mut self, pattern: &str) -> Result<MutationOutcome, ManifestError> {
        if self.manifest.members.iter().any(|m| m.as_str() == pattern) {
            return Ok(MutationOutcome::Unchanged { key: pattern.to_string() });
        }
        let existing_spans: Vec<(&str, Range<usize>)> = self
            .manifest
            .members
            .iter()
            .filter_map(|m| m.span.clone().map(|s| (m.as_str(), s)))
            .collect();
        let updated = insert_into_workspace_array(&self.source, "members", pattern, &existing_spans)?;
        let new_manifest = WorkspaceManifest::parse(&updated)?;
        self.source = updated;
        self.manifest = new_manifest;
        Ok(MutationOutcome::Added {
            key: "members".to_string(),
            formatted_value: format!("\"{pattern}\""),
        })
    }

    /// Removes an exact pattern from `[workspace].members` if present.
    pub fn remove_member_pattern(&mut self, pattern: &str) -> Result<MutationOutcome, ManifestError> {
        let Some(entry) = self.manifest.members.iter().find(|m| m.as_str() == pattern) else {
            return Ok(MutationOutcome::Unchanged { key: pattern.to_string() });
        };
        let Some(span) = entry.span.clone() else {
            return Ok(MutationOutcome::Unchanged { key: pattern.to_string() });
        };
        let updated = remove_from_workspace_array(&self.source, span);
        let new_manifest = WorkspaceManifest::parse(&updated)?;
        self.source = updated;
        self.manifest = new_manifest;
        Ok(MutationOutcome::Removed { key: pattern.to_string() })
    }

    /// Adds a pattern to `[workspace].exclude` in alphabetical order if not already present.
    pub fn add_exclude_pattern(&mut self, pattern: &str) -> Result<MutationOutcome, ManifestError> {
        if self.manifest.exclude.iter().any(|m| m.as_str() == pattern) {
            return Ok(MutationOutcome::Unchanged { key: pattern.to_string() });
        }
        let existing_spans: Vec<(&str, Range<usize>)> = self
            .manifest
            .exclude
            .iter()
            .filter_map(|m| m.span.clone().map(|s| (m.as_str(), s)))
            .collect();
        let updated = insert_into_workspace_array(&self.source, "exclude", pattern, &existing_spans)?;
        let new_manifest = WorkspaceManifest::parse(&updated)?;
        self.source = updated;
        self.manifest = new_manifest;
        Ok(MutationOutcome::Added {
            key: "exclude".to_string(),
            formatted_value: format!("\"{pattern}\""),
        })
    }

    /// Removes an exact pattern from `[workspace].exclude` if present.
    pub fn remove_exclude_pattern(&mut self, pattern: &str) -> Result<MutationOutcome, ManifestError> {
        let Some(entry) = self.manifest.exclude.iter().find(|m| m.as_str() == pattern) else {
            return Ok(MutationOutcome::Unchanged { key: pattern.to_string() });
        };
        let Some(span) = entry.span.clone() else {
            return Ok(MutationOutcome::Unchanged { key: pattern.to_string() });
        };
        let updated = remove_from_workspace_array(&self.source, span);
        let new_manifest = WorkspaceManifest::parse(&updated)?;
        self.source = updated;
        self.manifest = new_manifest;
        Ok(MutationOutcome::Removed { key: pattern.to_string() })
    }

    /// Removes a package identity from `[workspace].default-members` if present.
    pub fn remove_default_member(&mut self, pkg_name: &PackageName) -> Result<MutationOutcome, ManifestError> {
        let Some((_, Some(span))) = self.manifest.default_member_spans.iter().find(|(p, _)| p == pkg_name) else {
            return Ok(MutationOutcome::Unchanged {
                key: pkg_name.as_str().to_string(),
            });
        };
        let updated = remove_from_workspace_array(&self.source, span.clone());
        let new_manifest = WorkspaceManifest::parse(&updated)?;
        self.source = updated;
        self.manifest = new_manifest;
        Ok(MutationOutcome::Removed {
            key: pkg_name.as_str().to_string(),
        })
    }
}

impl std::fmt::Display for WorkspaceManifestDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.source)
    }
}

fn find_workspace_array_brackets(source: &str, key: &str) -> Option<(usize, usize)> {
    let mut in_workspace = false;
    let mut byte_offset = 0;

    for line in source.split_inclusive('\n') {
        let line_start = byte_offset;
        byte_offset += line.len();
        let trimmed = line.trim();
        if trimmed.starts_with('[') && !trimmed.starts_with("[[") && trimmed.ends_with(']') {
            let sec_name = trimmed[1..trimmed.len() - 1].trim();
            in_workspace = sec_name == "workspace";
            continue;
        }
        if !in_workspace || trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }
        if let Some(eq_idx) = line.find('=') {
            let k = line[..eq_idx].trim().trim_matches('"').trim_matches('\'');
            if k == key {
                let after_eq = line_start + eq_idx + 1;
                let rest = &source[after_eq..];
                let open_rel = rest.find('[')?;
                let open_idx = after_eq + open_rel;
                let mut in_string = false;
                let mut escape = false;
                let mut in_comment = false;
                for (i, ch) in source[open_idx + 1..].char_indices() {
                    if in_comment {
                        if ch == '\n' {
                            in_comment = false;
                        }
                        continue;
                    }
                    if in_string {
                        if escape {
                            escape = false;
                        } else if ch == '\\' {
                            escape = true;
                        } else if ch == '"' {
                            in_string = false;
                        }
                        continue;
                    }
                    match ch {
                        '"' => in_string = true,
                        '#' => in_comment = true,
                        ']' => return Some((open_idx, open_idx + 1 + i)),
                        _ => {}
                    }
                }
            }
        }
    }
    None
}

fn insert_into_workspace_array(source: &str, key: &str, new_item: &str, existing_spans: &[(&str, Range<usize>)]) -> Result<String, ManifestError> {
    if let Some((open_bracket, close_bracket)) = find_workspace_array_brackets(source, key) {
        let inside = &source[open_bracket + 1..close_bracket];
        let is_multiline = inside.contains('\n');
        let mut updated = source.to_string();

        if is_multiline {
            if let Some((_, next_span)) = existing_spans.iter().find(|(val, _)| *val > new_item) {
                let line_start = source[..next_span.start].rfind('\n').map(|i| i + 1).unwrap_or(0);
                let indent = &source[line_start..next_span.start];
                let indent_spaces: String = indent.chars().take_while(|c| c.is_whitespace()).collect();
                let indent_str = if indent_spaces.is_empty() { "    " } else { &indent_spaces };
                updated.insert_str(line_start, &format!("{indent_str}\"{new_item}\",\n"));
            } else if let Some((_, last_span)) = existing_spans.last() {
                let line_start = source[..last_span.start].rfind('\n').map(|i| i + 1).unwrap_or(0);
                let indent: String = source[line_start..last_span.start].chars().take_while(|c| c.is_whitespace()).collect();
                let indent_str = if indent.is_empty() { "    " } else { &indent };
                let line_end = source[last_span.end..]
                    .find('\n')
                    .map(|i| last_span.end + i + 1)
                    .unwrap_or(close_bracket);
                let after_val = &source[last_span.end..line_end];
                let code_before_comment = after_val.split('#').next().unwrap_or(after_val);
                if !code_before_comment.contains(',') {
                    updated.insert(last_span.end, ',');
                    updated.insert_str(line_end + 1, &format!("{indent_str}\"{new_item}\",\n"));
                } else {
                    updated.insert_str(line_end, &format!("{indent_str}\"{new_item}\",\n"));
                }
            } else {
                let close_line_start = source[..close_bracket].rfind('\n').map(|i| i + 1).unwrap_or(close_bracket);
                updated.insert_str(close_line_start, &format!("    \"{new_item}\",\n"));
            }
        } else if existing_spans.is_empty() {
            updated.replace_range(open_bracket + 1..close_bracket, &format!("\"{new_item}\""));
        } else if let Some((_, next_span)) = existing_spans.iter().find(|(val, _)| *val > new_item) {
            updated.insert_str(next_span.start, &format!("\"{new_item}\", "));
        } else if let Some((_, last_span)) = existing_spans.last() {
            let trailing = &source[last_span.end..close_bracket];
            if trailing.contains(',') {
                updated.insert_str(close_bracket, &format!(" \"{new_item}\""));
            } else {
                updated.insert_str(last_span.end, &format!(", \"{new_item}\""));
            }
        }
        return Ok(updated);
    }

    // Key does not exist yet in [workspace]; append at the end of the file
    let mut updated = source.to_string();
    if !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&format!("\n{key} = [\n    \"{new_item}\",\n]\n"));
    Ok(updated)
}

fn remove_from_workspace_array(source: &str, span: Range<usize>) -> String {
    let line_start = source[..span.start].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = source[span.end..]
        .find('\n')
        .map(|i| span.end + i + 1)
        .unwrap_or(source.len());
    let before_on_line = source[line_start..span.start].trim();
    let after_on_line = source[span.end..line_end].trim();
    let after_without_comment = after_on_line.split('#').next().unwrap_or(after_on_line).trim();

    let mut updated = source.to_string();
    if before_on_line.is_empty() && (after_without_comment.is_empty() || after_without_comment == ",") {
        updated.replace_range(line_start..line_end, "");
        return updated;
    }

    // Inline array removal
    let mut remove_start = span.start;
    let mut remove_end = span.end;
    let after_bytes = &source[span.end..line_end];
    if let Some(comma_rel) = after_bytes.find(',') {
        if after_bytes[..comma_rel].trim().is_empty() {
            remove_end = span.end + comma_rel + 1;
            while remove_end < line_end && source.as_bytes()[remove_end] == b' ' {
                remove_end += 1;
            }
            updated.replace_range(remove_start..remove_end, "");
            return updated;
        }
    }
    let before_bytes = &source[line_start..span.start];
    if let Some(comma_rel) = before_bytes.rfind(',') {
        if before_bytes[comma_rel + 1..].trim().is_empty() {
            remove_start = line_start + comma_rel;
            while remove_start > line_start && source.as_bytes()[remove_start - 1] == b' ' {
                remove_start -= 1;
            }
        }
    }
    updated.replace_range(remove_start..remove_end, "");
    updated
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE_MANIFEST: &str = r#"[package]
name = "atlas"
namespace = "atlas"
version = "0.1.0"

[[bin]]
name = "atlas"
entry = "atlas.main"
"#;

    #[test]
    fn adds_dependency_to_new_section() {
        let mut doc = ManifestDocument::parse(BASE_MANIFEST).expect("valid manifest");
        let outcome = doc.upsert_dependency("dependencies", "collections", "\"^1.4.0\"").expect("upsert ok");
        assert_eq!(
            outcome,
            MutationOutcome::Added {
                key: "collections".into(),
                formatted_value: "\"^1.4.0\"".into(),
            }
        );
        let src = doc.to_string();
        assert!(src.contains("[dependencies]\ncollections = \"^1.4.0\"\n"), "{src}");
    }

    #[test]
    fn inserts_alphabetically_among_existing_dependencies() {
        let mut doc = ManifestDocument::parse(BASE_MANIFEST).expect("valid manifest");
        doc.upsert_dependency("dependencies", "zebra", "\"1.0.0\"").expect("add zebra");
        doc.upsert_dependency("dependencies", "alpha", "\"1.0.0\"").expect("add alpha");
        doc.upsert_dependency("dependencies", "middle", "\"1.0.0\"").expect("add middle");

        let src = doc.to_string();
        let alpha_pos = src.find("alpha").expect("alpha pos");
        let middle_pos = src.find("middle").expect("middle pos");
        let zebra_pos = src.find("zebra").expect("zebra pos");
        assert!(alpha_pos < middle_pos && middle_pos < zebra_pos, "expected alphabetical order in {src}");
    }

    #[test]
    fn updates_existing_dependency_and_preserves_inline_comment() {
        let manifest_text = r#"[package]
name = "atlas"
namespace = "atlas"
version = "0.1.0"

[[bin]]
name = "atlas"
entry = "atlas.main"

[dependencies]
collections = "^1.0.0" # essential collections
"#;
        let mut doc = ManifestDocument::parse(manifest_text).expect("valid");
        let outcome = doc.upsert_dependency("dependencies", "collections", "\"^1.4.0\"").expect("update");
        assert_eq!(
            outcome,
            MutationOutcome::Updated {
                key: "collections".into(),
                old_value: "\"^1.0.0\"".into(),
                new_value: "\"^1.4.0\"".into(),
            }
        );
        let src = doc.to_string();
        assert!(src.contains("collections = \"^1.4.0\" # essential collections"), "{src}");
    }

    #[test]
    fn no_op_when_value_is_identical() {
        let manifest_text = r#"[package]
name = "atlas"
namespace = "atlas"
version = "0.1.0"

[[bin]]
name = "atlas"
entry = "atlas.main"

[dependencies]
collections = "^1.4.0"
"#;
        let mut doc = ManifestDocument::parse(manifest_text).expect("valid");
        let outcome = doc.upsert_dependency("dependencies", "collections", "\"^1.4.0\"").expect("upsert");
        assert_eq!(outcome, MutationOutcome::Unchanged { key: "collections".into() });
        assert_eq!(doc.to_string(), manifest_text);
    }

    #[test]
    fn removes_dependency_and_cleans_empty_section_round_trip() {
        let mut doc = ManifestDocument::parse(BASE_MANIFEST).expect("valid");
        doc.upsert_dependency("dependencies", "collections", "\"^1.4.0\"").expect("add");
        assert!(doc.to_string().contains("[dependencies]"));

        let rm_outcome = doc.remove_dependency("dependencies", "collections").expect("remove");
        assert_eq!(rm_outcome, MutationOutcome::Removed { key: "collections".into() });
        assert_eq!(doc.to_string().trim(), BASE_MANIFEST.trim());
    }

    #[test]
    fn workspace_manifest_document_adds_and_removes_members_preserving_comments() {
        let ws_text = r#"# Workspace root
[workspace]
members = [
    "packages/parse",
    "packages/uuid",
]
exclude = [
    "packages/immer",
]
"#;
        let mut doc = WorkspaceManifestDocument::parse(ws_text).expect("valid ws");
        let add_out = doc.add_member_pattern("packages/slotmap").expect("add slotmap");
        assert!(matches!(add_out, MutationOutcome::Added { .. }));
        let s = doc.to_string();
        assert!(s.starts_with("# Workspace root\n[workspace]"));
        let p_parse = s.find("\"packages/parse\"").unwrap();
        let p_slot = s.find("\"packages/slotmap\"").unwrap();
        let p_uuid = s.find("\"packages/uuid\"").unwrap();
        assert!(p_parse < p_slot && p_slot < p_uuid, "expected alphabetical insertion: {s}");

        let rm_out = doc.remove_member_pattern("packages/slotmap").expect("remove slotmap");
        assert_eq!(rm_out, MutationOutcome::Removed { key: "packages/slotmap".into() });
        assert_eq!(doc.to_string(), ws_text);
    }
}
