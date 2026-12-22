//! TelosDoc `@expect.*` attachment and post-check semantic verification.
//!
//! Attaches contiguous documentation blocks to canonical `(SourceOwner, ExpressionId)`
//! / `BindingId` / declaration targets without modifying ordinary compilation, and
//! evaluates semantic expectations (`@expect.type`, `@expect.type.binding`,
//! `@expect.value.static`, `@expect.tuple.lookup.presence`, `@expect.tuple.lookup.slot`,
//! `@expect.diagnostic`) strictly post-check in an isolated read-only/child store.

use crate::checker::analysis::CallableAnalysis;
use crate::diagnostic::DiagnosticSeverity;
use crate::identity::{BindingId, CallableId, CallableOwnerId, DeclarationId, ExpressionId, SourceOwner};
use crate::snapshot::SemanticSnapshot;
use crate::static_constant::StaticConstantId;
use crate::static_value::{StaticValueData, StaticValueStore};
use crate::types::annotation::{TypeFormationSite, TypeLevelBinding, TypeResolver, resolve_type_annotation};
use crate::types::evidence::TypeKnowledge;
use crate::types::id::TypeId;
use crate::types::store::{TupleLane, TypeStore};
use crate::types::tuple_calculus::{Observation, Presence};
use num_bigint::BigInt;
use std::collections::HashMap;
use std::str::FromStr;
use telos_ast::ast::{
    BindingKind, ClassMember, Expr, FunctionDef, LetBinding, MemberBody, Pattern, Program, Statement,
};
use telos_ast::{parse_type_fragment, scan_comment_trivia};
use telos_common::range::SourceRange;
use telos_doc::{
    DocCommentKind, DocDiagnosticCode, DocDirectiveSyntax, ExpectationNamespace, ExpectationOption,
    form_doc_blocks, parse_documentation,
};
use telos_modules::identity::ModuleId;

/// Outcome status of a single expectation observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpectationOutcomeStatus {
    Pass,
    Fail,
    Blocked,
    NotRun,
}

/// Evaluation result for a single attached expectation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectationResult {
    pub expectation_id: u32,
    pub namespace: ExpectationNamespace,
    pub status: ExpectationOutcomeStatus,
    pub message: Option<Box<str>>,
    pub detail: Box<str>,
    pub directive_range: SourceRange,
}

/// Canonical target to which an expectation directive is attached.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExpectationTargetKind {
    Module,
    Initializer {
        owner: SourceOwner,
        callable: CallableId,
        expression: ExpressionId,
        binding: Option<BindingId>,
        const_name: Option<Box<str>>,
        range: SourceRange,
    },
    Expression {
        owner: SourceOwner,
        callable: CallableId,
        expression: ExpressionId,
        range: SourceRange,
    },
    Declaration {
        owner: SourceOwner,
        range: SourceRange,
    },
}

/// An `@expect.*` directive attached to a canonical semantic target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttachedExpectation {
    pub id: u32,
    pub module: ModuleId,
    pub namespace: ExpectationNamespace,
    pub options: Box<[ExpectationOption]>,
    pub payload: Box<str>,
    pub is_multiline_literal: bool,
    pub payload_range: SourceRange,
    pub directive_range: SourceRange,
    pub message: Option<Box<str>>,
    pub target: ExpectationTargetKind,
}

/// Error produced while attaching expectation directives to a module's AST/snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectationAttachmentError {
    pub range: SourceRange,
    pub message: Box<str>,
}

/// Restricted structural pattern for `@expect` / `@expect.value` / `@expect.value.static`.
#[derive(Clone, Debug, PartialEq)]
pub enum ExpectValuePattern {
    Unit,
    Bool(bool),
    Int(BigInt),
    Float(FloatPattern),
    String(Box<str>),
    Symbol(Box<str>),
    OptionNone,
    OptionSome(Box<ExpectValuePattern>),
    Tuple(Vec<TuplePatternElement>),
    List(Vec<ExpectValuePattern>),
}

/// Exact float pattern preserving signed zero, infinities, and explicit NaN.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FloatPattern {
    Exact(f64),
    NaN,
    PosInf,
    NegInf,
}

/// Single lane of a tuple pattern.
#[derive(Clone, Debug, PartialEq)]
pub struct TuplePatternElement {
    pub label: Option<Box<str>>,
    pub pattern: ExpectValuePattern,
}

/// Expected presence for `@expect.tuple.lookup.presence`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TuplePresenceExpectation {
    Guaranteed,
    Conditional,
    Impossible,
    Uninhabited,
}

/// Expected slot for `@expect.tuple.lookup.slot`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TupleSlotExpectation {
    Positional(u32),
    Labeled(u32),
    None,
}

/// Parses a restricted structural pattern from an `@expect` / `@expect.value` payload.
pub fn parse_expect_value_pattern(payload: &str) -> Result<ExpectValuePattern, String> {
    let mut parser = PatternParser::new(payload);
    let pat = parser.parse_pattern()?;
    parser.skip_ws();
    if !parser.is_eof() {
        return Err(format!(
            "unexpected trailing input in value pattern: `{}`",
            parser.rest()
        ));
    }
    Ok(pat)
}

