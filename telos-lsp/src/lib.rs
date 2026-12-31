//! In-process Language Server Protocol server for Telos.
//!
//! Implements [ADR-0056](../../docs/adr/proposed/0056-telos-lsp-architecture.md):
//! an editor-intelligence server that embeds `telos-ast` directly (no
//! subprocess, no CLI shelling) over `tower-lsp`. Deliberately **VM-free** —
//! this crate depends on [`telos_ast`] and [`telos_common`] only, never
//! `telos-core`, so it starts instantly and cannot be destabilized by
//! runtime/heap churn (ADR-0056 §2).
//!
//! Grows capability-by-capability per
//! `docs/forge/units/U-LSP/plan.md`'s staged plan. This crate currently
//! implements **Stage 1**: live, multi-error diagnostics on
//! `textDocument/didOpen`/`didChange`/`didClose`, superseding the
//! subprocess path's single-error, save-only `telos check`.
//!
//! # Modules
//!
//! - [`line_index`] — the standing correctness hotspot: byte offset ↔
//!   `(line, UTF-16 character)` position mapping.
//! - [`diagnostics`] — [`telos_ast::error::SyntaxError`] → LSP
//!   `Diagnostic`.
//! - [`documents`] — the open-document store (text + cached parse + cached
//!   [`line_index::LineIndex`]).
//! - [`analysis_service`] — one persistent compiler-owned semantic session and
//!   its published snapshot.
//! - [`completion`] — receiver-aware [`textDocument/completion`] from the
//!   published compiler snapshot plus snippet rendering.
//! - [`hover`] — [`textDocument/hover`] (Stage 4): keyword blurbs, selector
//!   signature/kind/defining-class rendering, and the Phaldoc harvest.
//! - [`semantic_tokens`] — flat, lexer-driven [`textDocument/semanticTokens/
//!   full`] (Stage 5): token classification and LSP delta-encoding.
//! - [`backend`] — the [`tower_lsp::LanguageServer`] trait implementation,
//!   exported as [`Backend`].
//!
//! [`textDocument/completion`]: tower_lsp::LanguageServer::completion
//! [`textDocument/hover`]: tower_lsp::LanguageServer::hover
//! [`textDocument/semanticTokens/full`]: tower_lsp::LanguageServer::semantic_tokens_full

#![warn(missing_docs)]

pub mod analysis_log;
pub mod analysis_service;
pub mod analysis_status;
pub mod backend;
pub mod code_actions;
pub mod completion;
mod contextual;
pub mod diagnostics;
pub mod documents;
pub mod format;
pub mod hover;
pub mod import_completion;
pub mod inlay_hints;
pub mod line_index;
pub mod navigation;
pub mod parity;
pub mod perf;
pub mod presentation;
pub(crate) mod publication;
pub mod request_context;
pub mod selectors;
pub mod semantic_tokens;
pub mod signature_help;
pub(crate) mod source_transport;
pub mod workspace_scan;

pub use analysis_log::{AnalysisLogEvent, AnalysisLogLevel, AnalysisLogNotification};
pub use analysis_status::{AnalysisPhase, AnalysisStatus, AnalysisStatusNotification, AnalysisStep};
pub use backend::Backend;
pub use publication::SemanticPublicationHandle;
