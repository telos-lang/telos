//! The only place HTML text is produced.
//!
//! Every string that reaches a page goes through [`escape`] or an attribute
//! value of [`HtmlWriter::open`]. Tag and attribute names are `&'static str`, so
//! authored text can never become markup (`SITE-I2`).

/// Escapes `& < > " '` for text and attribute contexts.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    push_escaped(&mut out, text);
    out
}

/// Appends `text` to `out`, escaped.
pub fn push_escaped(out: &mut String, text: &str) {
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
}

/// An append-only HTML builder with a checked element stack.
#[derive(Debug, Default)]
pub struct HtmlWriter {
    out: String,
    open: Vec<&'static str>,
}

impl HtmlWriter {
    /// An empty writer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens `<tag attr="value" …>`; values are escaped.
    pub fn open(&mut self, tag: &'static str, attributes: &[(&'static str, &str)]) -> &mut Self {
        self.start(tag, attributes);
        self.open.push(tag);
        self
    }

    /// Writes a void element such as `<meta>` or `<br>`.
    pub fn void(&mut self, tag: &'static str, attributes: &[(&'static str, &str)]) -> &mut Self {
        self.start(tag, attributes);
        self
    }

    fn start(&mut self, tag: &'static str, attributes: &[(&'static str, &str)]) {
        self.out.push('<');
        self.out.push_str(tag);
        for (name, value) in attributes {
            self.out.push(' ');
            self.out.push_str(name);
            self.out.push_str("=\"");
            push_escaped(&mut self.out, value);
            self.out.push('"');
        }
        self.out.push('>');
    }

    /// Closes the innermost open element.
    ///
    /// # Panics
    /// Panics when no element is open; that is a bug in a template, not input.
    pub fn close(&mut self) -> &mut Self {
        let tag = self.open.pop().expect("close() with no open element");
        self.out.push_str("</");
        self.out.push_str(tag);
        self.out.push('>');
        self
    }

    /// Writes escaped text.
    pub fn text(&mut self, text: &str) -> &mut Self {
        push_escaped(&mut self.out, text);
        self
    }

    /// Splices HTML this crate produced itself (rendered Markdown). Never pass authored text.
    pub(crate) fn trusted(&mut self, html: &str) -> &mut Self {
        self.out.push_str(html);
        self
    }

    /// Writes a newline between block elements for readable output.
    pub fn newline(&mut self) -> &mut Self {
        self.out.push('\n');
        self
    }

    /// Finishes the document.
    ///
    /// # Panics
    /// Panics when elements remain open.
    pub fn finish(self) -> String {
        assert!(self.open.is_empty(), "unclosed elements: {:?}", self.open);
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_and_attributes_are_escaped() {
        let mut writer = HtmlWriter::new();
        writer.open("a", &[("href", "x\" onclick=\"y")]).text("<b>&'").close();
        assert_eq!(writer.finish(), "<a href=\"x&quot; onclick=&quot;y\">&lt;b&gt;&amp;&#39;</a>");
    }

    #[test]
    #[should_panic(expected = "unclosed")]
    fn unclosed_elements_are_a_template_bug() {
        let mut writer = HtmlWriter::new();
        writer.open("p", &[]);
        let _ = writer.finish();
    }
}