struct PatternParser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> PatternParser<'a> {
    fn new(src: &'a str) -> Self {
        Self { src, pos: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn skip_ws(&mut self) {
        while let Some(ch) = self.rest().chars().next() {
            if ch.is_whitespace() {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
    }

    fn peek_char(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn parse_pattern(&mut self) -> Result<ExpectValuePattern, String> {
        self.skip_ws();
        let rest = self.rest();
        if rest.is_empty() {
            return Err("empty value pattern".to_string());
        }

        if rest.starts_with("()") {
            self.pos += 2;
            return Ok(ExpectValuePattern::Unit);
        }
        if rest.starts_with('(') {
            return self.parse_tuple_or_grouped();
        }
        if rest.starts_with('[') {
            return self.parse_list();
        }
        if rest.starts_with('"') {
            let s = self.parse_quoted_string()?;
            return Ok(ExpectValuePattern::String(s.into_boxed_str()));
        }
        if rest.starts_with('#') {
            self.pos += 1;
            if self.rest().starts_with('"') {
                let s = self.parse_quoted_string()?;
                return Ok(ExpectValuePattern::Symbol(s.into_boxed_str()));
            }
            let ident = self.parse_ident()?;
            return Ok(ExpectValuePattern::Symbol(ident.into()));
        }

        // Check keywords / identifiers / numbers.
        if rest.starts_with("true") && is_atom_boundary(&rest[4..]) {
            self.pos += 4;
            return Ok(ExpectValuePattern::Bool(true));
        }
        if rest.starts_with("false") && is_atom_boundary(&rest[5..]) {
            self.pos += 5;
            return Ok(ExpectValuePattern::Bool(false));
        }
        if rest.starts_with("unit") && is_atom_boundary(&rest[4..]) {
            self.pos += 4;
            return Ok(ExpectValuePattern::Unit);
        }
        if rest.starts_with("None") && is_atom_boundary(&rest[4..]) {
            self.pos += 4;
            return Ok(ExpectValuePattern::OptionNone);
        }
        if rest.starts_with("Some") && rest[4..].trim_start().starts_with('(') {
            self.pos += 4;
            self.skip_ws();
            self.pos += 1; // '('
            let inner = self.parse_pattern()?;
            self.skip_ws();
            if !self.rest().starts_with(')') {
                return Err("expected `)` after `Some(...)` pattern".to_string());
            }
            self.pos += 1;
            return Ok(ExpectValuePattern::OptionSome(Box::new(inner)));
        }
        if (rest.starts_with("nan") || rest.starts_with("NaN")) && is_atom_boundary(&rest[3..]) {
            self.pos += 3;
            return Ok(ExpectValuePattern::Float(FloatPattern::NaN));
        }
        if rest.starts_with("inf") && is_atom_boundary(&rest[3..]) {
            self.pos += 3;
            return Ok(ExpectValuePattern::Float(FloatPattern::PosInf));
        }
        if rest.starts_with("+inf") && is_atom_boundary(&rest[4..]) {
            self.pos += 4;
            return Ok(ExpectValuePattern::Float(FloatPattern::PosInf));
        }
        if rest.starts_with("-inf") && is_atom_boundary(&rest[4..]) {
            self.pos += 4;
            return Ok(ExpectValuePattern::Float(FloatPattern::NegInf));
        }

        if let Some(first) = self.peek_char() {
            if first.is_ascii_digit() || first == '-' || first == '+' {
                return self.parse_number();
            }
        }

        Err(format!("unsupported value pattern `{}`", rest))
    }

    fn parse_tuple_or_grouped(&mut self) -> Result<ExpectValuePattern, String> {
        self.pos += 1; // '('
        self.skip_ws();
        if self.rest().starts_with(')') {
            self.pos += 1;
            return Ok(ExpectValuePattern::Unit);
        }

        let mut elements = Vec::new();
        let mut saw_comma = false;
        loop {
            self.skip_ws();
            if self.rest().starts_with(')') {
                self.pos += 1;
                break;
            }
            let label = self.try_parse_label();
            let pattern = self.parse_pattern()?;
            elements.push(TuplePatternElement { label, pattern });
            self.skip_ws();
            if self.rest().starts_with(',') {
                saw_comma = true;
                self.pos += 1;
                self.skip_ws();
                if self.rest().starts_with(')') {
                    self.pos += 1;
                    break;
                }
            } else if self.rest().starts_with(')') {
                self.pos += 1;
                break;
            } else {
                return Err(format!("expected `,` or `)` in tuple pattern, found `{}`", self.rest()));
            }
        }

        if elements.len() == 1 && !saw_comma && elements[0].label.is_none() {
            Ok(elements.into_iter().next().unwrap().pattern)
        } else {
            Ok(ExpectValuePattern::Tuple(elements))
        }
    }

    fn parse_list(&mut self) -> Result<ExpectValuePattern, String> {
        self.pos += 1; // '['
        let mut elements = Vec::new();
        loop {
            self.skip_ws();
            if self.rest().starts_with(']') {
                self.pos += 1;
                break;
            }
            let pattern = self.parse_pattern()?;
            elements.push(pattern);
            self.skip_ws();
            if self.rest().starts_with(',') {
                self.pos += 1;
                self.skip_ws();
                if self.rest().starts_with(']') {
                    self.pos += 1;
                    break;
                }
            } else if self.rest().starts_with(']') {
                self.pos += 1;
                break;
            } else {
                return Err(format!("expected `,` or `]` in list pattern, found `{}`", self.rest()));
            }
        }
        Ok(ExpectValuePattern::List(elements))
    }

    fn try_parse_label(&mut self) -> Option<Box<str>> {
        let saved = self.pos;
        if let Ok(ident) = self.parse_ident() {
            self.skip_ws();
            if self.rest().starts_with(':') && !self.rest().starts_with("::") {
                self.pos += 1;
                return Some(ident.into());
            }
        }
        self.pos = saved;
        None
    }

    fn parse_ident(&mut self) -> Result<&'a str, String> {
        let rest = self.rest();
        let mut end = 0usize;
        for (idx, ch) in rest.char_indices() {
            if idx == 0 {
                if !ch.is_ascii_alphabetic() && ch != '_' {
                    return Err(format!("expected identifier, found `{rest}`"));
                }
            } else if !ch.is_ascii_alphanumeric() && ch != '_' {
                break;
            }
            end = idx + ch.len_utf8();
        }
        if end == 0 {
            return Err(format!("expected identifier, found `{rest}`"));
        }
        let ident = &rest[..end];
        self.pos += end;
        Ok(ident)
    }

    fn parse_quoted_string(&mut self) -> Result<String, String> {
        if !self.rest().starts_with('"') {
            return Err("expected `\"`".to_string());
        }
        self.pos += 1;
        let mut out = String::new();
        let mut chars = self.rest().char_indices();
        while let Some((idx, ch)) = chars.next() {
            match ch {
                '"' => {
                    self.pos += idx + 1;
                    return Ok(out);
                }
                '\\' => {
                    let Some((_, esc)) = chars.next() else {
                        return Err("unterminated escape in string pattern".to_string());
                    };
                    match esc {
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        '\\' => out.push('\\'),
                        '"' => out.push('"'),
                        '0' => out.push('\0'),
                        other => return Err(format!("unsupported escape `\\{other}` in string pattern")),
                    }
                }
                other => out.push(other),
            }
        }
        Err("unterminated string literal in value pattern".to_string())
    }

    fn parse_number(&mut self) -> Result<ExpectValuePattern, String> {
        let rest = self.rest();
        let mut end = 0usize;
        for (idx, ch) in rest.char_indices() {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '+' || ch == '-' {
                if (ch == '+' || ch == '-') && idx > 0 {
                    let prev = rest.as_bytes()[idx - 1];
                    if prev != b'e' && prev != b'E' {
                        break;
                    }
                }
                end = idx + ch.len_utf8();
            } else {
                break;
            }
        }
        let token = &rest[..end];
        let clean: String = token.chars().filter(|&c| c != '_').collect();
        self.pos += end;

        if clean.contains('.') || clean.contains('e') || clean.contains('E') {
            let val: f64 = clean
                .parse()
                .map_err(|_| format!("invalid float literal `{token}` in value pattern"))?;
            if val.is_nan() {
                return Err("use explicit `NaN` pattern instead of numeric NaN literal".to_string());
            }
            Ok(ExpectValuePattern::Float(FloatPattern::Exact(val)))
        } else {
            let val = BigInt::from_str(&clean)
                .map_err(|_| format!("invalid integer literal `{token}` in value pattern"))?;
            Ok(ExpectValuePattern::Int(val))
        }
    }
}

fn is_atom_boundary(rest: &str) -> bool {
    rest.chars()
        .next()
        .is_none_or(|c| c.is_whitespace() || matches!(c, ',' | ')' | ']' | '}'))
}

/// Attaches contiguous documentation blocks in `module` to canonical targets in `snapshot`.
pub fn attach_module_expectations(
    snapshot: &SemanticSnapshot,
    module: &ModuleId,
) -> Result<Vec<AttachedExpectation>, ExpectationAttachmentError> {
    let Some(unit) = snapshot.sources.get(module) else {
        return Ok(Vec::new());
    };
    let source = &unit.text;
    let trivia = scan_comment_trivia(source).map_err(|err| ExpectationAttachmentError {
        range: SourceRange::new(0, 0),
        message: format!("{err:?}").into_boxed_str(),
    })?;
    let blocks = form_doc_blocks(source, &trivia);

    let mut candidate_targets = Vec::new();
    collect_module_targets(snapshot, module, &unit.program, &mut candidate_targets);
    candidate_targets.sort_by_key(|t| (t.start_offset(), t.end_offset()));

    let mut attached = Vec::new();
    let mut next_id = 0u32;

    for block in &blocks {
        let parsed = parse_documentation(block);
        let mut block_expectations: Vec<(
            ExpectationNamespace,
            Box<[ExpectationOption]>,
            Box<str>,
            bool,
            SourceRange,
            SourceRange,
            Option<Box<str>>,
        )> = Vec::new();

        for directive in parsed.document.directives.iter() {
            match directive {
                DocDirectiveSyntax::Expect {
                    namespace,
                    options,
                    payload,
                    is_multiline_literal,
                    payload_range,
                    range,
                    ..
                } => {
                    block_expectations.push((
                        namespace.clone(),
                        options.clone(),
                        payload.clone(),
                        *is_multiline_literal,
                        *payload_range,
                        *range,
                        None,
                    ));
                }
                DocDirectiveSyntax::Msg { message, range } => {
                    let Some(last) = block_expectations.last_mut() else {
                        return Err(ExpectationAttachmentError {
                            range: *range,
                            message: "orphan `@msg` directive with no preceding expectation in block"
                                .into(),
                        });
                    };
                    if last.6.is_some() {
                        return Err(ExpectationAttachmentError {
                            range: *range,
                            message: "duplicate `@msg` directive for the same expectation".into(),
                        });
                    }
                    last.6 = Some(message.text.clone());
                }
                DocDirectiveSyntax::Param { .. }
                | DocDirectiveSyntax::TypeParam { .. }
                | DocDirectiveSyntax::Returns { .. }
                | DocDirectiveSyntax::Raises { .. }
                | DocDirectiveSyntax::See { .. }
                | DocDirectiveSyntax::Issue { .. }
                | DocDirectiveSyntax::Note { .. } => {}
            }
        }

        if block_expectations.is_empty() {
            continue;
        }

        let target = match block.kind {
            DocCommentKind::Inner => ExpectationTargetKind::Module,
            DocCommentKind::Outer => {
                let Some(found) = find_immediately_following_target(source, block.source_range, &candidate_targets) else {
                    return Err(ExpectationAttachmentError {
                        range: block.source_range,
                        message: "outer expectation block does not immediately precede a supported construct"
                            .into(),
                    });
                };
                found.target.clone()
            }
        };

        for (namespace, options, payload, is_multiline_literal, payload_range, directive_range, message) in block_expectations {
            attached.push(AttachedExpectation {
                id: next_id,
                module: module.clone(),
                namespace,
                options,
                payload,
                is_multiline_literal,
                payload_range,
                directive_range,
                message,
                target: target.clone(),
            });
            next_id += 1;
        }
    }

    Ok(attached)
}

#[derive(Clone, Debug)]
struct CandidateTarget {
    /// Earliest byte offset where the construct (including leading attributes) begins.
    attach_start: usize,
    /// End byte offset of the construct.
    attach_end: usize,
    target: ExpectationTargetKind,
}

impl CandidateTarget {
    fn start_offset(&self) -> usize {
        self.attach_start
    }

    fn end_offset(&self) -> usize {
        self.attach_end
    }
}

fn find_immediately_following_target<'a>(
    source: &str,
    block_range: SourceRange,
    candidates: &'a [CandidateTarget],
) -> Option<&'a CandidateTarget> {
    let mut best: Option<&CandidateTarget> = None;
    for cand in candidates {
        if cand.attach_start < block_range.end {
            continue;
        }
        let between = &source[block_range.end..cand.attach_start];
        if !has_only_single_line_break_and_ws(between) {
            continue;
        }
        match best {
            None => best = Some(cand),
            Some(prev) if cand.attach_start < prev.attach_start => best = Some(cand),
            Some(prev) if cand.attach_start == prev.attach_start && cand.attach_end < prev.attach_end => {
                // Prefer the more specific inner root when spans start at the exact same offset.
                best = Some(cand);
            }
            _ => {}
        }
    }
    best
}

fn has_only_single_line_break_and_ws(between: &str) -> bool {
    let mut newlines = 0usize;
    for b in between.bytes() {
        match b {
            b'\n' => {
                newlines += 1;
                if newlines > 1 {
                    return false;
                }
            }
            b' ' | b'\t' | b'\r' => {}
            _ => return false,
        }
    }
    true
}

fn collect_module_targets(
    snapshot: &SemanticSnapshot,
    module: &ModuleId,
    program: &Program,
    out: &mut Vec<CandidateTarget>,
) {
    let module_owner = SourceOwner::Module(module.clone());
    let module_analysis = find_module_main_analysis(snapshot, module, &module_owner);

    for stmt in &program.statements {
        collect_statement_targets(snapshot, module, &module_owner, module_analysis, stmt, out);
    }
}

fn find_module_main_analysis<'a>(
    snapshot: &'a SemanticSnapshot,
    module: &ModuleId,
    owner: &SourceOwner,
) -> Option<&'a CallableAnalysis> {
    snapshot
        .callable_analyses
        .values()
        .find(|analysis| {
            analysis.callable.module() == module
                && matches!(
                    &analysis.callable.selector.base,
                    telos_common::selector::SelectorBase::Named(name) if name == "<main>"
                )
        })
        .or_else(|| {
            snapshot
                .callable_analyses
                .values()
                .find(|analysis| analysis.body_source_owner.as_ref() == Some(owner))
        })
        .map(std::sync::Arc::as_ref)
}

