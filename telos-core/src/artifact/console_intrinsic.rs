//! Deterministic portable serialization for [`ExecutableIntrinsicSpec`] pools.
//!
//! Uses a versioned binary envelope (`TCIN\x01`) so `chunk.executable_semantics.console_intrinsics`
//! can round-trip deterministically across `.telosc` artifacts.

use crate::vm::console_intrinsic::{
    ArgFormatDispatch, DebugSiteMetadata, ExecutableColorMode, ExecutableIntrinsicSpec, ExecutablePrettyConfig, FormatAlign, FormatSign, FormatSpec,
    FormatType, IoStreamTarget,
};
use std::io;

const MAGIC: &[u8; 5] = b"TCIN\x01";

/// Encodes a slice of [`ExecutableIntrinsicSpec`] into a deterministic byte buffer.
pub fn encode_console_intrinsics(specs: &[ExecutableIntrinsicSpec]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    write_u32(&mut out, specs.len() as u32);
    for spec in specs {
        write_spec(&mut out, spec);
    }
    out
}

/// Decodes [`ExecutableIntrinsicSpec`] entries from bytes produced by [`encode_console_intrinsics`].
pub fn decode_console_intrinsics(bytes: &[u8]) -> Result<Vec<ExecutableIntrinsicSpec>, String> {
    if bytes.len() < MAGIC.len() || &bytes[..MAGIC.len()] != MAGIC {
        return Err("invalid ConsoleIntrinsics magic or version".to_string());
    }
    let mut r = Reader::new(&bytes[MAGIC.len()..]);
    let count = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(read_spec(&mut r)?);
    }
    if !r.is_eof() {
        return Err(format!("trailing bytes in ConsoleIntrinsics: {} remaining", r.remaining()));
    }
    Ok(out)
}

fn write_spec(out: &mut Vec<u8>, spec: &ExecutableIntrinsicSpec) {
    match spec {
        ExecutableIntrinsicSpec::Print {
            stream,
            separator,
            terminator,
            force_flush,
            discard_result,
            arg_plans,
        } => {
            out.push(0);
            write_stream(out, *stream);
            write_opt_str(out, separator.as_deref());
            write_opt_str(out, terminator.as_deref());
            write_opt_bool(out, *force_flush);
            out.push(u8::from(*discard_result));
            write_plans(out, arg_plans);
        }
        ExecutableIntrinsicSpec::PrintFused {
            stream,
            literals,
            holes,
            terminator,
            force_flush,
            discard_result,
        } => {
            out.push(1);
            write_stream(out, *stream);
            write_str_slice(out, literals);
            write_holes(out, holes);
            write_str(out, terminator);
            out.push(u8::from(*force_flush));
            out.push(u8::from(*discard_result));
        }
        ExecutableIntrinsicSpec::FormatInterpolated { literals, holes } => {
            out.push(2);
            write_str_slice(out, literals);
            write_holes(out, holes);
        }
        ExecutableIntrinsicSpec::WriteFused { literals, holes } => {
            out.push(5);
            write_str_slice(out, literals);
            write_holes(out, holes);
        }
        ExecutableIntrinsicSpec::Dbg { site, has_label, arg_plans } => {
            out.push(3);
            write_str(out, &site.file);
            write_u32(out, site.line);
            write_u32(out, site.column);
            write_str_slice(out, &site.expr_sources);
            out.push(u8::from(*has_label));
            write_plans(out, arg_plans);
        }
        ExecutableIntrinsicSpec::Pretty {
            stream,
            base_config,
            arg_plan,
            discard_result,
        } => {
            out.push(4);
            write_stream(out, *stream);
            write_pretty_config(out, base_config);
            write_plan(out, arg_plan);
            out.push(u8::from(*discard_result));
        }
    }
}

