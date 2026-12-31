//! Strict guest-facing adapters. The VM boxes both arms using the checked
//! Result instantiation. No guest failure here is a VM transport error.
use telos_common::selector::{Selector, SelectorBase, SelectorError, SelectorKind, SelectorSlot};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Utf8Error {
    pub valid_up_to: usize,
    pub error_length: Option<usize>,
}
pub fn utf8(input: &[u8]) -> Result<&str, Utf8Error> {
    std::str::from_utf8(input).map_err(|fault| Utf8Error {
        valid_up_to: fault.valid_up_to(),
        error_length: fault.error_len(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextPosition {
    pub offset: usize,
    pub line: usize,
    pub column: usize,
}
impl TextPosition {
    pub fn at(text: &str, offset: usize) -> Option<Self> {
        let prefix = text.get(..offset)?;
        Some(Self {
            offset,
            line: 1 + prefix.bytes().filter(|&b| b == b'\n').count(),
            column: 1 + prefix.rsplit('\n').next()?.chars().count(),
        })
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct SyntaxFailure {
    pub position: Option<TextPosition>,
    pub reason: &'static str,
}

fn reason(error: &SelectorError) -> &'static str {
    match error {
        SelectorError::EmptyBase => "missing selector base",
        SelectorError::InvalidBase(_) => "invalid selector base",
        SelectorError::TooManySlots => "selector exceeds 255 slots",
        SelectorError::PositionalAfterLabel => "positional slot follows a label",
        SelectorError::IncompatibleKind { .. } => "incompatible selector kind",
        SelectorError::IncompatiblePatternKind { .. }
        | SelectorError::MissingGap
        | SelectorError::InvalidPatternSlots
        | SelectorError::SubscriptAliasUnsupported
        | SelectorError::WildcardBaseAliasUnsupported => "expected an exact selector",
        SelectorError::InvalidSyntax(_) => "invalid exact selector syntax",
    }
}
pub fn parse_selector(text: &str) -> Result<Selector, SyntaxFailure> {
    Selector::try_decode_exact(text).map_err(|failure| SyntaxFailure {
        // The current strict decoder does not return a span for other failures.
        position: if text.is_empty() { TextPosition::at(text, 0) } else { None },
        reason: reason(&failure),
    })
}
#[derive(Debug, PartialEq, Eq)]
pub enum FormationFailure {
    SlotOrder { slot: usize },
    KindBaseMismatch { kind: SelectorKind, base: SelectorBase },
    InvalidShape { reason: &'static str },
}
pub fn form_selector(base: SelectorBase, kind: SelectorKind, slots: &[SelectorSlot]) -> Result<Selector, FormationFailure> {
    Selector::new(base, kind, slots.into()).map_err(|failure| match failure {
        SelectorError::IncompatibleKind { base, kind } => FormationFailure::KindBaseMismatch { base, kind },
        SelectorError::PositionalAfterLabel => {
            let mut named = false;
            for (slot, item) in slots.iter().enumerate() {
                match item {
                    SelectorSlot::Positional if named => return FormationFailure::SlotOrder { slot },
                    SelectorSlot::Positional => (),
                    _ => named = true,
                }
            }
            FormationFailure::InvalidShape { reason: reason(&failure) }
        }
        other => FormationFailure::InvalidShape { reason: reason(&other) },
    })
}

/// Keep construction errors in the host channel. In particular never
/// recursively allocate a second guest error when boxing the first fails.
pub fn box_result<T, E, V, F>(value: Result<T, E>, ok: impl FnOnce(T) -> Result<V, F>, error: impl FnOnce(E) -> Result<V, F>) -> Result<V, F> {
    match value {
        Ok(v) => ok(v),
        Err(e) => error(e),
    }
}