fn find_analysis_for_owner<'a>(
    snapshot: &'a SemanticSnapshot,
    owner: &SourceOwner,
) -> Option<&'a CallableAnalysis> {
    snapshot
        .callable_analyses
        .values()
        .find(|analysis| analysis.body_source_owner.as_ref() == Some(owner))
        .map(std::sync::Arc::as_ref)
}

fn find_analysis_for_callable_range<'a>(
    snapshot: &'a SemanticSnapshot,
    body_range: SourceRange,
) -> Option<&'a CallableAnalysis> {
    snapshot
        .callable_analyses
        .values()
        .find(|analysis| analysis.body_range == body_range)
        .map(std::sync::Arc::as_ref)
}

fn find_expression_by_range(analysis: &CallableAnalysis, range: SourceRange) -> Option<ExpressionId> {
    analysis
        .expressions
        .iter()
        .find(|(_, expr)| expr.range == range)
        .map(|(id, _)| *id)
}

fn find_binding_by_range(analysis: &CallableAnalysis, range: SourceRange) -> Option<BindingId> {
    analysis
        .bindings
        .iter()
        .find(|(_, binding)| binding.range == range)
        .map(|(id, _)| *id)
}

fn const_binding_name(binding: &LetBinding) -> Option<Box<str>> {
    if binding.kind != BindingKind::Const {
        return None;
    }
    match &binding.pattern {
        Pattern::Name { name, .. } => Some(name.clone().into_boxed_str()),
        _ => None,
    }
}

