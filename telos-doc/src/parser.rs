//! Telosdoc structural parser.

use crate::diagnostic::{DocDiagnostic, DocDiagnosticCode, DocDiagnosticSeverity};
use crate::directive::DocDirectiveSyntax;
use crate::example::{DocExampleMode, DocExampleSyntax};
use crate::raw::{RawDocBlock, RawDocLine};
use crate::reference::{DocReferenceSyntax, ReferenceTarget, parse_reference_target};
use crate::syntax::{DocDocumentSyntax, DocMarkdownFragment};
use phalcom_common::range::SourceRange;

/// Result of parsing a documentation block.
#[derive(Clone, Debug)]
pub struct DocParseResult {
    pub document: DocDocumentSyntax,
    pub diagnostics: Vec<DocDiagnostic>,
}

/// Parses a `RawDocBlock` into a structured `DocDocumentSyntax` with diagnostics.
pub fn parse_documentation(block: &RawDocBlock) -> DocParseResult {
    let mut parser = DocParser::new(block);
    parser.parse()
}

struct DocParser<'a> {
    block: &'a RawDocBlock,
    diagnostics: Vec<DocDiagnostic>,
}

impl<'a> DocParser<'a> {
    fn new(block: &'a RawDocBlock) -> Self {
        Self {
            block,
            diagnostics: Vec::new(),
        }
    }

    fn map_range(&self, start: usize, end: usize) -> SourceRange {
        map_normalized_range(&self.block.lines, start, end)
    }

    fn parse(&mut self) -> DocParseResult {
        let text = &self.block.text;
        let mut body_lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
        let mut lines = text.split('\n').enumerate().peekable();

        let mut summary_lines: Vec<String> = Vec::new();
        let mut summary_start_offset: Option<usize> = None;
        let mut summary_end_offset: Option<usize> = None;
        let mut in_summary = true;

        let mut directives: Vec<DocDirectiveSyntax> = Vec::new();
        let mut examples: Vec<DocExampleSyntax> = Vec::new();
        let mut current_offset = 0;

        let mut in_fence = false;
        let mut fence_char = '`';
        let mut fence_len = 0;
        let mut fence_lang = String::new();
        let mut fence_start_offset = 0;
        let mut fence_body = String::new();

        while let Some((line_index, line)) = lines.next() {
            let line_start = current_offset;
            let line_end = current_offset + line.len();
            current_offset = line_end + 1; // +1 for '\n'

            let trimmed = line.trim();

            // Check for code fence opening or closing
            if is_fence_delimiter(trimmed) {
                let (ch, count) = fence_marker(trimmed);
                if in_fence {
                    if ch == fence_char && count >= fence_len {
                        // Close fence
                        let example_range = self.map_range(fence_start_offset, line_end);
                        let (mode, clean_lang) = parse_example_mode(&fence_lang);
                        examples.push(DocExampleSyntax {
                            language: clean_lang.into_boxed_str(),
                            mode,
                            source: std::mem::take(&mut fence_body).into_boxed_str(),
                            range: example_range,
                        });
                        in_fence = false;
                        continue;
                    }
                } else {
                    // Open fence
                    in_fence = true;
                    fence_char = ch;
                    fence_len = count;
                    fence_start_offset = line_start;
                    fence_lang = trimmed[count..].trim().to_string();
                    in_summary = false;
                    continue;
                }
            }

            if in_fence {
                if !fence_body.is_empty() {
                    fence_body.push('\n');
                }
                fence_body.push_str(line);
                continue;
            }

            // Outside code fences
            if trimmed.is_empty() {
                if !summary_lines.is_empty() {
                    in_summary = false;
                }
                continue;
            }

            if trimmed.starts_with('#') {
                in_summary = false;
                continue;
            }

            // Check for directives
            if trimmed.starts_with('@') {
                in_summary = false;
                body_lines[line_index].clear();
                let segments = directive_segments(line);
                let last_segment = segments.len().saturating_sub(1);
                for (index, (start, end)) in segments.into_iter().enumerate() {
                    let segment = &line[start..end];
                    if let Some(directive) = self.parse_directive(
                        segment,
                        line_start + start,
                        line_start + end,
                        &mut lines,
                        &mut current_offset,
                        &mut body_lines,
                        index == last_segment,
                    ) {
                        directives.push(directive);
                    }
                }
                continue;
            }

            // In summary
            if in_summary {
                if summary_start_offset.is_none() {
                    summary_start_offset = Some(line_start);
                }
                summary_end_offset = Some(line_end);
                summary_lines.push(trimmed.to_string());
            }
        }

        if in_fence {
            self.diagnostics.push(DocDiagnostic {
                code: DocDiagnosticCode::UnclosedFence,
                severity: DocDiagnosticSeverity::Error,
                range: self.map_range(fence_start_offset, current_offset.saturating_sub(1)),
                message: "unclosed code fence in documentation".into(),
                labels: Box::new([]),
            });
        }

        let summary = match (summary_start_offset, summary_end_offset) {
            (Some(start), Some(end)) if !summary_lines.is_empty() => Some(DocMarkdownFragment {
                text: summary_lines.join(" ").into_boxed_str(),
                source_range: self.map_range(start, end),
            }),
            _ => None,
        };

        // Keep directive lines in their structured form, not duplicated in prose Markdown.
        let body_text = body_lines.join("\n");
        let references = self.extract_references(&body_text);

        let document = DocDocumentSyntax {
            summary,
            body: DocMarkdownFragment {
                text: body_text.into_boxed_str(),
                source_range: self.block.source_range,
            },
            directives: directives.into_boxed_slice(),
            references: references.into_boxed_slice(),
            examples: examples.into_boxed_slice(),
            source_range: self.block.source_range,
        };

        DocParseResult {
            document,
            diagnostics: self.diagnostics.clone(),
        }
    }

