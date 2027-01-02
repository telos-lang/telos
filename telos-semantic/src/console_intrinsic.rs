//! Canonical console printing intrinsic registry and formatting specifiers.
//!
//! Maps exact complete [`CallableId`] identities owned by `universe.io.console`
//! to [`ConsoleIntrinsicId`] variants. Selector spelling alone never authorizes
//! an intrinsic binding.

use crate::identity::{CallableId, DispatchSide, ModuleId};
use crate::module_functions::callable_id_for_function;
use crate::types::id::TypeId;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};
use telos_common::selector::{Selector, SelectorSlot};

/// The 15 ratified console/pretty-printing/formatting intrinsics declared in
/// `packages/universe/src/io/console.telos`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ConsoleIntrinsicId {
    PrintOne,
    PrintOptions,
    EprintOne,
    EprintOptions,
    DbgOne,
    DbgLabeled,
    DbgMany,
    PprintOptions,
    PprintConfig,
    PprintConfigToWriter,
    EpprintOptions,
    EpprintConfig,
    FormatOptions,
    PformatOptions,
    PformatConfig,
}

impl ConsoleIntrinsicId {
    pub const ALL: [Self; 15] = [
        Self::PrintOne,
        Self::PrintOptions,
        Self::EprintOne,
        Self::EprintOptions,
        Self::DbgOne,
        Self::DbgLabeled,
        Self::DbgMany,
        Self::PprintOptions,
        Self::PprintConfig,
        Self::PprintConfigToWriter,
        Self::EpprintOptions,
        Self::EpprintConfig,
        Self::FormatOptions,
        Self::PformatOptions,
        Self::PformatConfig,
    ];

    /// Whether this intrinsic checks arguments against `Display` (vs `Debug`).
    pub const fn uses_display(self) -> bool {
        matches!(
            self,
            Self::PrintOne | Self::PrintOptions | Self::EprintOne | Self::EprintOptions | Self::FormatOptions
        )
    }

    /// Valid flat `**options` labels accepted by this intrinsic, if any.
    pub const fn allowed_options(self) -> &'static [&'static str] {
        match self {
            Self::PrintOptions => &["separator", "terminator", "flush", "to"],
            Self::EprintOptions | Self::FormatOptions => &["separator", "terminator", "to"],
            Self::PprintOptions => &[
                "indent",
                "width",
                "depth",
                "compact",
                "expand",
                "sortKeys",
                "maxItems",
                "maxStringLength",
                "color",
                "to",
            ],
            Self::EpprintOptions | Self::PformatOptions => &[
                "indent",
                "width",
                "depth",
                "compact",
                "expand",
                "sortKeys",
                "maxItems",
                "maxStringLength",
                "color",
            ],
            _ => &[],
        }
    }

    /// Returns a closest matching option label when `unknown` is a likely typo.
    pub fn suggest_option(self, unknown: &str) -> Option<&'static str> {
        let mut best: Option<(&'static str, usize)> = None;
        for &candidate in self.allowed_options() {
            let dist = levenshtein(unknown, candidate);
            if dist <= 2 && best.is_none_or(|(_, best_dist)| dist < best_dist) {
                best = Some((candidate, dist));
            }
        }
        best.map(|(name, _)| name)
    }
}

/// Canonical registry mapping exact `universe.io.console` `CallableId`s to
/// [`ConsoleIntrinsicId`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConsoleIntrinsicRegistry {
    operations: BTreeMap<CallableId, ConsoleIntrinsicId>,
}

static CANONICAL_CONSOLE_REGISTRY: OnceLock<Arc<ConsoleIntrinsicRegistry>> = OnceLock::new();

impl ConsoleIntrinsicRegistry {
    pub fn canonical_module() -> ModuleId {
        crate::core_surface::universe_module(&["io", "console"])
    }