fn collect_statement_targets(
    snapshot: &SemanticSnapshot,
    module: &ModuleId,
    owner: &SourceOwner,
    analysis: Option<&CallableAnalysis>,
    stmt: &Statement,
    out: &mut Vec<CandidateTarget>,
) {
    let stmt_range = stmt.range();
    match stmt {
        Statement::Let(binding) => {
            let mut pushed = false;
            if let (Some(init), Some(ana)) = (&binding.value, analysis) {
                let init_range = init.range();
                if let Some(expr_id) = find_expression_by_range(ana, init_range) {
                    let binding_id = find_binding_by_range(ana, binding.pattern.range());
                    out.push(CandidateTarget {
                        attach_start: stmt_range.start,
                        attach_end: stmt_range.end,
                        target: ExpectationTargetKind::Initializer {
                            owner: owner.clone(),
                            callable: ana.callable.clone(),
                            expression: expr_id,
                            binding: binding_id,
                            const_name: const_binding_name(binding),
                            range: init_range,
                        },
                    });
                    pushed = true;
                }
                collect_expr_targets(snapshot, module, owner, analysis, init, out);
            }
            if !pushed {
                out.push(CandidateTarget {
                    attach_start: stmt_range.start,
                    attach_end: stmt_range.end,
                    target: ExpectationTargetKind::Declaration {
                        owner: owner.clone(),
                        range: stmt_range,
                    },
                });
            }
        }
        Statement::Return(ret) => {
            if let (Some(val), Some(ana)) = (&ret.value, analysis) {
                let val_range = val.range();
                if let Some(expr_id) = find_expression_by_range(ana, val_range) {
                    out.push(CandidateTarget {
                        attach_start: stmt_range.start,
                        attach_end: stmt_range.end,
                        target: ExpectationTargetKind::Expression {
                            owner: owner.clone(),
                            callable: ana.callable.clone(),
                            expression: expr_id,
                            range: val_range,
                        },
                    });
                }
                collect_expr_targets(snapshot, module, owner, analysis, val, out);
            } else {
                out.push(CandidateTarget {
                    attach_start: stmt_range.start,
                    attach_end: stmt_range.end,
                    target: ExpectationTargetKind::Declaration {
                        owner: owner.clone(),
                        range: stmt_range,
                    },
                });
            }
        }
        Statement::Expr { expr, .. } => {
            let mut pushed = false;
            if let Some(ana) = analysis {
                let expr_range = expr.range();
                if let Some(expr_id) = find_expression_by_range(ana, expr_range) {
                    out.push(CandidateTarget {
                        attach_start: stmt_range.start,
                        attach_end: stmt_range.end,
                        target: ExpectationTargetKind::Expression {
                            owner: owner.clone(),
                            callable: ana.callable.clone(),
                            expression: expr_id,
                            range: expr_range,
                        },
                    });
                    pushed = true;
                }
            }
            if !pushed {
                out.push(CandidateTarget {
                    attach_start: stmt_range.start,
                    attach_end: stmt_range.end,
                    target: ExpectationTargetKind::Declaration {
                        owner: owner.clone(),
                        range: stmt_range,
                    },
                });
            }
            collect_expr_targets(snapshot, module, owner, analysis, expr, out);
        }
        Statement::Function(func) => {
            out.push(CandidateTarget {
                attach_start: stmt_range.start,
                attach_end: stmt_range.end,
                target: ExpectationTargetKind::Declaration {
                    owner: owner.clone(),
                    range: stmt_range,
                },
            });
            collect_function_body_targets(snapshot, module, func, out);
        }
        Statement::Class(class_def) => {
            out.push(CandidateTarget {
                attach_start: stmt_range.start,
                attach_end: stmt_range.end,
                target: ExpectationTargetKind::Declaration {
                    owner: owner.clone(),
                    range: stmt_range,
                },
            });
            for member in &class_def.members {
                if let ClassMember::Method(method) = member {
                    let m_range = method.range;
                    let m_owner = owner.clone();
                    out.push(CandidateTarget {
                        attach_start: m_range.start,
                        attach_end: m_range.end,
                        target: ExpectationTargetKind::Declaration {
                            owner: m_owner.clone(),
                            range: m_range,
                        },
                    });
                    if let Some(stmts) = method.body.statements() {
                        let body_ana = find_analysis_for_callable_range(snapshot, m_range);
                        let body_owner = body_ana
                            .and_then(|a| a.body_source_owner.clone())
                            .or_else(|| body_ana.map(|a| SourceOwner::Callable(a.callable.clone())))
                            .unwrap_or(m_owner);
                        for body_stmt in stmts {
                            collect_statement_targets(snapshot, module, &body_owner, body_ana, body_stmt, out);
                        }
                    } else if let MemberBody::Expression(body_expr) = &method.body {
                        let body_ana = find_analysis_for_callable_range(snapshot, m_range);
                        let body_owner = body_ana
                            .and_then(|a| a.body_source_owner.clone())
                            .or_else(|| body_ana.map(|a| SourceOwner::Callable(a.callable.clone())))
                            .unwrap_or(m_owner);
                        if let Some(ana) = body_ana {
                            let expr_range = body_expr.range();
                            if let Some(expr_id) = find_expression_by_range(ana, expr_range) {
                                out.push(CandidateTarget {
                                    attach_start: expr_range.start,
                                    attach_end: expr_range.end,
                                    target: ExpectationTargetKind::Expression {
                                        owner: body_owner.clone(),
                                        callable: ana.callable.clone(),
                                        expression: expr_id,
                                        range: expr_range,
                                    },
                                });
                            }
                        }
                        collect_expr_targets(snapshot, module, &body_owner, body_ana, body_expr, out);
                    }
                }
            }
        }
        Statement::Impl(impl_def) => {
            out.push(CandidateTarget {
                attach_start: stmt_range.start,
                attach_end: stmt_range.end,
                target: ExpectationTargetKind::Declaration {
                    owner: owner.clone(),
                    range: stmt_range,
                },
            });
            for member in &impl_def.members {
                if let telos_ast::ast::ImplMember::Behavior(method) = member {
                    let m_range = method.range();
                    let m_owner = owner.clone();
                    out.push(CandidateTarget {
                        attach_start: m_range.start,
                        attach_end: m_range.end,
                        target: ExpectationTargetKind::Declaration {
                            owner: m_owner.clone(),
                            range: m_range,
                        },
                    });
                    let m_body = method.body();
                    if let Some(stmts) = m_body.statements() {
                        let body_ana = find_analysis_for_callable_range(snapshot, m_range);
                        let body_owner = body_ana
                            .and_then(|a| a.body_source_owner.clone())
                            .or_else(|| body_ana.map(|a| SourceOwner::Callable(a.callable.clone())))
                            .unwrap_or(m_owner);
                        for body_stmt in stmts {
                            collect_statement_targets(snapshot, module, &body_owner, body_ana, body_stmt, out);
                        }
                    } else if let MemberBody::Expression(body_expr) = m_body {
                        let body_ana = find_analysis_for_callable_range(snapshot, m_range);
                        let body_owner = body_ana
                            .and_then(|a| a.body_source_owner.clone())
                            .or_else(|| body_ana.map(|a| SourceOwner::Callable(a.callable.clone())))
                            .unwrap_or(m_owner);
                        if let Some(ana) = body_ana {
                            let expr_range = body_expr.range();
                            if let Some(expr_id) = find_expression_by_range(ana, expr_range) {
                                out.push(CandidateTarget {
                                    attach_start: expr_range.start,
                                    attach_end: expr_range.end,
                                    target: ExpectationTargetKind::Expression {
                                        owner: body_owner.clone(),
                                        callable: ana.callable.clone(),
                                        expression: expr_id,
                                        range: expr_range,
                                    },
                                });
                            }
                        }
                        collect_expr_targets(snapshot, module, &body_owner, body_ana, &body_expr, out);
                    }
                }
            }
        }
        Statement::For(for_stmt) => {
            out.push(CandidateTarget {
                attach_start: stmt_range.start,
                attach_end: stmt_range.end,
                target: ExpectationTargetKind::Declaration {
                    owner: owner.clone(),
                    range: stmt_range,
                },
            });
            collect_expr_targets(snapshot, module, owner, analysis, &for_stmt.body, out);
        }
        Statement::Data(_)
        | Statement::Trait(_)
        | Statement::Protocol(_)
        | Statement::TypeDefinition(_)
        | Statement::Break { .. }
        | Statement::Continue { .. }
        | Statement::Throw { .. }
        | Statement::Export(_) => {
            out.push(CandidateTarget {
                attach_start: stmt_range.start,
                attach_end: stmt_range.end,
                target: ExpectationTargetKind::Declaration {
                    owner: owner.clone(),
                    range: stmt_range,
                },
            });
        }
        #[allow(deprecated)]
        Statement::TypeAlias(_) => {
            out.push(CandidateTarget {
                attach_start: stmt_range.start,
                attach_end: stmt_range.end,
                target: ExpectationTargetKind::Declaration {
                    owner: owner.clone(),
                    range: stmt_range,
                },
            });
        }
    }
}

fn collect_function_body_targets(
    snapshot: &SemanticSnapshot,
    module: &ModuleId,
    func: &FunctionDef,
    out: &mut Vec<CandidateTarget>,
) {
    let body_ana = find_analysis_for_callable_range(snapshot, func.behavior.range());
    let body_owner = body_ana
        .and_then(|a| a.body_source_owner.clone())
        .or_else(|| body_ana.map(|a| SourceOwner::Callable(a.callable.clone())))
        .unwrap_or_else(|| SourceOwner::Module(module.clone()));

    let body = func.behavior.body();
    if let Some(stmts) = body.statements() {
        for stmt in stmts {
            collect_statement_targets(snapshot, module, &body_owner, body_ana, stmt, out);
        }
    } else if let MemberBody::Expression(expr) = body {
        if let Some(ana) = body_ana {
            let expr_range = expr.range();
            if let Some(expr_id) = find_expression_by_range(ana, expr_range) {
                out.push(CandidateTarget {
                    attach_start: expr_range.start,
                    attach_end: expr_range.end,
                    target: ExpectationTargetKind::Expression {
                        owner: body_owner.clone(),
                        callable: ana.callable.clone(),
                        expression: expr_id,
                        range: expr_range,
                    },
                });
            }
        }
        collect_expr_targets(snapshot, module, &body_owner, body_ana, &expr, out);
    }
}

