//! Pure compiler diagnostic presentation.

use crate::compiler::lib::CompilerError;
use crate::error::PhError;
use telos_common::range::SourceRange;
use telos_diagnostics::{Label, LabelKind, LabelRole, RenderConfig, ReportNote, Severity, SourceSnippet, format_diagnostic};
use serde_json::{Value, json};

/// Why a compiler failure occurred, as presented to a user.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompilerDiagnosticClass {
    /// The source violates a language or compiler rule.
    UserSource,
    /// The source is valid, but this lowering path is not implemented.
    UnsupportedLowering,
    /// A compiler invariant failed after semantic analysis.
    InternalCompiler,
    /// The source exceeds a fixed representation limit.
    RepresentationLimit,
}

/// A related compiler source location.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompilerRelatedSpan {
    pub span: SourceRange,
    pub message: String,
}

/// Source facts retained for a compiler diagnostic.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompilerDiagnosticEvidence {
    pub code: &'static str,
    pub class: CompilerDiagnosticClass,
    pub title: String,
    pub primary: Option<SourceRange>,
    pub related: Vec<CompilerRelatedSpan>,
    pub help: Vec<String>,
    pub notes: Vec<String>,
}

/// Source text and display path available to a pure diagnostic presenter.
pub struct DiagnosticSource<'a> {
    pub path: Option<&'a str>,
    pub text: &'a str,
}