    fn parse_directive(
        &mut self,
        first_line: &str,
        line_start: usize,
        line_end: usize,
        lines: &mut std::iter::Peekable<std::iter::Enumerate<std::str::Split<'_, char>>>,
        current_offset: &mut usize,
        body_lines: &mut [String],
        consume_continuations: bool,
    ) -> Option<DocDirectiveSyntax> {
        let trimmed = first_line.trim_start();
        let leading_spaces = first_line.len() - trimmed.len();
        let dir_start = line_start + leading_spaces;

        let mut parts = trimmed.split_whitespace();
        let tag = parts.next()?;

        let mut desc_lines = Vec::new();
        let mut final_end = line_end;

        match tag {
            "@param" => {
                let name = parts.next()?;
                let rest_of_line = extract_after_words(trimmed, 2);
                let (clean_desc, _) = strip_directive_separator(rest_of_line);
                if !clean_desc.is_empty() {
                    desc_lines.push(clean_desc.to_string());
                }
                if consume_continuations {
                    self.consume_continuation_lines(lines, current_offset, &mut desc_lines, &mut final_end, body_lines);
                }

                let full_desc = desc_lines.join(" ");
                let dir_range = self.map_range(dir_start, final_end);
                Some(DocDirectiveSyntax::Param {
                    name: name.into(),
                    description: DocMarkdownFragment {
                        text: full_desc.into_boxed_str(),
                        source_range: dir_range,
                    },
                    range: dir_range,
                })
            }
            "@typeparam" => {
                let name = parts.next()?;
                let rest_of_line = extract_after_words(trimmed, 2);
                let (clean_desc, _) = strip_directive_separator(rest_of_line);
                if !clean_desc.is_empty() {
                    desc_lines.push(clean_desc.to_string());
                }
                if consume_continuations {
                    self.consume_continuation_lines(lines, current_offset, &mut desc_lines, &mut final_end, body_lines);
                }

                let full_desc = desc_lines.join(" ");
                let dir_range = self.map_range(dir_start, final_end);
                Some(DocDirectiveSyntax::TypeParam {
                    name: name.into(),
                    description: DocMarkdownFragment {
                        text: full_desc.into_boxed_str(),
                        source_range: dir_range,
                    },
                    range: dir_range,
                })
            }
            "@returns" | "@return" => {
                let rest_of_line = extract_after_words(trimmed, 1);
                let (clean_desc, _) = strip_directive_separator(rest_of_line);
                if !clean_desc.is_empty() {
                    desc_lines.push(clean_desc.to_string());
                }
                if consume_continuations {
                    self.consume_continuation_lines(lines, current_offset, &mut desc_lines, &mut final_end, body_lines);
                }

                let full_desc = desc_lines.join(" ");
                let dir_range = self.map_range(dir_start, final_end);
                Some(DocDirectiveSyntax::Returns {
                    description: DocMarkdownFragment {
                        text: full_desc.into_boxed_str(),
                        source_range: dir_range,
                    },
                    range: dir_range,
                })
            }
            "@raises" | "@throws" => {
                let target_raw = parts.next()?;
                let rest_of_line = extract_after_words(trimmed, 2);
                let (clean_desc, _) = strip_directive_separator(rest_of_line);
                if !clean_desc.is_empty() {
                    desc_lines.push(clean_desc.to_string());
                }
                if consume_continuations {
                    self.consume_continuation_lines(lines, current_offset, &mut desc_lines, &mut final_end, body_lines);
                }

                let full_desc = desc_lines.join(" ");
                let dir_range = self.map_range(dir_start, final_end);
                let target = parse_single_reference(target_raw, dir_range);
                Some(DocDirectiveSyntax::Raises {
                    target,
                    description: DocMarkdownFragment {
                        text: full_desc.into_boxed_str(),
                        source_range: dir_range,
                    },
                    range: dir_range,
                })
            }
            "@see" => {
                let rest_of_line = extract_after_words(trimmed, 1);
                let dir_range = self.map_range(dir_start, final_end);
                let mut targets = Vec::new();
                for target_raw in rest_of_line.split_whitespace() {
                    targets.push(parse_single_reference(target_raw, dir_range));
                }
                Some(DocDirectiveSyntax::See {
                    targets: targets.into_boxed_slice(),
                    range: dir_range,
                })
            }
            other => {
                self.diagnostics.push(DocDiagnostic {
                    code: DocDiagnosticCode::UnknownDirective,
                    severity: DocDiagnosticSeverity::Warning,
                    range: self.map_range(dir_start, line_end),
                    message: format!("unknown documentation directive `{other}`").into_boxed_str(),
                    labels: Box::new([]),
                });
                None
            }
        }
    }