fn collect_expr_targets(
    snapshot: &SemanticSnapshot,
    module: &ModuleId,
    owner: &SourceOwner,
    analysis: Option<&CallableAnalysis>,
    expr: &Expr,
    out: &mut Vec<CandidateTarget>,
) {
    match expr {
        Expr::LexicalBlock(block) => {
            for stmt in &block.body {
                collect_statement_targets(snapshot, module, owner, analysis, stmt, out);
            }
        }
        Expr::Block(block) => {
            let block_ana = find_analysis_for_callable_range(snapshot, block.range);
            let block_owner = block_ana
                .and_then(|a| a.body_source_owner.clone())
                .or_else(|| block_ana.map(|a| SourceOwner::Callable(a.callable.clone())))
                .unwrap_or_else(|| owner.clone());
            for stmt in &block.body {
                collect_statement_targets(snapshot, module, &block_owner, block_ana, stmt, out);
            }
        }
        Expr::If(if_expr) => {
            collect_expr_targets(snapshot, module, owner, analysis, &if_expr.then_branch, out);
            if let Some(else_branch) = &if_expr.else_branch {
                collect_expr_targets(snapshot, module, owner, analysis, else_branch, out);
            }
        }
        Expr::While(while_expr) => {
            collect_expr_targets(snapshot, module, owner, analysis, &while_expr.body, out);
        }
        Expr::Let(let_expr) => {
            collect_expr_targets(snapshot, module, owner, analysis, &let_expr.initializer, out);
            collect_expr_targets(snapshot, module, owner, analysis, &let_expr.body, out);
        }
        Expr::Match(match_expr) => {
            for arm in &match_expr.arms {
                match &arm.branch {
                    telos_ast::ast::MatchArmBody::Expression(expr) => {
                        collect_expr_targets(snapshot, module, owner, analysis, expr, out);
                    }
                    telos_ast::ast::MatchArmBody::Block(block) => {
                        for stmt in &block.body {
                            collect_statement_targets(snapshot, module, owner, analysis, stmt, out);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// Evaluates all semantic/static/diagnostic expectations strictly post-check
/// without mutating `snapshot`.
pub fn evaluate_semantic_expectations(
    snapshot: &SemanticSnapshot,
    expectations: &[AttachedExpectation],
) -> Vec<ExpectationResult> {
    let mut results = Vec::with_capacity(expectations.len());
    for exp in expectations {
        let res = evaluate_one(snapshot, exp);
        results.push(res);
    }
    results
}

fn evaluate_one(snapshot: &SemanticSnapshot, exp: &AttachedExpectation) -> ExpectationResult {
    let make = |status: ExpectationOutcomeStatus, detail: String| ExpectationResult {
        expectation_id: exp.id,
        namespace: exp.namespace.clone(),
        status,
        message: exp.message.clone(),
        detail: detail.into_boxed_str(),
        directive_range: exp.directive_range,
    };

    match &exp.namespace {
        ExpectationNamespace::Unknown(raw) => make(
            ExpectationOutcomeStatus::Blocked,
            format!("{}: unknown expectation namespace `@expect.{raw}`", DocDiagnosticCode::UnknownExpectationNamespace.as_str()),
        ),
        ExpectationNamespace::Value
        | ExpectationNamespace::TypeRuntime
        | ExpectationNamespace::Class
        | ExpectationNamespace::Error
        | ExpectationNamespace::Stdout
        | ExpectationNamespace::Stderr => make(
            ExpectationOutcomeStatus::NotRun,
            "runtime expectation requires VM execution".to_string(),
        ),
        ExpectationNamespace::Type => evaluate_type_expectation(snapshot, exp, make),
        ExpectationNamespace::TypeBinding => evaluate_binding_type_expectation(snapshot, exp, make),
        ExpectationNamespace::ValueStatic => evaluate_static_value_expectation(snapshot, exp, make),
        ExpectationNamespace::TupleLookupPresence => evaluate_tuple_presence_expectation(snapshot, exp, make),
        ExpectationNamespace::TupleLookupSlot => evaluate_tuple_slot_expectation(snapshot, exp, make),
        ExpectationNamespace::Diagnostic => evaluate_diagnostic_expectation(snapshot, exp, make),
    }
}

fn evaluate_type_expectation(
    snapshot: &SemanticSnapshot,
    exp: &AttachedExpectation,
    make: impl Fn(ExpectationOutcomeStatus, String) -> ExpectationResult,
) -> ExpectationResult {
    let (callable, expression) = match &exp.target {
        ExpectationTargetKind::Initializer { callable, expression, .. }
        | ExpectationTargetKind::Expression { callable, expression, .. } => (callable, *expression),
        _ => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "`@expect.type` requires an expression or initializer target".to_string(),
            );
        }
    };

    let Some(expr_analysis) = snapshot.formal_expression(callable, expression) else {
        return make(
            ExpectationOutcomeStatus::Blocked,
            "missing checked expression analysis (unreachable or rejected body)".to_string(),
        );
    };

    let actual_ty = match &expr_analysis.knowledge {
        TypeKnowledge::Known(ev) => ev.ty(),
        TypeKnowledge::Unknown(_) => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "actual expression type is Unknown".to_string(),
            );
        }
        TypeKnowledge::Dynamic(_) => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "actual expression type is Dynamic".to_string(),
            );
        }
    };

    let (expected_store, expected_ty) = match resolve_expected_type_in_isolated_store(snapshot, &exp.module, callable, &exp.payload) {
        Ok(ty) => ty,
        Err(err) => return make(ExpectationOutcomeStatus::Blocked, err),
    };

    if actual_ty == expected_ty {
        make(ExpectationOutcomeStatus::Pass, "canonical TypeId matched".to_string())
    } else {
        let actual_str = snapshot.store.format_type(actual_ty);
        let expected_str = expected_store.format_type(expected_ty);
        make(
            ExpectationOutcomeStatus::Fail,
            format!("expected type `{expected_str}` (TypeId {expected_ty:?}), got `{actual_str}` (TypeId {actual_ty:?})"),
        )
    }
}

fn evaluate_binding_type_expectation(
    snapshot: &SemanticSnapshot,
    exp: &AttachedExpectation,
    make: impl Fn(ExpectationOutcomeStatus, String) -> ExpectationResult,
) -> ExpectationResult {
    let (callable, binding) = match &exp.target {
        ExpectationTargetKind::Initializer { callable, binding: Some(b), .. } => (callable, *b),
        _ => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "`@expect.type.binding` requires a binding initializer target".to_string(),
            );
        }
    };

    let Some(binding_state) = snapshot.formal_binding(callable, binding) else {
        return make(
            ExpectationOutcomeStatus::Blocked,
            "missing checked binding state".to_string(),
        );
    };

    let actual_ty = match &binding_state.current {
        TypeKnowledge::Known(ev) => ev.ty(),
        _ => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "actual binding type is not Known".to_string(),
            );
        }
    };

    let (expected_store, expected_ty) = match resolve_expected_type_in_isolated_store(snapshot, &exp.module, callable, &exp.payload) {
        Ok(ty) => ty,
        Err(err) => return make(ExpectationOutcomeStatus::Blocked, err),
    };

    if actual_ty == expected_ty {
        make(ExpectationOutcomeStatus::Pass, "canonical binding TypeId matched".to_string())
    } else {
        let actual_str = snapshot.store.format_type(actual_ty);
        let expected_str = expected_store.format_type(expected_ty);
        make(
            ExpectationOutcomeStatus::Fail,
            format!("expected binding type `{expected_str}`, got `{actual_str}`"),
        )
    }
}

/// Resolves an expectation type without publishing types into the checked snapshot.
/// The returned store owns the result, including any newly interned type forms.
pub fn resolve_expected_type_in_isolated_store(
    snapshot: &SemanticSnapshot,
    module: &ModuleId,
    callable: &CallableId,
    payload: &str,
) -> Result<(TypeStore, TypeId), String> {
    let ast_ty = parse_type_fragment(payload.trim())
        .map_err(|err| format!("invalid expected type syntax `{payload}`: {err}"))?;

    // Clone the snapshot's TypeStore so inference/dependency authority is never mutated.
    let mut isolated_store: TypeStore = (*snapshot.store).clone();
    let resolver = IsolatedExpectationTypeResolver::new(snapshot, &mut isolated_store, callable);
    let site = TypeFormationSite::module(module.clone());
    let mut diagnostics = Vec::new();
    let knowledge = resolve_type_annotation(
        &mut isolated_store,
        &snapshot.declarations,
        &resolver,
        &site,
        &ast_ty,
        &mut diagnostics,
    );

    match knowledge {
        TypeKnowledge::Known(ev) if diagnostics.is_empty() => Ok((isolated_store, ev.ty())),
        _ => {
            let msg = diagnostics
                .first()
                .map(|d| d.message.to_string())
                .unwrap_or_else(|| format!("unresolved expected type `{payload}`"));
            Err(msg)
        }
    }
}