impl CompilerError {
    /// Stable diagnostic identifier, independent of the human-readable message.
    pub fn diagnostic_code(&self) -> &'static str {
        self.metadata().0
    }

    /// Presentation classification for this compiler failure.
    pub fn diagnostic_class(&self) -> CompilerDiagnosticClass {
        self.metadata().1
    }

    /// Returns stable identity, classification, and all source ranges carried by this variant.
    pub fn diagnostic_evidence(&self) -> CompilerDiagnosticEvidence {
        let (code, class, primary, related) = self.metadata();
        let rendered = self.to_string();
        let prefix = format!("{code}: ");
        let title = rendered.strip_prefix(&prefix).unwrap_or(&rendered).to_string();
        let notes = if class == CompilerDiagnosticClass::InternalCompiler {
            vec!["this is a compiler defect, not invalid Telos source".to_string()]
        } else {
            Vec::new()
        };
        CompilerDiagnosticEvidence {
            code,
            class,
            title,
            primary,
            related,
            help: Vec::new(),
            notes,
        }
    }

    fn metadata(&self) -> (&'static str, CompilerDiagnosticClass, Option<SourceRange>, Vec<CompilerRelatedSpan>) {
        use CompilerDiagnosticClass::{InternalCompiler as Internal, RepresentationLimit as Limit, UnsupportedLowering as Unsupported, UserSource as User};
        use CompilerError::*;

        let no_spans = Vec::new();
        match self {
            ArityLimit { span, .. } => ("compiler.arity_limit", User, Some(*span), no_spans),
            Unknown => ("compiler.unknown", Internal, None, no_spans),
            UndefinedVariable(_) => ("compiler.undefined_variable", User, None, no_spans),
            InvalidAssignmentTarget => ("compiler.invalid_assignment_target", User, None, no_spans),
            InternalNamespaceReserved(_, span) => ("compiler.namespace_reserved", User, Some(*span), no_spans),
            AssignToImmutable(_) => ("binding.immutable_assignment", User, None, no_spans),
            ConstWithoutInitializer(_) => ("binding.const_requires_initializer", User, None, no_spans),
            StaticConstUnmaterialized(_) => ("compiler.static_const_unmaterialized", Unsupported, None, no_spans),
            StaticConstStructuralDeferred(_) => ("compiler.static_const_structural_deferred", Unsupported, None, no_spans),
            ModuleFunctionUnsupported(_, span) => ("compiler.module_function_lowering_unimplemented", Unsupported, Some(*span), no_spans),
            CurrentModuleUnsupported(span) => ("compiler.current_module_lowering_unimplemented", Unsupported, Some(*span), no_spans),
            DestructuringWithoutInitializer(span) => ("pattern.destructuring_requires_initializer", User, Some(*span), no_spans),
            FieldNoMutableKeyword(_) => ("field.mutable_keyword_not_allowed", User, None, no_spans),
            ConstFieldWrite(_) => ("field.const_write", User, None, no_spans),
            BindingRedeclared(_) => ("binding.redeclared", User, None, no_spans),
            OptionTruthiness => ("condition.option_truthiness", User, None, no_spans),
            Parse(error) => ("syntax.parse", User, Some(error.range.clone().into()), no_spans),
            Message(_) => ("compiler.message", User, None, no_spans),
            FieldRequiresClassContext { span, .. } => ("compiler.field_requires_class_context", User, Some(*span), no_spans),
            ReadBeforeWrite(_) => ("field.read_before_write", User, None, no_spans),
            ReturnValueFromInitializer => ("return.value_from_initializer", User, None, no_spans),
            SuperOutsideMethod => ("compiler.super_outside_method", User, None, no_spans),
            BareSuper => ("compiler.bare_super", User, None, no_spans),
            BreakOutsideLoop(span) => ("flow.break_outside_loop", User, Some(*span), no_spans),
            ContinueOutsideLoop(span) => ("flow.continue_outside_loop", User, Some(*span), no_spans),
            ThrowNonError(span) => ("throw.non_error_literal", User, Some(*span), no_spans),
            ProductLiteralNotLoweredYet(span) => ("compiler.product_literal_not_lowered", Unsupported, Some(*span), no_spans),
            MissingPositionalExpansionLowering(span) => ("compiler.missing_positional_expansion_lowering", Internal, Some(*span), no_spans),
            MissingSequenceLiteralLowering(span) => ("compiler.missing_sequence_literal_lowering", Internal, Some(*span), no_spans),
            MissingTypeTestLowering(span) => ("compiler.missing_type_test_lowering", Internal, Some(*span), no_spans),
            ClassAlreadyDefined(_, current, previous, _, _) => (
                "class.duplicate_definition",
                User,
                Some(*current),
                vec![CompilerRelatedSpan {
                    span: *previous,
                    message: "previous declaration".into(),
                }],
            ),
            DuplicateSelector(_, _, current, previous, _, _) => (
                "class.duplicate_selector",
                User,
                Some(*current),
                vec![CompilerRelatedSpan {
                    span: *previous,
                    message: "previous declaration".into(),
                }],
            ),
            DuplicateField(_, _, current, previous, _, _) => (
                "class.duplicate_field",
                User,
                Some(*current),
                vec![CompilerRelatedSpan {
                    span: *previous,
                    message: "previous declaration".into(),
                }],
            ),
            ClassReservedName(_, span) => ("class.reserved_name", User, Some(*span), no_spans),
            ProvablyUnboundedExhaustion { span, .. } => ("iteration.provably_unbounded_exhaustion", User, Some(*span), no_spans),
            DuplicateArgumentLabel { span, first_span, .. } => (
                "call.duplicate_argument_label",
                User,
                Some(*span),
                vec![CompilerRelatedSpan {
                    span: *first_span,
                    message: "first supplied here".into(),
                }],
            ),
            ProductCountLimit { span, .. } => ("product.count_limit", Limit, Some(*span), no_spans),
            PackExpansionNotYetSupported(span) => ("compiler.pack_expansion_not_supported", Unsupported, Some(*span), no_spans),
            ComputedLabelNotYetSupported(span) => ("compiler.computed_label_not_supported", Unsupported, Some(*span), no_spans),
            RestModeUnsupportedForMember(span) => ("function.rest_mode_unsupported_for_member", User, Some(*span), no_spans),
            InvalidRestDeclaration { span, .. } => ("function.rest_invalid", User, Some(*span), no_spans),
            DuplicateRestMethodFamily { span, first_span, .. } => (
                "class.duplicate_rest_family",
                User,
                Some(*span),
                vec![CompilerRelatedSpan {
                    span: *first_span,
                    message: "first declaration".into(),
                }],
            ),
            DeclarationBodyRequiresImplementation(_, span) => ("class.declaration_requires_implementation", User, Some(*span), no_spans),
            AttributeHiddenLayoutOverflow(span) => ("attribute.hidden-layout-overflow", User, Some(*span), no_spans),
            AttributeRepresentationLoweringUnimplemented(span) => ("attribute.representation-lowering-unimplemented", Internal, Some(*span), no_spans),
            AttributeChainLoweringUnimplemented(span) => ("attribute.chain-lowering-unimplemented", Internal, Some(*span), no_spans),
            AttributeRegistrationLoweringUnimplemented(span) => ("attribute.registration-lowering-unimplemented", Internal, Some(*span), no_spans),
            AttributePlanConflict { code, range, .. } => (*code, User, Some(*range), no_spans),
            ForeignBindingUnimplemented(_, span) => ("foreign.binding_unimplemented", Unsupported, Some(*span), no_spans),
            EnumNotLoweredYet(span) => ("enum.lowering_unimplemented", Unsupported, Some(*span), no_spans),
            AssociatedLookupNotLoweredYet(span) => ("associated.lookup_unimplemented", Unsupported, Some(*span), no_spans),
            AssociatedInvokeNotLoweredYet(span) => ("associated.invoke_unimplemented", Unsupported, Some(*span), no_spans),
            CallableReferenceNotLoweredYet(span) => ("callable.reference_unimplemented", Unsupported, Some(*span), no_spans),
            MissingEnumLoweringSemantics(span) => ("compiler.missing_enum_lowering_semantics", Internal, Some(*span), no_spans),
            MissingDataLoweringSemantics(span) => ("compiler.missing_data_lowering_semantics", Internal, Some(*span), no_spans),
            MissingIntrinsicRuntimeFacadeSemantics(_) => ("compiler.missing_intrinsic_runtime_facade", Internal, None, no_spans),
            MissingIntrinsicRuntimeOwnerClass(_) => ("compiler.missing_intrinsic_runtime_owner", Internal, None, no_spans),
            MissingAssociatedResolution(span) => ("compiler.missing_associated_resolution", Internal, Some(*span), no_spans),
            MissingFamilyApplicationResolution(span) => ("compiler.missing_family_application_resolution", Internal, Some(*span), no_spans),
            MissingMatchLoweringSemantics(span) => ("compiler.missing_match_lowering_semantics", Internal, Some(*span), no_spans),
            MissingPatternSiteLoweringSemantics(span) => ("compiler.missing_pattern_site_lowering_semantics", Internal, Some(*span), no_spans),
            InvalidExecutablePattern(span) => ("compiler.invalid_executable_pattern", Internal, Some(*span), no_spans),
            MissingVariantFieldLayout(span) => ("compiler.missing_variant_field_layout", Internal, Some(*span), no_spans),
            AmbiguousLoweringSiteAttachment(span) => ("compiler.ambiguous_lowering_site_attachment", Internal, Some(*span), no_spans),
            UnmaterializedExecutableTarget(span) => ("compiler.unmaterialized_executable_target", Internal, Some(*span), no_spans),
            ExecutableSemanticPoolOverflow { span, .. } => ("compiler.executable_semantic_pool_overflow", Limit, Some(*span), no_spans),
            ExecutableOperandOverflow { span, .. } => ("compiler.executable_operand_overflow", Limit, Some(*span), no_spans),
            IllegalStaticOnVariantMember(_, span) => ("variant.static_member_illegal", User, Some(*span), no_spans),
            MissingImplLoweringSemantics(span) => ("compiler.missing_impl_lowering_semantics", Internal, Some(*span), no_spans),
            ImplCallableMismatch(span) => ("compiler.impl_callable_mismatch", Internal, Some(*span), no_spans),
            StaticTypeFormHasNoRuntimeValue { range } => {
                ("compiler.static_type_form_has_no_runtime_value", Unsupported, Some(*range), no_spans)
            }
        }
    }
}

