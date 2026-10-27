//! Reusable terminal presentation primitives for Phalcom diagnostics and inspection.
//!
//! Provides tables, trees, field lists, meters, and digest formatting that respect
//! [`RenderConfig`] color and glyph modes.

use crate::snippet::display_width;
use crate::style::{GlyphSet, RenderConfig, Role, Styler};
use std::fmt::Write as _;

/// Text alignment within a table column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Alignment {
    /// Left-aligned text (default for names, paths, identifiers).
    #[default]
    Left,
    /// Right-aligned text (default for numbers, sizes, percentages).
    Right,
}

/// Column definition for [`Table`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableColumn {
    pub title: String,
    pub alignment: Alignment,
}

impl TableColumn {
    #[must_use]
    pub fn new(title: impl Into<String>, alignment: Alignment) -> Self {
        Self {
            title: title.into(),
            alignment,
        }
    }

    #[must_use]
    pub fn left(title: impl Into<String>) -> Self {
        Self::new(title, Alignment::Left)
    }

    #[must_use]
    pub fn right(title: impl Into<String>) -> Self {
        Self::new(title, Alignment::Right)
    }
}

/// One styled cell in a [`Table`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableCell {
    pub text: String,
    pub role: Option<Role>,
    pub alignment: Option<Alignment>,
}

impl TableCell {
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            role: None,
            alignment: None,
        }
    }

    #[must_use]
    pub fn styled(text: impl Into<String>, role: Role) -> Self {
        Self {
            text: text.into(),
            role: Some(role),
            alignment: None,
        }
    }

    #[must_use]
    pub fn right(mut self) -> Self {
        self.alignment = Some(Alignment::Right);
        self
    }
}

impl<T: Into<String>> From<T> for TableCell {
    fn from(s: T) -> Self {
        TableCell::plain(s)
    }
}

/// A tabular layout aligned by column widths.
#[derive(Clone, Debug, Default)]
pub struct Table {
    columns: Vec<TableColumn>,
    rows: Vec<Vec<TableCell>>,
    indent: usize,
    column_spacing: usize,
}

impl Table {
    #[must_use]
    pub fn new(columns: Vec<TableColumn>) -> Self {
        Self {
            columns,
            rows: Vec::new(),
            indent: 2,
            column_spacing: 2,
        }
    }

    #[must_use]
    pub fn indent(mut self, spaces: usize) -> Self {
        self.indent = spaces;
        self
    }

    #[must_use]
    pub fn column_spacing(mut self, spaces: usize) -> Self {
        self.column_spacing = spaces;
        self
    }

    pub fn add_row(&mut self, row: impl IntoIterator<Item = impl Into<TableCell>>) {
        self.rows.push(row.into_iter().map(Into::into).collect());
    }

    #[must_use]
    pub fn render(&self, config: &RenderConfig) -> String {
        let styler = Styler::new(config);
        let num_cols = self.columns.len();
        if num_cols == 0 {
            return String::new();
        }

        // Calculate maximum display width for each column.
        let mut widths = Vec::with_capacity(num_cols);
        for col in &self.columns {
            widths.push(display_width(&col.title));
        }

        for row in &self.rows {
            for (col_idx, cell) in row.iter().enumerate() {
                if col_idx < num_cols {
                    let w = display_width(&cell.text);
                    if w > widths[col_idx] {
                        widths[col_idx] = w;
                    }
                }
            }
        }

        let mut out = String::new();
        let indent_str = " ".repeat(self.indent);
        let spacing_str = " ".repeat(self.column_spacing);

        // Header row
        out.push_str(&indent_str);
        for (i, col) in self.columns.iter().enumerate() {
            let width = widths[i];
            let title_w = display_width(&col.title);
            let pad = width.saturating_sub(title_w);
            let title_painted = styler.paint(Role::Heading, &col.title);

            if col.alignment == Alignment::Right {
                out.push_str(&" ".repeat(pad));
                out.push_str(&title_painted);
            } else {
                out.push_str(&title_painted);
                if i + 1 < num_cols {
                    out.push_str(&" ".repeat(pad));
                }
            }
            if i + 1 < num_cols {
                out.push_str(&spacing_str);
            }
        }
        out.push('\n');

        // Data rows
        for row in &self.rows {
            out.push_str(&indent_str);
            for i in 0..num_cols {
                let cell = row.get(i);
                let text = cell.map_or("", |c| c.text.as_str());
                let role = cell.and_then(|c| c.role);
                let align = cell
                    .and_then(|c| c.alignment)
                    .unwrap_or(self.columns[i].alignment);
                let width = widths[i];
                let text_w = display_width(text);
                let pad = width.saturating_sub(text_w);

                let painted = match role {
                    Some(r) => styler.paint(r, text),
                    None => std::borrow::Cow::Borrowed(text),
                };

                if align == Alignment::Right {
                    out.push_str(&" ".repeat(pad));
                    out.push_str(&painted);
                } else {
                    out.push_str(&painted);
                    if i + 1 < num_cols {
                        out.push_str(&" ".repeat(pad));
                    }
                }
                if i + 1 < num_cols {
                    out.push_str(&spacing_str);
                }
            }
            out.push('\n');
        }

        out
    }
}