struct IsolatedExpectationTypeResolver<'a> {
    snapshot: &'a SemanticSnapshot,
    type_params: HashMap<String, TypeId>,
}

impl<'a> IsolatedExpectationTypeResolver<'a> {
    fn new(snapshot: &'a SemanticSnapshot, store: &mut TypeStore, callable: &CallableId) -> Self {
        let mut type_params = HashMap::new();

        // Collect enclosing declaration generic parameters if callable belongs to a class/trait/enum.
        let owner_decl = match &callable.owner {
            CallableOwnerId::Declaration(declaration) => Some(declaration),
            _ => None,
        };
        if let Some(decl_id) = owner_decl {
            if let Some(decl_info) = snapshot.declarations.get(decl_id) {
                if let Some(sig) = &decl_info.generic_signature {
                    for &param_id in sig.parameters.iter() {
                        let name = store.type_parameter(param_id).name.to_string();
                        type_params.insert(name, store.parameter_form(param_id));
                    }
                }
            }
        }

        // Collect callable's own generic parameters (shadowing enclosing if same name).
        if let Some(sig) = snapshot.callable_signatures.get(callable) {
            if let Some(generics) = &sig.generics {
                for &param_id in generics.parameters.iter() {
                    let name = store.type_parameter(param_id).name.to_string();
                    type_params.insert(name, store.parameter_form(param_id));
                }
            }
        }

        Self {
            snapshot,
            type_params,
        }
    }
}

impl TypeResolver for IsolatedExpectationTypeResolver<'_> {
    fn resolve_type_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        if members.is_empty() {
            let candidate = DeclarationId::new(current_module.clone(), root.into());
            if self.snapshot.declarations.get(&candidate).is_some()
                || self.snapshot.type_aliases.get(&candidate).is_some()
            {
                return Some(candidate);
            }
            // Check builtin/prelude declarations across known declarations.
            for (decl_id, _) in self.snapshot.declarations.iter() {
                if decl_id.name.as_ref() == root {
                    return Some(decl_id.clone());
                }
            }
        }
        None
    }

    fn resolve_type_level_binding(&self, name: &str) -> Option<TypeLevelBinding> {
        self.type_params.get(name).copied().map(TypeLevelBinding::TypeForm)
    }

    fn resolve_alias_form(&self, declaration: &DeclarationId) -> Option<TypeId> {
        self.snapshot.type_aliases.get(declaration).map(|alias| alias.form)
    }

    fn resolve_associated_type_member(
        &self,
        owner: &DeclarationId,
        selector: &crate::types::type_member::TypeMemberSelector,
    ) -> Option<std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>> {
        use crate::types::type_member::TypeMemberSelector;
        use telos_common::selector::SelectorBase;
        let base = match selector {
            TypeMemberSelector::Named(name) => SelectorBase::Named(name.to_string()),
            TypeMemberSelector::Subscript => SelectorBase::Subscript,
        };
        let surface = self.snapshot.associated_surfaces.surfaces.get(owner)?;
        let family = surface.families.get(&base)?;
        let crate::associated::AssociatedMemberId::TypeMember(id) = family.members.first()? else {
            return None;
        };
        self.snapshot.type_member_declarations.get(id).cloned()
    }
}

fn evaluate_static_value_expectation(
    snapshot: &SemanticSnapshot,
    exp: &AttachedExpectation,
    make: impl Fn(ExpectationOutcomeStatus, String) -> ExpectationResult,
) -> ExpectationResult {
    let pattern = match parse_expect_value_pattern(&exp.payload) {
        Ok(p) => p,
        Err(err) => return make(ExpectationOutcomeStatus::Blocked, err),
    };

    let const_name = match &exp.target {
        ExpectationTargetKind::Initializer { const_name: Some(name), .. } => name.as_ref(),
        _ => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "`@expect.value.static` requires a `const` binding target".to_string(),
            );
        }
    };

    let const_id = StaticConstantId::new(exp.module.clone(), const_name);
    let Some(product) = snapshot.static_constants.get(&const_id) else {
        return make(
            ExpectationOutcomeStatus::Blocked,
            format!("missing static constant product for `{const_name}`"),
        );
    };

    let Some(val_ref) = product.value else {
        return make(
            ExpectationOutcomeStatus::Blocked,
            format!("static constant `{const_name}` has no evaluated static value"),
        );
    };

    let Ok(data) = snapshot.static_values.get(val_ref) else {
        return make(
            ExpectationOutcomeStatus::Blocked,
            "failed to read static value from store".to_string(),
        );
    };

    match match_static_value(&snapshot.static_values, data, &pattern) {
        Ok(()) => make(ExpectationOutcomeStatus::Pass, "static value matched".to_string()),
        Err(mismatch) => make(ExpectationOutcomeStatus::Fail, mismatch),
    }
}

fn match_static_value(
    values: &StaticValueStore,
    actual: &StaticValueData,
    expected: &ExpectValuePattern,
) -> Result<(), String> {
    match (actual, expected) {
        (StaticValueData::Unit, ExpectValuePattern::Unit) => Ok(()),
        (StaticValueData::Bool(a), ExpectValuePattern::Bool(e)) if a == e => Ok(()),
        (StaticValueData::Int(a), ExpectValuePattern::Int(e)) if a.to_bigint() == *e => Ok(()),
        (StaticValueData::Float(a), ExpectValuePattern::Float(e)) => {
            let av = a.to_f64();
            let matched = match e {
                FloatPattern::NaN => av.is_nan(),
                FloatPattern::PosInf => av == f64::INFINITY,
                FloatPattern::NegInf => av == f64::NEG_INFINITY,
                FloatPattern::Exact(ev) => av.to_bits() == ev.to_bits(),
            };
            if matched {
                Ok(())
            } else {
                Err(format!("static float mismatch: expected `{e:?}`, got `{av}`"))
            }
        }
        (StaticValueData::String(sid), ExpectValuePattern::String(e)) => {
            let actual_str = values.get_string(*sid).unwrap_or("");
            if actual_str == e.as_ref() {
                Ok(())
            } else {
                Err(format!("static string mismatch: expected `{e}`, got `{actual_str}`"))
            }
        }
        (StaticValueData::Symbol(sid), ExpectValuePattern::Symbol(e)) => {
            let actual_sym = values.get_symbol(*sid).unwrap_or("");
            if actual_sym == e.as_ref() {
                Ok(())
            } else {
                Err(format!("static symbol mismatch: expected `#{e}`, got `#{actual_sym}`"))
            }
        }
        (StaticValueData::Tuple(id), ExpectValuePattern::Tuple(elements)) => {
            let shape = values.get_tuple_data(*id).map_err(|e| format!("invalid static tuple shape: {e:?}"))?;
            let labels = values.tuple_labels(*id).map_err(|e| format!("invalid static tuple labels: {e:?}"))?;
            if shape.arity() != elements.len() {
                return Err(format!("static tuple arity mismatch: expected {}, got {}", elements.len(), shape.arity()));
            }
            for (index, element) in elements.iter().enumerate() {
                let label = if index < shape.positional_len as usize { None } else {
                    Some(values.get_symbol(labels[index - shape.positional_len as usize]).ok_or("invalid static tuple label")?)
                };
                if label != element.label.as_deref() {
                    return Err(format!("static tuple label mismatch at element {index}: expected {:?}, got {label:?}", element.label));
                }
                let child = values.tuple_value_at(*id, index).map_err(|e| format!("invalid static tuple element: {e:?}"))?;
                let child = values.get(child).map_err(|e| format!("invalid static tuple value: {e:?}"))?;
                match_static_value(values, child, &element.pattern).map_err(|e| format!("static tuple element {index}: {e}"))?;
            }
            Ok(())
        }
        (StaticValueData::Variant(id), ExpectValuePattern::OptionNone | ExpectValuePattern::OptionSome(_)) => {
            let variant = values.get_variant(*id).map_err(|e| format!("invalid static variant: {e:?}"))?;
            if variant.variant.owner != crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Option) {
                return Err("static value is not canonical Option".into());
            }
            let selector = variant.variant.selector.encode();
            match (expected, selector.as_str(), variant.fields.as_ref()) {
                (ExpectValuePattern::OptionNone, "None", []) => Ok(()),
                (ExpectValuePattern::OptionSome(inner), "Some(_)", [(_, child)]) => {
                    let child = values.get(*child).map_err(|e| format!("invalid static Option payload: {e:?}"))?;
                    match_static_value(values, child, inner)
                }
                _ => Err(format!("static Option case mismatch: expected {expected:?}, got {selector}")),
            }
        }
        _ => Err(format!("static value mismatch: expected `{expected:?}`, got `{actual:?}`")),
    }
}

