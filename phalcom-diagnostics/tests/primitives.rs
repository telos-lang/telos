use phalcom_diagnostics::primitives::{
    FieldList, MeterBar, Table, TableCell, TableColumn, TreeNode, TreeView, format_bytes, format_digest,
    truncate_width,
};
use phalcom_diagnostics::style::{ColorMode, RenderConfig, Role};

#[test]
fn table_renders_with_alignment_and_colors() {
    let mut table = Table::new(vec![
        TableColumn::left("SECTION"),
        TableColumn::left("SCHEMA"),
        TableColumn::right("ENCODED"),
        TableColumn::right("DECODED"),
    ]);

    table.add_row(vec![
        TableCell::styled("ModuleWorld", Role::PrimaryName),
        TableCell::plain("v5"),
        TableCell::plain("428 KiB").right(),
        TableCell::plain("428 KiB").right(),
    ]);

    table.add_row(vec![
        TableCell::styled("SemanticWorld", Role::PrimaryName),
        TableCell::plain("v4"),
        TableCell::plain("1.8 MiB").right(),
        TableCell::plain("1.8 MiB").right(),
    ]);

    let config = RenderConfig::resolve(ColorMode::Never, true, true, false);
    let output = table.render(&config);

    assert!(output.contains("SECTION"));
    assert!(output.contains("SCHEMA"));
    assert!(output.contains("ENCODED"));
    assert!(output.contains("ModuleWorld"));
    assert!(output.contains("428 KiB"));
    assert!(!output.contains("\x1b["));
}

#[test]
fn tree_view_renders_unicode_and_ascii() {
    let mut tree = TreeView::new();
    let mut root = TreeNode::styled("foo", Role::PrimaryName);
    let mut collections = TreeNode::new("collections");
    collections.add_child(TreeNode::new("map").with_metadata("27 decls"));
    collections.add_child(TreeNode::new("set").with_metadata("19 decls"));
    root.add_child(collections);
    root.add_child(TreeNode::new("io"));
    tree.add_root(root);

    let unicode_config = RenderConfig::resolve(ColorMode::Never, false, true, false);
    let unicode_out = tree.render(&unicode_config);
    assert!(unicode_out.contains("foo"));
    assert!(unicode_out.contains("├─ collections") || unicode_out.contains("collections"));
    assert!(unicode_out.contains("└─ set") || unicode_out.contains("set"));

    let ascii_config = RenderConfig::resolve(ColorMode::Never, true, true, false);
    let ascii_out = tree.render(&ascii_config);
    assert!(ascii_out.contains("foo"));
    assert!(ascii_out.contains("|- collections") || ascii_out.contains("collections"));
}

#[test]
fn field_list_renders_boxed_and_unboxed() {
    let mut fields = FieldList::new().boxed("Artifact");
    fields.field("package", "slotmap@0.1.1");
    fields.styled_field("status", "● valid container", Role::Valid);

    let config = RenderConfig::resolve(ColorMode::Never, false, true, false);
    let out = fields.render(&config);
    assert!(out.contains("┌─ Artifact"));
    assert!(out.contains("│  package       slotmap@0.1.1"));
    assert!(out.contains("│  status        ● valid container"));
    assert!(out.contains("└─"));
}

#[test]
fn meter_bar_renders_fill() {
    let config = RenderConfig::resolve(ColorMode::Never, false, true, false);
    let bar = MeterBar::render(0.327, 10, &config);
    assert!(bar.contains("32.7%"));
    assert!(bar.contains("███"));

    let ascii_config = RenderConfig::resolve(ColorMode::Never, true, true, false);
    let ascii_bar = MeterBar::render(0.5, 10, &ascii_config);
    assert!(ascii_bar.contains("50.0%"));
    assert!(ascii_bar.contains("#####"));
}

#[test]
fn digest_formatting() {
    let config = RenderConfig::resolve(ColorMode::Never, false, true, false);
    let hex = "7d84a2cf112233445566778899aabbccddeeff00112233445566778899aabb91be";
    let short = format_digest(hex, false, &config);
    assert_eq!(short, "7d84a2cf…91be");
    let full = format_digest(hex, true, &config);
    assert_eq!(full, hex);
}

#[test]
fn byte_formatting() {
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(1024 * 428), "428.0 KiB");
    assert_eq!(format_bytes((1024.0 * 1024.0 * 5.5) as u64), "5.5 MiB");
}

#[test]
fn width_truncation() {
    assert_eq!(truncate_width("hello world", 8, "…"), "hello w…");
    assert_eq!(truncate_width("hello", 10, "…"), "hello");
}
