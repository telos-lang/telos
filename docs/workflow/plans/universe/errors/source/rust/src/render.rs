//! Shared projection and layout for explicit reporting and uncaught errors.
//! A frozen host snapshot cannot call a guest getter. Live projection may
//! raise an ordinary guest failure or report termination through a separate arm.
use crate::{
    MAX_BYTES, MAX_DISPLACED, MAX_FRAMES, MAX_LEVELS, MAX_NODES,
    control::{Frame, FrameKind, Origin, Raised, Stop},
    recipe::valid_code,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    sync::Arc,
};

/// VM-issued graph identity. Never a value hash or a guest equality key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(pub u64);
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code {
    pub package: u64,
    pub value: Arc<str>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Human,
    Inline,
    Verbose,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Auto,
    Never,
    Always,
}
#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub style: Style,
    pub color: Color,
    pub source: bool,
    pub debug: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            style: Style::Human,
            color: Color::Auto,
            source: false,
            debug: false,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    String,
    Stderr { terminal: bool },
    Machine,
}

/// An authorized, local projection. A missing summary is a forwarding node
/// or a help-only Report. The underlying identity is still searchable.
#[derive(Debug, Clone, Default)]
pub struct Node {
    pub summary: Option<Arc<str>>,
    pub cause: Option<Id>,
    pub code: Option<Code>,
    pub report_hint: Option<Arc<str>>,
    pub help: Option<Arc<str>>,
    pub authorized_debug: Option<Arc<str>>,
    pub authorized_source: Option<Arc<str>>,
}
impl Node {
    pub fn leaf(text: impl Into<Arc<str>>) -> Self {
        Self {
            summary: Some(text.into()),
            ..Self::default()
        }
    }
    pub fn forward(cause: Id) -> Self {
        Self {
            cause: Some(cause),
            ..Self::default()
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Fault {
    GuestFormatter,
    Host(Stop),
}
pub type Frozen = BTreeMap<Id, Node>;
pub enum Input<'a> {
    Frozen(&'a Frozen),
    Live(&'a mut dyn FnMut(Id, Options) -> Result<Node, Fault>),
}
impl Input<'_> {
    fn project(&mut self, id: Id, options: Options) -> Result<Node, Stop> {
        match self {
            Self::Frozen(snapshot) => Ok(snapshot.get(&id).cloned().unwrap_or_else(|| Node::leaf("<opaque error>"))),
            Self::Live(get) => match get(id, options) {
                Ok(n) => Ok(n),
                Err(Fault::GuestFormatter) => Ok(Node::leaf("<error formatting failed>")),
                Err(Fault::Host(stop)) => Err(stop),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Complete,
    Cycle,
    Truncated,
}
#[derive(Debug, Clone)]
pub struct Hint {
    pub owner: Id,
    pub text: Arc<str>,
}
#[derive(Debug)]
pub struct Branch {
    pub summaries: Vec<Arc<str>>,
    pub code: Option<Code>,
    pub hints: Vec<Hint>,
    pub location: Option<Origin>,
    pub frames: Vec<Frame>,
    pub trace_cut: bool,
    pub unavailable: Option<Arc<str>>,
    pub end: End,
    source: Option<Arc<str>>,
    debug: Option<Arc<str>>,
}
/// The host JSON owner consumes these fields before terminal styling.
/// 'kind' comes from the approved host classifier, independent of display.
#[derive(Debug)]
pub struct Diagnostic {
    pub primary: Branch,
    pub displaced: Vec<Branch>,
    pub displaced_cut: bool,
}
struct Walk<'a> {
    input: Input<'a>,
    cache: BTreeMap<Id, Node>,
    options: Options,
    nodes: usize,
    frames: usize,
}

fn add_hint(hints: &mut Vec<Hint>, owner: Id, text: Option<Arc<str>>) {
    if let Some(text) = text
        && !text.trim().is_empty()
        && !hints.iter().any(|h| h.text == text)
    {
        hints.push(Hint { owner, text });
    }
}

impl Walk<'_> {
    fn branch(&mut self, root: Id, raised: Option<&Raised<Id>>) -> Result<Branch, Stop> {
        let mut current = Some(root);
        let mut seen = BTreeSet::new();
        let mut branch = Branch {
            summaries: Vec::new(),
            code: None,
            hints: Vec::new(),
            location: None,
            frames: vec![],
            trace_cut: false,
            unavailable: None,
            end: End::Complete,
            source: None,
            debug: None,
        };
        let mut report_hints = Vec::new();
        let mut ordinary = Vec::new();
        let mut suggestion = raised.and_then(Raised::help).map(Arc::from);
        let mut at_occurrence = false;
        while let Some(id) = current {
            if !seen.insert(id) {
                branch.end = End::Cycle;
                break;
            }
            if self.nodes == MAX_NODES || branch.summaries.len() == MAX_LEVELS {
                branch.end = End::Truncated;
                break;
            }
            self.nodes += 1;
            if let std::collections::btree_map::Entry::Vacant(slot) = self.cache.entry(id) {
                slot.insert(self.input.project(id, self.options)?);
            }
            let node = &self.cache[&id];
            at_occurrence |= raised.is_some_and(|r| r.payload().handle == id);
            add_hint(&mut report_hints, id, node.report_hint.clone());
            if let Some(summary) = &node.summary {
                if branch.summaries.is_empty() {
                    if self.options.source {
                        branch.source = node.authorized_source.clone();
                    }
                    if self.options.debug {
                        branch.debug = node.authorized_debug.clone();
                    }
                }
                branch.summaries.push(summary.clone());
                if branch.code.is_none() {
                    branch.code = node.code.clone().filter(|c| valid_code(&c.value));
                }
                add_hint(&mut ordinary, id, node.help.clone());
                if at_occurrence {
                    add_hint(&mut ordinary, id, suggestion.take());
                }
            }
            current = node.cause;
        }
        if branch.summaries.is_empty() {
            branch.summaries.push(Arc::from("<opaque error>"));
        }
        branch.hints = report_hints;
        for hint in ordinary {
            add_hint(&mut branch.hints, hint.owner, Some(hint.text));
        }
        if let Some(r) = raised {
            branch.location = Some(r.primary_location().clone());
            let take = r.frames().len().min(MAX_FRAMES - self.frames);
            self.frames += take;
            branch.frames.extend_from_slice(&r.frames()[..take]);
            branch.trace_cut = r.trace_cut() || take < r.frames().len();
            branch.unavailable = r.unavailable().map(Arc::from);
        }
        Ok(branch)
    }
}

/// A report can carry an occurrence whose payload is deeper than its root.
/// Displacement and causation have independent visited sets and hint order.
pub fn collect(input: Input<'_>, root: Id, raised: Option<&Raised<Id>>, options: Options) -> Result<Diagnostic, Stop> {
    let mut walk = Walk {
        input,
        options,
        cache: BTreeMap::new(),
        nodes: 0,
        frames: 0,
    };
    let primary = walk.branch(root, raised)?;
    let mut cursor = raised;
    let mut displaced = Vec::new();
    let mut displaced_cut = false;
    while let Some(r) = cursor {
        displaced_cut |= r.displaced_cut();
        cursor = r.displaced();
        if let Some(prior) = cursor {
            if displaced.len() == MAX_DISPLACED || walk.nodes == MAX_NODES {
                displaced_cut = true;
                break;
            }
            displaced.push(walk.branch(prior.payload().handle, Some(prior))?);
        }
    }
    Ok(Diagnostic {
        primary,
        displaced,
        displaced_cut,
    })
}

/// Only layout emits ANSI or literal newlines. Write complete escaped
/// scalars and reserve enough room for the truncation marker.
#[derive(Default)]
struct Buffer {
    text: String,
    full: bool,
}
impl Buffer {
    fn raw(&mut self, s: &str) {
        if self.full {
            return;
        }
        if self.text.len() + s.len() > MAX_BYTES - "…".len() {
            self.full = true;
            self.text.push('…');
        } else {
            self.text.push_str(s);
        }
    }
    fn user(&mut self, s: &str) {
        for c in s.chars() {
            if self.full {
                break;
            }
            match c {
                '\n' => self.raw("\\n"),
                '\r' => self.raw("\\r"),
                '\t' => self.raw("\\t"),
                c if c.is_control() || matches!(c,'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}') => self.raw(&format!("\\u{{{:x}}}", c as u32)),
                c => self.raw(c.encode_utf8(&mut [0; 4])),
            }
        }
    }
    fn location(&mut self, at: &Origin) {
        match at {
            Origin::Unavailable => self.raw("<unavailable>"),
            Origin::Native(name) => {
                self.raw("native ");
                self.user(name);
            }
            Origin::Source {
                module,
                file,
                start,
                line,
                column,
                ..
            } => {
                self.user(file.as_deref().unwrap_or(module));
                if let Some(line) = line {
                    self.raw(&format!(":{line}"));
                    if let Some(column) = column {
                        self.raw(&format!(":{column}"));
                    }
                } else {
                    self.raw(&format!("+{start}"));
                }
            }
        }
    }
    fn branch(&mut self, branch: &Branch, style: Style) {
        let inline = style == Style::Inline;
        let sep = if inline { ": " } else { "\n  caused by: " };
        for (n, s) in branch.summaries.iter().enumerate() {
            if n != 0 {
                self.raw(sep);
            }
            self.user(s);
        }
        match branch.end {
            End::Complete => (),
            End::Cycle => {
                self.raw(sep);
                self.raw("<cycle>");
            }
            End::Truncated => {
                self.raw(sep);
                self.raw("<truncated>");
            }
        }
        if inline {
            return;
        }
        if let Some(at) = &branch.location
            && !matches!(at, Origin::Unavailable)
        {
            self.raw("\n  at ");
            self.location(at);
        }
        if let Some(source) = &branch.source {
            self.raw("\n  source: ");
            self.user(source);
        }
        if let Some(debug) = &branch.debug {
            self.raw("\n  debug: ");
            self.user(debug);
        }
        if style == Style::Verbose {
            for frame in &branch.frames {
                self.raw("\n    ");
                match &frame.kind {
                    FrameKind::Call(name) => self.user(name),
                    FrameKind::Fiber => self.raw("fiber boundary"),
                    FrameKind::Await => self.raw("await boundary"),
                }
                self.raw(" at ");
                self.location(&frame.at);
            }
            if branch.trace_cut {
                self.raw("\n    <frames truncated>");
            }
            if let Some(reason) = &branch.unavailable {
                self.raw("\n    trace unavailable: ");
                self.user(reason);
            }
        }
    }
}
impl Diagnostic {
    pub fn format(&self, options: Options, to: Destination) -> String {
        let inline = options.style == Style::Inline;
        let color = !inline
            && to != Destination::Machine
            && match options.color {
                Color::Always => true,
                Color::Never => false,
                Color::Auto => matches!(to, Destination::Stderr { terminal: true }),
            };
        let mut out = Buffer::default();
        if !inline {
            out.raw(if color { "\x1b[1;31merror\x1b[0m" } else { "error" });
        }
        if let Some(code) = &self.primary.code {
            out.raw("[");
            out.user(&code.value);
            out.raw("]");
            if inline {
                out.raw(" ");
            }
        }
        if !inline {
            out.raw(": ");
        }
        out.branch(&self.primary, options.style);
        if !inline {
            for d in &self.displaced {
                out.raw("\n  displaced: ");
                if options.style == Style::Verbose {
                    out.branch(d, options.style);
                } else {
                    out.user(&d.summaries[0]);
                }
            }
            if self.displaced_cut {
                out.raw("\n  <displaced errors truncated>");
            }
            let limit = if options.style == Style::Verbose { self.primary.hints.len() } else { 1 };
            for hint in self.primary.hints.iter().take(limit) {
                out.raw("\n  help: ");
                out.user(&hint.text);
            }
        }
        out.text
    }

    /// The VM supplies the configured sink. Never fall back to process stderr
    /// after a write failure. Telos eprintError uses format and its own sink.
    pub fn emit(&self, output: &mut impl Write, options: Options, terminal: bool) -> io::Result<()> {
        let mut line = self.format(options, Destination::Stderr { terminal });
        line.push('\n');
        output.write_all(line.as_bytes())?;
        output.flush()
    }
}

pub fn render_diagnostic(input: Input<'_>, root: Id, occurrence: Option<&Raised<Id>>, options: Options, to: Destination) -> Result<String, Stop> {
    collect(input, root, occurrence, options).map(|report| report.format(options, to))
}