fn parse_tuple_presence(payload: &str) -> Result<TuplePresenceExpectation, String> {
    match payload.trim() {
        "Guaranteed" => Ok(TuplePresenceExpectation::Guaranteed),
        "Conditional" => Ok(TuplePresenceExpectation::Conditional),
        "Impossible" => Ok(TuplePresenceExpectation::Impossible),
        "Uninhabited" => Ok(TuplePresenceExpectation::Uninhabited),
        other => Err(format!("invalid `@expect.tuple.lookup.presence` payload `{other}`")),
    }
}

fn parse_tuple_slot(payload: &str) -> Result<TupleSlotExpectation, String> {
    let trimmed = payload.trim();
    if trimmed == "None" {
        return Ok(TupleSlotExpectation::None);
    }
    if let Some(inner) = trimmed.strip_prefix("Positional(").and_then(|s| s.strip_suffix(')')) {
        let idx: u32 = inner
            .trim()
            .parse()
            .map_err(|_| format!("invalid Positional index `{inner}`"))?;
        return Ok(TupleSlotExpectation::Positional(idx));
    }
    if let Some(inner) = trimmed.strip_prefix("Labeled(").and_then(|s| s.strip_suffix(')')) {
        let idx: u32 = inner
            .trim()
            .parse()
            .map_err(|_| format!("invalid Labeled index `{inner}`"))?;
        return Ok(TupleSlotExpectation::Labeled(idx));
    }
    Err(format!("invalid `@expect.tuple.lookup.slot` payload `{trimmed}`"))
}

fn evaluate_tuple_presence_expectation(
    snapshot: &SemanticSnapshot,
    exp: &AttachedExpectation,
    make: impl Fn(ExpectationOutcomeStatus, String) -> ExpectationResult,
) -> ExpectationResult {
    let expected = match parse_tuple_presence(&exp.payload) {
        Ok(p) => p,
        Err(err) => return make(ExpectationOutcomeStatus::Blocked, err),
    };

    let (callable, expression) = match &exp.target {
        ExpectationTargetKind::Initializer { callable, expression, .. }
        | ExpectationTargetKind::Expression { callable, expression, .. } => (callable, *expression),
        _ => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "`@expect.tuple.lookup.presence` requires an expression or initializer target"
                    .to_string(),
            );
        }
    };

    let Some(expr_analysis) = snapshot.formal_expression(callable, expression) else {
        return make(
            ExpectationOutcomeStatus::Blocked,
            "missing checked expression analysis for tuple lookup".to_string(),
        );
    };

    let Some(obs) = expr_analysis.tuple_at_source_observation.as_ref() else {
        return make(
            ExpectationOutcomeStatus::Blocked,
            "missing checked tuple lookup evidence on root expression".to_string(),
        );
    };

    let actual = match obs.result() {
        Some(Observation::Resolved(lookup)) => match lookup.presence() {
            Presence::Guaranteed => TuplePresenceExpectation::Guaranteed,
            Presence::Conditional => TuplePresenceExpectation::Conditional,
            Presence::Impossible => TuplePresenceExpectation::Impossible,
        },
        Some(Observation::Uninhabited) => TuplePresenceExpectation::Uninhabited,
        Some(Observation::Symbolic) | None => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "tuple lookup presence is symbolic or unavailable".to_string(),
            );
        }
    };

    if actual == expected {
        make(ExpectationOutcomeStatus::Pass, "tuple lookup presence matched".to_string())
    } else {
        make(
            ExpectationOutcomeStatus::Fail,
            format!("expected tuple lookup presence `{expected:?}`, got `{actual:?}`"),
        )
    }
}

fn evaluate_tuple_slot_expectation(
    snapshot: &SemanticSnapshot,
    exp: &AttachedExpectation,
    make: impl Fn(ExpectationOutcomeStatus, String) -> ExpectationResult,
) -> ExpectationResult {
    let expected = match parse_tuple_slot(&exp.payload) {
        Ok(s) => s,
        Err(err) => return make(ExpectationOutcomeStatus::Blocked, err),
    };

    let (callable, expression) = match &exp.target {
        ExpectationTargetKind::Initializer { callable, expression, .. }
        | ExpectationTargetKind::Expression { callable, expression, .. } => (callable, *expression),
        _ => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "`@expect.tuple.lookup.slot` requires an expression or initializer target"
                    .to_string(),
            );
        }
    };

    let Some(expr_analysis) = snapshot.formal_expression(callable, expression) else {
        return make(
            ExpectationOutcomeStatus::Blocked,
            "missing checked expression analysis for tuple lookup".to_string(),
        );
    };

    let Some(obs) = expr_analysis.tuple_at_source_observation.as_ref() else {
        return make(
            ExpectationOutcomeStatus::Blocked,
            "missing checked tuple lookup evidence on root expression".to_string(),
        );
    };

    let actual = match obs.result() {
        Some(Observation::Resolved(lookup)) => match lookup.slot() {
            None => TupleSlotExpectation::None,
            Some(slot) => match slot.lane {
                TupleLane::Positional => TupleSlotExpectation::Positional(slot.index),
                TupleLane::Labeled => TupleSlotExpectation::Labeled(slot.index),
            },
        },
        Some(Observation::Uninhabited) | Some(Observation::Symbolic) | None => {
            return make(
                ExpectationOutcomeStatus::Blocked,
                "tuple lookup slot is symbolic, uninhabited, or unavailable".to_string(),
            );
        }
    };

    if actual == expected {
        make(ExpectationOutcomeStatus::Pass, "tuple lookup slot matched".to_string())
    } else {
        make(
            ExpectationOutcomeStatus::Fail,
            format!("expected tuple lookup slot `{expected:?}`, got `{actual:?}`"),
        )
    }
}

