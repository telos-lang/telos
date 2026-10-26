//! Validated relative site paths and the reversible name escape.

use crate::error::SiteError;
use std::fmt;

/// A validated, relative, ASCII, forward-slash path inside a generated site.
///
/// Construction is the only validation point: a `SitePath` never contains an
/// empty, `.`, or `..` segment, a leading `/`, a backslash, or a byte outside
/// printable ASCII, so joining it under a directory cannot leave that directory.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SitePath(String);

impl SitePath {
    /// Validates `path` against `max_bytes`.
    pub fn new(path: impl Into<String>, max_bytes: usize) -> Result<Self, SiteError> {
        let path = path.into();
        let reject = |reason| Err(SiteError::InvalidPath { path: path.clone(), reason });
        if path.is_empty() {
            return reject("empty");
        }
        if path.len() > max_bytes {
            return reject("too long");
        }
        if path.starts_with('/') {
            return reject("absolute");
        }
        if !path.bytes().all(|byte| byte.is_ascii_graphic()) || path.contains('\\') {
            return reject("not printable ASCII");
        }
        if path.split('/').any(|segment| segment.is_empty() || segment == "." || segment == "..") {
            return reject("empty, `.`, or `..` segment");
        }
        Ok(Self(path))
    }

    /// The path as a `/`-separated string.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Number of directories above this path.
    pub fn depth(&self) -> usize {
        self.0.matches('/').count()
    }

    /// The relative prefix (`""`, `"../"`, …) that reaches the site root from this path's directory.
    pub fn root_prefix(&self) -> String {
        "../".repeat(self.depth())
    }
}

impl fmt::Display for SitePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// Escapes one name component: bytes outside `[A-Za-z0-9_-]` become `~XX` (uppercase hex of each UTF-8 byte).
///
/// `.` is escaped too, so a dot inside a component never collides with the
/// `.` that joins components.
pub fn escape_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-' {
            out.push(byte as char);
        } else {
            out.push('~');
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0xf) as usize] as char);
        }
    }
    out
}

/// Inverse of [`escape_component`]; `None` when `text` is not a valid escape.
pub fn unescape_component(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'~' => {
                let high = hex_value(*bytes.get(index + 1)?)?;
                let low = hex_value(*bytes.get(index + 2)?)?;
                out.push(high << 4 | low);
                index += 3;
            }
            byte if byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-' => {
                out.push(byte);
                index += 1;
            }
            _ => return None,
        }
    }
    String::from_utf8(out).ok()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Escapes each part and joins them with `.`.
pub fn escape_dotted<S: AsRef<str>>(parts: &[S]) -> String {
    parts.iter().map(|part| escape_component(part.as_ref())).collect::<Vec<_>>().join(".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_round_trips_including_operators_and_unicode() {
        for text in ["Counter", "+", "[]", "a.b", "naïve", "~", "foo(_, _)", "日本", ""] {
            let escaped = escape_component(text);
            assert!(
                escaped.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'~'),
                "{escaped}"
            );
            assert_eq!(unescape_component(&escaped).as_deref(), Some(text));
        }
        assert_eq!(escape_component("+"), "~2B");
        assert_eq!(escape_component("a.b"), "a~2Eb");
    }

    #[test]
    fn unescape_rejects_malformed_input() {
        for text in ["~", "~G0", "~2", "a b", "a.b", "~2b"] {
            assert_eq!(unescape_component(text), None, "{text}");
        }
    }

    #[test]
    fn site_paths_cannot_leave_their_directory() {
        for bad in ["", "/etc", "../x", "a/../b", "a//b", "a/./b", "a\\b", "a b", "é", "a/"] {
            assert!(SitePath::new(bad, 200).is_err(), "{bad:?}");
        }
        assert!(SitePath::new("a".repeat(201), 200).is_err());
        let ok = SitePath::new("modules/counter.html", 200).unwrap();
        assert_eq!(ok.depth(), 1);
        assert_eq!(ok.root_prefix(), "../");
        assert_eq!(SitePath::new("index.html", 200).unwrap().root_prefix(), "");
    }
}