fn read_spec(r: &mut Reader<'_>) -> Result<ExecutableIntrinsicSpec, String> {
    match r.read_u8()? {
        0 => Ok(ExecutableIntrinsicSpec::Print {
            stream: read_stream(r)?,
            separator: r.read_opt_string()?.map(Into::into),
            terminator: r.read_opt_string()?.map(Into::into),
            force_flush: r.read_opt_bool()?,
            discard_result: r.read_bool()?,
            arg_plans: read_plans(r)?,
        }),
        1 => Ok(ExecutableIntrinsicSpec::PrintFused {
            stream: read_stream(r)?,
            literals: read_str_slice(r)?,
            holes: read_holes(r)?,
            terminator: r.read_string()?.into(),
            force_flush: r.read_bool()?,
            discard_result: r.read_bool()?,
        }),
        2 => Ok(ExecutableIntrinsicSpec::FormatInterpolated {
            literals: read_str_slice(r)?,
            holes: read_holes(r)?,
        }),
        5 => Ok(ExecutableIntrinsicSpec::WriteFused {
            literals: read_str_slice(r)?,
            holes: read_holes(r)?,
        }),
        3 => Ok(ExecutableIntrinsicSpec::Dbg {
            site: DebugSiteMetadata {
                file: r.read_string()?.into(),
                line: r.read_u32()?,
                column: r.read_u32()?,
                expr_sources: read_str_slice(r)?,
            },
            has_label: r.read_bool()?,
            arg_plans: read_plans(r)?,
        }),
        4 => Ok(ExecutableIntrinsicSpec::Pretty {
            stream: read_stream(r)?,
            base_config: read_pretty_config(r)?,
            arg_plan: read_plan(r)?,
            discard_result: r.read_bool()?,
        }),
        other => Err(format!("invalid ExecutableIntrinsicSpec tag {other}")),
    }
}

fn write_stream(out: &mut Vec<u8>, s: IoStreamTarget) {
    out.push(match s {
        IoStreamTarget::Stdout => 0,
        IoStreamTarget::Stderr => 1,
        IoStreamTarget::StackWriter => 2,
        IoStreamTarget::ReturnString => 3,
    });
}

fn read_stream(r: &mut Reader<'_>) -> Result<IoStreamTarget, String> {
    match r.read_u8()? {
        0 => Ok(IoStreamTarget::Stdout),
        1 => Ok(IoStreamTarget::Stderr),
        2 => Ok(IoStreamTarget::StackWriter),
        3 => Ok(IoStreamTarget::ReturnString),
        other => Err(format!("invalid IoStreamTarget tag {other}")),
    }
}

fn write_plan(out: &mut Vec<u8>, plan: &ArgFormatDispatch) {
    out.push(match plan {
        ArgFormatDispatch::FastString => 0,
        ArgFormatDispatch::FastSubstring => 1,
        ArgFormatDispatch::FastInt => 2,
        ArgFormatDispatch::FastFloat => 3,
        ArgFormatDispatch::FastBool => 4,
        ArgFormatDispatch::FastChar => 5,
        ArgFormatDispatch::StructuralDebug => 6,
        ArgFormatDispatch::DynamicDisplayFallback => 7,
        ArgFormatDispatch::DynamicDebugFallback => 8,
    });
}

fn read_plan(r: &mut Reader<'_>) -> Result<ArgFormatDispatch, String> {
    match r.read_u8()? {
        0 => Ok(ArgFormatDispatch::FastString),
        1 => Ok(ArgFormatDispatch::FastSubstring),
        2 => Ok(ArgFormatDispatch::FastInt),
        3 => Ok(ArgFormatDispatch::FastFloat),
        4 => Ok(ArgFormatDispatch::FastBool),
        5 => Ok(ArgFormatDispatch::FastChar),
        6 => Ok(ArgFormatDispatch::StructuralDebug),
        7 => Ok(ArgFormatDispatch::DynamicDisplayFallback),
        8 => Ok(ArgFormatDispatch::DynamicDebugFallback),
        other => Err(format!("invalid ArgFormatDispatch tag {other}")),
    }
}

fn write_plans(out: &mut Vec<u8>, plans: &[ArgFormatDispatch]) {
    write_u32(out, plans.len() as u32);
    for p in plans {
        write_plan(out, p);
    }
}

fn read_plans(r: &mut Reader<'_>) -> Result<Box<[ArgFormatDispatch]>, String> {
    let n = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(read_plan(r)?);
    }
    Ok(out.into_boxed_slice())
}

fn write_holes(out: &mut Vec<u8>, holes: &[(ArgFormatDispatch, FormatSpec)]) {
    write_u32(out, holes.len() as u32);
    for (p, spec) in holes {
        write_plan(out, p);
        write_format_spec(out, spec);
    }
}

fn read_holes(r: &mut Reader<'_>) -> Result<Box<[(ArgFormatDispatch, FormatSpec)]>, String> {
    let n = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push((read_plan(r)?, read_format_spec(r)?));
    }
    Ok(out.into_boxed_slice())
}