    /// Builds the canonical registry from the exact 15 selectors declared in
    /// `packages/universe/src/io/console.telos`.
    pub fn canonical_universe() -> Self {
        let module = Self::canonical_module();
        let mut operations = BTreeMap::new();
        let entries: [(&str, &[SelectorSlot], ConsoleIntrinsicId); 15] = [
            ("print", &[SelectorSlot::Positional], ConsoleIntrinsicId::PrintOne),
            ("print", &[], ConsoleIntrinsicId::PrintOptions),
            ("eprint", &[SelectorSlot::Positional], ConsoleIntrinsicId::EprintOne),
            ("eprint", &[], ConsoleIntrinsicId::EprintOptions),
            ("dbg", &[SelectorSlot::Positional], ConsoleIntrinsicId::DbgOne),
            (
                "dbg",
                &[SelectorSlot::Positional, SelectorSlot::Label("label".into())],
                ConsoleIntrinsicId::DbgLabeled,
            ),
            ("dbg", &[SelectorSlot::Positional, SelectorSlot::Positional], ConsoleIntrinsicId::DbgMany),
            ("pprint", &[SelectorSlot::Positional], ConsoleIntrinsicId::PprintOptions),
            (
                "pprint",
                &[SelectorSlot::Positional, SelectorSlot::Label("options".into())],
                ConsoleIntrinsicId::PprintConfig,
            ),
            (
                "pprint",
                &[
                    SelectorSlot::Positional,
                    SelectorSlot::Label("options".into()),
                    SelectorSlot::Label("to".into()),
                ],
                ConsoleIntrinsicId::PprintConfigToWriter,
            ),
            ("epprint", &[SelectorSlot::Positional], ConsoleIntrinsicId::EpprintOptions),
            (
                "epprint",
                &[SelectorSlot::Positional, SelectorSlot::Label("options".into())],
                ConsoleIntrinsicId::EpprintConfig,
            ),
            ("format", &[], ConsoleIntrinsicId::FormatOptions),
            ("pformat", &[SelectorSlot::Positional], ConsoleIntrinsicId::PformatOptions),
            (
                "pformat",
                &[SelectorSlot::Positional, SelectorSlot::Label("options".into())],
                ConsoleIntrinsicId::PformatConfig,
            ),
        ];
        for (name, slots, id) in entries {
            let selector = Selector::method(name, slots.to_vec()).expect("valid console intrinsic selector");
            let callable = CallableId::new(crate::identity::module_behavior_declaration(module.clone()), selector, DispatchSide::Instance);
            operations.insert(callable, id);
        }
        Self { operations }
    }

    pub fn shared_canonical_universe() -> Arc<Self> {
        CANONICAL_CONSOLE_REGISTRY.get_or_init(|| Arc::new(Self::canonical_universe())).clone()
    }

    pub fn get(&self, callable: &CallableId) -> Option<ConsoleIntrinsicId> {
        self.operations.get(callable).copied()
    }

    pub fn len(&self) -> usize {
        self.operations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }

    /// Validates that every `intrinsic fn` in `universe.io.console` has a
    /// 1-to-1 entry in this registry.
    pub fn verify_against_program(&self, program: &telos_ast::ast::Program) -> Result<(), String> {
        let module = Self::canonical_module();
        let mut seen = 0usize;
        for stmt in &program.statements {
            let telos_ast::ast::Statement::Function(fn_def) = stmt else {
                continue;
            };
            if fn_def.behavior.implementation() != telos_common::modifier::ImplementationKind::Intrinsic {
                continue;
            }
            let Some(callable) = callable_id_for_function(module.clone(), fn_def) else {
                return Err(format!("could not form CallableId for intrinsic fn `{}`", fn_def.behavior.name()));
            };
            if !self.operations.contains_key(&callable) {
                return Err(format!("unregistered intrinsic fn `{}` in universe.io.console", callable.selector.encode()));
            }
            seen += 1;
        }
        if seen != self.operations.len() {
            return Err(format!(
                "ConsoleIntrinsicRegistry count mismatch: source has {seen}, registry has {}",
                self.operations.len()
            ));
        }
        Ok(())
    }
}

/// Per-argument formatting dispatch plan produced by semantic checking.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArgFormatPlan {
    DisplayWitness { ty: TypeId },
    DebugWitness { ty: TypeId },
    StructuralDebug { ty: TypeId },
    DynamicDisplayFallback,
    DynamicDebugFallback,
}

/// Alignment directive inside an interpolation format specifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FormatAlign {
    Left,
    Center,
    Right,
}

/// Sign directive inside an interpolation format specifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FormatSign {
    Plus,
    Minus,
}

/// Presentation type inside an interpolation format specifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Default)]
pub enum FormatType {
    #[default]
    Default,
    Debug,
    LowerHex,
    UpperHex,
    Binary,
    Octal,
    LowerExp,
    UpperExp,
}