    fn consume_continuation_lines(
        &self,
        lines: &mut std::iter::Peekable<std::iter::Enumerate<std::str::Split<'_, char>>>,
        current_offset: &mut usize,
        desc_lines: &mut Vec<String>,
        final_end: &mut usize,
        body_lines: &mut [String],
    ) {
        while let Some(&(line_index, next_line)) = lines.peek() {
            let next_trimmed = next_line.trim();
            if next_trimmed.is_empty() || next_trimmed.starts_with('@') || next_trimmed.starts_with('#') || is_fence_delimiter(next_trimmed) {
                break;
            }
            // If line is indented or continues the paragraph
            let next_line_len = next_line.len();
            *final_end = *current_offset + next_line_len;
            *current_offset = *final_end + 1;
            desc_lines.push(next_trimmed.to_string());
            body_lines[line_index].clear();
            lines.next();
        }
    }

    fn extract_references(&self, text: &str) -> Vec<DocReferenceSyntax> {
        let mut references = Vec::new();
        let bytes = text.as_bytes();
        let mut i = 0;

        while i < bytes.len() {
            // Check for [`...`]
            if bytes[i] == b'[' && i + 1 < bytes.len() && bytes[i + 1] == b'`' {
                let start = i;
                let content_start = i + 2;
                if let Some(content_end) = text[content_start..].find('`') {
                    let abs_content_end = content_start + content_end;
                    if abs_content_end + 1 < bytes.len() && bytes[abs_content_end + 1] == b']' {
                        let end = abs_content_end + 2;
                        let target_str = &text[content_start..abs_content_end];
                        let range = self.map_range(start, end);
                        references.push(parse_single_reference(target_str, range));
                        i = end;
                        continue;
                    }
                }
            }
            i += 1;
        }

        references
    }
}