/// A hierarchical node in a [`TreeView`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub label: String,
    pub role: Option<Role>,
    pub metadata: Option<String>,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            role: None,
            metadata: None,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn styled(label: impl Into<String>, role: Role) -> Self {
        Self {
            label: label.into(),
            role: Some(role),
            metadata: None,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_metadata(mut self, meta: impl Into<String>) -> Self {
        self.metadata = Some(meta.into());
        self
    }

    pub fn add_child(&mut self, child: TreeNode) {
        self.children.push(child);
    }
}

/// A tree renderer using box-drawing hierarchy connectors.
#[derive(Clone, Debug, Default)]
pub struct TreeView {
    roots: Vec<TreeNode>,
    indent: usize,
}

impl TreeView {
    #[must_use]
    pub fn new() -> Self {
        Self {
            roots: Vec::new(),
            indent: 2,
        }
    }

    #[must_use]
    pub fn indent(mut self, spaces: usize) -> Self {
        self.indent = spaces;
        self
    }

    pub fn add_root(&mut self, root: TreeNode) {
        self.roots.push(root);
    }

    #[must_use]
    pub fn render(&self, config: &RenderConfig) -> String {
        let styler = Styler::new(config);
        let glyphs = config.glyphs.glyphs();
        let mut out = String::new();
        let indent_str = " ".repeat(self.indent);

        for (i, root) in self.roots.iter().enumerate() {
            let is_last = i + 1 == self.roots.len();
            self.render_node(root, &indent_str, "", is_last, true, &styler, &glyphs, &mut out);
        }

        out
    }

    fn render_node(
        &self,
        node: &TreeNode,
        indent: &str,
        prefix: &str,
        is_last: bool,
        is_root: bool,
        styler: &Styler,
        glyphs: &crate::style::Glyphs,
        out: &mut String,
    ) {
        out.push_str(indent);
        out.push_str(prefix);
        if !is_root {
            let branch = if is_last {
                glyphs.tree_corner
            } else {
                glyphs.tree_branch
            };
            out.push_str(&styler.paint(Role::Rail, branch));
        }

        let label_painted = match node.role {
            Some(r) => styler.paint(r, &node.label),
            None => std::borrow::Cow::Borrowed(node.label.as_str()),
        };
        out.push_str(&label_painted);

        if let Some(ref meta) = node.metadata {
            out.push(' ');
            out.push_str(&styler.paint(Role::Secondary, meta));
        }
        out.push('\n');

        let child_prefix = if is_root {
            String::new()
        } else if is_last {
            format!("{prefix}    ")
        } else {
            format!("{prefix}{}", glyphs.tree_vertical)
        };

        for (ci, child) in node.children.iter().enumerate() {
            let child_is_last = ci + 1 == node.children.len();
            self.render_node(child, indent, &child_prefix, child_is_last, false, styler, glyphs, out);
        }
    }
}

/// One item in a [`FieldList`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldItem {
    Field {
        label: String,
        value: String,
        role: Option<Role>,
    },
    SectionHeading(String),
    BlankLine,
    Bullet(String),
}

/// A formatted list of label-value fields, with optional box styling.
#[derive(Clone, Debug, Default)]
pub struct FieldList {
    title: Option<String>,
    items: Vec<FieldItem>,
    boxed: bool,
    indent: usize,
    min_label_width: usize,
}

impl FieldList {
    #[must_use]
    pub fn new() -> Self {
        Self {
            title: None,
            items: Vec::new(),
            boxed: false,
            indent: 2,
            min_label_width: 14,
        }
    }

    #[must_use]
    pub fn min_label_width(mut self, width: usize) -> Self {
        self.min_label_width = width;
        self
    }