impl FormatType {
    /// Canonical formatter obligation shared by interpolation and checked templates.
    pub const fn trait_name(self) -> &'static str {
        match self {
            Self::Default => "Display",
            Self::Debug => "Debug",
            Self::LowerHex => "LowerHex",
            Self::UpperHex => "UpperHex",
            Self::Binary => "Binary",
            Self::Octal => "Octal",
            Self::LowerExp => "LowerExp",
            Self::UpperExp => "UpperExp",
        }
    }
}

/// Parsed compile-time format specifier (`[[fill]align][sign][#][0][width][.precision][type]`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct FormatSpec {
    pub fill: Option<char>,
    pub align: Option<FormatAlign>,
    pub sign: Option<FormatSign>,
    pub alternate: bool,
    pub zero_pad: bool,
    pub width: Option<u32>,
    pub precision: Option<u32>,
    pub fmt_type: FormatType,
}

impl FormatSpec {
    /// Parses a format specifier string following the top-level `:` in `\(expr:spec)`.
    pub fn parse(input: &str) -> Result<Self, String> {
        let mut spec = Self::default();
        let chars: Vec<char> = input.chars().collect();
        let mut i = 0;

        // [[fill]align]
        if i + 1 < chars.len() && matches!(chars[i + 1], '<' | '^' | '>') {
            spec.fill = Some(chars[i]);
            spec.align = Some(parse_align(chars[i + 1]));
            i += 2;
        } else if i < chars.len() && matches!(chars[i], '<' | '^' | '>') {
            spec.align = Some(parse_align(chars[i]));
            i += 1;
        }

        // [sign]
        if i < chars.len() {
            match chars[i] {
                '+' => {
                    spec.sign = Some(FormatSign::Plus);
                    i += 1;
                }
                '-' => {
                    spec.sign = Some(FormatSign::Minus);
                    i += 1;
                }
                _ => {}
            }
        }

        // [#]
        if i < chars.len() && chars[i] == '#' {
            spec.alternate = true;
            i += 1;
        }

        // [0]
        if i < chars.len() && chars[i] == '0' {
            spec.zero_pad = true;
            i += 1;
        }

        // [width]
        let width_start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        if i > width_start {
            let s: String = chars[width_start..i].iter().collect();
            spec.width = Some(s.parse::<u32>().map_err(|_| format!("invalid width `{s}`"))?);
        }

        // [.precision]
        if i < chars.len() && chars[i] == '.' {
            i += 1;
            let prec_start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i == prec_start {
                return Err("expected precision digits after `.`".to_string());
            }
            let s: String = chars[prec_start..i].iter().collect();
            spec.precision = Some(s.parse::<u32>().map_err(|_| format!("invalid precision `{s}`"))?);
        }

        // [type]
        if i < chars.len() {
            spec.fmt_type = match chars[i] {
                '?' => FormatType::Debug,
                'x' => FormatType::LowerHex,
                'X' => FormatType::UpperHex,
                'b' => FormatType::Binary,
                'o' => FormatType::Octal,
                'e' => FormatType::LowerExp,
                'E' => FormatType::UpperExp,
                other => return Err(format!("unknown format specifier type `{other}`")),
            };
            i += 1;
        }

        if i != chars.len() {
            let rest: String = chars[i..].iter().collect();
            return Err(format!("unexpected trailing format specifier characters `{rest}`"));
        }

        Ok(spec)
    }
}

fn parse_align(c: char) -> FormatAlign {
    match c {
        '<' => FormatAlign::Left,
        '^' => FormatAlign::Center,
        '>' => FormatAlign::Right,
        _ => unreachable!(),
    }
}

