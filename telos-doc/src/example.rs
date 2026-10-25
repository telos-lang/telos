//! Code example syntax inside documentation.

use phalcom_common::range::SourceRange;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum DocExampleMode {
    Run,
    NoRun,
    CompileFail,
    Ignore,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocExampleSyntax {
    pub language: Box<str>,
    pub mode: Option<DocExampleMode>,
    pub source: Box<str>,
    pub range: SourceRange,
}