/// Renders a compiler error without emitting output. The calling frontend owns the sink.
pub fn render_compiler_diagnostic(error: &CompilerError, source: Option<DiagnosticSource<'_>>, config: &RenderConfig) -> String {
    let evidence = error.diagnostic_evidence();
    let mut labels = Vec::new();
    if let (Some(source), Some(primary)) = (&source, evidence.primary) {
        labels.push(Label {
            span: primary,
            text: evidence.title.as_str(),
            kind: LabelKind::Primary,
        });
        labels.extend(evidence.related.iter().map(|related| Label {
            span: related.span,
            text: related.message.as_str(),
            kind: LabelKind::Secondary(LabelRole::Supporting),
        }));
        let snippet = SourceSnippet {
            file: source.path.map(str::to_string),
            source: source.text,
            labels,
        };
        let notes = evidence
            .notes
            .iter()
            .map(|message| ReportNote {
                message: message.clone(),
                is_help: false,
            })
            .collect::<Vec<_>>();
        let help = evidence
            .help
            .iter()
            .map(|message| ReportNote {
                message: message.clone(),
                is_help: true,
            })
            .collect::<Vec<_>>();
        let mut all_notes = notes;
        all_notes.extend(help);
        return format_diagnostic(Some(evidence.code), Severity::Error, &evidence.title, &[snippet], &all_notes, &[], config);
    }
    let notes = evidence
        .notes
        .iter()
        .map(|message| ReportNote {
            message: message.clone(),
            is_help: false,
        })
        .collect::<Vec<_>>();
    format_diagnostic(Some(evidence.code), Severity::Error, &evidence.title, &[], &notes, &[], config)
}