fn evaluate_diagnostic_expectation(
    snapshot: &SemanticSnapshot,
    exp: &AttachedExpectation,
    make: impl Fn(ExpectationOutcomeStatus, String) -> ExpectationResult,
) -> ExpectationResult {
    let expected_code = match telos_doc::decode_expectation_string_payload(&exp.payload, exp.is_multiline_literal) {
        Ok(code) => code,
        Err(err) => return make(ExpectationOutcomeStatus::Blocked, err),
    };
    let mut expected_severity: Option<DiagnosticSeverity> = None;
    let mut expected_phase: Option<&str> = None;
    let mut expected_msg: Option<String> = None;

    for opt in exp.options.iter() {
        match opt.name.as_ref() {
            "severity" => match opt.value.as_ref() {
                "error" => expected_severity = Some(DiagnosticSeverity::Error),
                "warning" => expected_severity = Some(DiagnosticSeverity::Warning),
                other => {
                    return make(
                        ExpectationOutcomeStatus::Blocked,
                        format!("invalid diagnostic severity option `{other}`"),
                    );
                }
            },
            "phase" => expected_phase = Some(opt.value.as_ref()),
            "message" => {
                match telos_doc::decode_expectation_string_payload(&opt.value, false) {
                    Ok(decoded) => expected_msg = Some(decoded),
                    Err(err) => return make(ExpectationOutcomeStatus::Blocked, err),
                }
            }
            other => {
                return make(
                    ExpectationOutcomeStatus::Blocked,
                    format!("unsupported diagnostic option `{other}`"),
                );
            }
        }
    }

    if let Some(phase) = expected_phase {
        if phase != "semantic" {
            return make(
                ExpectationOutcomeStatus::NotRun,
                format!("diagnostic phase `{phase}` is not semantic"),
            );
        }
    }

    let module_diags = snapshot
        .diagnostics
        .get(&exp.module)
        .map(|slice| slice.as_ref())
        .unwrap_or(&[]);

    let target_range = match &exp.target {
        ExpectationTargetKind::Module => None,
        ExpectationTargetKind::Initializer { range, .. }
        | ExpectationTargetKind::Expression { range, .. }
        | ExpectationTargetKind::Declaration { range, .. } => Some(*range),
    };

    let matched = module_diags.iter().any(|diag| {
        if diag.code.as_str() != expected_code {
            return false;
        }
        if let Some(sev) = expected_severity {
            if diag.severity != sev {
                return false;
            }
        }
        if let Some(msg) = &expected_msg {
            if diag.message.as_str() != msg.as_str() {
                return false;
            }
        }
        if let Some(tr) = target_range {
            diag.primary.range.start >= tr.start && diag.primary.range.end <= tr.end
        } else {
            true
        }
    });

    if matched {
        make(
            ExpectationOutcomeStatus::Pass,
            format!("matched semantic diagnostic `{expected_code}`"),
        )
    } else {
        make(
            ExpectationOutcomeStatus::Fail,
            format!("no matching semantic diagnostic `{expected_code}` found"),
        )
    }
}

/// A finite nonnegative tolerance for a floating-point value expectation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExpectTolerance {
    Absolute(f64),
    Relative(f64),
}

/// Parses an optional absolute `tolerance` or relative `relTolerance` option.
/// Relative tolerance is measured against the magnitude of the expected value.
/// A zero expectation under relative tolerance retains its exact sign bit.
pub fn parse_expect_tolerance(options: &[ExpectationOption]) -> Result<Option<ExpectTolerance>, String> {
    let mut tolerance = None;
    for opt in options {
        if matches!(opt.name.as_ref(), "tolerance" | "relTolerance") {
            let parsed: f64 = opt.value.trim().parse()
                .map_err(|_| format!("invalid tolerance `{}`", opt.value))?;
            if !parsed.is_finite() || parsed < 0.0 {
                return Err(format!("tolerance must be finite and non-negative, got `{parsed}`"));
            }
            if tolerance.is_some() {
                return Err("duplicate or conflicting tolerance option".to_string());
            }
            tolerance = Some(if opt.name.as_ref() == "tolerance" {
                ExpectTolerance::Absolute(parsed)
            } else {
                ExpectTolerance::Relative(parsed)
            });
        }
    }
    Ok(tolerance)
}

/// Compares actual stdout bytes against an expected string according to spec 07:
/// unless `exact == true`, strips at most one terminal LF or CRLF from each operand.
pub fn matches_expected_stdout(actual: &[u8], expected: &str, exact: bool) -> Result<(), String> {
    let mut act = actual.to_vec();
    let mut exp = expected.as_bytes().to_vec();
    if !exact {
        if act.ends_with(b"\n") {
            act.pop();
            if act.ends_with(b"\r") {
                act.pop();
            }
        }
        if exp.ends_with(b"\n") {
            exp.pop();
            if exp.ends_with(b"\r") {
                exp.pop();
            }
        }
    }
    if act == exp {
        Ok(())
    } else {
        Err(format!(
            "stdout mismatch: expected {:?}, got {:?}",
            String::from_utf8_lossy(&exp),
            String::from_utf8_lossy(&act)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_absolute_and_relative_tolerances_without_conflicts() {
        fn option(name: &str, value: &str) -> ExpectationOption {
            ExpectationOption {
                name: name.into(), value: value.into(),
                name_range: SourceRange::default(), value_range: SourceRange::default(), range: SourceRange::default(),
            }
        }
        assert_eq!(parse_expect_tolerance(&[option("tolerance", "1e-9")]).unwrap(), Some(ExpectTolerance::Absolute(1e-9)));
        assert_eq!(parse_expect_tolerance(&[option("relTolerance", "3e-12")]).unwrap(), Some(ExpectTolerance::Relative(3e-12)));
        assert!(parse_expect_tolerance(&[option("relTolerance", "-1")]).is_err());
        assert!(parse_expect_tolerance(&[option("tolerance", "NaN")]).is_err());
        assert!(parse_expect_tolerance(&[option("tolerance", "1"), option("relTolerance", "1")]).is_err());
    }

    #[test]
    fn parses_restricted_value_patterns() {
        assert_eq!(parse_expect_value_pattern("42").unwrap(), ExpectValuePattern::Int(BigInt::from(42)));
        assert_eq!(parse_expect_value_pattern("-0.0").unwrap(), ExpectValuePattern::Float(FloatPattern::Exact(-0.0)));
        assert_eq!(parse_expect_value_pattern("NaN").unwrap(), ExpectValuePattern::Float(FloatPattern::NaN));
        assert_eq!(parse_expect_value_pattern("None").unwrap(), ExpectValuePattern::OptionNone);
        assert_eq!(
            parse_expect_value_pattern("Some((1, label: \"ok\"))").unwrap(),
            ExpectValuePattern::OptionSome(Box::new(ExpectValuePattern::Tuple(vec![
                TuplePatternElement {
                    label: None,
                    pattern: ExpectValuePattern::Int(BigInt::from(1)),
                },
                TuplePatternElement {
                    label: Some("label".into()),
                    pattern: ExpectValuePattern::String("ok".into()),
                },
            ])))
        );
        assert!(parse_expect_value_pattern("1 + 2").is_err());
    }

    #[test]
    fn static_tuple_patterns_match_visible_lanes_and_reject_wrong_values() {
        let mut values = StaticValueStore::new();
        let hidden = values.intern_int(0);
        let actual = values.intern_int(7);
        let ready = values.intern_bool(true);
        let name = values.intern_symbol_id("ready");
        let root = values.intern_tuple_lanes(vec![hidden, actual], vec![(name, ready)]).unwrap();
        let view = values.intern_tuple_slice(root, 1, 1, 0, 1).unwrap();
        let view = values.get(view).unwrap();
        assert!(match_static_value(&values, view, &parse_expect_value_pattern("(7, ready: true)").unwrap()).is_ok());
        for pattern in ["(0, ready: true)", "(7, other: true)", "(7, ready: false)", "(0, 7, ready: true)"] {
            assert!(match_static_value(&values, view, &parse_expect_value_pattern(pattern).unwrap()).is_err(), "{pattern}");
        }
    }

    #[test]
    fn parses_tuple_presence_and_slot_expectations() {
        assert_eq!(parse_tuple_presence("Guaranteed").unwrap(), TuplePresenceExpectation::Guaranteed);
        assert_eq!(parse_tuple_presence("Conditional").unwrap(), TuplePresenceExpectation::Conditional);
        assert_eq!(parse_tuple_presence("Impossible").unwrap(), TuplePresenceExpectation::Impossible);
        assert_eq!(parse_tuple_presence("Uninhabited").unwrap(), TuplePresenceExpectation::Uninhabited);
        assert!(parse_tuple_presence("Unknown").is_err());

        assert_eq!(parse_tuple_slot("Positional(1)").unwrap(), TupleSlotExpectation::Positional(1));
        assert_eq!(parse_tuple_slot("Labeled(2)").unwrap(), TupleSlotExpectation::Labeled(2));
        assert_eq!(parse_tuple_slot("None").unwrap(), TupleSlotExpectation::None);
        assert!(parse_tuple_slot("Positional(x)").is_err());
    }
}
