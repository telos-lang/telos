//! Diagnostic rendering substrate: roles, glyphs, styles, caret snippets, and report formatting.

pub mod labels;
pub mod primitives;
pub mod report;
pub mod snippet;
pub mod style;

pub use labels::{LabelLine, layout_labels};
pub use primitives::{
    Alignment, FieldItem, FieldList, MeterBar, Table, TableCell, TableColumn, TreeNode, TreeView, format_bytes,
    format_digest, truncate_width,
};
pub use report::{ReportNote, ReportSection, ReportSectionKind, Severity, SourceSnippet, format_diagnostic};
pub use snippet::{Label, LabelKind, LabelRole, Snippet, col_of, display_width, expand_tabs, line_col_1based, locate_line};
pub use style::{AnsiColor, ColorMode, GlyphSet, Glyphs, RenderConfig, Role, Styler, Weight};
