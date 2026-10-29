//! Comment-preserving, span-aware surgical editing for `Archon.toml`.
//!
//! Provides [`ManifestDocument`] to perform lossless table updates (`upsert_dependency`,
//! `remove_dependency`) while maintaining comments, formatting, and section order,
//! with in-memory round-trip validation against [`Manifest::parse`].

use crate::error::ProjectError;
use crate::manifest::{Manifest, ManifestError};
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
}
