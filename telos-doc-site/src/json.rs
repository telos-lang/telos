//! JSON text for the generated `.js` data files.
//!
//! Hand-written because the files are tiny and fixed in shape, and the escaping rule
//! matters more than the encoder: everything that is not printable ASCII, and each of
//! `< > & '`, becomes a `\uXXXX` escape, so no authored name can end a script element
//! or change how the file decodes.

/// Appends `path` as a JSON array of strings.
pub(crate) fn push_json_path(out: &mut String, path: &[String]) {
    out.push('[');
    for (position, part) in path.iter().enumerate() {
        if position > 0 {
            out.push(',');
        }
        push_json_string(out, part);
    }
    out.push(']');
}

/// Appends `text` as a JSON string literal that is pure ASCII and safe inside a script.
///
/// Everything outside printable ASCII, and `< > & '`, becomes a `\uXXXX` escape, so
/// no authored name can end a script element or change how the file decodes.
pub(crate) fn push_json_string(out: &mut String, text: &str) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ' '..='~' if !matches!(character, '<' | '>' | '&' | '\'') => out.push(character),
            other => {
                let mut units = [0u16; 2];
                for unit in other.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_strings_are_ascii_and_script_safe() {
        let mut out = String::new();
        push_json_string(&mut out, "a\"b\\c</script>&'é日\u{1F600}\n");
        assert!(out.is_ascii());
        assert!(!out.contains('<') && !out.contains('>') && !out.contains('&') && !out.contains('\''));
        assert_eq!(out, "\"a\\\"b\\\\c\\u003c/script\\u003e\\u0026\\u0027\\u00e9\\u65e5\\ud83d\\ude00\\u000a\"");
    }
}