    #[must_use]
    pub fn boxed(mut self, title: impl Into<String>) -> Self {
        self.boxed = true;
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn indent(mut self, spaces: usize) -> Self {
        self.indent = spaces;
        self
    }

    pub fn field(&mut self, label: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.items.push(FieldItem::Field {
            label: label.into(),
            value: value.into(),
            role: None,
        });
        self
    }

    pub fn styled_field(&mut self, label: impl Into<String>, value: impl Into<String>, role: Role) -> &mut Self {
        self.items.push(FieldItem::Field {
            label: label.into(),
            value: value.into(),
            role: Some(role),
        });
        self
    }

    pub fn heading(&mut self, heading: impl Into<String>) -> &mut Self {
        self.items.push(FieldItem::SectionHeading(heading.into()));
        self
    }

    pub fn bullet(&mut self, text: impl Into<String>) -> &mut Self {
        self.items.push(FieldItem::Bullet(text.into()));
        self
    }

    pub fn blank(&mut self) -> &mut Self {
        self.items.push(FieldItem::BlankLine);
        self
    }

    #[must_use]
    pub fn render(&self, config: &RenderConfig) -> String {
        let styler = Styler::new(config);
        let glyphs = config.glyphs.glyphs();
        let mut out = String::new();

        // Calculate max label width among fields
        let mut max_label_w = self.min_label_width;
        for item in &self.items {
            if let FieldItem::Field { label, .. } = item {
                let w = display_width(label);
                if w > max_label_w {
                    max_label_w = w;
                }
            }
        }

        if self.boxed {
            let top_left = glyphs.box_top_left;
            let title_text = self.title.as_deref().unwrap_or("Info");
            let _ = writeln!(
                out,
                "{top_left} {}",
                styler.paint(Role::PrimaryName, title_text)
            );

            let rail = styler.paint(Role::Rail, glyphs.rail);
            for item in &self.items {
                match item {
                    FieldItem::Field { label, value, role } => {
                        let w = display_width(label);
                        let pad = " ".repeat(max_label_w.saturating_sub(w));
                        let val_str = match role {
                            Some(r) => styler.paint(*r, value),
                            None => std::borrow::Cow::Borrowed(value.as_str()),
                        };
                        let _ = writeln!(out, "{rail}  {label}{pad}{val_str}");
                    }
                    FieldItem::SectionHeading(h) => {
                        let _ = writeln!(out, "{rail}  {}", styler.paint(Role::Heading, h));
                    }
                    FieldItem::Bullet(b) => {
                        let _ = writeln!(out, "{rail}  {b}");
                    }
                    FieldItem::BlankLine => {
                        let _ = writeln!(out, "{rail}");
                    }
                }
            }
            let bottom_left = glyphs.box_bottom_left;
            let _ = writeln!(out, "{bottom_left}");
        } else {
            if let Some(ref title) = self.title {
                let _ = writeln!(out, "{}", styler.paint(Role::Heading, title));
            }
            let indent_str = " ".repeat(self.indent);
            for item in &self.items {
                match item {
                    FieldItem::Field { label, value, role } => {
                        let w = display_width(label);
                        let pad = " ".repeat(max_label_w.saturating_sub(w));
                        let val_str = match role {
                            Some(r) => styler.paint(*r, value),
                            None => std::borrow::Cow::Borrowed(value.as_str()),
                        };
                        let _ = writeln!(out, "{indent_str}{label}{pad}{val_str}");
                    }
                    FieldItem::SectionHeading(h) => {
                        let _ = writeln!(out, "\n{indent_str}{}", styler.paint(Role::Heading, h));
                    }
                    FieldItem::Bullet(b) => {
                        let _ = writeln!(out, "{indent_str}  {b}");
                    }
                    FieldItem::BlankLine => {
                        out.push('\n');
                    }
                }
            }
        }

        out
    }
}

/// Visual horizontal progress/share meter.
pub struct MeterBar;

impl MeterBar {
    /// Renders a percentage and visual bar with block characters.
    ///
    /// Example output: ` 32.7%  █████████████`
    #[must_use]
    pub fn render(share_ratio: f64, max_bar_chars: usize, config: &RenderConfig) -> String {
        let glyphs = config.glyphs.glyphs();
        let pct = (share_ratio * 100.0).clamp(0.0, 100.0);
        let filled_chars = ((share_ratio.clamp(0.0, 1.0) * max_bar_chars as f64).round() as usize).min(max_bar_chars);
        let fill = glyphs.meter_fill.repeat(filled_chars);

        format!("{pct:>5.1}%  {fill}")
    }
}

/// Truncates a 64-char hexadecimal digest according to display rules.
///
/// Under `full = false`: produces `7d84a2cf…91be` (16 chars).
/// Under `full = true`: returns the full digest unchanged.
#[must_use]
pub fn format_digest(hex: &str, full: bool, config: &RenderConfig) -> String {
    if full || hex.len() <= 16 {
        return hex.to_string();
    }
    let ellipsis = if config.glyphs == GlyphSet::Unicode { "…" } else { "..." };
    format!("{}{ellipsis}{}", &hex[..8], &hex[hex.len() - 4..])
}

/// Formats a byte quantity into a human-readable size string.
///
/// Example: `5.5 MiB`, `428 KiB`, `11.8 KiB`, `512 B`.
#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

    let b = bytes as f64;
    if b >= GIB {
        format!("{:.1} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

/// Truncates string `s` to display width `max_width`, appending an ellipsis if truncated.
#[must_use]
pub fn truncate_width(s: &str, max_width: usize, ellipsis: &str) -> String {
    if display_width(s) <= max_width {
        return s.to_string();
    }
    let ellipsis_w = display_width(ellipsis);
    if max_width <= ellipsis_w {
        return ellipsis.chars().take(max_width).collect();
    }
    let target_w = max_width - ellipsis_w;
    let mut current_w = 0;
    let mut truncated = String::new();
    for c in s.chars() {
        let cw = display_width(&c.to_string());
        if current_w + cw > target_w {
            break;
        }
        truncated.push(c);
        current_w += cw;
    }
    truncated.push_str(ellipsis);
    truncated
}