fn write_format_spec(out: &mut Vec<u8>, spec: &FormatSpec) {
    match spec.fill {
        None => out.push(0),
        Some(c) => {
            out.push(1);
            write_u32(out, c as u32);
        }
    }
    out.push(match spec.align {
        None => 0,
        Some(FormatAlign::Left) => 1,
        Some(FormatAlign::Center) => 2,
        Some(FormatAlign::Right) => 3,
    });
    out.push(match spec.sign {
        None => 0,
        Some(FormatSign::Plus) => 1,
        Some(FormatSign::Minus) => 2,
    });
    out.push(u8::from(spec.alternate));
    out.push(u8::from(spec.zero_pad));
    write_opt_u32(out, spec.width);
    write_opt_u32(out, spec.precision);
    out.push(match spec.fmt_type {
        FormatType::Default => 0,
        FormatType::Debug => 1,
        FormatType::LowerHex => 2,
        FormatType::UpperHex => 3,
        FormatType::Binary => 4,
        FormatType::Octal => 5,
        FormatType::LowerExp => 6,
        FormatType::UpperExp => 7,
    });
}

fn read_format_spec(r: &mut Reader<'_>) -> Result<FormatSpec, String> {
    let fill = match r.read_u8()? {
        0 => None,
        1 => {
            let cp = r.read_u32()?;
            Some(char::from_u32(cp).ok_or_else(|| format!("invalid FormatSpec fill scalar {cp:#x}"))?)
        }
        other => return Err(format!("invalid FormatSpec fill tag {other}")),
    };
    let align = match r.read_u8()? {
        0 => None,
        1 => Some(FormatAlign::Left),
        2 => Some(FormatAlign::Center),
        3 => Some(FormatAlign::Right),
        other => return Err(format!("invalid FormatAlign tag {other}")),
    };
    let sign = match r.read_u8()? {
        0 => None,
        1 => Some(FormatSign::Plus),
        2 => Some(FormatSign::Minus),
        other => return Err(format!("invalid FormatSign tag {other}")),
    };
    let alternate = r.read_bool()?;
    let zero_pad = r.read_bool()?;
    let width = r.read_opt_u32()?;
    let precision = r.read_opt_u32()?;
    let fmt_type = match r.read_u8()? {
        0 => FormatType::Default,
        1 => FormatType::Debug,
        2 => FormatType::LowerHex,
        3 => FormatType::UpperHex,
        4 => FormatType::Binary,
        5 => FormatType::Octal,
        6 => FormatType::LowerExp,
        7 => FormatType::UpperExp,
        other => return Err(format!("invalid FormatType tag {other}")),
    };
    Ok(FormatSpec {
        fill,
        align,
        sign,
        alternate,
        zero_pad,
        width,
        precision,
        fmt_type,
    })
}

fn write_pretty_config(out: &mut Vec<u8>, c: &ExecutablePrettyConfig) {
    write_u32(out, c.indent);
    write_opt_u32(out, c.width);
    write_opt_u32(out, c.depth);
    out.push(u8::from(c.compact));
    out.push(u8::from(c.expand));
    out.push(u8::from(c.sort_keys));
    write_opt_u32(out, c.max_items);
    write_opt_u32(out, c.max_string_length);
    out.push(match c.color {
        ExecutableColorMode::Auto => 0,
        ExecutableColorMode::Always => 1,
        ExecutableColorMode::Never => 2,
    });
}

fn read_pretty_config(r: &mut Reader<'_>) -> Result<ExecutablePrettyConfig, String> {
    Ok(ExecutablePrettyConfig {
        indent: r.read_u32()?,
        width: r.read_opt_u32()?,
        depth: r.read_opt_u32()?,
        compact: r.read_bool()?,
        expand: r.read_bool()?,
        sort_keys: r.read_bool()?,
        max_items: r.read_opt_u32()?,
        max_string_length: r.read_opt_u32()?,
        color: match r.read_u8()? {
            0 => ExecutableColorMode::Auto,
            1 => ExecutableColorMode::Always,
            2 => ExecutableColorMode::Never,
            other => return Err(format!("invalid ExecutableColorMode tag {other}")),
        },
    })
}

fn write_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_opt_u32(out: &mut Vec<u8>, v: Option<u32>) {
    match v {
        None => out.push(0),
        Some(n) => {
            out.push(1);
            write_u32(out, n);
        }
    }
}

