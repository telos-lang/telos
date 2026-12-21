//! Telosdoc structural parser.

use crate::diagnostic::{DocDiagnostic, DocDiagnosticCode, DocDiagnosticSeverity};
use crate::directive::{DocDirectiveSyntax, ExpectationNamespace, ExpectationOption};
use crate::example::{DocExampleMode, DocExampleSyntax};
use crate::raw::{RawDocBlock, RawDocLine};
use crate::reference::{DocReferenceSyntax, ReferenceTarget, parse_reference_target};
use crate::syntax::{DocDocumentSyntax, DocMarkdownFragment};
use telos_common::range::SourceRange;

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
                if is_expectation_directive_start(trimmed) {
                    if let Some(directive) = self.parse_expectation_directive(
                        line,
                        line_start..line_end,
                        &mut lines,
                        &mut current_offset,
                        &mut body_lines,
                    ) {
                        directives.push(directive);
                    }
                    continue;
                }
                let segments = directive_segments(line);
                let last_segment = segments.len().saturating_sub(1);
                for (index, (start, end)) in segments.into_iter().enumerate() {
                    let segment = &line[start..end];
                    if let Some(directive) = self.parse_directive(
                        segment,
                        line_start + start..line_start + end,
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
        line_range: std::ops::Range<usize>,
        lines: &mut std::iter::Peekable<std::iter::Enumerate<std::str::Split<'_, char>>>,
        current_offset: &mut usize,
        body_lines: &mut [String],
        consume_continuations: bool,
    ) -> Option<DocDirectiveSyntax> {
        let trimmed = first_line.trim_start();
        let leading_spaces = first_line.len() - trimmed.len();
        let dir_start = line_range.start + leading_spaces;

        let mut parts = trimmed.split_whitespace();
        let tag = parts.next()?;

        let mut desc_lines = Vec::new();
        let mut final_end = line_range.end;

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
            "@msg" => {
                let rest_of_line = extract_after_words(trimmed, 1);
                if !rest_of_line.trim().is_empty() {
                    desc_lines.push(rest_of_line.trim().to_string());
                }
                if consume_continuations {
                    self.consume_continuation_lines(lines, current_offset, &mut desc_lines, &mut final_end, body_lines);
                }
                let full_msg = desc_lines.join(" ");
                let dir_range = self.map_range(dir_start, final_end);
                Some(DocDirectiveSyntax::Msg {
                    message: DocMarkdownFragment {
                        text: full_msg.into_boxed_str(),
                        source_range: dir_range,
                    },
                    range: dir_range,
                })
            }
            "@note" => {
                let rest_of_line = extract_after_words(trimmed, 1);
                if !rest_of_line.trim().is_empty() {
                    desc_lines.push(rest_of_line.trim().to_string());
                }
                if consume_continuations {
                    self.consume_continuation_lines(lines, current_offset, &mut desc_lines, &mut final_end, body_lines);
                }
                let full_note = desc_lines.join(" ");
                let dir_range = self.map_range(dir_start, final_end);
                Some(DocDirectiveSyntax::Note {
                    note: DocMarkdownFragment {
                        text: full_note.into_boxed_str(),
                        source_range: dir_range,
                    },
                    range: dir_range,
                })
            }
            "@issue" => {
                let rest_of_line = extract_after_words(trimmed, 1).trim();
                let dir_range = self.map_range(dir_start, final_end);
                let (label, destination) = parse_markdown_link(rest_of_line);
                Some(DocDirectiveSyntax::Issue {
                    label: label.into(),
                    destination: destination.into(),
                    raw: DocMarkdownFragment {
                        text: rest_of_line.into(),
                        source_range: dir_range,
                    },
                    range: dir_range,
                })
            }
            other => {
                self.diagnostics.push(DocDiagnostic {
                    code: DocDiagnosticCode::UnknownDirective,
                    severity: DocDiagnosticSeverity::Warning,
                    range: self.map_range(dir_start, line_range.end),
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

    fn parse_expectation_directive(
        &mut self,
        first_line: &str,
        line_range: std::ops::Range<usize>,
        lines: &mut std::iter::Peekable<std::iter::Enumerate<std::str::Split<'_, char>>>,
        current_offset: &mut usize,
        body_lines: &mut [String],
    ) -> Option<DocDirectiveSyntax> {
        let trimmed = first_line.trim_start();
        let leading_spaces = first_line.len() - trimmed.len();
        let dir_start = line_range.start + leading_spaces;
        let mut final_end = line_range.end;

        // Parse `@expect` and optional `.segment`s.
        let bytes = trimmed.as_bytes();
        let mut head_end = "@expect".len();
        while head_end < bytes.len() && bytes[head_end] == b'.' {
            let seg_start = head_end + 1;
            let mut seg_end = seg_start;
            while seg_end < bytes.len() && (bytes[seg_end].is_ascii_alphanumeric() || bytes[seg_end] == b'_') {
                seg_end += 1;
            }
            if seg_end == seg_start {
                self.diagnostics.push(DocDiagnostic {
                    code: DocDiagnosticCode::InvalidDirective,
                    severity: DocDiagnosticSeverity::Error,
                    range: self.map_range(dir_start, line_range.end),
                    message: "malformed expectation namespace".into(),
                    labels: Box::new([]),
                });
                return None;
            }
            head_end = seg_end;
        }

        if head_end < bytes.len() && !bytes[head_end].is_ascii_whitespace() && bytes[head_end] != b'(' {
            self.diagnostics.push(DocDiagnostic {
                code: DocDiagnosticCode::InvalidDirective,
                severity: DocDiagnosticSeverity::Error,
                range: self.map_range(dir_start, line_range.end),
                message: "invalid expectation directive head".into(),
                labels: Box::new([]),
            });
            return None;
        }

        let ns_suffix = if head_end > "@expect".len() {
            &trimmed["@expect.".len()..head_end]
        } else {
            ""
        };
        let namespace = ExpectationNamespace::parse(ns_suffix);
        let namespace_range = self.map_range(dir_start, dir_start + head_end);

        // Parse optional `(...)` immediately attached to the head.
        let mut options = Vec::new();
        let mut after_opts_start_in_current = head_end;
        let mut current_line_str: String = trimmed.to_string();
        let mut current_line_norm_start = dir_start;

        if trimmed.as_bytes().get(head_end) == Some(&b'(') {
            let args_norm_start = dir_start + head_end;
            let mut depth = 0usize;
            let mut in_string = false;
            let mut escaped = false;
            let mut collected = String::new();
            let mut scan_pos = head_end;
            let mut closed = false;

            loop {
                let slice = &current_line_str[scan_pos..];
                let mut found_close_offset = None;
                for (rel_idx, ch) in slice.char_indices() {
                    if in_string {
                        if escaped {
                            escaped = false;
                        } else if ch == '\\' {
                            escaped = true;
                        } else if ch == '"' {
                            in_string = false;
                        }
                    } else {
                        match ch {
                            '"' => in_string = true,
                            '(' => depth += 1,
                            ')' => {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    found_close_offset = Some(scan_pos + rel_idx);
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }

                if let Some(close_idx) = found_close_offset {
                    collected.push_str(&current_line_str[scan_pos..close_idx]);
                    after_opts_start_in_current = close_idx + 1;
                    closed = true;
                    break;
                } else {
                    collected.push_str(&current_line_str[scan_pos..]);
                    collected.push('\n');
                    if let Some((next_idx, next_line)) = lines.next() {
                        let next_len = next_line.len();
                        current_line_norm_start = *current_offset;
                        final_end = *current_offset + next_len;
                        *current_offset = final_end + 1;
                        body_lines[next_idx].clear();
                        current_line_str = next_line.to_string();
                        scan_pos = 0;
                    } else {
                        break;
                    }
                }
            }

            if !closed {
                self.diagnostics.push(DocDiagnostic {
                    code: DocDiagnosticCode::InvalidDirective,
                    severity: DocDiagnosticSeverity::Error,
                    range: self.map_range(dir_start, final_end),
                    message: "unclosed option list in expectation directive".into(),
                    labels: Box::new([]),
                });
                return None;
            }

            // Strip leading '(' from collected.
            let inner = collected.strip_prefix('(').unwrap_or(&collected);
            options = self.parse_expectation_options(inner, args_norm_start + 1);
        }

        let after_opts = &current_line_str[after_opts_start_in_current..];
        let ws_len = after_opts.len() - after_opts.trim_start().len();
        let payload_start_in_line = after_opts_start_in_current + ws_len;
        let payload_rest = &current_line_str[payload_start_in_line..];

        if let Some(after_triple) = payload_rest.strip_prefix("\"\"\"") {
            if after_triple.trim().is_empty() {
                // Triple-quoted multiline block literal.
                let payload_open_norm = current_line_norm_start + payload_start_in_line;
                let mut interior_lines: Vec<String> = Vec::new();
                let mut closed = false;
                for (next_idx, next_line) in lines.by_ref() {
                    let next_len = next_line.len();
                    let next_start = *current_offset;
                    final_end = next_start + next_len;
                    *current_offset = final_end + 1;
                    body_lines[next_idx].clear();
                    if next_line.trim() == "\"\"\"" {
                        closed = true;
                        break;
                    }
                    interior_lines.push(next_line.to_string());
                }
                if !closed {
                    self.diagnostics.push(DocDiagnostic {
                        code: DocDiagnosticCode::InvalidDirective,
                        severity: DocDiagnosticSeverity::Error,
                        range: self.map_range(dir_start, final_end),
                        message: "unterminated triple-quoted expectation payload".into(),
                        labels: Box::new([]),
                    });
                    return None;
                }

                let normalized_payload = normalize_triple_quoted_lines(&interior_lines);
                let dir_range = self.map_range(dir_start, final_end);
                let payload_range = self.map_range(payload_open_norm, final_end);
                return Some(DocDirectiveSyntax::Expect {
                    namespace,
                    namespace_range,
                    options: options.into_boxed_slice(),
                    payload: normalized_payload.into_boxed_str(),
                    payload_range,
                    is_multiline_literal: true,
                    range: dir_range,
                });
            }
        }

        let payload_trimmed = payload_rest.trim_end();
        let payload_norm_start = current_line_norm_start + payload_start_in_line;
        let payload_norm_end = payload_norm_start + payload_trimmed.len();
        let dir_range = self.map_range(dir_start, final_end);
        let payload_range = self.map_range(payload_norm_start, payload_norm_end);
        Some(DocDirectiveSyntax::Expect {
            namespace,
            namespace_range,
            options: options.into_boxed_slice(),
            payload: payload_trimmed.into(),
            payload_range,
            is_multiline_literal: false,
            range: dir_range,
        })
    }

    fn parse_expectation_options(&self, raw: &str, base_norm_offset: usize) -> Vec<ExpectationOption> {
        let mut options = Vec::new();
        let mut start = 0usize;
        let mut in_string = false;
        let mut escaped = false;
        let mut paren_depth = 0usize;

        for (idx, ch) in raw.char_indices() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_string = false;
                }
                continue;
            }
            match ch {
                '"' => in_string = true,
                '(' | '[' | '{' => paren_depth += 1,
                ')' | ']' | '}' => paren_depth = paren_depth.saturating_sub(1),
                ',' if paren_depth == 0 => {
                    if let Some(opt) = self.parse_single_option(&raw[start..idx], base_norm_offset + start) {
                        options.push(opt);
                    }
                    start = idx + 1;
                }
                _ => {}
            }
        }
        if start < raw.len() {
            if let Some(opt) = self.parse_single_option(&raw[start..], base_norm_offset + start) {
                options.push(opt);
            }
        }
        options
    }

    fn parse_single_option(&self, segment: &str, seg_norm_offset: usize) -> Option<ExpectationOption> {
        let trimmed = segment.trim();
        if trimmed.is_empty() {
            return None;
        }
        let leading = segment.len() - segment.trim_start().len();
        let opt_norm_start = seg_norm_offset + leading;
        let opt_norm_end = opt_norm_start + trimmed.len();

        let colon_pos = trimmed.find(':')?;
        let name_raw = trimmed[..colon_pos].trim_end();
        let val_part = &trimmed[colon_pos + 1..];
        let val_leading = val_part.len() - val_part.trim_start().len();
        let val_raw = val_part.trim();
        let val_norm_start = opt_norm_start + colon_pos + 1 + val_leading;
        let val_norm_end = val_norm_start + val_raw.len();

        Some(ExpectationOption {
            name: name_raw.into(),
            name_range: self.map_range(opt_norm_start, opt_norm_start + name_raw.len()),
            value: val_raw.into(),
            value_range: self.map_range(val_norm_start, val_norm_end),
            range: self.map_range(opt_norm_start, opt_norm_end),
        })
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

    // Normalize legacy 'telos' lang to 'telos'
    let canonical_lang = if lang == "telos" { "telos" } else { lang };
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

fn is_expectation_directive_start(trimmed: &str) -> bool {
    let Some(rest) = trimmed.strip_prefix("@expect") else {
        return false;
    };
    rest.is_empty() || rest.starts_with('.') || rest.starts_with('(') || rest.starts_with(|c: char| c.is_ascii_whitespace())
}

/// Extracts the first module-level `//! @expect.stdout` directive from `source`,
/// returning `(decoded_stdout, exact)`.
pub fn extract_module_stdout_expectation(source: &str) -> Result<Option<(String, bool)>, String> {
    let trivia = telos_ast::scan_comment_trivia(source).map_err(|e| format!("{e:?}"))?;
    for block in crate::normalize::form_doc_blocks(source, &trivia) {
        if block.kind != crate::raw::DocCommentKind::Inner {
            continue;
        }
        let parsed = parse_documentation(&block);
        for directive in parsed.document.directives {
            if let DocDirectiveSyntax::Expect {
                namespace: ExpectationNamespace::Stdout,
                options,
                payload,
                is_multiline_literal,
                ..
            } = directive
            {
                let exact = options
                    .iter()
                    .any(|o| o.name.as_ref() == "exact" && o.value.trim() == "true");
                let decoded = decode_expectation_string_payload(&payload, is_multiline_literal)?;
                return Ok(Some((decoded, exact)));
            }
        }
    }
    Ok(None)
}

/// Extracts the first `@expect.diagnostic` or `@expect.error` expectation string
/// (code or message) from `source` for CLI/perf harnesses.
pub fn extract_first_negative_expectation(source: &str) -> Result<Option<String>, String> {
    let trivia = telos_ast::scan_comment_trivia(source).map_err(|e| format!("{e:?}"))?;
    for block in crate::normalize::form_doc_blocks(source, &trivia) {
        let parsed = parse_documentation(&block);
        for directive in parsed.document.directives {
            if let DocDirectiveSyntax::Expect {
                namespace: ExpectationNamespace::Diagnostic | ExpectationNamespace::Error,
                payload,
                is_multiline_literal,
                ..
            } = directive
            {
                let decoded = decode_expectation_string_payload(&payload, is_multiline_literal)?;
                return Ok(Some(decoded));
            }
        }
    }
    Ok(None)
}

/// Decodes an expectation string payload (`@expect.stdout`, `@expect.stderr`,
/// `@expect.diagnostic`, `@expect.error`, or `message:` option).
///
/// Multiline triple-quoted payloads (`is_multiline_literal == true`) are already
/// normalized by `normalize_triple_quoted_lines` and returned verbatim.
/// Single-line payloads must be double-quoted string literals and are unescaped.
pub fn decode_expectation_string_payload(payload: &str, is_multiline_literal: bool) -> Result<String, String> {
    if is_multiline_literal {
        return Ok(payload.to_string());
    }
    let trimmed = payload.trim();
    let Some(inner) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
        return Err(format!("expected double-quoted string payload, found `{trimmed}`"));
    };
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let Some(esc) = chars.next() else {
            return Err("unterminated escape sequence in expectation string payload".to_string());
        };
        match esc {
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            '0' => out.push('\0'),
            'u' => {
                if chars.next() != Some('{') {
                    return Err("expected `{` after `\\u` in expectation string payload".to_string());
                }
                let mut hex = String::new();
                let mut closed = false;
                for hc in chars.by_ref() {
                    if hc == '}' {
                        closed = true;
                        break;
                    }
                    hex.push(hc);
                }
                if !closed || hex.is_empty() {
                    return Err("malformed `\\u{...}` escape in expectation string payload".to_string());
                }
                let code = u32::from_str_radix(&hex, 16)
                    .map_err(|_| format!("invalid hex in `\\u{{{hex}}}`"))?;
                let decoded = char::from_u32(code)
                    .ok_or_else(|| format!("invalid Unicode scalar `\\u{{{hex}}}`"))?;
                out.push(decoded);
            }
            other => return Err(format!("unsupported escape `\\{other}` in expectation string payload")),
        }
    }
    Ok(out)
}

fn normalize_triple_quoted_lines(interior_lines: &[String]) -> String {
    if interior_lines.is_empty() {
        return String::new();
    }
    let min_indent = interior_lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.bytes().take_while(|b| *b == b' ' || *b == b'\t').count())
        .min()
        .unwrap_or(0);

    let normalized: Vec<&str> = interior_lines
        .iter()
        .map(|line| {
            if line.trim().is_empty() {
                ""
            } else {
                &line[min_indent.min(line.len())..]
            }
        })
        .collect();
    normalized.join("\n")
}

fn parse_markdown_link(raw: &str) -> (&str, &str) {
    let trimmed = raw.trim();
    if let Some(after_open) = trimmed.strip_prefix('[') {
        if let Some(close_bracket) = after_open.find("](") {
            let label = &after_open[..close_bracket];
            let rest = &after_open[close_bracket + 2..];
            if let Some(close_paren) = rest.rfind(')') {
                let destination = &rest[..close_paren];
                return (label.trim(), destination.trim());
            }
        }
    }
    ("", trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::normalize::form_doc_blocks;
    use telos_ast::scan_comment_trivia;

    fn parse_single_block(src: &str) -> DocParseResult {
        let trivia = scan_comment_trivia(src).expect("comment trivia");
        let blocks = form_doc_blocks(src, &trivia);
        assert_eq!(blocks.len(), 1, "expected 1 block, got {}", blocks.len());
        parse_documentation(&blocks[0])
    }

    #[test]
    fn parses_expectation_namespaces_and_options() {
        let src = "\
/// @expect 42
/// @expect.value.static 6 * 7
/// @expect.type Int
/// @expect.type.runtime (Int, String)
/// @expect.type.binding Any
/// @expect.class Int
/// @expect.diagnostic(phase: semantic, severity: error) \"class.not_base\"
/// @expect.error(type: RuntimeError) \"boom\"
/// @expect.stdout(exact: true) \"hi\\n\"
/// @expect.stderr \"err\"
/// @expect.tuple.lookup.presence Guaranteed
/// @expect.tuple.lookup.slot Positional(1)
/// @expect (1, 2)
/// @expect(tolerance: 0.01) 3.14
";
        let res = parse_single_block(src);
        assert!(res.diagnostics.is_empty(), "unexpected diagnostics: {:?}", res.diagnostics);
        assert_eq!(res.document.directives.len(), 14);

        match &res.document.directives[0] {
            DocDirectiveSyntax::Expect { namespace, payload, options, .. } => {
                assert_eq!(*namespace, ExpectationNamespace::Value);
                assert_eq!(payload.as_ref(), "42");
                assert!(options.is_empty());
            }
            other => panic!("unexpected directive: {other:?}"),
        }
        match &res.document.directives[6] {
            DocDirectiveSyntax::Expect { namespace, options, payload, .. } => {
                assert_eq!(*namespace, ExpectationNamespace::Diagnostic);
                assert_eq!(options.len(), 2);
                assert_eq!(options[0].name.as_ref(), "phase");
                assert_eq!(options[0].value.as_ref(), "semantic");
                assert_eq!(options[1].name.as_ref(), "severity");
                assert_eq!(options[1].value.as_ref(), "error");
                assert_eq!(payload.as_ref(), "\"class.not_base\"");
            }
            other => panic!("unexpected directive: {other:?}"),
        }
        match &res.document.directives[12] {
            DocDirectiveSyntax::Expect { namespace, options, payload, .. } => {
                assert_eq!(*namespace, ExpectationNamespace::Value);
                assert!(options.is_empty());
                assert_eq!(payload.as_ref(), "(1, 2)");
            }
            other => panic!("unexpected directive: {other:?}"),
        }
        match &res.document.directives[13] {
            DocDirectiveSyntax::Expect { namespace, options, payload, .. } => {
                assert_eq!(*namespace, ExpectationNamespace::Value);
                assert_eq!(options.len(), 1);
                assert_eq!(options[0].name.as_ref(), "tolerance");
                assert_eq!(options[0].value.as_ref(), "0.01");
                assert_eq!(payload.as_ref(), "3.14");
            }
            other => panic!("unexpected directive: {other:?}"),
        }
    }

    #[test]
    fn parses_triple_quoted_expectation_and_metadata_directives() {
        let src = "\
/// @expect.stdout \"\"\"
///   Hello
///     Telos
///
/// \"\"\"
/// @msg Output must match.
/// @issue [bug.1](https://example.com/1)
/// @note Informative note.
";
        let res = parse_single_block(src);
        assert!(res.diagnostics.is_empty(), "unexpected diagnostics: {:?}", res.diagnostics);
        assert_eq!(res.document.directives.len(), 4);

        match &res.document.directives[0] {
            DocDirectiveSyntax::Expect { namespace, payload, is_multiline_literal, .. } => {
                assert_eq!(*namespace, ExpectationNamespace::Stdout);
                assert!(*is_multiline_literal);
                assert_eq!(payload.as_ref(), "Hello\n  Telos\n");
            }
            other => panic!("unexpected directive: {other:?}"),
        }
        assert!(matches!(&res.document.directives[1], DocDirectiveSyntax::Msg { message, .. } if message.text.as_ref() == "Output must match."));
        match &res.document.directives[2] {
            DocDirectiveSyntax::Issue { label, destination, .. } => {
                assert_eq!(label.as_ref(), "bug.1");
                assert_eq!(destination.as_ref(), "https://example.com/1");
            }
            other => panic!("unexpected directive: {other:?}"),
        }
        assert!(matches!(&res.document.directives[3], DocDirectiveSyntax::Note { note, .. } if note.text.as_ref() == "Informative note."));
    }

    #[test]
    fn unknown_expectation_namespace_is_silently_retained() {
        let src = "\
/// @expect.future.feature 123
/// @expect \"@param not split\"
";
        let res = parse_single_block(src);
        assert!(res.diagnostics.is_empty(), "expected zero diagnostics, got: {:?}", res.diagnostics);
        assert_eq!(res.document.directives.len(), 2);
        match &res.document.directives[0] {
            DocDirectiveSyntax::Expect { namespace, payload, .. } => {
                assert_eq!(*namespace, ExpectationNamespace::Unknown("future.feature".into()));
                assert_eq!(payload.as_ref(), "123");
            }
            other => panic!("unexpected directive: {other:?}"),
        }
        match &res.document.directives[1] {
            DocDirectiveSyntax::Expect { payload, .. } => {
                assert_eq!(payload.as_ref(), "\"@param not split\"");
            }
            other => panic!("unexpected directive: {other:?}"),
        }
    }
}
