//! `telos-lsp` binary entry point: thin stdio wiring for the language
//! server.
//!
//! Constructs a [`telos_lsp::Backend`] and serves it over stdin/stdout via
//! `tower-lsp`'s JSON-RPC transport — the standard way editors (VS Code via
//! `vscode-languageclient`, etc.) launch an LSP server as a child process.
//! All server logic lives in the `telos_lsp` library crate; this binary
//! contains no logic of its own beyond transport wiring.

use telos_lsp::Backend;
use tower_lsp::{LspService, Server};

/// Wires stdin/stdout to a fresh [`Backend`] and serves it until the client
/// disconnects.
#[tokio::main]
async fn main() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::build(Backend::new)
        .custom_method("telos/sourceText", Backend::source_text)
        .custom_method("telos/exactSourcePublished", Backend::exact_source_published)
        .custom_method("telos/hoverRange", Backend::hover_range)
        .custom_method("telos/serverStats", Backend::server_stats)
        .finish();
    Server::new(stdin, stdout, socket).serve(service).await;
}