fn write_opt_bool(out: &mut Vec<u8>, v: Option<bool>) {
    match v {
        None => out.push(0),
        Some(b) => {
            out.push(1);
            out.push(u8::from(b));
        }
    }
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    write_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

fn write_opt_str(out: &mut Vec<u8>, s: Option<&str>) {
    match s {
        None => out.push(0),
        Some(text) => {
            out.push(1);
            write_str(out, text);
        }
    }
}

fn write_str_slice(out: &mut Vec<u8>, items: &[Box<str>]) {
    write_u32(out, items.len() as u32);
    for s in items {
        write_str(out, s);
    }
}

fn read_str_slice(r: &mut Reader<'_>) -> Result<Box<[Box<str>]>, String> {
    let n = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(r.read_string()?.into());
    }
    Ok(out.into_boxed_slice())
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos == self.bytes.len()
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    fn read_u8(&mut self) -> Result<u8, String> {
        let b = *self
            .bytes
            .get(self.pos)
            .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof).to_string())?;
        self.pos += 1;
        Ok(b)
    }

    fn read_bool(&mut self) -> Result<bool, String> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(format!("invalid bool tag {other}")),
        }
    }

    fn read_opt_bool(&mut self) -> Result<Option<bool>, String> {
        match self.read_u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.read_bool()?)),
            other => Err(format!("invalid optional bool tag {other}")),
        }
    }

    fn read_u32(&mut self) -> Result<u32, String> {
        let end = self.pos.checked_add(4).ok_or_else(|| "length overflow".to_string())?;
        let slice = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof).to_string())?;
        self.pos = end;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    fn read_opt_u32(&mut self) -> Result<Option<u32>, String> {
        match self.read_u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.read_u32()?)),
            other => Err(format!("invalid optional u32 tag {other}")),
        }
    }

    fn read_string(&mut self) -> Result<String, String> {
        let len = self.read_u32()? as usize;
        let end = self.pos.checked_add(len).ok_or_else(|| "string overflow".to_string())?;
        let slice = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof).to_string())?;
        self.pos = end;
        std::str::from_utf8(slice).map(str::to_string).map_err(|e| e.to_string())
    }

    fn read_opt_string(&mut self) -> Result<Option<String>, String> {
        match self.read_u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.read_string()?)),
            other => Err(format!("invalid optional string tag {other}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_console_intrinsic_spec_variant() {
        let specs = vec![
            ExecutableIntrinsicSpec::Print {
                stream: IoStreamTarget::Stdout,
                separator: Some(", ".into()),
                terminator: Some("\n".into()),
                force_flush: Some(true),
                discard_result: false,
                arg_plans: Box::new([ArgFormatDispatch::FastInt, ArgFormatDispatch::FastString]),
            },
            ExecutableIntrinsicSpec::PrintFused {
                stream: IoStreamTarget::Stderr,
                literals: Box::new(["a=".into(), " b=".into(), "".into()]),
                holes: Box::new([
                    (ArgFormatDispatch::FastFloat, FormatSpec::parse(".2").unwrap()),
                    (ArgFormatDispatch::FastBool, FormatSpec::default()),
                ]),
                terminator: "\n".into(),
                force_flush: true,
                discard_result: true,
            },
            ExecutableIntrinsicSpec::FormatInterpolated {
                literals: Box::new(["hi ".into(), "!".into()]),
                holes: Box::new([(ArgFormatDispatch::DynamicDisplayFallback, FormatSpec::parse("^6").unwrap())]),
            },
            ExecutableIntrinsicSpec::WriteFused {
                literals: Box::new(["id=".into(), "".into()]),
                holes: Box::new([(ArgFormatDispatch::FastInt, FormatSpec::parse("#06x").unwrap())]),
            },
            ExecutableIntrinsicSpec::Dbg {
                site: DebugSiteMetadata {
                    file: "main.telos".into(),
                    line: 12,
                    column: 5,
                    expr_sources: Box::new(["x + y".into()]),
                },
                has_label: true,
                arg_plans: Box::new([ArgFormatDispatch::DynamicDebugFallback]),
            },
            ExecutableIntrinsicSpec::Pretty {
                stream: IoStreamTarget::ReturnString,
                base_config: ExecutablePrettyConfig {
                    indent: 4,
                    width: Some(100),
                    depth: Some(3),
                    compact: true,
                    expand: false,
                    sort_keys: true,
                    max_items: Some(25),
                    max_string_length: Some(80),
                    color: ExecutableColorMode::Never,
                },
                arg_plan: ArgFormatDispatch::StructuralDebug,
                discard_result: false,
            },
        ];

        let bytes = encode_console_intrinsics(&specs);
        let decoded = decode_console_intrinsics(&bytes).expect("decode ok");
        assert_eq!(decoded, specs);
    }

    #[test]
    fn rejects_invalid_console_intrinsic_bytes() {
        assert!(decode_console_intrinsics(b"NOPE").is_err());
        let mut bytes = encode_console_intrinsics(&[]);
        bytes.push(0x01);
        assert!(decode_console_intrinsics(&bytes).is_err());
    }
}