fn parse_single_reference(raw: &str, range: SourceRange) -> DocReferenceSyntax {
    match parse_reference_target(raw) {
        ReferenceTarget::Member { owner, side, selector } => DocReferenceSyntax::Member { owner, side, selector, range },
        ReferenceTarget::LexicalDeclaration { path } => DocReferenceSyntax::LexicalDeclaration { path, range },
    }
}

/// Splits a directive line containing multiple tags into independent directive spans.
/// A tag is recognized only at the start of the line or after whitespace, so ordinary
/// `@` characters in prose (such as email addresses) remain part of the description.
fn directive_segments(line: &str) -> Vec<(usize, usize)> {
    const TAGS: [&str; 7] = ["@param", "@typeparam", "@returns", "@return", "@raises", "@throws", "@see"];

    let mut starts = Vec::new();
    for (index, _) in line.match_indices('@') {
        if index > 0 && !line[..index].chars().next_back().is_some_and(char::is_whitespace) {
            continue;
        }
        if TAGS
            .iter()
            .any(|tag| line[index..].starts_with(tag) && line[index + tag.len()..].chars().next().is_none_or(char::is_whitespace))
        {
            starts.push(index);
        }
    }

    if starts.is_empty() {
        return vec![(0, line.len())];
    }

    let mut segments = Vec::with_capacity(starts.len());
    for (index, start) in starts.iter().copied().enumerate() {
        // Preserve any indentation before the first directive for source-range mapping.
        let segment_start = if index == 0 { 0 } else { start };
        let end = starts.get(index + 1).copied().unwrap_or(line.len());
        segments.push((segment_start, end));
    }
    segments
}

fn is_fence_delimiter(trimmed: &str) -> bool {
    (trimmed.starts_with("```") || trimmed.starts_with("~~~")) && trimmed.len() >= 3
}

fn fence_marker(trimmed: &str) -> (char, usize) {
    let ch = trimmed.chars().next().unwrap_or('`');
    let count = trimmed.chars().take_while(|&c| c == ch).count();
    (ch, count)
}

fn parse_example_mode(info: &str) -> (Option<DocExampleMode>, String) {
    let mut parts = info.split_whitespace();
    let lang = parts.next().unwrap_or("telos");
    let mode_str = parts.next();

    let mode = match mode_str {
        Some("run") => Some(DocExampleMode::Run),
        Some("no_run") => Some(DocExampleMode::NoRun),
        Some("compile_fail") => Some(DocExampleMode::CompileFail),
        Some("ignore") => Some(DocExampleMode::Ignore),
        _ => None,
    };

    // Normalize legacy 'phalcom' lang to 'telos'
    let canonical_lang = if lang == "phalcom" { "telos" } else { lang };
    (mode, canonical_lang.to_string())
}

fn extract_after_words(s: &str, count: usize) -> &str {
    let mut words = 0;
    let mut in_word = false;
    for (i, c) in s.char_indices() {
        if c.is_whitespace() {
            if in_word {
                words += 1;
                in_word = false;
                if words == count {
                    return s[i..].trim_start();
                }
            }
        } else {
            in_word = true;
        }
    }
    ""
}

fn strip_directive_separator(s: &str) -> (&str, bool) {
    let trimmed = s.trim();
    if let Some(rest) = trimmed.strip_prefix('—') {
        (rest.trim(), true)
    } else if let Some(rest) = trimmed.strip_prefix('-') {
        (rest.trim(), true)
    } else if let Some(rest) = trimmed.strip_prefix(':') {
        (rest.trim(), true)
    } else {
        (trimmed, false)
    }
}

fn map_normalized_offset(lines: &[RawDocLine], offset: usize) -> usize {
    if lines.is_empty() {
        return offset;
    }
    for line in lines {
        if offset >= line.normalized_range.start && offset <= line.normalized_range.end {
            let delta = offset - line.normalized_range.start;
            return (line.content_range.start + delta).min(line.content_range.end);
        }
    }
    lines.last().map(|l| l.content_range.end).unwrap_or(offset)
}

fn map_normalized_range(lines: &[RawDocLine], start: usize, end: usize) -> SourceRange {
    SourceRange::new(map_normalized_offset(lines, start), map_normalized_offset(lines, end))
}
