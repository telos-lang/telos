use std::collections::BTreeMap;
use thiserror::Error;

/// Zero-based line and UTF-16 column position, matching `telos_test_support::MarkerPosition`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct MarkerPosition {
    pub byte_offset: usize,
    pub line: u32,
    pub utf16_character: u32,
}

/// Source text with `/*@name*/` markers stripped and their positions recorded.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkedFile {
    pub stripped_text: String,
    pub anchors: BTreeMap<String, MarkerPosition>,
}

/// Failure while parsing `/*@name*/` anchor markers.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum MarkerError {
    #[error("unterminated anchor marker near `{0}`")]
    Unterminated(String),
    #[error("anchor marker name must not be empty")]
    EmptyName,
    #[error("duplicate anchor marker `{0}`")]
    Duplicate(String),
}

/// Converts a byte offset in `text` into a 0-based `(line, utf16_character)` position.
pub fn offset_to_position(text: &str, byte_offset: usize) -> MarkerPosition {
    let clamped = byte_offset.min(text.len());
    let prefix = &text[..clamped];
    let line_start = prefix.rfind('\n').map_or(0, |idx| idx + 1);
    let line = prefix[..line_start].bytes().filter(|byte| *byte == b'\n').count() as u32;
    let utf16_character = prefix[line_start..].encode_utf16().count() as u32;
    MarkerPosition {
        byte_offset: clamped,
        line,
        utf16_character,
    }
}

/// Strips `/*@name*/` markers from `input` and records each anchor's post-strip position.
pub fn parse_marked_source(input: &str) -> Result<MarkedFile, MarkerError> {
    let mut output = String::with_capacity(input.len());
    let mut anchors = BTreeMap::new();
    let mut rest = input;

    loop {
        let Some(start) = rest.find("/*@") else {
            output.push_str(rest);
            break;
        };

        output.push_str(&rest[..start]);
        let tail = &rest[start + 3..];
        let Some(end) = tail.find("*/") else {
            let preview: String = tail.chars().take(24).collect();
            return Err(MarkerError::Unterminated(preview));
        };
        let name = &tail[..end];
        if name.is_empty() {
            return Err(MarkerError::EmptyName);
        }
        let position = offset_to_position(&output, output.len());
        if anchors.insert(name.to_string(), position).is_some() {
            return Err(MarkerError::Duplicate(name.to_string()));
        }
        rest = &tail[end + 2..];
    }

    Ok(MarkedFile {
        stripped_text: output,
        anchors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conforms_to_telos_test_support_marked_source() {
        let samples = [
            "α./*@completion*/beta()\n",
            "/*@start*/const x: String = /*@val*/1\n/*@end*/",
            "line0\n  /*@a*/foo /*@b*/bar\n",
        ];
        for sample in samples {
            let ours = parse_marked_source(sample).expect("parse ours");
            let reference = telos_test_support::MarkedSource::parse(sample);
            assert_eq!(ours.stripped_text, reference.text);
            let ref_markers: BTreeMap<String, (usize, u32, u32)> = reference
                .markers()
                .map(|(k, p)| (k.to_string(), (p.byte_offset, p.line, p.utf16_character)))
                .collect();
            let our_markers: BTreeMap<String, (usize, u32, u32)> = ours
                .anchors
                .iter()
                .map(|(k, p)| (k.clone(), (p.byte_offset, p.line, p.utf16_character)))
                .collect();
            assert_eq!(our_markers, ref_markers);
        }
    }

    #[test]
    fn rejects_duplicate_empty_and_unterminated_markers() {
        assert_eq!(parse_marked_source("/*@a*/x/*@a*/y"), Err(MarkerError::Duplicate("a".into())));
        assert_eq!(parse_marked_source("/*@*/x"), Err(MarkerError::EmptyName));
        assert!(matches!(parse_marked_source("/*@open"), Err(MarkerError::Unterminated(_))));
    }
}