/// Projects compiler diagnostic facts into JSON without serializing rendered text.
pub fn compiler_diagnostic_json(error: &CompilerError, source: Option<&str>, path: Option<&str>) -> Value {
    let evidence = error.diagnostic_evidence();
    let primary = evidence.primary.map_or(Value::Null, |span| {
        json!({
            "source": path,
            "range": {
                "start": compiler_json_position(source, span.start),
                "end": compiler_json_position(source, span.end),
            }
        })
    });
    let related = evidence
        .related
        .iter()
        .map(|related| {
            json!({
                "source": path,
                "range": {
                    "start": compiler_json_position(source, related.span.start),
                    "end": compiler_json_position(source, related.span.end),
                },
                "message": related.message,
            })
        })
        .collect::<Vec<_>>();
    json!({
        "severity": "error",
        "code": evidence.code,
        "message": evidence.title,
        "family": "compiler",
        "class": compiler_class_name(evidence.class),
        "primary": primary,
        "related": related,
        "notes": evidence.notes,
        "helps": evidence.help,
    })
}

fn compiler_class_name(class: CompilerDiagnosticClass) -> &'static str {
    match class {
        CompilerDiagnosticClass::UserSource => "UserSource",
        CompilerDiagnosticClass::UnsupportedLowering => "UnsupportedLowering",
        CompilerDiagnosticClass::InternalCompiler => "InternalCompiler",
        CompilerDiagnosticClass::RepresentationLimit => "RepresentationLimit",
    }
}

fn compiler_json_position(source: Option<&str>, offset: usize) -> Value {
    match source {
        Some(source) => {
            let mut end = offset.min(source.len());
            while !source.is_char_boundary(end) {
                end -= 1;
            }
            let mut line = 1;
            let mut column = 1;
            for ch in source[..end].chars() {
                if ch == '\n' {
                    line += 1;
                    column = 1;
                } else {
                    column += 1;
                }
            }
            json!({ "line": line, "column": column })
        }
        None => json!({ "byte": offset }),
    }
}

