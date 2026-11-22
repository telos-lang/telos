//! Parsing of URI text into the structured, validated `Uri` data.
//!
//! The Telos `Uri` data (`packages/universe/src/reflect/uri.telos`) cannot
//! express an invalid URI, so every `Uri` value is built from a [`ParsedUri`]
//! produced here. Parsing lowercases the scheme and host and splits the text
//! into the three forms the `Uri` sum distinguishes.

use crate::error::PhResult;
use crate::value::Value;
use crate::vm::VM;

/// Authority component of a [`ParsedUri::WithAuthority`] URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedAuthority {
    /// User information before `@`, when present.
    pub user_info: Option<String>,
    /// Lowercase host; empty for `file:///`-style URIs.
    pub host: String,
    /// Port in `0..=65535`, when present.
    pub port: Option<u16>,
}

/// A URI split into the form-specific components of the `Uri` sum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ParsedUri {
    /// `scheme://authority/path?query#fragment`.
    WithAuthority {
        /// Lowercase scheme.
        scheme: String,
        /// The authority.
        authority: ParsedAuthority,
        /// Empty or starting with `/`.
        path: String,
        /// Query without `?`.
        query: Option<String>,
        /// Fragment without `#`.
        fragment: Option<String>,
    },
    /// `scheme:/path?query#fragment` with no authority.
    Absolute {
        /// Lowercase scheme.
        scheme: String,
        /// Path starting with a single `/`.
        path: String,
        /// Query without `?`.
        query: Option<String>,
        /// Fragment without `#`.
        fragment: Option<String>,
    },
    /// `scheme:part#fragment` with no hierarchy.
    Opaque {
        /// Lowercase scheme.
        scheme: String,
        /// Non-empty part after the scheme.
        part: String,
        /// Fragment without `#`.
        fragment: Option<String>,
    },
}

fn valid_scheme(scheme: &str) -> bool {
    let mut chars = scheme.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_alphabetic()) && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

fn parse_authority(text: &str) -> Result<ParsedAuthority, String> {
    let (user_info, host_port) = match text.rfind('@') {
        Some(at) => (Some(text[..at].to_owned()), &text[at + 1..]),
        None => (None, text),
    };
    let (host, port_text) = if host_port.starts_with('[') {
        let close = host_port.find(']').ok_or("unterminated `[` in host")?;
        let rest = &host_port[close + 1..];
        match rest.strip_prefix(':') {
            Some(port) => (&host_port[..=close], Some(port)),
            None if rest.is_empty() => (&host_port[..=close], None),
            None => return Err("unexpected text after bracketed host".into()),
        }
    } else {
        match host_port.rfind(':') {
            Some(colon) => (&host_port[..colon], Some(&host_port[colon + 1..])),
            None => (host_port, None),
        }
    };
    let port = match port_text {
        None | Some("") => None,
        Some(digits) if digits.chars().all(|c| c.is_ascii_digit()) => Some(digits.parse::<u16>().map_err(|_| format!("port `{digits}` is out of range"))?),
        Some(other) => return Err(format!("port `{other}` is not a number")),
    };
    Ok(ParsedAuthority {
        user_info,
        host: host.to_ascii_lowercase(),
        port,
    })
}

/// Parses `text` as one URI, normalizing scheme and host to lowercase.
///
/// # Errors
///
/// Returns a human-readable reason when `text` is not a URI.
pub(crate) fn parse_uri(text: &str) -> Result<ParsedUri, String> {
    if text.chars().any(|c| c.is_control() || c == ' ') {
        return Err("a URI cannot contain spaces or control characters".into());
    }
    let (scheme, rest) = text.split_once(':').ok_or("missing scheme")?;
    if !valid_scheme(scheme) {
        return Err(format!("`{scheme}` is not a valid scheme"));
    }
    let scheme = scheme.to_ascii_lowercase();
    let (before_fragment, fragment) = match rest.split_once('#') {
        Some((head, fragment)) if fragment.contains('#') => {
            let _ = head;
            return Err("a URI has at most one `#`".into());
        }
        Some((head, fragment)) => (head, Some(fragment.to_owned())),
        None => (rest, None),
    };
    let (hierarchy, query) = match before_fragment.split_once('?') {
        Some((head, query)) => (head, Some(query.to_owned())),
        None => (before_fragment, None),
    };
    if let Some(after) = hierarchy.strip_prefix("//") {
        let (authority_text, path) = match after.find('/') {
            Some(slash) => (&after[..slash], &after[slash..]),
            None => (after, ""),
        };
        return Ok(ParsedUri::WithAuthority {
            scheme,
            authority: parse_authority(authority_text)?,
            path: path.to_owned(),
            query,
            fragment,
        });
    }
    if hierarchy.starts_with('/') {
        return Ok(ParsedUri::Absolute {
            scheme,
            path: hierarchy.to_owned(),
            query,
            fragment,
        });
    }
    if hierarchy.is_empty() {
        return Err("a URI needs something after its scheme".into());
    }
    // An opaque URI has no hierarchy, so a `?` is part of the opaque text.
    let part = match &query {
        Some(query) => format!("{hierarchy}?{query}"),
        None => hierarchy.to_owned(),
    };
    Ok(ParsedUri::Opaque { scheme, part, fragment })
}

/// Builds `file://` URI text for an absolute filesystem path, percent-encoding
/// the characters a URI cannot carry literally.
pub(crate) fn file_uri(path: &str) -> String {
    let mut out = String::from("file://");
    if !path.starts_with('/') {
        out.push('/');
    }
    for byte in path.bytes() {
        match byte {
            b' ' | b'%' | b'?' | b'#' | 0..=0x1f | 0x7f => out.push_str(&format!("%{byte:02X}")),
            _ => out.push(byte as char),
        }
    }
    out
}

/// Signature: `Uri.class::parse(_)`
#[telos_native_macros::primitive(Uri, "parse(_)", side = class)]
pub fn uri_parse(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let text = args
        .first()
        .and_then(|value| value.as_obj())
        .and_then(|id| vm.heap.as_string(id))
        .map(|string| string.value())
        .ok_or_else(|| crate::error::RuntimeError::Type {
            expected: "String",
            found: args.first().map_or("nothing", |value| value.type_name()),
        })?;
    Ok(crate::modules::reflection_cache::ReflectionCache::parse_uri_result(vm, &text)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_three_forms() {
        assert!(
            matches!(parse_uri("HTTPS://User@Example.ORG:8080/a/b?x=1#top"), Ok(ParsedUri::WithAuthority { ref scheme, ref authority, ref path, .. })
            if scheme == "https" && authority.host == "example.org" && authority.port == Some(8080) && authority.user_info.as_deref() == Some("User") && path == "/a/b")
        );
        assert!(
            matches!(parse_uri("file:///tmp/x"), Ok(ParsedUri::WithAuthority { ref authority, ref path, .. }) if authority.host.is_empty() && path == "/tmp/x")
        );
        assert!(matches!(parse_uri("urn:/a/b"), Ok(ParsedUri::Absolute { .. })));
        assert!(matches!(parse_uri("mod:universe:reflect.uri"), Ok(ParsedUri::Opaque { ref part, .. }) if part == "universe:reflect.uri"));
    }

    #[test]
    fn rejects_invalid_states() {
        for bad in [
            "nocolon",
            "1x:y",
            ":x",
            "mailto:",
            "http://h:99999/",
            "http://h:ab/",
            "a:b#c#d",
            "a:b c",
            "http://[::1/",
        ] {
            assert!(parse_uri(bad).is_err(), "{bad} should be rejected");
        }
    }
}