fn levenshtein(a: &str, b: &str) -> usize {
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr = vec![0; b_chars.len() + 1];
    for (i, ac) in a.chars().enumerate() {
        curr[0] = i + 1;
        for (j, &bc) in b_chars.iter().enumerate() {
            let cost = usize::from(ac != bc);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b_chars.len()]
}

/// Constructs a canonical `lint.dbg_in_release` warning diagnostic.
pub fn dbg_in_release_warning(module: ModuleId, range: telos_common::range::SourceRange) -> crate::diagnostic::SemanticDiagnostic {
    crate::diagnostic::SemanticDiagnostic::warning_in(
        module,
        crate::diagnostic::DiagnosticCode::Lint(crate::diagnostic::LintCode::DbgInRelease),
        "`dbg(...)` left in release build; remove it or guard it before shipping",
        range,
    )
}

/// Checks whether a static console argument requires `Display` or `Debug`
/// based on the target [`ConsoleIntrinsicId`], returning a formatted diagnostic
/// when `has_witness` is `false` and the argument is non-`Dynamic`.
pub fn check_console_arg_witness(
    intrinsic: ConsoleIntrinsicId,
    type_name: &str,
    is_dynamic: bool,
    has_witness: bool,
    module: ModuleId,
    range: telos_common::range::SourceRange,
) -> Option<crate::diagnostic::SemanticDiagnostic> {
    if is_dynamic || has_witness {
        return None;
    }
    let required_trait = if intrinsic.uses_display() { "Display" } else { "Debug" };
    let mut diag = crate::diagnostic::SemanticDiagnostic::error_in(
        module,
        crate::diagnostic::DiagnosticCode::GenericConstraintUnsatisfied,
        format!("type `{type_name}` does not conform to `{required_trait}`"),
        range,
    );
    if intrinsic.uses_display() {
        diag = diag.with_note(format!("implement `Display` for `{type_name}`, or use `dbg(...)` / `:?`"));
    } else {
        diag = diag.with_note(format!("add `deriving Debug` or `impl Debug for {type_name}`"));
    }
    Some(diag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_registry_matches_universe_console_telos() {
        let source = include_str!("../../packages/universe/src/io/console.telos");
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "console.telos parse errors: {:?}", parsed.errors);
        let registry = ConsoleIntrinsicRegistry::canonical_universe();
        assert_eq!(registry.len(), 15);
        registry.verify_against_program(&parsed.program).expect("1-to-1 registry match");
    }

    #[test]
    fn option_typo_suggestion_finds_close_labels() {
        assert_eq!(ConsoleIntrinsicId::PprintOptions.suggest_option("wdith"), Some("width"));
        assert_eq!(ConsoleIntrinsicId::PprintOptions.suggest_option("sortKey"), Some("sortKeys"));
        assert_eq!(ConsoleIntrinsicId::PrintOptions.suggest_option("seperator"), Some("separator"));
        assert_eq!(ConsoleIntrinsicId::EpprintOptions.suggest_option("to"), None);
    }

    #[test]
    fn format_spec_parses_all_sections() {
        let s = FormatSpec::parse("#06x").expect("#06x");
        assert!(s.alternate);
        assert!(s.zero_pad);
        assert_eq!(s.width, Some(6));
        assert_eq!(s.fmt_type, FormatType::LowerHex);

        let s2 = FormatSpec::parse(".2e").expect(".2e");
        assert_eq!(s2.precision, Some(2));
        assert_eq!(s2.fmt_type, FormatType::LowerExp);

        let s3 = FormatSpec::parse("*^10").expect("*^10");
        assert_eq!(s3.fill, Some('*'));
        assert_eq!(s3.align, Some(FormatAlign::Center));
        assert_eq!(s3.width, Some(10));

        assert!(FormatSpec::parse("z").is_err());
        assert!(FormatSpec::parse(".").is_err());
    }

    #[test]
    fn dbg_in_release_warning_and_console_arg_witness_diagnostics() {
        let module = crate::core_surface::universe_module(&["test", "console"]);
        let range = telos_common::range::SourceRange::new(0, 5);

        let dbg_warn = dbg_in_release_warning(module.clone(), range);
        assert_eq!(dbg_warn.severity, crate::diagnostic::DiagnosticSeverity::Warning);
        assert_eq!(
            dbg_warn.code,
            crate::diagnostic::DiagnosticCode::Lint(crate::diagnostic::LintCode::DbgInRelease)
        );

        assert!(check_console_arg_witness(ConsoleIntrinsicId::PrintOne, "Dynamic", true, false, module.clone(), range).is_none());
        assert!(check_console_arg_witness(ConsoleIntrinsicId::PrintOne, "Int", false, true, module.clone(), range).is_none());

        let missing_display =
            check_console_arg_witness(ConsoleIntrinsicId::PrintOne, "Widget", false, false, module.clone(), range).expect("missing Display error");
        assert!(missing_display.message.contains("Display"));

        let missing_debug = check_console_arg_witness(ConsoleIntrinsicId::DbgOne, "Widget", false, false, module, range).expect("missing Debug error");
        assert!(missing_debug.message.contains("Debug"));
    }
}