/// Renders a compiler-facing VM error without writing to a process stream.
pub fn render_compile_failure(error: &PhError, source: Option<DiagnosticSource<'_>>, config: &RenderConfig) -> String {
    match error {
        PhError::Compile(error) => render_compiler_diagnostic(error, source, config),
        PhError::Parse(error) => render_compiler_diagnostic(&CompilerError::Parse(error.clone()), source, config),
        other => format_diagnostic(Some("compiler.failure"), Severity::Error, &other.to_string(), &[], &[], &[], config),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_diagnostics::{ColorMode, GlyphSet};

    fn config() -> RenderConfig {
        RenderConfig {
            color: ColorMode::Never,
            glyphs: GlyphSet::Unicode,
            width: 80,
        }
    }

    #[test]
    fn duplicate_argument_label_retains_both_source_ranges() {
        let error = CompilerError::DuplicateArgumentLabel {
            label: "name".into(),
            span: SourceRange { start: 10, end: 14 },
            first_span: SourceRange { start: 2, end: 6 },
        };
        let evidence = error.diagnostic_evidence();
        assert_eq!(error.diagnostic_code(), "call.duplicate_argument_label");
        assert_eq!(evidence.primary, Some(SourceRange { start: 10, end: 14 }));
        assert_eq!(evidence.related[0].span, SourceRange { start: 2, end: 6 });
    }

    #[test]
    fn source_less_compiler_failure_has_a_stable_heading_without_a_snippet() {
        let error = CompilerError::Unknown;
        let rendered = render_compiler_diagnostic(&error, None, &config());
        assert!(rendered.starts_with("error[compiler.unknown]: Unknown error during compilation.\n"));
        assert!(!rendered.contains("╭─"));
        assert!(rendered.contains("this is a compiler defect, not invalid Telos source"));
    }

    #[test]
    fn field_context_failure_keeps_source_range_and_json_location() {
        let source = "impl Sample {\n  value -> Int = self._value\n}\n";
        let start = source.find("self._value").expect("field expression");
        let field_start = start + "self.".len();
        let span = SourceRange::new(field_start, field_start + "_value".len());
        let error = CompilerError::FieldRequiresClassContext { field: "_value".into(), span };
        let config = config();

        let text = render_compiler_diagnostic(
            &error,
            Some(DiagnosticSource {
                path: Some("sample.telos"),
                text: source,
            }),
            &config,
        );
        assert!(text.contains("error[compiler.field_requires_class_context]"));
        assert!(text.contains("sample.telos"));
        assert!(text.contains("self._value"));
        assert!(text.contains("class body"));

        let json = compiler_diagnostic_json(&error, Some(source), Some("sample.telos"));
        assert_eq!(json["family"], "compiler");
        assert_eq!(json["class"], "UserSource");
        assert_eq!(json["primary"]["source"], "sample.telos");
        assert_eq!(json["primary"]["range"]["start"]["line"], 2);
        assert_eq!(json["primary"]["range"]["start"]["column"], 23);
    }

    #[test]
    fn compiler_diagnostic_rendering_is_pure_and_shows_both_duplicate_spans() {
        let source = "let name = 1\ncall(name: 1, name: 2)";
        let second = source.rfind("name").expect("second label");
        let first = source.find("name").expect("first label");
        let error = CompilerError::DuplicateArgumentLabel {
            label: "name".into(),
            span: SourceRange {
                start: second,
                end: second + 4,
            },
            first_span: SourceRange { start: first, end: first + 4 },
        };
        let rendered = render_compiler_diagnostic(
            &error,
            Some(DiagnosticSource {
                path: Some("main.telos"),
                text: source,
            }),
            &config(),
        );
        assert_eq!(rendered.matches("╭─[main.telos:").count(), 1);
        assert!(rendered.contains("first supplied here"));
        assert!(!rendered.contains("\x1b["));
    }
}
