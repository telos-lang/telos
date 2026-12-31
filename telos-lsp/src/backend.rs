//! The `tower_lsp::LanguageServer` implementation.
//!
//! Stage 1 (ADR-0056 §3, §6): `initialize`/`initialized`/`shutdown` for the
//! server lifecycle, and `did_open`/`did_change`/`did_close` to maintain the
//! [`DocumentStore`] and publish live, multi-error diagnostics.
//!
//! Stage 2 (ADR-0056 §4, `docs/forge/units/U-LSP/plan.md` "Stage 2"): a
//! compiler-owned source indexes for exact definition, reference, and symbol
//! requests, with syntax-only behavior for stale or unmapped buffers.
//!
//! Stage 3 (ADR-0056 §4, `docs/forge/units/U-LSP/plan.md` "Stage 3"):
//! receiver-aware `textDocument/completion`, resolving the receiver through
//! live semantic facts and offering its source/native semantic surface.
//!
//! Stage 4 (ADR-0056 §4, `docs/forge/units/U-LSP/plan.md` "Stage 4"):
//! `textDocument/hover`, composing whichever of [`crate::hover`]'s three
//! independent sources resolve at the cursor — a keyword blurb, or a
//! selector's signature/kind/defining-class plus its harvested Phaldoc
//! summary/tags.
//!
//! Stage 5 (ADR-0056, `docs/forge/units/U-LSP/plan.md` "Stage 5"):
//! `textDocument/semanticTokens/full`, a flat lexer-driven token-coloring
//! pass ([`crate::semantic_tokens`]).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, RwLock};

use crate::analysis_service::{AnalysisEvent, AnalysisService, CachedSource, DiskRefresh, SourceCache, WorkspaceScanRequest, builtin_module_from_uri};
use crate::analysis_status::AnalysisStatusNotification;

use serde::Deserialize;
use serde_json::Value as JsonValue;
use telos_common::source_layout::{PACKAGE_ROOT_FILE, SOURCE_SUFFIX};
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::{
    CompletionList, CompletionOptions, CompletionParams, CompletionResponse, DidChangeConfigurationParams, DidChangeTextDocumentParams,
    DidChangeWatchedFilesParams, DidChangeWorkspaceFoldersParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams, FileChangeType, GotoDefinitionParams,
    GotoDefinitionResponse, Hover, HoverContents, HoverParams, HoverProviderCapability, InitializeParams, InitializeResult, InitializedParams, InlayHint,
    InlayHintOptions, InlayHintParams, InlayHintServerCapabilities, Location, MarkupContent, MarkupKind, MessageType, OneOf, Position, PositionEncodingKind,
    PrepareRenameResponse, ReferenceParams, Registration, RenameParams, SemanticTokensDelta, SemanticTokensDeltaParams, SemanticTokensFullDeltaResult,
    SemanticTokensFullOptions, SemanticTokensOptions, SemanticTokensParams, SemanticTokensResult, SemanticTokensServerCapabilities, ServerCapabilities,
    SignatureHelp, SignatureHelpOptions, SignatureHelpParams, SymbolInformation, SymbolKind, TextDocumentPositionParams, TextDocumentSyncCapability,
    TextDocumentSyncKind, TextEdit, Url, WorkspaceEdit, WorkspaceFoldersServerCapabilities, WorkspaceServerCapabilities, WorkspaceSymbolParams,
};
use tower_lsp::{Client, LanguageServer};

use crate::completion;
use crate::diagnostics::{SemanticDiagnosticSource, semantic_diagnostics_to_lsp_diagnostics_with_snapshot, syntax_errors_to_diagnostics};
use crate::documents::DocumentStore;
use crate::hover::{self, SelectorSite};
use crate::inlay_hints::HintPolicy;
use crate::line_index::LineIndex;
use crate::parity::CanonicalParityHarness;
use crate::perf::{PerfCountersHandle, PerfSpan};
use crate::request_context::{RequestContext, SourceMatch};
use crate::semantic_tokens;
use crate::signature_help;
use telos_semantic::FormalPresentation;

use crate::workspace_scan::AnalysisMode;

type CompilerCallableHover = (
    String,
    SelectorSite,
    Option<std::sync::Arc<telos_semantic::documentation::DocumentationRecord>>,
    FormalPresentation,
    Option<telos_semantic::advisory::AdvisoryFact>,
    Option<telos_semantic::NativeCallablePresentation>,
);

type CompilerFieldHover = (
    String,
    SelectorSite,
    Option<std::sync::Arc<telos_semantic::documentation::DocumentationRecord>>,
    Option<telos_semantic::advisory::AdvisoryFact>,
);

type LineIndexCache = Arc<Mutex<HashMap<telos_modules::ModuleId, (Arc<str>, Arc<LineIndex>)>>>;

struct DiagnosticPublication {
    diagnostics: Vec<tower_lsp::lsp_types::Diagnostic>,
    version: Option<i32>,
}

fn combined_diagnostics_for(
    documents: &DocumentStore,
    compiler_snapshot: Option<&telos_semantic::SemanticSnapshot>,
    uri: &Url,
) -> Option<DiagnosticPublication> {
    let document = documents.snapshot(uri)?;
    let mut diagnostics = syntax_errors_to_diagnostics(&document.parse.errors, &document.line_index);
    let syntax_only = |diagnostics| DiagnosticPublication {
        diagnostics,
        version: document.version,
    };
    let Some(compiler_snapshot) = compiler_snapshot else {
        return Some(syntax_only(diagnostics));
    };
    let Some(module) = compiler_module_for_uri(compiler_snapshot, uri) else {
        return Some(syntax_only(diagnostics));
    };
    let Some(static_source) = compiler_snapshot.sources.get(module) else {
        return Some(syntax_only(diagnostics));
    };
    if static_source.text.as_ref() != document.text.as_ref() {
        return Some(syntax_only(diagnostics));
    }
    if let Some(semantic_diagnostics) = compiler_snapshot.diagnostics.get(module) {
        let mut diagnostic_sources = BTreeMap::new();
        let mut related_modules = BTreeSet::new();
        for diagnostic in semantic_diagnostics.iter() {
            related_modules.extend(diagnostic.labels.iter().map(|label| label.span.module.clone()));
        }
        related_modules.remove(module);
        for related_module in related_modules {
            let Some(source_uri) = compiler_uri_for_module(compiler_snapshot, &related_module) else {
                continue;
            };
            let source = compiler_snapshot
                .sources
                .get(&related_module)
                .map(|published| published.text.as_ref())
                .or_else(|| compiler_snapshot.presentation_source(&related_module));
            let Some(source) = source else {
                continue;
            };
            diagnostic_sources.insert(
                related_module,
                SemanticDiagnosticSource {
                    uri: source_uri,
                    line_index: LineIndex::new(source),
                },
            );
        }
        diagnostic_sources.insert(
            module.clone(),
            SemanticDiagnosticSource {
                uri: uri.clone(),
                line_index: (*document.line_index).clone(),
            },
        );
        diagnostics.extend(semantic_diagnostics_to_lsp_diagnostics_with_snapshot(
            semantic_diagnostics,
            compiler_snapshot,
            &document.line_index,
            uri,
            &diagnostic_sources,
        ));
    }
    let doc_diags = compiler_snapshot.documentation.diagnostics_for_module(module);
    if !doc_diags.is_empty() {
        diagnostics.extend(crate::diagnostics::doc_diagnostics_to_lsp_diagnostics(doc_diags, &document.line_index));
    }
    Some(DiagnosticPublication {
        diagnostics,
        version: document.version,
    })
}

fn compiler_module_for_uri<'a>(compiler: &'a telos_semantic::SemanticSnapshot, uri: &Url) -> Option<&'a telos_modules::ModuleId> {
    if let Ok(path) = uri.to_file_path() {
        if let Some(module) = compiler.module_for_display_path(&path) {
            return Some(module);
        }
        if let Some(source) = crate::source_transport::source_id_for_uri(uri) {
            return compiler.module_for_source(&source);
        }
        return None;
    }
    let module = crate::analysis_service::builtin_module_from_uri(uri)?;
    compiler
        .sources
        .keys()
        .find(|candidate| **candidate == module)
        .or_else(|| compiler.presentation_sources.keys().find(|candidate| **candidate == module))
}

fn compiler_uri_for_module(compiler: &telos_semantic::SemanticSnapshot, module: &telos_modules::ModuleId) -> Option<Url> {
    if let Some(raw) = telos_modules::universe_module_uri(module) {
        return Url::parse(&raw).ok();
    }
    let source = compiler.sources.get(module)?.source.as_ref()?;
    Url::from_file_path(&source.display_path)
        .ok()
        .or_else(|| Url::parse(source.source_id.0.as_ref()).ok())
        .or_else(|| telos_modules::universe_module_uri(module).and_then(|raw| Url::parse(&raw).ok()))
}

/// Parameters for the custom `telos/hoverRange` request.
#[derive(Clone, Debug, Deserialize)]
pub struct HoverRangeParams {
    /// Target document identifier.
    #[serde(rename = "textDocument")]
    pub text_document: tower_lsp::lsp_types::TextDocumentIdentifier,
    /// Selected range inside the document.
    pub range: tower_lsp::lsp_types::Range,
}

/// Parameters for the read-only virtual source provider request.
#[derive(Clone, Debug, Deserialize)]
pub struct SourceTextParams {
    /// Virtual or physical source URI requested by the editor.
    pub uri: Url,
}

/// Parameters for checking whether one exact editor source is present in the
/// request-visible canonical semantic publication.
#[derive(Clone, Debug, Deserialize)]
pub struct ExactSourcePublicationParams {
    /// Physical source URI whose canonical module publication is queried.
    pub uri: Url,
    /// Exact editor text that must be present in the canonical publication.
    pub text: String,
}

/// Runtime configuration that affects semantic source discovery and hint UI.
#[derive(Clone, Debug)]
pub struct ServerConfig {
    /// Analysis scope mode.
    pub analysis_mode: AnalysisMode,
    /// Glob-style workspace paths excluded from Telos source indexing.
    pub analysis_exclude: Vec<String>,
    /// Inlay-hint display policy.
    pub inlay_hints: HintPolicy,
    /// Whether obvious literal initializers should omit their hint.
    pub suppress_obvious: bool,
    /// Full Wave 3 inlay-hint configuration.
    pub inlay_hint_config: crate::inlay_hints::InlayHintConfig,
    /// Whether dot completion includes operator selectors by default.
    pub show_operators: bool,
    /// How callable completion items format parameter snippets.
    pub snippet_mode: completion::CallableSnippetMode,
    /// Module path substrings excluded from completion (`--` prefix opts back in).
    pub excluded_modules: Vec<String>,
    /// Client-advertised commands allowed on completion items and hover footers.
    pub client_commands: Vec<String>,
    /// Maximum Unicode scalar values shown for truncated type substitutions.
    pub max_substitution_len: usize,
    /// Maximum route arms shown inline in concise hover mode.
    pub max_route_arms: usize,
    /// Whether hover renders expanded route details.
    pub hover_verbose: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            analysis_mode: AnalysisMode::Local,
            analysis_exclude: Vec::new(),
            inlay_hints: HintPolicy::Stable,
            suppress_obvious: true,
            inlay_hint_config: crate::inlay_hints::InlayHintConfig::default(),
            show_operators: false,
            snippet_mode: completion::CallableSnippetMode::FillArguments,
            excluded_modules: Vec::new(),
            client_commands: Vec::new(),
            max_substitution_len: 32,
            max_route_arms: 6,
            hover_verbose: false,
        }
    }
}

impl ServerConfig {
    fn from_json(value: Option<&JsonValue>) -> Self {
        let mut config = Self::default();
        let Some(value) = value else { return config };
        let root = value.get("telos").unwrap_or(value);
        let lsp = root.get("lsp").unwrap_or(root);
        let analysis = root.get("analysis").unwrap_or(root);

        if let Some(mode) = value.get("telos.analysis.mode").and_then(JsonValue::as_str) {
            config.analysis_mode = mode.parse().unwrap_or(AnalysisMode::Local);
        } else if let Some(mode) = analysis.get("mode").and_then(JsonValue::as_str) {
            config.analysis_mode = mode.parse().unwrap_or(AnalysisMode::Local);
        }

        if let Some(exclude) = value.get("telos.analysis.exclude").and_then(JsonValue::as_array) {
            config.analysis_exclude = exclude.iter().filter_map(JsonValue::as_str).map(ToString::to_string).collect();
        } else if let Some(exclude) = analysis.get("exclude").and_then(JsonValue::as_array) {
            config.analysis_exclude = exclude.iter().filter_map(JsonValue::as_str).map(ToString::to_string).collect();
        }

        let hints = root.get("inlayHints").or_else(|| lsp.get("inlayHints"));
        if let Some(enabled) = hints.and_then(JsonValue::as_bool) {
            config.inlay_hints = if enabled { HintPolicy::Stable } else { HintPolicy::Off };
        } else if let Some(hints) = hints {
            if let Some(types) = hints.get("types").and_then(JsonValue::as_str) {
                config.inlay_hints = match types {
                    "off" => HintPolicy::Off,
                    "all" => HintPolicy::All,
                    _ => HintPolicy::Stable,
                };
            }
            if let Some(suppress) = hints.get("suppressObvious").and_then(JsonValue::as_bool) {
                config.suppress_obvious = suppress;
            }
        }
        if let Some(types) = value.get("telos.inlayHints.types").and_then(JsonValue::as_str) {
            config.inlay_hints = match types {
                "off" => HintPolicy::Off,
                "all" => HintPolicy::All,
                _ => HintPolicy::Stable,
            };
        }
        if let Some(suppress) = value.get("telos.inlayHints.suppressObvious").and_then(JsonValue::as_bool) {
            config.suppress_obvious = suppress;
        }
        config.inlay_hint_config.policy = config.inlay_hints;
        config.inlay_hint_config.suppress_obvious = config.suppress_obvious;
        if let Some(rt) = value
            .get("telos.inlayHints.returnTypes")
            .and_then(JsonValue::as_bool)
            .or_else(|| hints.and_then(|h| h.get("returnTypes")).and_then(JsonValue::as_bool))
        {
            config.inlay_hint_config.return_types = rt;
        }
        if let Some(pn) = value
            .get("telos.inlayHints.parameterNames")
            .and_then(JsonValue::as_str)
            .or_else(|| hints.and_then(|h| h.get("parameterNames")).and_then(JsonValue::as_str))
        {
            config.inlay_hint_config.parameter_names = match pn {
                "off" => crate::inlay_hints::ParameterNameHints::Off,
                "all" => crate::inlay_hints::ParameterNameHints::All,
                _ => crate::inlay_hints::ParameterNameHints::Literals,
            };
        }
        if let Some(ch) = value
            .get("telos.inlayHints.chainingHints")
            .and_then(JsonValue::as_bool)
            .or_else(|| hints.and_then(|h| h.get("chainingHints")).and_then(JsonValue::as_bool))
        {
            config.inlay_hint_config.chaining_hints = ch;
        }
        if let Some(ra) = value
            .get("telos.inlayHints.routeArm")
            .and_then(JsonValue::as_bool)
            .or_else(|| hints.and_then(|h| h.get("routeArm")).and_then(JsonValue::as_bool))
        {
            config.inlay_hint_config.route_arm = ra;
        }
        if let Some(ml) = value
            .get("telos.inlayHints.maxLength")
            .and_then(JsonValue::as_u64)
            .or_else(|| hints.and_then(|h| h.get("maxLength")).and_then(JsonValue::as_u64))
        {
            config.inlay_hint_config.max_length = (ml > 0).then_some(ml as usize);
        }
        if let Some(hn) = value
            .get("telos.inlayHints.hideNamedConstructor")
            .and_then(JsonValue::as_bool)
            .or_else(|| hints.and_then(|h| h.get("hideNamedConstructor")).and_then(JsonValue::as_bool))
        {
            config.inlay_hint_config.hide_named_constructor = hn;
        }
        if let Some(show_ops) = value.get("telos.completion.showOperators").and_then(JsonValue::as_bool) {
            config.show_operators = show_ops;
        } else if let Some(show_ops) = root
            .get("completion")
            .or_else(|| lsp.get("completion"))
            .and_then(|c| c.get("showOperators"))
            .and_then(JsonValue::as_bool)
        {
            config.show_operators = show_ops;
        }
        let completion_obj = root.get("completion").or_else(|| lsp.get("completion"));
        if let Some(mode) = value.get("telos.completion.callable.snippets").and_then(JsonValue::as_str).or_else(|| {
            completion_obj
                .and_then(|c| c.get("callable"))
                .and_then(|c| c.get("snippets"))
                .and_then(JsonValue::as_str)
        }) {
            config.snippet_mode = match mode {
                "add_parenthesis" => completion::CallableSnippetMode::AddParenthesis,
                "none" => completion::CallableSnippetMode::None,
                _ => completion::CallableSnippetMode::FillArguments,
            };
        }
        if let Some(arr) = value
            .get("telos.completion.excludedModules")
            .and_then(JsonValue::as_array)
            .or_else(|| completion_obj.and_then(|c| c.get("excludedModules")).and_then(JsonValue::as_array))
        {
            config.excluded_modules = arr.iter().filter_map(JsonValue::as_str).map(ToString::to_string).collect();
        }
        if let Some(arr) = value
            .get("telos.clientCommands")
            .and_then(JsonValue::as_array)
            .or_else(|| root.get("clientCommands").and_then(JsonValue::as_array))
        {
            config.client_commands = arr.iter().filter_map(JsonValue::as_str).map(ToString::to_string).collect();
        }
        let hover_obj = root.get("hover").or_else(|| lsp.get("hover"));
        if let Some(max_sub) = value
            .get("telos.hover.maxSubstitutionLength")
            .and_then(JsonValue::as_u64)
            .or_else(|| hover_obj.and_then(|h| h.get("maxSubstitutionLength")).and_then(JsonValue::as_u64))
        {
            config.max_substitution_len = max_sub as usize;
        }
        if let Some(max_arms) = value
            .get("telos.hover.maxRouteArms")
            .and_then(JsonValue::as_u64)
            .or_else(|| hover_obj.and_then(|h| h.get("maxRouteArms")).and_then(JsonValue::as_u64))
        {
            config.max_route_arms = max_arms as usize;
        }
        if let Some(v) = value
            .get("telos.hover.verbosity")
            .and_then(JsonValue::as_str)
            .or_else(|| hover_obj.and_then(|h| h.get("verbosity")).and_then(JsonValue::as_str))
        {
            config.hover_verbose = v == "verbose";
        }
        config
    }
}

/// Semantic analysis configuration subset used to determine invalidation on setting changes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalysisConfig {
    /// Analysis scope mode.
    pub mode: AnalysisMode,
    /// Workspace path fragments or file patterns excluded from indexing.
    pub excludes: Vec<String>,
}

impl ServerConfig {
    /// Extracts the semantic analysis configuration subset.
    pub fn analysis_config(&self) -> AnalysisConfig {
        AnalysisConfig {
            mode: self.analysis_mode,
            excludes: self.analysis_exclude.clone(),
        }
    }
}

/// The Telos language server.
///
/// Holds the `tower-lsp` [`Client`] handle, open documents, and the
/// compiler-owned analysis service.
pub struct Backend {
    /// Handle back to the LSP client, used to send notifications
    /// (`textDocument/publishDiagnostics`, `window/logMessage`, …).
    client: Client,
    /// The open-document store: text + cached parse + cached [`LineIndex`]
    /// per open file.
    documents: DocumentStore,
    /// Background semantic analysis service.
    analysis: AnalysisService,
    /// Receiver for worker analysis events (taken in `initialized`).
    analysis_events: Mutex<Option<tokio::sync::mpsc::UnboundedReceiver<AnalysisEvent>>>,
    /// Current workspace roots advertised by the client.
    workspace_roots: RwLock<Vec<Url>>,
    /// Closed-file text, parse, and line metadata populated by worker/index events.
    closed_sources: SourceCache,
    /// Mutable server configuration.
    config: RwLock<ServerConfig>,
    /// Optional canonical parity evidence. Production servers leave this off;
    /// focused integration tests enable the bounded evidence channel.
    parity: Option<CanonicalParityHarness>,
    /// Whether client requested dynamic watched-file registration.
    watch_registration: RwLock<bool>,
    inlay_refresh: Arc<PublicationRefresh>,
    semantic_token_refresh: Arc<PublicationRefresh>,
    /// Last semantic-token result per open document, retained only for the
    /// protocol's result-id/delta window.
    semantic_tokens: Mutex<BTreeMap<Url, CachedSemanticTokens>>,
    /// Byte-anchored inlay hints retained across stale revisions to avoid flicker.
    cached_hints: Mutex<HashMap<Url, crate::inlay_hints::CachedHintState>>,
    /// Whether the client advertised snippet support in `initialize`.
    client_snippet_support: RwLock<bool>,
    /// Preserved user-selected `activeSignature` per `(uri, open_paren_offset)`.
    signature_states: Mutex<HashMap<(Url, usize), usize>>,
    /// Request-adaptation line indexes keyed by immutable source identity.
    /// The cache stores indexes, not source text or snapshots.
    line_index_cache: LineIndexCache,
}

struct CachedSemanticTokens {
    revision: telos_modules::SourceRevision,
    semantic_generation: Option<u64>,
    result_id: String,
    data: Vec<tower_lsp::lsp_types::SemanticToken>,
}

#[derive(Default)]
struct PublicationRefresh {
    state: Mutex<PublicationRefreshState>,
}

#[derive(Default)]
struct PublicationRefreshState {
    in_flight: bool,
    pending: bool,
}

impl PublicationRefresh {
    fn request(&self) -> bool {
        let mut state = self.state.lock().expect("publication refresh lock poisoned");
        state.pending = true;
        if state.in_flight {
            false
        } else {
            state.in_flight = true;
            state.pending = false;
            true
        }
    }

    fn finished_refresh(&self) -> bool {
        let mut state = self.state.lock().expect("publication refresh lock poisoned");
        if state.pending {
            state.pending = false;
            true
        } else {
            state.in_flight = false;
            false
        }
    }
}

impl Backend {
    /// Creates a new [`Backend`] bound to `client`, with an empty document
    /// store and an empty workspace index.
    pub fn new(client: Client) -> Self {
        Self::new_with_parity(client, None)
    }

    /// Creates a backend with optional canonical parity evidence.
    pub fn new_with_parity(client: Client, parity: Option<CanonicalParityHarness>) -> Self {
        let _span = PerfSpan::start_with_counters("backend_construction", Arc::new(crate::perf::PerfCounters::new()));
        let closed_sources = Arc::new(RwLock::new(BTreeMap::new()));
        let (analysis, event_rx) = AnalysisService::new_with_source_cache(Some(closed_sources.clone()));
        Self {
            client,
            documents: DocumentStore::new(),
            analysis,
            analysis_events: Mutex::new(Some(event_rx)),
            workspace_roots: RwLock::new(Vec::new()),
            closed_sources,
            config: RwLock::new(ServerConfig::default()),
            parity,
            watch_registration: RwLock::new(false),
            inlay_refresh: Arc::new(PublicationRefresh::default()),
            semantic_token_refresh: Arc::new(PublicationRefresh::default()),
            semantic_tokens: Mutex::new(BTreeMap::new()),
            cached_hints: Mutex::new(HashMap::new()),
            client_snippet_support: RwLock::new(true),
            signature_states: Mutex::new(HashMap::new()),
            line_index_cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Returns this backend's compact performance counters for diagnostics and
    /// benchmark harnesses. The counters are owned by this backend's worker.
    pub fn perf_counters(&self) -> PerfCountersHandle {
        self.analysis.perf_counters()
    }

    /// Returns a read-only publication-coherence handle for integration
    /// scheduling. It cannot perform semantic queries or mutate compiler state.
    pub fn semantic_publication_handle(&self) -> crate::publication::SemanticPublicationHandle {
        self.analysis.semantic_publication_handle()
    }

    /// Returns the observational parity handle used by live editor queries.
    pub fn parity_harness(&self) -> Option<CanonicalParityHarness> {
        self.parity.clone()
    }

    /// Serves live server counters and diagnostics for `telos/serverStats`.
    pub async fn server_stats(&self, _params: Option<JsonValue>) -> Result<JsonValue> {
        Ok(self.analysis.stats_snapshot())
    }

    async fn run_isolated<T>(&self, method: &str, context: &str, f: impl FnOnce() -> T) -> Result<T> {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            Ok(result) => Ok(result),
            Err(_) => {
                self.client
                    .log_message(MessageType::ERROR, format!("internal panic during {method} for `{context}`"))
                    .await;
                Err(tower_lsp::jsonrpc::Error::internal_error())
            }
        }
    }

    /// Serves the exact formal type covering a selected expression range.
    pub async fn hover_range(&self, params: HoverRangeParams) -> Result<Option<Hover>> {
        let uri_str = params.text_document.uri.to_string();
        self.run_isolated("telos/hoverRange", &uri_str, || {
            let request = self.request_context(&params.text_document.uri)?;
            if !matches!(request.source_match, SourceMatch::Exact) {
                return None;
            }
            let compiler = request.compiler.as_deref()?;
            let module = request.compiler_module()?;
            let start = request.document.line_index.offset(params.range.start);
            let end = request.document.line_index.offset(params.range.end);
            let expr_text = request.document.text.get(start..end.max(start)).unwrap_or_default().trim();
            let probe = if start < end { start } else { start.saturating_sub(1) };
            let target = self.compiler_target_at_request(&request, probe)?;
            let ty_text = match target {
                telos_semantic::SemanticTargetId::Binding(binding) => compiler
                    .formal_binding_at(&binding)
                    .map(|state| telos_semantic::TypePresenter::new(&compiler.store).present_knowledge(&state.current).text()),
                telos_semantic::SemanticTargetId::Callable(callable) => compiler.callable_signatures().get(&callable).map(|sig| {
                    let presenter = telos_semantic::TypePresenter::new(&compiler.store);
                    let source = compiler.source_index().callable_source(&callable);
                    telos_semantic::CallablePresentation::from_signature(sig, source, &presenter).return_type.text()
                }),
                telos_semantic::SemanticTargetId::Field(field) => compiler
                    .field_signatures
                    .get(&field)
                    .and_then(|sig| sig.declared_type.canonical_type())
                    .map(|ty| telos_semantic::TypePresenter::new(&compiler.store).present_type(ty)),
                telos_semantic::SemanticTargetId::Declaration(decl) => Some(decl.name.to_string()),
                _ => None,
            };
            let Some(ty_text) = ty_text else {
                let _ = module;
                return None;
            };
            let snippet = if expr_text.is_empty() {
                crate::format::fence_telos(&ty_text)
            } else {
                crate::format::fence_telos(&format!("{expr_text}: {ty_text}"))
            };
            Some(Hover {
                contents: markdown_contents(snippet),
                range: Some(params.range),
            })
        })
        .await
    }

    /// Serves canonical Universe source text to an editor content
    /// provider without mutating or refreshing semantic state.
    pub async fn source_text(&self, params: SourceTextParams) -> Result<Option<String>> {
        if let Some(module) = builtin_module_from_uri(&params.uri) {
            let snapshot = match self.analysis.snapshot() {
                Some(snapshot) => Some(snapshot),
                None => self.analysis.wait_for_snapshot(std::time::Duration::from_secs(2)).await,
            };
            if let Some(text) = snapshot.and_then(|s| s.presentation_source(&module).map(str::to_owned)) {
                return Ok(Some(text));
            }
        }
        match virtual_source_text(&params.uri) {
            Ok(Some(text)) => return Ok(Some(text)),
            Ok(None) => {}
            Err(error) => {
                self.client
                    .log_message(
                        MessageType::WARNING,
                        format!("failed to load virtual source text for `{}`: {error}", params.uri),
                    )
                    .await;
                return Ok(None);
            }
        }

        if let Some(document) = self.documents.snapshot(&params.uri) {
            return Ok(Some(document.text.to_string()));
        }
        Ok(self.cached_source(&params.uri).map(|source| source.text.to_string()))
    }

    /// Returns whether the latest request-visible semantic publication contains
    /// exactly the supplied source text for the supplied physical source URI.
    ///
    /// This is a read-only synchronization probe for editor integration tests
    /// and tooling. It does not trigger analysis, path canonicalization, or
    /// semantic queries.
    pub async fn exact_source_published(&self, params: ExactSourcePublicationParams) -> Result<bool> {
        let Ok(path) = params.uri.to_file_path() else {
            return Ok(false);
        };
        Ok(self.semantic_publication_handle().contains_exact_source(&path, &params.text))
    }

    /// Pins open-document data and one published semantic generation before
    /// any request-local work begins. The document map guard is released by
    /// `DocumentStore::snapshot` before this returns.
    fn request_context(&self, uri: &Url) -> Option<RequestContext> {
        let document = self.documents.snapshot(uri)?;
        Some(RequestContext::new(document, self.analysis.snapshot(), uri))
    }

    /// Reparses the document at `uri` (already updated in the store by the
    /// caller), refreshes its compiler-owned source slice, and publishes
    /// its current [`SyntaxError`](telos_ast::error::SyntaxError)s as LSP
    /// diagnostics.
    ///
    /// Publishes unconditionally, including an empty list, so a
    /// previously-errored document that becomes clean has its squiggles
    /// cleared.
    async fn publish_diagnostics_for(&self, uri: Url, version: Option<i32>) {
        let compiler = self.analysis.snapshot();
        let diagnostics = combined_diagnostics_for(&self.documents, compiler.as_deref(), &uri)
            .map(|publication| publication.diagnostics)
            .unwrap_or_default();
        self.client.publish_diagnostics(uri, diagnostics, version).await;
    }

    fn update_semantic_for_source(&self, uri: &Url, revision: telos_modules::SourceRevision, text: Arc<str>, program: telos_ast::ast::Program) {
        if crate::source_transport::source_location_for_uri(uri).is_none() {
            return;
        }
        self.analysis.enqueue_file_update(uri.clone(), revision, text, Arc::new(program));
    }

    fn cache_source(&self, uri: Url, text: impl Into<Arc<str>>) {
        let text = text.into();
        let source = CachedSource { text };
        let mut cache = self.closed_sources.write().expect("closed source cache lock poisoned");
        cache.insert(uri, source);
    }

    fn remove_indexed_file(&self, uri: &Url) {
        self.analysis.enqueue_file_removal(uri.clone());
        self.closed_sources.write().expect("closed source cache lock poisoned").remove(uri);
    }

    fn schedule_workspace_scan(&self, roots: &[Url]) {
        let config = self.config.read().expect("server config lock poisoned").clone();
        let filesystem_roots = roots.iter().filter_map(|root| root.to_file_path().ok()).collect();
        self.analysis.configure_workspace(WorkspaceScanRequest {
            roots: filesystem_roots,
            mode: config.analysis_mode,
            excludes: config.analysis_exclude,
        });
    }

    fn remove_workspace_root(&self, root: &Url) {
        let Ok(root_path) = root.to_file_path() else { return };
        let files = self
            .closed_sources
            .read()
            .expect("closed source cache lock poisoned")
            .keys()
            .filter(|uri| uri.to_file_path().ok().is_some_and(|path| path.starts_with(&root_path)))
            .cloned()
            .collect::<Vec<_>>();
        for uri in &files {
            self.closed_sources.write().expect("closed source cache lock poisoned").remove(uri);
        }
        self.analysis.enqueue_file_removals(files);
    }

    /// Resolves a completion receiver through the pinned compiler snapshot.
    ///
    /// Formal expression/binding knowledge is authoritative. Advisory runtime
    /// shapes are consulted only when the formal product has no concrete class
    /// denotation. This path intentionally does not call the legacy semantic
    /// database or reconstruct a module surface from the request buffer.
    fn compiler_receiver(&self, request: &RequestContext, position: Position) -> Option<telos_semantic::ResolvedReceiver> {
        if !matches!(request.source_match, SourceMatch::Exact) {
            return None;
        }
        let target = completion::target_at_snapshot(&request.document, position)?;
        self.compiler_receiver_for_range(request, target.receiver_range)
    }

    fn compiler_receiver_for_range(
        &self,
        request: &RequestContext,
        receiver_range: telos_common::range::SourceRange,
    ) -> Option<telos_semantic::ResolvedReceiver> {
        let compiler = request.compiler.as_deref()?;
        let module = request.compiler_module()?;
        compiler.editor().resolve_receiver_at(module, receiver_range)
    }

    fn compiler_callable_owner_at(
        &self,
        compiler: &telos_semantic::SemanticSnapshot,
        module: &telos_modules::ModuleId,
        offset: usize,
    ) -> Option<telos_semantic::DeclarationId> {
        let source = compiler.source_index().module(module)?;
        for offset in [offset, offset.saturating_sub(1)] {
            if let Some(site) = source.expression_site_at(offset)
                && let telos_semantic::SourceOwner::Callable(callable) = &site.id.owner
                && let Some(owner) = callable.owner.try_declaration()
            {
                return Some(owner.clone());
            }
        }
        source.structure.sites.values().filter_map(|site| {
            let telos_semantic::SourceSiteKind::Callable(callable) = &site.kind else {
                return None;
            };
            let owner = callable.owner.try_declaration()?;
            site.range.contains(offset).then_some(owner.clone())
        }).min_by_key(|owner| {
            source
                .structure
                .sites
                .values()
                .find(|site| matches!(&site.kind, telos_semantic::SourceSiteKind::Callable(callable) if callable.owner.try_declaration() == Some(owner) && site.range.contains(offset)))
                .map_or(usize::MAX, |site| site.range.len())
        })
    }

    fn compiler_target_at_request(&self, request: &RequestContext, offset: usize) -> Option<telos_semantic::SemanticTargetId> {
        if !matches!(request.source_match, SourceMatch::Exact) {
            return None;
        }
        let compiler = request.compiler.as_deref()?;
        let module = request.compiler_module()?;
        compiler.editor().target_at(module, offset)
    }

    /// Builds selector-hover inputs from one canonical compiler callable.
    ///
    /// The compiler snapshot owns target identity, selector, dispatch side,
    /// signature, and return facts. The protocol member surface is consulted
    /// only for presentation metadata that has no compiler source-index
    /// equivalent yet (member kind and Phaldoc source ranges).
    fn compiler_callable_hover(&self, request: &RequestContext, callable: &telos_semantic::identity::CallableId) -> Option<CompilerCallableHover> {
        let compiler = request.compiler.as_deref()?;
        let signature = compiler.callable_signatures.get(callable);
        let source = compiler.source_index().callable_source(callable);
        if signature.is_none() && source.is_none() {
            return None;
        }
        let kind = source.map_or(hover::MemberKind::Method, |source| match source.kind {
            telos_semantic::SourceCallableKind::Getter => hover::MemberKind::Getter,
            telos_semantic::SourceCallableKind::Setter => hover::MemberKind::Setter,
            telos_semantic::SourceCallableKind::Constructor => hover::MemberKind::Initializer,
            telos_semantic::SourceCallableKind::IndexGet => hover::MemberKind::Method,
            telos_semantic::SourceCallableKind::IndexSet => hover::MemberKind::Method,
            telos_semantic::SourceCallableKind::Method => match callable.side {
                telos_semantic::DispatchSide::Instance => hover::MemberKind::Method,
                telos_semantic::DispatchSide::Class => hover::MemberKind::StaticMethod,
            },
        });
        let doc = compiler
            .documentation
            .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Callable(callable.clone()));
        let presenter = telos_semantic::TypePresenter::new(&compiler.store);
        let formal = signature.map_or(FormalPresentation::Unknown, |signature| {
            telos_semantic::CallablePresentation::from_signature(signature, source, &presenter).return_type
        });
        let selector = callable.selector.encode();
        let advisory = compiler.advisory_callable(callable).map(|summary| summary.return_fact.clone());
        let native = compiler.editor().native_callable_presentation(callable);
        let owner = if let Some(owner) = callable.owner.try_declaration() {
            owner.clone()
        } else {
            let impl_id = callable.owner.conformance()?;
            compiler
                .conformance_index
                .iter()
                .find(|(_, contribution)| &contribution.impl_id == impl_id)
                .map(|(_, contribution)| contribution.target.declaration().clone())?
        };
        let visibility = if callable.is_module_function() || callable.owner.conformance().is_some() {
            compiler
                .surfaces
                .get(&owner)
                .and_then(|surface| surface.surface(callable.side).callable_visibility.get(&callable.selector).copied())
                .unwrap_or_default()
        } else {
            compiler
                .surfaces
                .get(&owner)?
                .surface(callable.side)
                .callable_visibility
                .get(&callable.selector)
                .copied()
                .unwrap_or_default()
        };
        if let (Some(parity), Some(module)) = (&self.parity, request.compiler_module()) {
            parity.observe_hover(module, &telos_semantic::SemanticTargetId::Callable(callable.clone()), Some(&formal));
        }
        Some((
            selector,
            SelectorSite {
                owner,
                receiver: None,
                kind,
                visibility,
                implementation: if native.is_some() { "native" } else { "telos" },
            },
            doc,
            formal,
            advisory,
            native,
        ))
    }

    /// Builds class-hover inputs from compiler declaration identity and
    /// hierarchy products.
    fn compiler_class_hover(
        &self,
        request: &RequestContext,
        declaration: &telos_semantic::identity::DeclarationId,
    ) -> Option<(
        telos_semantic::DeclarationId,
        Option<telos_semantic::DeclarationId>,
        Option<std::sync::Arc<telos_semantic::documentation::DocumentationRecord>>,
    )> {
        let compiler = request.compiler.as_deref()?;
        compiler.surfaces.get(declaration)?;
        let superclass = compiler.hierarchy.superclass(declaration).cloned();
        let doc = compiler
            .documentation
            .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Declaration(declaration.clone()));
        Some((declaration.clone(), superclass, doc))
    }

    /// Builds field-hover inputs from compiler field identity, documentation, and advisory
    /// field products.
    fn compiler_field_hover(&self, request: &RequestContext, field: &telos_semantic::identity::FieldId) -> Option<CompilerFieldHover> {
        let compiler = request.compiler.as_deref()?;
        let side = field.side;
        let surface = compiler.surfaces.get(&field.owner)?.surface(side);
        surface.get_field(&field.name)?;
        let doc = compiler
            .documentation
            .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Field(field.clone()));
        Some((
            field.name.to_string(),
            SelectorSite {
                owner: field.owner.clone(),
                receiver: None,
                kind: hover::MemberKind::Field,
                visibility: surface.field_visibility.get(field.name.as_ref()).copied().unwrap_or_default(),
                implementation: "telos",
            },
            doc,
            compiler.advisory().field(field).cloned(),
        ))
    }

    fn compiler_binding_hover(&self, request: &RequestContext, binding: &telos_semantic::SourceSiteId) -> Option<String> {
        let compiler = request.compiler.as_deref()?;
        let source = compiler.source_index().module_for_site(binding)?;
        let info = source.structure.bindings.get(binding)?;
        let kind = match info.kind {
            telos_semantic::SourceBindingKind::MethodParameter
            | telos_semantic::SourceBindingKind::SetterParameter
            | telos_semantic::SourceBindingKind::IndexParameter
            | telos_semantic::SourceBindingKind::ClosureParameter => "parameter",
            telos_semantic::SourceBindingKind::TopLevelConst | telos_semantic::SourceBindingKind::LocalConst => "static constant",
            _ if info.mutable => "mutable binding",
            _ => "immutable binding",
        };
        let mut sections = vec![format!("`{}` — {kind}", info.name)];
        if let Some(state) = compiler.formal_binding_at(binding) {
            match telos_semantic::TypePresenter::new(&compiler.store).present_knowledge(&state.current) {
                FormalPresentation::Known(text) => sections.push(format!("type: `{text}`")),
                FormalPresentation::Dynamic => sections.push("type: `Dynamic`".to_string()),
                _ => {}
            }
        }
        if let Some(advisory) = compiler.advisory_fact(binding)
            && !matches!(advisory.shape, telos_semantic::ValueShape::Unknown)
        {
            sections.push(format!(
                "runtime value: `{}`",
                telos_semantic::AdvisoryPresenter::present_shape(&advisory.shape)
            ));
        }
        let doc = compiler
            .editor()
            .target_documentation(&telos_semantic::SemanticTargetId::Binding(binding.clone()))
            .or_else(|| {
                let origin = compiler
                    .source_index()
                    .module_for_site(binding)
                    .and_then(|module| module.structure.import_origin(binding))?;
                compiler.editor().target_documentation(&origin.remote_target)
            });
        if let Some(doc) = doc {
            sections.extend(hover::render_doc_record(doc));
        }
        Some(sections.join("\n\n---\n\n"))
    }

    fn compiler_associated_type_hover(&self, request: &RequestContext, requirement: &telos_semantic::traits::AssociatedTypeRequirementId) -> Option<String> {
        let compiler = request.compiler.as_deref()?;
        let surface = compiler.trait_surfaces.get(&requirement.owner)?;
        let associated = surface.associated_types.get(requirement)?;
        Some(format!("`{}::{}`\n\nassociated type", requirement.owner.name, associated.name))
    }

    fn compiler_uri_for_module(&self, compiler: &telos_semantic::SemanticSnapshot, module: &telos_modules::ModuleId) -> Option<Url> {
        compiler_uri_for_module(compiler, module)
    }
}

/// Cached location mapper translating compiler source sites to LSP Locations.
pub struct SnapshotLocationMapper<'a> {
    compiler: &'a telos_semantic::SemanticSnapshot,
    line_indices: HashMap<telos_modules::ModuleId, Arc<LineIndex>>,
    uris: HashMap<telos_modules::ModuleId, Option<Url>>,
    counters: Option<PerfCountersHandle>,
    line_index_cache: Option<LineIndexCache>,
}

impl<'a> SnapshotLocationMapper<'a> {
    /// Creates a new location mapper over the given semantic snapshot.
    pub fn new(compiler: &'a telos_semantic::SemanticSnapshot) -> Self {
        Self {
            compiler,
            line_indices: HashMap::new(),
            uris: HashMap::new(),
            counters: None,
            line_index_cache: None,
        }
    }

    /// Creates a mapper that records bounded request-local conversion work.
    pub fn new_with_counters(compiler: &'a telos_semantic::SemanticSnapshot, counters: PerfCountersHandle) -> Self {
        let mut mapper = Self::new(compiler);
        mapper.counters = Some(counters);
        mapper
    }

    /// Creates a mapper that shares immutable line indexes across requests.
    pub fn new_with_cache(compiler: &'a telos_semantic::SemanticSnapshot, line_index_cache: LineIndexCache) -> Self {
        let mut mapper = Self::new(compiler);
        mapper.line_index_cache = Some(line_index_cache);
        mapper
    }

    /// Creates a counter-enabled mapper with the shared line-index cache.
    pub fn new_with_counters_and_cache(compiler: &'a telos_semantic::SemanticSnapshot, counters: PerfCountersHandle, line_index_cache: LineIndexCache) -> Self {
        let mut mapper = Self::new_with_cache(compiler, line_index_cache);
        mapper.counters = Some(counters);
        mapper
    }

    /// Resolves and caches the LSP URI for a module identity.
    pub fn uri_for_module(&mut self, module: &telos_modules::ModuleId) -> Option<&Url> {
        self.uris
            .entry(module.clone())
            .or_insert_with(|| compiler_uri_for_module(self.compiler, module))
            .as_ref()
    }

    /// Resolves and caches the LSP Location for a compiler source site identity.
    pub fn site_location(&mut self, site: &telos_semantic::SourceSiteId) -> Option<Location> {
        let source = self.compiler.source_site(site)?;
        let module = match &site.owner {
            telos_semantic::SourceOwner::Module(module) => module,
            telos_semantic::SourceOwner::Callable(callable) => callable.owner.module(),
        };
        let uri = self.uri_for_module(module)?.clone();
        if !self.line_indices.contains_key(module) {
            let index = if let Some(published) = self.compiler.sources.get(module) {
                let cached = self.line_index_cache.as_ref().and_then(|cache| {
                    cache
                        .lock()
                        .expect("line-index cache lock poisoned")
                        .get(module)
                        .and_then(|(cached_text, cached_index)| Arc::ptr_eq(cached_text, &published.text).then(|| Arc::clone(cached_index)))
                });
                if let Some(index) = cached {
                    index
                } else {
                    let index = Arc::new(LineIndex::from_arc(Arc::clone(&published.text)));
                    if let Some(cache) = &self.line_index_cache {
                        cache
                            .lock()
                            .expect("line-index cache lock poisoned")
                            .insert(module.clone(), (Arc::clone(&published.text), Arc::clone(&index)));
                    }
                    if let Some(counters) = &self.counters {
                        counters.reference_line_indexes_built.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                    index
                }
            } else {
                let text = self.compiler.presentation_source(module)?;
                if let Some(counters) = &self.counters {
                    counters.reference_line_indexes_built.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
                Arc::new(LineIndex::new(text))
            };
            self.line_indices.insert(module.clone(), index);
            if let Some(counters) = &self.counters {
                counters.reference_source_modules_converted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
        let line_index = self.line_indices.get(module)?;
        let range = line_index.range(source.range.start..source.range.end);
        Some(Location { uri, range })
    }
}

impl Backend {
    fn compiler_target_locations(&self, compiler: &telos_semantic::SemanticSnapshot, target: &telos_semantic::SemanticTargetId) -> Vec<Location> {
        let mut mapper = SnapshotLocationMapper::new_with_counters_and_cache(compiler, self.perf_counters(), self.line_index_cache.clone());
        let mut locations = Vec::new();
        for definition in compiler.editor().definition_locations(target) {
            let location = match definition {
                telos_semantic::SemanticDefinitionLocation::SourceSite(site) => mapper.site_location(&site),
                telos_semantic::SemanticDefinitionLocation::Module(module) => self.compiler_module_definition_location(compiler, &module),
            };
            if let Some(location) = location {
                locations.push(location);
            }
        }
        locations
    }

    fn compiler_module_definition_location(&self, compiler: &telos_semantic::SemanticSnapshot, module: &telos_modules::ModuleId) -> Option<Location> {
        compiler.module_queries().definition_source(module)?;
        Some(Location {
            uri: self.compiler_uri_for_module(compiler, module)?,
            range: tower_lsp::lsp_types::Range::default(),
        })
    }

    fn compiler_reference_locations(
        &self,
        compiler: &telos_semantic::SemanticSnapshot,
        target: &telos_semantic::SemanticTargetId,
        include_declaration: bool,
    ) -> Vec<Location> {
        let sites = compiler.editor().reference_sites(target);
        let mut mapper = SnapshotLocationMapper::new_with_counters_and_cache(compiler, self.perf_counters(), self.line_index_cache.clone());
        let mut locations = Vec::with_capacity(sites.len());
        for site in sites {
            if let Some(location) = mapper.site_location(&site) {
                locations.push(location);
            }
        }
        if include_declaration {
            for definition in compiler.editor().definition_locations(target) {
                let location = match definition {
                    telos_semantic::SemanticDefinitionLocation::SourceSite(site) => mapper.site_location(&site),
                    telos_semantic::SemanticDefinitionLocation::Module(module) => self.compiler_module_definition_location(compiler, &module),
                };
                if let Some(location) = location {
                    locations.push(location);
                }
            }
        }
        locations
    }

    fn compiler_workspace_symbols(&self, compiler: &telos_semantic::SemanticSnapshot, query: &str) -> Vec<SymbolInformation> {
        let entries = compiler.editor().workspace_symbols(query, usize::MAX);
        // Workspace-symbol conversion is a separate request domain. The
        // reference/definition counters must not depend on which symbols were
        // mapped since their last reset.
        let mut mapper = SnapshotLocationMapper::new_with_cache(compiler, self.line_index_cache.clone());
        let mut symbols = Vec::with_capacity(entries.len());
        for entry in entries {
            let kind = match entry.kind {
                telos_semantic::EditorSymbolKind::Class => SymbolKind::CLASS,
                telos_semantic::EditorSymbolKind::Data => SymbolKind::STRUCT,
                telos_semantic::EditorSymbolKind::TypeData => SymbolKind::TYPE_PARAMETER,
                telos_semantic::EditorSymbolKind::Trait => SymbolKind::INTERFACE,
                telos_semantic::EditorSymbolKind::TypeAlias => SymbolKind::TYPE_PARAMETER,
                telos_semantic::EditorSymbolKind::Callable => SymbolKind::METHOD,
                telos_semantic::EditorSymbolKind::Field => SymbolKind::FIELD,
                telos_semantic::EditorSymbolKind::Variant => SymbolKind::ENUM_MEMBER,
                telos_semantic::EditorSymbolKind::VariantField => SymbolKind::FIELD,
                telos_semantic::EditorSymbolKind::DataComponent => SymbolKind::FIELD,
                telos_semantic::EditorSymbolKind::Module => SymbolKind::MODULE,
                telos_semantic::EditorSymbolKind::Binding => SymbolKind::VARIABLE,
            };
            let Some(location) = mapper.site_location(&entry.declaration_site) else {
                continue;
            };
            #[allow(deprecated)]
            symbols.push(SymbolInformation {
                name: entry.name.to_string(),
                kind,
                tags: None,
                deprecated: None,
                location,
                container_name: entry.container_name.as_ref().map(|c| c.to_string()),
            });
        }
        symbols
    }

    /// Maps source metadata from closed files through the current canonical
    /// publication.
    fn cached_source(&self, uri: &Url) -> Option<CachedSource> {
        let source = self.closed_sources.read().expect("closed source cache lock poisoned").get(uri).cloned()?;
        let Some(snapshot) = self.analysis.snapshot() else {
            return Some(source);
        };
        if let Some(module) = compiler_module_for_uri(&snapshot, uri)
            && snapshot
                .sources
                .get(module)
                .is_some_and(|published| published.text.as_ref() != source.text.as_ref())
        {
            return None;
        }
        Some(source)
    }

    /// Answers `textDocument/hover` from compiler-owned declaration, callable,
    /// field, source, and advisory metadata.
    fn hover_at(&self, uri: &Url, position: Position) -> Option<Hover> {
        let request = self.request_context(uri)?;
        self.hover_at_request(&request, uri, position)
    }

    /// Resolves read-only signature help from the pinned source and semantic snapshot.
    #[allow(dead_code)]
    fn signature_help_at(&self, uri: &Url, position: Position) -> Option<SignatureHelp> {
        let request = self.request_context(uri)?;
        self.signature_help_at_request(&request, uri, position, None)
    }

    fn signature_help_at_request(
        &self,
        request: &RequestContext,
        uri: &Url,
        position: Position,
        previous_active_signature: Option<usize>,
    ) -> Option<SignatureHelp> {
        let offset = request.document.line_index.offset(position);
        let site = signature_help::call_site_at(&request.document.text, offset)?;

        if let Some(compiler) = request.compiler.as_deref()
            && let Some(module) = request.compiler_module()
        {
            let signatures = compiler_signatures_for_call(compiler, module, &site);
            if !signatures.is_empty() {
                let stored = previous_active_signature.or_else(|| {
                    self.signature_states
                        .lock()
                        .expect("signature state lock poisoned")
                        .get(&(uri.clone(), site.open_paren_offset))
                        .copied()
                });
                let candidates = signatures
                    .into_iter()
                    .map(|signature| {
                        let advisory = compiler.advisory_callable(&signature.callable);
                        let doc = compiler.editor().callable_documentation(&signature.callable);
                        let entry = telos_semantic::identity::DispatchEntryId::new(
                            signature.callable.owner.clone(),
                            signature.callable.selector.clone(),
                            signature.callable.side,
                        );
                        let route_arm_count = compiler.module_routes.get(&entry).map(|r| r.arms.len()).filter(|&n| n > 1);
                        let (route_arm_index, dispatch_status) = if route_arm_count.is_some() {
                            (Some(0), Some(telos_semantic::RouteDispatchStatus::CandidateResidual))
                        } else {
                            (None, None)
                        };
                        signature_help::SignatureHelpCandidate {
                            signature,
                            advisory,
                            doc,
                            route_arm_index,
                            route_arm_count,
                            dispatch_status,
                        }
                    })
                    .collect::<Vec<_>>();
                let help = signature_help::render_signature_help_candidates(
                    &candidates,
                    &compiler.store,
                    site.active_parameter,
                    site.active_label.as_deref(),
                    stored.or(Some(0)),
                );
                if let Some(active) = help.active_signature {
                    self.signature_states
                        .lock()
                        .expect("signature state lock poisoned")
                        .insert((uri.clone(), site.open_paren_offset), active as usize);
                }
                return Some(help);
            }
        }
        None
    }

    fn compiler_enclosing_callable_at(
        &self,
        compiler: &telos_semantic::SemanticSnapshot,
        module: &telos_modules::ModuleId,
        offset: usize,
    ) -> Option<telos_semantic::identity::CallableId> {
        let source = compiler.source_index().module(module)?;
        for probe in [offset, offset.saturating_sub(1)] {
            if let Some(site) = source.expression_site_at(probe)
                && let telos_semantic::SourceOwner::Callable(callable) = &site.id.owner
            {
                return Some(callable.clone());
            }
        }
        if let Some(callable) = source
            .structure
            .callable_sources
            .values()
            .filter(|info| info.declaration_range.contains(offset))
            .min_by_key(|info| info.declaration_range.len())
            .map(|info| info.id.clone())
        {
            return Some(callable);
        }
        source
            .structure
            .sites
            .values()
            .filter_map(|site| {
                let callable = match (&site.kind, &site.id.owner) {
                    (telos_semantic::SourceSiteKind::Callable(callable), _) => callable,
                    (_, telos_semantic::SourceOwner::Callable(callable)) => callable,
                    _ => return None,
                };
                site.range.contains(offset).then_some((site.range.len(), callable.clone()))
            })
            .min_by_key(|(len, _)| *len)
            .map(|(_, callable)| callable)
    }

    fn compiler_keyword_hover(
        &self,
        compiler: &telos_semantic::SemanticSnapshot,
        module: &telos_modules::ModuleId,
        word: &str,
        offset: usize,
    ) -> Option<String> {
        match word {
            "self" => {
                let owner = self.compiler_callable_owner_at(compiler, module, offset)?;
                let mut sections = if let Some(callable) = self.compiler_enclosing_callable_at(compiler, module, offset) {
                    vec![format!(
                        "```telos\n// receiver in {}::{}\nself: {}\n```",
                        owner.name,
                        callable.selector.encode(),
                        owner.name
                    )]
                } else {
                    vec![format!("```telos\nself: {}\n```", owner.name)]
                };
                if let Some(doc) = compiler
                    .documentation
                    .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Declaration(owner))
                {
                    sections.extend(hover::render_doc_record(doc.as_ref()));
                }
                Some(sections.join("\n\n---\n\n"))
            }
            "super" => {
                let owner = self.compiler_callable_owner_at(compiler, module, offset)?;
                if let Some(superclass) = compiler.hierarchy.superclass(&owner) {
                    let mut sections = vec![format!("```telos\nsuper: {}\n```", superclass.name)];
                    if let Some(doc) = compiler
                        .documentation
                        .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Declaration(superclass.clone()))
                    {
                        sections.extend(hover::render_doc_record(doc.as_ref()));
                    }
                    Some(sections.join("\n\n---\n\n"))
                } else {
                    Some(format!("`super` — `{}` has no declared superclass", owner.name))
                }
            }
            "Self" => {
                let owner = self.compiler_callable_owner_at(compiler, module, offset)?;
                let mut sections = vec![format!("```telos\nSelf = {}\n```", owner.name)];
                if let Some(doc) = compiler
                    .documentation
                    .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Declaration(owner))
                {
                    sections.extend(hover::render_doc_record(doc.as_ref()));
                }
                Some(sections.join("\n\n---\n\n"))
            }
            "return" => {
                let callable = self.compiler_enclosing_callable_at(compiler, module, offset)?;
                let signature = compiler.callable_signatures.get(&callable)?;
                let presenter = telos_semantic::TypePresenter::new(&compiler.store);
                let source = compiler.source_index().callable_source(&callable);
                let return_type = telos_semantic::CallablePresentation::from_signature(signature, source, &presenter).return_type;
                Some(format!("```telos\nreturn -> {}\n```", return_type.text()))
            }
            "throw" => {
                let callable = self.compiler_enclosing_callable_at(compiler, module, offset)?;
                let doc = compiler.editor().callable_documentation(&callable)?;
                let raises = doc
                    .directives
                    .iter()
                    .filter_map(|dir| match dir {
                        telos_semantic::documentation::ResolvedDocDirective::Raises(r) => {
                            let target = hover::format_doc_reference(&r.target);
                            if r.description.is_empty() {
                                Some(format!("- **@raises** `{target}`"))
                            } else {
                                Some(format!("- **@raises** `{target}` {}", r.description))
                            }
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                if raises.is_empty() {
                    None
                } else {
                    Some(format!("**throw** _(keyword)_\n\n{}", raises.join("\n")))
                }
            }
            _ => None,
        }
    }

    fn hover_at_request(&self, request: &RequestContext, _uri: &Url, position: Position) -> Option<Hover> {
        let offset = request.document.line_index.offset(position);
        if !matches!(request.source_match, SourceMatch::Exact) {
            return None;
        }
        let compiler = request.compiler.as_deref()?;
        let module = request.compiler_module()?;
        if let Some((contents, range)) = hover::cli_hover(compiler, module, offset) {
            return Some(Hover {
                contents: markdown_contents(contents),
                range: Some(request.document.line_index.range(range)),
            });
        }
        if let Some(occurrence) = compiler.occurrence_at(module, offset) {
            let span = request
                .document
                .line_index
                .range(occurrence.occurrence.range.start..occurrence.occurrence.range.end);
            if let Some(target) = self.compiler_target_at_request(request, offset) {
                if let Some(hover) = self.render_target_hover(request, compiler, target, span) {
                    return Some(hover);
                }
            }
        }
        if let Some((word, range)) = hover::keyword_at_offset(&request.document.text, offset) {
            if let Some(contents) = self.compiler_keyword_hover(compiler, module, word, offset) {
                return Some(Hover {
                    contents: markdown_contents(contents),
                    range: Some(request.document.line_index.range(range)),
                });
            }
            if let Some(blurb) = hover::keyword_blurb(word) {
                return Some(Hover {
                    contents: markdown_contents(format!("`{word}` — {blurb}")),
                    range: Some(request.document.line_index.range(range)),
                });
            }
        }
        if let Some((ident, range)) = hover::identifier_at_offset(&request.document.text, offset)
            && ident == "Self"
            && let Some(contents) = self.compiler_keyword_hover(compiler, module, "Self", offset)
        {
            return Some(Hover {
                contents: markdown_contents(contents),
                range: Some(request.document.line_index.range(range)),
            });
        }
        None
    }

    fn render_target_hover(
        &self,
        request: &RequestContext,
        compiler: &telos_semantic::SemanticSnapshot,
        target: telos_semantic::SemanticTargetId,
        span: tower_lsp::lsp_types::Range,
    ) -> Option<Hover> {
        {
            match target {
                telos_semantic::SemanticTargetId::Callable(callable) => {
                    if let Some((selector, site, doc, formal, advisory, native)) = self.compiler_callable_hover(request, &callable)
                        && let Some(mut contents) =
                            hover::render_selector_hover_with_formal_value(&selector, &[site], doc.as_deref(), Some(&formal), advisory.as_ref())
                    {
                        if let Some(module) = request.compiler_module()
                            && let Some(route) = compiler
                                .editor()
                                .route_hover_at(module, 0, &telos_semantic::SemanticTargetId::Callable(callable.clone()))
                        {
                            let cfg = self.config.read().expect("server config lock poisoned");
                            contents.push_str("\n\n---\n\n");
                            contents.push_str(&hover::render_route_hover(&route, cfg.max_route_arms, cfg.hover_verbose));
                        }
                        if let Some(native) = native {
                            contents.push_str("\n\n---\n\n");
                            contents.push_str(&hover::render_native_callable_details(native.documentation));
                        }
                        if let Some(dep) = compiler.deprecations.callable(&callable) {
                            let banner = dep.hover_banner(&selector);
                            contents = format!("{banner}\n\n---\n\n{contents}");
                        }
                        return Some(Hover {
                            contents: markdown_contents(contents),
                            range: Some(span),
                        });
                    }
                }
                telos_semantic::SemanticTargetId::Declaration(declaration) => {
                    if let Some((class, superclass, doc)) = self.compiler_class_hover(request, &declaration) {
                        return Some(Hover {
                            contents: markdown_contents(hover::render_class_hover(&class, superclass.as_ref(), doc.as_deref())),
                            range: Some(span),
                        });
                    }
                    if let Some(info) = compiler.source_index().declaration_source(&declaration) {
                        let doc = compiler
                            .documentation
                            .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Declaration(declaration.clone()));
                        let kind = match info.kind {
                            telos_semantic::source_index::SourceDeclarationKind::Class => "class",
                            telos_semantic::source_index::SourceDeclarationKind::Data => "data",
                            telos_semantic::source_index::SourceDeclarationKind::TypeData => "type data",
                            telos_semantic::source_index::SourceDeclarationKind::Trait => "trait",
                            telos_semantic::source_index::SourceDeclarationKind::TypeAlias => "type alias",
                            telos_semantic::source_index::SourceDeclarationKind::IntrinsicType => "intrinsic type",
                        };
                        let mut sections = vec![format!("`{}` — {kind}", declaration.name)];
                        if let Some(doc) = doc.as_deref() {
                            sections.extend(hover::render_doc_record(doc));
                        }
                        return Some(Hover {
                            contents: markdown_contents(sections.join("\n\n---\n\n")),
                            range: Some(span),
                        });
                    }
                }
                telos_semantic::SemanticTargetId::Variant(variant) => {
                    let mut sections = vec![format!("`{}::{}` — variant", variant.owner.name, variant.selector.encode())];
                    if let Some(doc) = compiler
                        .editor()
                        .target_documentation(&telos_semantic::SemanticTargetId::Variant(variant.clone()))
                    {
                        sections.extend(hover::render_doc_record(doc));
                    }
                    return Some(Hover {
                        contents: markdown_contents(sections.join("\n\n---\n\n")),
                        range: Some(span),
                    });
                }
                telos_semantic::SemanticTargetId::DataComponent(component) => {
                    let name = compiler
                        .data_semantics
                        .get(&component.owner)
                        .and_then(|info| info.components.iter().find(|candidate| candidate.id == component))
                        .map(|c| c.external_label.as_deref().unwrap_or(c.local_name.as_ref()))
                        .unwrap_or("component");
                    return Some(Hover {
                        contents: markdown_contents(format!("`{}.{name}` — data component", component.owner.name)),
                        range: Some(span),
                    });
                }
                telos_semantic::SemanticTargetId::Field(field) => {
                    if let Some((name, site, doc, advisory)) = self.compiler_field_hover(request, &field)
                        && let Some(contents) = hover::render_selector_hover_with_value(&name, &[site], doc.as_deref(), advisory.as_ref())
                    {
                        return Some(Hover {
                            contents: markdown_contents(contents),
                            range: Some(span),
                        });
                    }
                }
                telos_semantic::SemanticTargetId::Binding(binding) => {
                    if let Some(contents) = self.compiler_binding_hover(request, &binding) {
                        return Some(Hover {
                            contents: markdown_contents(contents),
                            range: Some(span),
                        });
                    }
                }
                telos_semantic::SemanticTargetId::AssociatedType(requirement) => {
                    if let Some(contents) = self.compiler_associated_type_hover(request, &requirement) {
                        return Some(Hover {
                            contents: markdown_contents(contents),
                            range: Some(span),
                        });
                    }
                }
                telos_semantic::SemanticTargetId::TypeMember(member) => {
                    return Some(Hover {
                        contents: markdown_contents(format!("type member: `{}::{}`", member.owner.name, member.selector.name())),
                        range: Some(span),
                    });
                }
                telos_semantic::SemanticTargetId::ModuleBinding(symbol) => {
                    let target = telos_semantic::SemanticTargetId::ModuleBinding(symbol);
                    let definitions = compiler.editor().definition_locations(&target);
                    let [telos_semantic::SemanticDefinitionLocation::SourceSite(binding)] = definitions.as_slice() else {
                        return None;
                    };
                    if let Some(contents) = self.compiler_binding_hover(request, binding) {
                        return Some(Hover {
                            contents: markdown_contents(contents),
                            range: Some(span),
                        });
                    }
                }
                telos_semantic::SemanticTargetId::Module(module) => {
                    if let Some(uri) = self.compiler_uri_for_module(compiler, &module) {
                        let mut blocks = vec![format!("module: `{uri}`")];
                        if let Some(doc) = compiler
                            .documentation
                            .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Module(module.clone()))
                        {
                            blocks.extend(hover::render_doc_record(doc.as_ref()));
                        }
                        return Some(Hover {
                            contents: markdown_contents(blocks.join("\n\n")),
                            range: Some(span),
                        });
                    }
                }
                _ => {}
            }
        }

        None
    }
}

fn is_identifier(value: &str) -> bool {
    use telos_ast::token::Token;

    let Ok(tokens) = telos_ast::lexer::Lexer::new(value).collect::<std::result::Result<Vec<_>, _>>() else {
        return false;
    };
    matches!(tokens.as_slice(), [(_, Token::Identifier(name), end), (_, Token::Eof, _)] if name == value && *end == value.len())
}

/// Recovers semantic structure lost when a live member-access expression ends
/// at the cursor, e.g. `_client.` inside a method body. The user-facing parse
/// and diagnostics stay untouched; only the semantic snapshot sees the dot
/// replaced by a space, keeping every source range stable.
pub(crate) fn semantic_recovery_parse(text: &str, parsed: &telos_ast::parser::Parse) -> Option<telos_ast::parser::Parse> {
    if parsed.errors.is_empty() {
        return None;
    }
    let recovered_text = blank_incomplete_member_dots(text);
    if recovered_text == text {
        return None;
    }
    let candidate = telos_ast::parser::parse(&recovered_text, 0);
    (candidate.errors.len() <= parsed.errors.len() && candidate.program.statements.len() >= parsed.program.statements.len()).then_some(candidate)
}

fn blank_incomplete_member_dots(text: &str) -> String {
    #[derive(Clone, Copy, Eq, PartialEq)]
    enum LexState {
        Code { paren_depth: usize },
        String { delimiter: u8 },
    }

    let bytes = text.as_bytes();
    let mut output = bytes.to_vec();
    let mut stack = vec![LexState::Code { paren_depth: 0 }];
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        match stack.last_mut() {
            Some(LexState::String { delimiter }) => {
                let delim = *delimiter;
                if byte == b'\\' {
                    if delim == b'"' && bytes.get(index + 1) == Some(&b'(') {
                        stack.push(LexState::Code { paren_depth: 0 });
                        index += 2;
                        continue;
                    }
                    index = (index + 2).min(bytes.len());
                    continue;
                }
                if byte == delim {
                    stack.pop();
                }
                index += 1;
            }
            Some(LexState::Code { paren_depth }) => {
                if byte == b'"' || byte == b'\'' {
                    stack.push(LexState::String { delimiter: byte });
                    index += 1;
                    continue;
                }
                if byte == b'(' {
                    *paren_depth += 1;
                    index += 1;
                    continue;
                }
                if byte == b')' {
                    if *paren_depth > 0 {
                        *paren_depth -= 1;
                    } else if stack.len() > 1 {
                        stack.pop();
                    }
                    index += 1;
                    continue;
                }
                if byte == b'.' && index > 0 && is_member_receiver_byte(bytes[index - 1]) {
                    let mut next = index + 1;
                    while next < bytes.len() && matches!(bytes[next], b' ' | b'\t') {
                        next += 1;
                    }
                    if next == bytes.len()
                        || matches!(bytes[next], b'\n' | b'\r' | b';' | b'}' | b')' | b']' | b',')
                        || (bytes[next] == b'/' && bytes.get(next + 1) == Some(&b'/'))
                    {
                        output[index] = b' ';
                    }
                }
                index += 1;
            }
            None => break,
        }
    }
    String::from_utf8(output).expect("replacing ASCII bytes preserves UTF-8")
}

#[allow(dead_code)]
fn is_universe_site(site: &telos_semantic::SourceSiteId) -> bool {
    let module = match &site.owner {
        telos_semantic::SourceOwner::Module(module) => module,
        telos_semantic::SourceOwner::Callable(callable) => callable.owner.module(),
    };
    module.project == telos_modules::ProjectIdentity::Universe || telos_modules::universe_module_uri(module).is_some()
}

fn is_member_receiver_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b')' | b']')
}

fn compiler_signatures_for_call<'a>(
    compiler: &'a telos_semantic::SemanticSnapshot,
    module: &telos_modules::ModuleId,
    site: &signature_help::CallSite,
) -> Vec<&'a telos_semantic::CallableSemanticSignature> {
    let exact = compiler
        .occurrence_at(module, site.name_range.start)
        .filter(|occurrence| occurrence.occurrence.role == telos_semantic::OccurrenceRole::Call)
        .and_then(|occurrence| match occurrence.target {
            Some(telos_semantic::SemanticTargetId::Callable(callable)) => Some(callable.clone()),
            _ => None,
        });
    if let Some(callable) = exact
        && let Some(signature) = compiler.callable_signatures().get(&callable)
    {
        return vec![signature];
    }

    let Some(receiver_range) = site.receiver_range else {
        return Vec::new();
    };
    let Some(receiver) = compiler.editor().resolve_receiver_at(module, receiver_range) else {
        return Vec::new();
    };
    let Ok(selector) = telos_common::selector::Selector::try_decode_exact(&site.selector) else {
        return Vec::new();
    };
    let pattern = telos_semantic::PartialCallPattern::from_selector_prefix(&selector);
    let access = compiler.editor().access_context_at(module, site.name_range.start);
    compiler
        .editor()
        .callable_candidates(&receiver, &pattern, &access)
        .into_iter()
        .filter_map(|callable| compiler.callable_signatures().get(&callable))
        .collect()
}

/// Wraps `value` as an LSP [`HoverContents::Markup`] block of
/// [`MarkupKind::Markdown`] — the one place `hover_at` builds a [`Hover`]'s
/// contents, so every hover renders through the same markdown wrapper.
fn markdown_contents(value: String) -> HoverContents {
    HoverContents::Markup(MarkupContent {
        kind: MarkupKind::Markdown,
        value,
    })
}

/// Recursively collects every `.telos` file under `root`, skipping VCS and
/// dependency/build directories (`.git`, `target`, `node_modules`) and any
/// other hidden (dot-prefixed) directory, so a workspace scan rooted at a
/// large repo doesn't walk into unrelated, potentially huge trees.
///
/// A plain, dependency-free recursive walk (no `walkdir`) — `telos-lsp`'s
/// `Cargo.toml` intentionally carries no new dependency for this (U-LSP
/// plan, "do NOT add a new heavy dependency without checking `Cargo.toml`
/// first").
#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    /// Advertises Stage 1 + Stage 2 capabilities: full-document sync
    /// (`textDocumentSync=Full` — Stage 1 has no incremental patch logic,
    /// see [`crate::documents`]), UTF-16 `positionEncoding` (the LSP
    /// default; ADR-0056 §5, DEC-LSP-C), Stage 2's
    /// `definition_provider`/`references_provider`/
    /// `workspace_symbol_provider`, Stage 3's `completion_provider` (with
    /// `.` as a trigger character), and Stage 4's `hover_provider`.
    ///
    /// Schedules progressive workspace discovery for every root named in
    /// `params`; discovery continues on the analysis worker after this
    /// response is returned.
    ///
    /// Also advertises Stage 5's `semanticTokensProvider` (full-document
    /// only, no `range`/`delta` support yet), with the legend built by
    /// [`semantic_tokens::legend`].
    async fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        let _span = PerfSpan::start_with_counters("initialize", self.perf_counters());
        let config = ServerConfig::from_json(params.initialization_options.as_ref());
        *self.config.write().expect("server config lock poisoned") = config;
        let dynamic_watch = params
            .capabilities
            .workspace
            .as_ref()
            .and_then(|workspace| workspace.did_change_watched_files.as_ref())
            .and_then(|watch| watch.dynamic_registration)
            .unwrap_or(false);
        *self.watch_registration.write().expect("watch registration lock poisoned") = dynamic_watch;
        let snippet_support = params
            .capabilities
            .text_document
            .as_ref()
            .and_then(|td| td.completion.as_ref())
            .and_then(|c| c.completion_item.as_ref())
            .and_then(|ci| ci.snippet_support)
            .unwrap_or(true);
        *self.client_snippet_support.write().expect("snippet support lock poisoned") = snippet_support;
        let mut roots: Vec<Url> = params.workspace_folders.unwrap_or_default().into_iter().map(|folder| folder.uri).collect();
        #[allow(deprecated)]
        if let Some(root_uri) = params.root_uri {
            if !roots.contains(&root_uri) {
                roots.push(root_uri);
            }
        }
        *self.workspace_roots.write().expect("workspace root lock poisoned") = roots.clone();
        self.schedule_workspace_scan(&roots);

        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::INCREMENTAL)),
                position_encoding: Some(PositionEncodingKind::UTF16),
                definition_provider: Some(OneOf::Left(true)),
                type_definition_provider: Some(tower_lsp::lsp_types::TypeDefinitionProviderCapability::Simple(true)),
                implementation_provider: Some(tower_lsp::lsp_types::ImplementationProviderCapability::Simple(true)),
                references_provider: Some(OneOf::Left(true)),
                document_highlight_provider: Some(OneOf::Left(true)),
                document_symbol_provider: Some(OneOf::Left(true)),
                folding_range_provider: Some(tower_lsp::lsp_types::FoldingRangeProviderCapability::Simple(true)),
                selection_range_provider: Some(tower_lsp::lsp_types::SelectionRangeProviderCapability::Simple(true)),
                rename_provider: Some(OneOf::Right(tower_lsp::lsp_types::RenameOptions {
                    prepare_provider: Some(true),
                    work_done_progress_options: Default::default(),
                })),
                workspace_symbol_provider: Some(OneOf::Left(true)),
                completion_provider: Some(CompletionOptions {
                    resolve_provider: Some(true),
                    // `.` triggers member/module completion; `:` triggers `::` variant and type annotation completion.
                    trigger_characters: Some(vec![".".to_string(), ":".to_string()]),
                    ..CompletionOptions::default()
                }),
                signature_help_provider: Some(SignatureHelpOptions {
                    trigger_characters: Some(vec!["(".to_string(), ",".to_string(), ":".to_string(), "<".to_string()]),
                    retrigger_characters: Some(vec![",".to_string(), ":".to_string(), ")".to_string()]),
                    ..SignatureHelpOptions::default()
                }),
                code_action_provider: Some(tower_lsp::lsp_types::CodeActionProviderCapability::Options(
                    tower_lsp::lsp_types::CodeActionOptions {
                        code_action_kinds: Some(vec![
                            tower_lsp::lsp_types::CodeActionKind::QUICKFIX,
                            tower_lsp::lsp_types::CodeActionKind::REFACTOR,
                            tower_lsp::lsp_types::CodeActionKind::SOURCE_ORGANIZE_IMPORTS,
                        ]),
                        ..Default::default()
                    },
                )),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                inlay_hint_provider: Some(OneOf::Right(InlayHintServerCapabilities::Options(InlayHintOptions {
                    resolve_provider: Some(true),
                    ..InlayHintOptions::default()
                }))),
                semantic_tokens_provider: Some(SemanticTokensServerCapabilities::SemanticTokensOptions(SemanticTokensOptions {
                    legend: semantic_tokens::legend(),
                    range: Some(true),
                    full: Some(SemanticTokensFullOptions::Delta { delta: Some(true) }),
                    ..SemanticTokensOptions::default()
                })),
                workspace: Some(WorkspaceServerCapabilities {
                    workspace_folders: Some(WorkspaceFoldersServerCapabilities {
                        supported: Some(true),
                        change_notifications: Some(OneOf::Left(true)),
                    }),
                    ..WorkspaceServerCapabilities::default()
                }),
                ..ServerCapabilities::default()
            },
            server_info: Some(tower_lsp::lsp_types::ServerInfo {
                name: "telos-lsp".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
        })
    }

    /// Logs that the server is ready and starts consuming worker events.
    async fn initialized(&self, _params: InitializedParams) {
        let _span = PerfSpan::start_with_counters("initialized", self.perf_counters());
        if let Some(mut events) = self.analysis_events.lock().expect("analysis events lock poisoned").take() {
            let client = self.client.clone();
            let closed_sources = self.closed_sources.clone();
            let inlay_refresh = self.inlay_refresh.clone();
            let semantic_token_refresh = self.semantic_token_refresh.clone();
            let counters = self.perf_counters();
            let documents = self.documents.clone();
            let publication = self.analysis.publication_handle();
            tokio::spawn(async move {
                while let Some(event) = events.recv().await {
                    match event {
                        AnalysisEvent::WorkspaceFileIndexed { uri, text: _, revision: _ } => {
                            let source = closed_sources.read().expect("closed source cache lock poisoned").get(&uri).cloned();
                            let Some(source) = source else { continue };
                            let mut cache = closed_sources.write().expect("closed source cache lock poisoned");
                            cache.insert(uri, source);
                        }
                        AnalysisEvent::WorkspaceFileRemoved { uri } => {
                            let mut cache = closed_sources.write().expect("closed source cache lock poisoned");
                            cache.remove(&uri);
                        }
                        AnalysisEvent::Published { effects, .. } => {
                            let compiler_snapshot = publication.load();
                            for uri in documents.open_uris() {
                                let affected = compiler_snapshot.as_ref().is_none_or(|snapshot| {
                                    compiler_module_for_uri(snapshot, &uri)
                                        .is_none_or(|module| effects.diagnostic_modules.iter().any(|affected| affected == module))
                                });
                                if !affected {
                                    continue;
                                }
                                let Some(publication) = combined_diagnostics_for(&documents, compiler_snapshot.as_deref(), &uri) else {
                                    continue;
                                };
                                client.publish_diagnostics(uri, publication.diagnostics, publication.version).await;
                            }
                            if effects.inlay_hints_changed && inlay_refresh.request() {
                                let client = client.clone();
                                let refresh = inlay_refresh.clone();
                                counters.inlay_refresh_requests.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                tokio::spawn(async move {
                                    loop {
                                        let _ = client.inlay_hint_refresh().await;
                                        if !refresh.finished_refresh() {
                                            break;
                                        }
                                    }
                                });
                            }
                            if effects.semantic_tokens_changed && semantic_token_refresh.request() {
                                let client = client.clone();
                                let refresh = semantic_token_refresh.clone();
                                counters.semantic_token_refresh_requests.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                tokio::spawn(async move {
                                    loop {
                                        let _ = client.semantic_tokens_refresh().await;
                                        if !refresh.finished_refresh() {
                                            break;
                                        }
                                    }
                                });
                            }
                        }
                        AnalysisEvent::Status(status) => {
                            client.send_notification::<AnalysisStatusNotification>(status).await;
                        }
                        AnalysisEvent::Log(log) => {
                            client.send_notification::<crate::analysis_log::AnalysisLogNotification>(*log).await;
                        }
                        AnalysisEvent::Error { message } => {
                            client.log_message(MessageType::ERROR, message).await;
                        }
                        AnalysisEvent::StaleBatchDiscarded { .. } => {}
                    }
                }
            });
        }
        self.client.log_message(MessageType::INFO, "telos-lsp initialized").await;
        if !*self.watch_registration.read().expect("watch registration lock poisoned") {
            return;
        }
        let source_glob = format!("**/*{SOURCE_SUFFIX}");
        let package_root_glob = format!("**/{PACKAGE_ROOT_FILE}");
        let _ = self
            .client
            .register_capability(vec![Registration {
                id: "telos-ph-source-watch".to_string(),
                method: "workspace/didChangeWatchedFiles".to_string(),
                register_options: Some(serde_json::json!({
                    "watchers": [
                        { "globPattern": source_glob },
                        { "globPattern": package_root_glob }
                    ]
                })),
            }])
            .await;
    }

    /// Applies changed settings and refreshes semantic analysis when configuration changes.
    async fn did_change_configuration(&self, params: DidChangeConfigurationParams) {
        let new_config = ServerConfig::from_json(Some(&params.settings));
        let (old_analysis_config, old_hint_config) = {
            let current = self.config.read().expect("server config lock poisoned");
            (current.analysis_config(), current.inlay_hint_config.clone())
        };
        let new_analysis_config = new_config.analysis_config();
        let hint_changed = old_hint_config != new_config.inlay_hint_config;
        *self.config.write().expect("server config lock poisoned") = new_config;

        if old_analysis_config != new_analysis_config {
            let roots = self.workspace_roots.read().expect("workspace root lock poisoned").clone();
            self.schedule_workspace_scan(&roots);
        }
        if hint_changed {
            let _ = self.client.inlay_hint_refresh().await;
        }
    }

    /// Refreshes semantic/index state when workspace folders are added or removed.
    async fn did_change_workspace_folders(&self, params: DidChangeWorkspaceFoldersParams) {
        for folder in &params.event.removed {
            self.remove_workspace_root(&folder.uri);
        }
        let roots = {
            let mut roots = self.workspace_roots.write().expect("workspace root lock poisoned");
            roots.retain(|root| !params.event.removed.iter().any(|folder| folder.uri == *root));
            for folder in &params.event.added {
                if !roots.contains(&folder.uri) {
                    roots.push(folder.uri.clone());
                }
            }
            roots.clone()
        };
        self.schedule_workspace_scan(&roots);
    }

    /// Refreshes closed-file contributions for watched `.telos` changes.
    ///
    /// An open document's live buffer is authoritative. Filesystem watcher
    /// traffic for that URI must not supersede, cancel, or remove its pending
    /// semantic publication; close handling explicitly refreshes disk state.
    async fn did_change_watched_files(&self, params: DidChangeWatchedFilesParams) {
        let mut removals = Vec::new();
        let mut refreshes = Vec::new();
        for change in params.changes {
            if change.uri.to_file_path().is_err() {
                continue;
            }
            if self.documents.snapshot(&change.uri).is_some() {
                continue;
            }
            if change.typ == FileChangeType::DELETED {
                self.closed_sources.write().expect("closed source cache lock poisoned").remove(&change.uri);
                removals.push(change.uri.clone());
            } else {
                refreshes.push(DiskRefresh { uri: change.uri });
            }
        }
        self.analysis.enqueue_file_mutations(removals, refreshes);
    }

    /// Reports readiness to shut down.
    async fn shutdown(&self) -> Result<()> {
        self.analysis.shutdown();
        Ok(())
    }

    /// Parses the newly-opened document, publishes its diagnostics, and
    /// refreshes its slice of the workspace index (via
    /// `Self::publish_diagnostics_for`).
    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let _span = PerfSpan::start_with_counters("did_open_source_parse", self.perf_counters());
        let uri = params.text_document.uri;
        let version = params.text_document.version;
        self.analysis.mark_open(uri.clone());
        self.closed_sources.write().expect("closed source cache lock poisoned").remove(&uri);
        self.documents.open_or_update_versioned(uri.clone(), params.text_document.text, Some(version));
        if let Some((revision, text, program)) = self.documents.with_document(&uri, |doc| {
            let recovered = semantic_recovery_parse(doc.text.as_ref(), &doc.parse);
            let program = recovered.map(|p| p.program).unwrap_or_else(|| doc.parse.program.clone());
            self.cache_source(uri.clone(), doc.text.clone());
            (doc.revision, doc.text.clone(), program)
        }) {
            self.update_semantic_for_source(&uri, revision, text, program);
        }
        self.publish_diagnostics_for(uri, Some(version)).await;
    }

    /// Reparses the document from the latest full-text change event,
    /// republishes its diagnostics, and refreshes its slice of the
    /// workspace index — so the index tracks the live/unsaved buffer, not
    /// just what's on disk (plan "Build order" step 3).
    ///
    /// Sync mode is `Full` (see [`initialize`](Self::initialize)), so the
    /// **last** entry in `content_changes` carries the complete new text;
    /// earlier entries (there should be at most one) are ignored.
    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let _span = PerfSpan::start_with_counters("did_change_source_parse", self.perf_counters());
        let uri = params.text_document.uri;
        let version = params.text_document.version;
        let Some((revision, text, deltas)) = self.documents.apply_incremental_changes(&uri, params.content_changes, Some(version)) else {
            return;
        };
        if !deltas.is_empty() {
            if let Some(cached) = self.cached_hints.lock().expect("cached hints lock poisoned").get_mut(&uri) {
                cached.pending_deltas.extend(deltas);
            }
        }
        self.analysis.mark_open(uri.clone());
        self.cache_source(uri.clone(), Arc::clone(&text));
        if crate::source_transport::source_location_for_uri(&uri).is_some() {
            self.analysis.enqueue_raw_file_update(uri.clone(), revision, text);
        }
        self.publish_diagnostics_for(uri, Some(version)).await;
    }

    /// Drops the closed document from the store and clears its diagnostics.
    ///
    /// The document's contribution to the workspace index is **not**
    /// removed here: an index entry survives a close, tracking the file's
    /// last-known (on-disk) content, until either it is reopened and
    /// reparsed, or the workspace is rescanned. Closing a buffer is not the
    /// same as deleting the file.
    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;
        self.semantic_tokens.lock().expect("semantic token cache lock poisoned").remove(&uri);
        self.cached_hints.lock().expect("cached hints lock poisoned").remove(&uri);
        self.signature_states
            .lock()
            .expect("signature state lock poisoned")
            .retain(|(cached_uri, _), _| cached_uri != &uri);
        self.documents.close(&uri);
        self.analysis.mark_closed(&uri);
        let _revision = self.documents.bump_revision(&uri);
        if uri.to_file_path().is_ok() {
            self.analysis.enqueue_disk_refresh(uri.clone());
        } else if builtin_module_from_uri(&uri).is_none() {
            self.remove_indexed_file(&uri);
        }
        self.client.publish_diagnostics(uri, Vec::new(), None).await;
    }

    /// Resolves the selector under the cursor
    /// (`Self::selector_at_position`) and returns every recorded
    /// definition site for it, mapped to LSP [`Location`]s
    /// (`Self::occurrences_to_locations`).
    ///
    /// Returns `Ok(None)` if the cursor sits on no selector-bearing node, or
    /// the selector has no recorded definition (e.g. a builtin Universe class
    /// method — the index only covers user `.telos` source; `core-table.json`
    /// lookup is a later stage, plan DEC-LSP-B).
    async fn goto_definition(&self, params: GotoDefinitionParams) -> Result<Option<GotoDefinitionResponse>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        let uri_str = uri.to_string();
        self.run_isolated("definition", &uri_str, || {
            let request = self.request_context(&uri)?;
            let offset = request.document.line_index.offset(position);
            let target = self.compiler_target_at_request(&request, offset)?;
            let compiler = request.compiler.as_deref()?;
            let mut locations = if let Some(module) = request.compiler_module() {
                crate::navigation::route_aware_definition_targets(compiler, module, offset, &target)
                    .into_iter()
                    .flat_map(|t| self.compiler_target_locations(compiler, &t))
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            if locations.is_empty() {
                locations = self.compiler_target_locations(compiler, &target);
            }
            (!locations.is_empty()).then_some(GotoDefinitionResponse::Array(locations))
        })
        .await
    }

    async fn goto_type_definition(
        &self,
        params: tower_lsp::lsp_types::request::GotoTypeDefinitionParams,
    ) -> Result<Option<tower_lsp::lsp_types::request::GotoTypeDefinitionResponse>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        let uri_str = uri.to_string();
        self.run_isolated("typeDefinition", &uri_str, || {
            let request = self.request_context(&uri)?;
            let compiler = request.compiler.as_deref()?;
            let module = request.compiler_module()?;
            let offset = request.document.line_index.offset(position);
            let targets = crate::navigation::type_definition_targets(compiler, module, offset);
            let mut locations = Vec::new();
            for target in targets {
                locations.extend(self.compiler_target_locations(compiler, &target));
            }
            locations.sort_by_key(|a| (a.uri.as_str().to_owned(), a.range.start.line, a.range.start.character));
            locations.dedup();
            (!locations.is_empty()).then_some(GotoDefinitionResponse::Array(locations))
        })
        .await
    }

    async fn goto_implementation(
        &self,
        params: tower_lsp::lsp_types::request::GotoImplementationParams,
    ) -> Result<Option<tower_lsp::lsp_types::request::GotoImplementationResponse>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        let uri_str = uri.to_string();
        self.run_isolated("implementation", &uri_str, || {
            let request = self.request_context(&uri)?;
            let compiler = request.compiler.as_deref()?;
            let offset = request.document.line_index.offset(position);
            let target = self.compiler_target_at_request(&request, offset)?;
            let mut mapper = SnapshotLocationMapper::new_with_counters_and_cache(compiler, self.perf_counters(), self.line_index_cache.clone());
            let locations = crate::navigation::implementation_locations(compiler, &target, |site| mapper.site_location(site));
            (!locations.is_empty()).then_some(GotoDefinitionResponse::Array(locations))
        })
        .await
    }

    async fn document_symbol(&self, params: tower_lsp::lsp_types::DocumentSymbolParams) -> Result<Option<tower_lsp::lsp_types::DocumentSymbolResponse>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri_str = params.text_document.uri.to_string();
        self.run_isolated("documentSymbol", &uri_str, || {
            let request = self.request_context(&params.text_document.uri)?;
            let symbols = crate::navigation::document_symbols(&request.document);
            Some(tower_lsp::lsp_types::DocumentSymbolResponse::Nested(symbols))
        })
        .await
    }

    async fn document_highlight(&self, params: tower_lsp::lsp_types::DocumentHighlightParams) -> Result<Option<Vec<tower_lsp::lsp_types::DocumentHighlight>>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        let uri_str = uri.to_string();
        self.run_isolated("documentHighlight", &uri_str, || {
            let request = self.request_context(&uri)?;
            let compiler = request.compiler.as_deref()?;
            let module = request.compiler_module()?;
            let offset = request.document.line_index.offset(position);
            Some(crate::navigation::document_highlights(compiler, &request.document, module, offset))
        })
        .await
    }

    async fn folding_range(&self, params: tower_lsp::lsp_types::FoldingRangeParams) -> Result<Option<Vec<tower_lsp::lsp_types::FoldingRange>>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri_str = params.text_document.uri.to_string();
        self.run_isolated("foldingRange", &uri_str, || {
            let request = self.request_context(&params.text_document.uri)?;
            Some(crate::navigation::folding_ranges(&request.document))
        })
        .await
    }

    async fn selection_range(&self, params: tower_lsp::lsp_types::SelectionRangeParams) -> Result<Option<Vec<tower_lsp::lsp_types::SelectionRange>>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri_str = params.text_document.uri.to_string();
        self.run_isolated("selectionRange", &uri_str, || {
            let request = self.request_context(&params.text_document.uri)?;
            Some(crate::navigation::selection_ranges(&request.document, params.positions))
        })
        .await
    }

    /// Resolves the selector under the cursor and returns every recorded
    /// send-site reference to it, mapped to LSP [`Location`]s. Includes the
    /// definition site(s) too when `context.include_declaration` is set
    /// (the LSP `references` convention).
    async fn references(&self, params: ReferenceParams) -> Result<Option<Vec<Location>>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;
        let uri_str = uri.to_string();
        self.run_isolated("references", &uri_str, || {
            let request = self.request_context(&uri)?;
            let offset = request.document.line_index.offset(position);
            let target = self.compiler_target_at_request(&request, offset)?;
            let compiler = request.compiler.as_deref()?;
            let locations = self.compiler_reference_locations(compiler, &target, params.context.include_declaration);
            (!locations.is_empty()).then_some(locations)
        })
        .await
    }

    async fn prepare_rename(&self, params: TextDocumentPositionParams) -> Result<Option<PrepareRenameResponse>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document.uri;
        let position = params.position;
        let uri_str = uri.to_string();
        self.run_isolated("prepareRename", &uri_str, || {
            let request = self.request_context(&uri)?;
            if !matches!(request.source_match, SourceMatch::Exact) {
                return None;
            }
            let offset = request.document.line_index.offset(position);
            let target = self.compiler_target_at_request(&request, offset)?;
            let compiler = request.compiler.as_deref()?;
            if crate::navigation::validate_rename_target(compiler, &target).is_err() {
                return None;
            }
            let definitions = compiler.editor().definition_locations(&target);
            let [telos_semantic::SemanticDefinitionLocation::SourceSite(_)] = definitions.as_slice() else {
                return None;
            };
            let module = request.compiler_module()?;
            let occurrence = compiler.occurrence_at(module, offset)?;
            let range = request
                .document
                .line_index
                .range(occurrence.occurrence.range.start..occurrence.occurrence.range.end);
            let placeholder = request.document.text.get(occurrence.occurrence.range.start..occurrence.occurrence.range.end)?;
            if placeholder.is_empty() {
                return None;
            }
            Some(PrepareRenameResponse::RangeWithPlaceholder {
                range,
                placeholder: placeholder.to_owned(),
            })
        })
        .await
    }

    async fn rename(&self, params: RenameParams) -> Result<Option<WorkspaceEdit>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;
        let uri_str = uri.to_string();
        self.run_isolated("rename", &uri_str, || {
            let request = self.request_context(&uri)?;
            if !matches!(request.source_match, SourceMatch::Exact) || !is_identifier(&params.new_name) {
                return None;
            }
            let offset = request.document.line_index.offset(position);
            let target = self.compiler_target_at_request(&request, offset)?;
            let compiler = request.compiler.as_deref()?;
            if crate::navigation::validate_rename_target(compiler, &target).is_err() {
                return None;
            }
            let definitions = compiler.editor().definition_locations(&target);
            let [telos_semantic::SemanticDefinitionLocation::SourceSite(_)] = definitions.as_slice() else {
                return None;
            };

            let mut sites = compiler.editor().reference_sites(&target);
            sites.extend(compiler.editor().definition_sites(&target).iter().cloned());
            if let telos_semantic::SemanticTargetId::Callable(callable) = &target
                && let Some(paired) = crate::navigation::paired_accessor_callable(compiler, callable)
            {
                let paired_target = telos_semantic::SemanticTargetId::Callable(paired);
                if crate::navigation::validate_rename_target(compiler, &paired_target).is_ok() {
                    sites.extend(compiler.editor().reference_sites(&paired_target));
                    sites.extend(compiler.editor().definition_sites(&paired_target).iter().cloned());
                }
            }
            sites.sort();
            sites.dedup();
            if sites.is_empty() {
                return None;
            }
            let mut mapper = SnapshotLocationMapper::new_with_counters_and_cache(compiler, self.perf_counters(), self.line_index_cache.clone());
            let mut changes: HashMap<Url, Vec<TextEdit>> = HashMap::new();
            let mut seen = BTreeSet::new();
            for site in sites {
                let Some(location) = mapper.site_location(&site) else { continue };
                let key = (
                    location.uri.to_string(),
                    location.range.start.line,
                    location.range.start.character,
                    location.range.end.line,
                    location.range.end.character,
                );
                if seen.insert(key) {
                    changes.entry(location.uri).or_default().push(TextEdit {
                        range: location.range,
                        new_text: params.new_name.clone(),
                    });
                }
            }
            if changes.is_empty() {
                return None;
            }
            for edits in changes.values_mut() {
                edits.sort_by_key(|edit| (edit.range.start.line, edit.range.start.character, edit.range.end.line, edit.range.end.character));
            }
            Some(WorkspaceEdit {
                changes: Some(changes),
                document_changes: None,
                change_annotations: None,
            })
        })
        .await
    }

    /// Answers `workspace/symbol` from compiler-owned source declarations
    /// whose names contain `params.query`.
    async fn symbol(&self, params: WorkspaceSymbolParams) -> Result<Option<Vec<SymbolInformation>>> {
        let query = params.query.clone();
        self.run_isolated("workspace/symbol", &query, || {
            let symbols = self
                .analysis
                .snapshot()
                .map(|compiler| self.compiler_workspace_symbols(&compiler, &params.query))
                .unwrap_or_default();
            Some(symbols)
        })
        .await
    }

    /// Answers `textDocument/completion` (Stage 3): receiver-aware member
    /// completion.
    ///
    /// Resolves the receiver under the cursor through the semantic database,
    /// then renders live source/native selectors as snippet completion items.
    /// Unknown receivers use the bounded live workspace surface.
    ///
    /// Returns `Ok(None)` if the document is not open.
    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let _span = PerfSpan::start_with_counters("completion", self.perf_counters());
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;
        let Some(mut request) = self.request_context(&uri) else { return Ok(None) };
        if !matches!(request.source_match, SourceMatch::Exact) && crate::source_transport::source_location_for_uri(&uri).is_some() {
            let updated_snapshot = self
                .analysis
                .wait_for_exact_source(&uri, request.document.text.as_ref(), std::time::Duration::from_millis(250))
                .await;
            request = RequestContext::new(request.document, updated_snapshot, &uri);
        }
        let uri_str = uri.to_string();
        self.run_isolated("completion", &uri_str, || {
            let offset = request.document.line_index.offset(position);
            let privileged = false;
            let cfg = self.config.read().expect("server config lock poisoned").clone();
            let show_operators = cfg.show_operators;
            let client_snippet_support = *self.client_snippet_support.read().expect("snippet support lock poisoned");
            let snippet_mode = if client_snippet_support {
                cfg.snippet_mode
            } else {
                completion::CallableSnippetMode::None
            };
            let double_colon = completion::double_colon_target_at(&request.document.text, offset);
            let is_type_colon = completion::is_type_annotation_position(&request.document.text, offset);
            if params.context.as_ref().and_then(|c| c.trigger_character.as_deref()) == Some(":") && double_colon.is_none() && !is_type_colon {
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: Vec::new(),
                })));
            }
            let line_prefix = request.document.text[..offset].rsplit('\n').next().unwrap_or_default();
            if let Some(items) = completion::cli_attributes(line_prefix) {
                return Ok(Some(CompletionResponse::List(CompletionList { is_incomplete: false, items })));
            }
            let import_context = crate::import_completion::detect_import_context(line_prefix);
            let items = if let Some(context) = import_context {
                match (request.compiler.as_deref(), request.compiler_module(), request.source_match) {
                    (Some(compiler), Some(module), SourceMatch::Exact) => crate::import_completion::import_completions(compiler, module, &context),
                    _ => Vec::new(),
                }
            } else if let (Some(compiler), Some(module)) = (request.compiler.as_deref(), request.compiler_module())
                && matches!(request.source_match, SourceMatch::Exact)
            {
                let resolved = self.compiler_receiver(&request, position);
                let module_receiver = completion::target_at_snapshot(&request.document, position)
                    .and_then(|target| compiler.editor().resolve_module_receiver_at(module, target.receiver_range));
                let lexical_class = self.compiler_callable_owner_at(compiler, module, offset);
                completion::compiler_contextual_completions(
                    compiler,
                    completion::CompilerCompletionContext {
                        resolved: resolved.as_ref(),
                        module_receiver: module_receiver.as_ref(),
                        lexical_class: lexical_class.as_ref(),
                        privileged,
                        show_operators,
                        module,
                        text: &request.document.text,
                        offset,
                        type_kind_position: completion::is_generic_kind_position(&request.document.parse.program, offset),
                        snippet_mode,
                        excluded_modules: &cfg.excluded_modules,
                        client_commands: &cfg.client_commands,
                        expected_type: None,
                        generation: compiler.generation,
                    },
                )
            } else if let (Some(compiler), Some(module)) = (request.compiler.as_deref(), request.compiler_module())
                && double_colon.is_some()
            {
                let lexical_class = self.compiler_callable_owner_at(compiler, module, offset);
                completion::compiler_contextual_completions(
                    compiler,
                    completion::CompilerCompletionContext {
                        resolved: None,
                        module_receiver: None,
                        lexical_class: lexical_class.as_ref(),
                        privileged,
                        show_operators,
                        module,
                        text: &request.document.text,
                        offset,
                        type_kind_position: false,
                        snippet_mode,
                        excluded_modules: &cfg.excluded_modules,
                        client_commands: &cfg.client_commands,
                        expected_type: None,
                        generation: compiler.generation,
                    },
                )
            } else if let (Some(compiler), Some(module), Some(target)) = (
                request.compiler.as_deref(),
                request.compiler_module(),
                completion::target_at_snapshot(&request.document, position),
            ) && compiler
                .sources
                .get(module)
                .and_then(|published| published.text.get(target.receiver_range.start..target.receiver_range.end))
                == request.document.text.get(target.receiver_range.start..target.receiver_range.end)
            {
                let resolved = compiler.editor().resolve_receiver_at(module, target.receiver_range);
                let module_receiver = compiler.editor().resolve_module_receiver_at(module, target.receiver_range);
                let lexical_class = self.compiler_callable_owner_at(compiler, module, target.receiver_range.start);
                completion::compiler_contextual_completions(
                    compiler,
                    completion::CompilerCompletionContext {
                        resolved: resolved.as_ref(),
                        module_receiver: module_receiver.as_ref(),
                        lexical_class: lexical_class.as_ref(),
                        privileged,
                        show_operators,
                        module,
                        text: &request.document.text,
                        offset,
                        type_kind_position: completion::is_generic_kind_position(&request.document.parse.program, offset),
                        snippet_mode,
                        excluded_modules: &cfg.excluded_modules,
                        client_commands: &cfg.client_commands,
                        expected_type: None,
                        generation: compiler.generation,
                    },
                )
            } else {
                completion::syntax_visible_completions(&request.document.parse.program, &request.document.text, offset)
            };
            Ok(Some(CompletionResponse::List(CompletionList { is_incomplete: false, items })))
        })
        .await?
    }

    /// Lazily resolves documentation and details for a completion item.
    async fn completion_resolve(&self, mut item: tower_lsp::lsp_types::CompletionItem) -> Result<tower_lsp::lsp_types::CompletionItem> {
        let _interactive = self.analysis.notify_interactive_request();
        let label = item.label.clone();
        self.run_isolated("completionItem/resolve", &label, || {
            let Some(data) = item.data.clone() else {
                return item;
            };
            let Ok(payload) = serde_json::from_value::<completion::CompletionResolveData>(data) else {
                return item;
            };
            if let Some(compiler) = self.analysis.snapshot() {
                let rendered = if let Some(owner_name) = payload.owner.as_deref() {
                    let callable_doc = compiler
                        .callable_signatures()
                        .iter()
                        .find(|(c, _)| c.owner.try_declaration().is_some_and(|d| d.name.as_ref() == owner_name) && c.selector.encode() == payload.symbol)
                        .and_then(|(c, _)| compiler.editor().callable_documentation(c));
                    if let Some(doc) = callable_doc {
                        hover::render_doc_record(doc).join("\n\n")
                    } else if let Some(decl) = compiler.surfaces.keys().find(|d| d.name.as_ref() == owner_name) {
                        let field_doc = compiler
                            .surfaces
                            .get(decl)
                            .and_then(|s| {
                                let inst_field = telos_semantic::identity::FieldId {
                                    owner: decl.clone(),
                                    side: telos_semantic::DispatchSide::Instance,
                                    name: payload.symbol.as_str().into(),
                                };
                                s.instance.get_field(&payload.symbol).map(|_| inst_field)
                            })
                            .and_then(|field| {
                                compiler
                                    .documentation
                                    .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Field(field))
                            });
                        let variant_doc = compiler
                            .enum_semantics
                            .enum_info(decl)
                            .and_then(|info| info.variants.iter().find(|v| v.selector.encode() == payload.symbol))
                            .and_then(|variant| {
                                compiler
                                    .documentation
                                    .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Variant((*variant).clone()))
                            });
                        let decl_doc = if payload.symbol == owner_name {
                            compiler
                                .documentation
                                .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Declaration(decl.clone()))
                        } else {
                            None
                        };
                        field_doc
                            .or(variant_doc)
                            .or(decl_doc)
                            .map(|d| hover::render_doc_record(d.as_ref()).join("\n\n"))
                            .unwrap_or_default()
                    } else {
                        // Module-qualified functions or declarations (`owner_name` is a module segment)
                        let module_fn_doc = compiler
                            .callable_signatures()
                            .iter()
                            .find(|(c, _)| {
                                c.is_module_function()
                                    && c.module().path.to_string().rsplit('.').next() == Some(owner_name)
                                    && c.selector.encode() == payload.symbol
                            })
                            .and_then(|(c, _)| compiler.editor().callable_documentation(c));
                        if let Some(doc) = module_fn_doc {
                            hover::render_doc_record(doc).join("\n\n")
                        } else {
                            String::new()
                        }
                    }
                } else {
                    // Unqualified targets: declarations (classes, data, enums, traits, aliases), module functions, or modules.
                    let decl_doc = compiler
                        .declarations
                        .iter()
                        .map(|(d, _)| d)
                        .chain(compiler.trait_headers.iter().map(|(d, _)| d))
                        .chain(compiler.type_aliases.iter().map(|(d, _)| d))
                        .find(|d| d.name.as_ref() == payload.symbol)
                        .and_then(|decl| {
                            compiler
                                .documentation
                                .get_arc(&telos_semantic::documentation::DocumentationOwnerId::Declaration(decl.clone()))
                        });
                    if let Some(doc) = decl_doc {
                        hover::render_doc_record(doc.as_ref()).join("\n\n")
                    } else if let Some(doc) = compiler
                        .callable_signatures()
                        .iter()
                        .find(|(c, _)| c.is_module_function() && c.selector.encode() == payload.symbol)
                        .and_then(|(c, _)| compiler.editor().callable_documentation(c))
                    {
                        hover::render_doc_record(doc).join("\n\n")
                    } else if let Some(doc) = compiler.documentation.iter().find_map(|(owner, record)| match owner {
                        telos_semantic::documentation::DocumentationOwnerId::Module(module)
                            if module.path.to_string().rsplit('.').next() == Some(payload.symbol.as_str()) =>
                        {
                            Some(record)
                        }
                        _ => None,
                    }) {
                        hover::render_doc_record(doc).join("\n\n")
                    } else {
                        String::new()
                    }
                };
                if !rendered.is_empty() {
                    item.documentation = Some(tower_lsp::lsp_types::Documentation::MarkupContent(MarkupContent {
                        kind: MarkupKind::Markdown,
                        value: rendered,
                    }));
                }
            }
            // Never emit empty `additional_text_edits: Some(vec![])`.
            if item.additional_text_edits.as_ref().is_some_and(Vec::is_empty) {
                item.additional_text_edits = None;
            }
            item
        })
        .await
    }

    /// Answers `textDocument/codeAction` with compiler diagnostic fixes and targeted assists.
    async fn code_action(&self, params: tower_lsp::lsp_types::CodeActionParams) -> Result<Option<tower_lsp::lsp_types::CodeActionResponse>> {
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document.uri;
        let uri_str = uri.to_string();
        self.run_isolated("codeAction", &uri_str, || {
            let request = self.request_context(&uri)?;
            Some(crate::code_actions::code_actions_for_request(&request, &uri, params.range))
        })
        .await
    }

    /// Answers `textDocument/hover` (Stage 4). See `Self::hover_at` for the
    /// resolution/composition logic; this is a thin `async` shim over it.
    /// Cross-file source metadata comes from the worker-maintained cache, so
    /// this request never performs disk I/O or waits for semantic analysis.
    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let _span = PerfSpan::start_with_counters("hover", self.perf_counters());
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.hover_at(&uri, position))) {
            Ok(result) => Ok(result),
            Err(_) => {
                self.client
                    .log_message(MessageType::ERROR, format!("internal panic during hover for `{uri}`"))
                    .await;
                Err(tower_lsp::jsonrpc::Error::internal_error())
            }
        }
    }

    /// Answers `textDocument/signatureHelp` from the pinned read-only snapshot,
    /// waiting up to 150 ms for an exact publication when stale.
    async fn signature_help(&self, params: SignatureHelpParams) -> Result<Option<SignatureHelp>> {
        let _span = PerfSpan::start_with_counters("signature_help", self.perf_counters());
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        let previous = params
            .context
            .as_ref()
            .and_then(|c| c.active_signature_help.as_ref())
            .and_then(|h| h.active_signature)
            .map(|idx| idx as usize);
        let Some(mut request) = self.request_context(&uri) else {
            return Ok(None);
        };
        if !matches!(request.source_match, SourceMatch::Exact) && crate::source_transport::source_location_for_uri(&uri).is_some() {
            let updated_snapshot = self
                .analysis
                .wait_for_exact_source(&uri, request.document.text.as_ref(), std::time::Duration::from_millis(150))
                .await;
            request = RequestContext::new(request.document, updated_snapshot, &uri);
        }
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.signature_help_at_request(&request, &uri, position, previous)
        })) {
            Ok(result) => Ok(result),
            Err(_) => {
                self.client
                    .log_message(MessageType::ERROR, format!("internal panic during signatureHelp for `{uri}`"))
                    .await;
                Err(tower_lsp::jsonrpc::Error::internal_error())
            }
        }
    }

    /// Answers standard inlay-hint requests from the live semantic database.
    async fn inlay_hint(&self, params: InlayHintParams) -> Result<Option<Vec<InlayHint>>> {
        let _span = PerfSpan::start_with_counters("inlay", self.perf_counters());
        let _interactive = self.analysis.notify_interactive_request();
        let uri = params.text_document.uri.clone();
        let uri_str = uri.to_string();
        self.run_isolated("inlayHint", &uri_str, || {
            let config = self.config.read().expect("server config lock poisoned").clone();
            let request = self.request_context(&uri)?;
            let hints = match request.source_match {
                SourceMatch::Exact => {
                    let anchored = if let Some(compiler) = request.compiler.as_deref() {
                        let mut mapper = SnapshotLocationMapper::new_with_counters_and_cache(compiler, self.perf_counters(), self.line_index_cache.clone());
                        crate::inlay_hints::hints_for_request_with_config_and_mapper(
                            &request,
                            params.range,
                            &config.inlay_hint_config,
                            self.parity.as_ref(),
                            |decl_name| {
                                let decl = compiler.surfaces.keys().find(|d| d.name.as_ref() == decl_name).cloned()?;
                                let def_sites = compiler.editor().definition_sites(&telos_semantic::SemanticTargetId::Declaration(decl));
                                def_sites.first().and_then(|site| mapper.site_location(site))
                            },
                        )
                    } else {
                        crate::inlay_hints::anchored_hints_for_request_with_parity(
                            &request,
                            params.range,
                            config.inlay_hints,
                            config.suppress_obvious,
                            self.parity.as_ref(),
                        )
                    };
                    let rendered = anchored.iter().map(|entry| entry.hint.clone()).collect();
                    if let Some(compiler) = request.compiler.as_deref() {
                        self.cached_hints.lock().expect("cached hints lock poisoned").insert(
                            uri,
                            crate::inlay_hints::CachedHintState {
                                snapshot_generation: compiler.generation,
                                snapshot_revision: request.document.revision,
                                hints: anchored,
                                pending_deltas: Vec::new(),
                            },
                        );
                    }
                    rendered
                }
                SourceMatch::Stale => self
                    .cached_hints
                    .lock()
                    .expect("cached hints lock poisoned")
                    .get(&uri)
                    .map(|state| crate::inlay_hints::shift_cached_hints(state, &request.document.line_index, params.range))
                    .unwrap_or_default(),
                SourceMatch::Unmapped => Vec::new(),
            };
            Some(hints)
        })
        .await
    }

    async fn inlay_hint_resolve(&self, hint: InlayHint) -> Result<InlayHint> {
        self.run_isolated("inlayHint/resolve", "hint", || {
            if let Some(snapshot) = self.analysis.snapshot() {
                crate::inlay_hints::resolve_inlay_hint(&snapshot, hint)
            } else {
                hint
            }
        })
        .await
    }

    /// Answers `textDocument/semanticTokens/full` (Stage 5).
    async fn semantic_tokens_full(&self, params: SemanticTokensParams) -> Result<Option<SemanticTokensResult>> {
        let uri = params.text_document.uri;
        let uri_str = uri.to_string();
        self.run_isolated("semanticTokens/full", &uri_str, || {
            let Some(request) = self.request_context(&uri) else { return Ok(None) };
            let cached = self.semantic_tokens_for_request(&request);
            if self.documents.snapshot(&uri).is_some_and(|latest| latest.revision != request.document.revision) {
                return Err(tower_lsp::jsonrpc::Error::request_cancelled());
            }
            Ok(Some(SemanticTokensResult::Tokens(tower_lsp::lsp_types::SemanticTokens {
                result_id: Some(cached.result_id),
                data: cached.data,
            })))
        })
        .await?
    }

    /// Answers `textDocument/semanticTokens/full/delta` from the same cached
    /// token vector used by the full request.
    async fn semantic_tokens_full_delta(&self, params: SemanticTokensDeltaParams) -> Result<Option<SemanticTokensFullDeltaResult>> {
        let uri = params.text_document.uri;
        let uri_str = uri.to_string();
        self.run_isolated("semanticTokens/full/delta", &uri_str, || {
            let Some(request) = self.request_context(&uri) else { return Ok(None) };
            let previous = self
                .semantic_tokens
                .lock()
                .expect("semantic token cache lock poisoned")
                .get(&uri)
                .and_then(|entry| (entry.result_id == params.previous_result_id).then(|| (entry.data.clone(), entry.result_id.clone())));
            let cached = self.semantic_tokens_for_request(&request);
            if self.documents.snapshot(&uri).is_some_and(|latest| latest.revision != request.document.revision) {
                return Err(tower_lsp::jsonrpc::Error::request_cancelled());
            }
            let result = match previous {
                Some((_, result_id)) if result_id == cached.result_id => SemanticTokensFullDeltaResult::TokensDelta(SemanticTokensDelta {
                    result_id: Some(result_id),
                    edits: Vec::new(),
                }),
                Some((prev_data, _)) => SemanticTokensFullDeltaResult::TokensDelta(SemanticTokensDelta {
                    result_id: Some(cached.result_id),
                    edits: semantic_tokens::compute_token_delta(&prev_data, &cached.data),
                }),
                None => SemanticTokensFullDeltaResult::Tokens(tower_lsp::lsp_types::SemanticTokens {
                    result_id: Some(cached.result_id),
                    data: cached.data,
                }),
            };
            Ok(Some(result))
        })
        .await?
    }

    async fn semantic_tokens_range(
        &self,
        params: tower_lsp::lsp_types::SemanticTokensRangeParams,
    ) -> Result<Option<tower_lsp::lsp_types::SemanticTokensRangeResult>> {
        let uri = params.text_document.uri;
        let uri_str = uri.to_string();
        self.run_isolated("semanticTokens/range", &uri_str, || {
            let Some(request) = self.request_context(&uri) else { return Ok(None) };
            let cached = self.semantic_tokens_for_request(&request);
            if self.documents.snapshot(&uri).is_some_and(|latest| latest.revision != request.document.revision) {
                return Err(tower_lsp::jsonrpc::Error::request_cancelled());
            }
            let data = semantic_tokens::tokens_for_range(&cached.data, params.range);
            Ok(Some(tower_lsp::lsp_types::SemanticTokensRangeResult::Tokens(
                tower_lsp::lsp_types::SemanticTokens {
                    result_id: Some(cached.result_id),
                    data,
                },
            )))
        })
        .await?
    }
}

impl Backend {
    fn semantic_tokens_for_request(&self, request: &RequestContext) -> CachedSemanticTokens {
        let semantic_generation = if matches!(request.source_match, SourceMatch::Exact) {
            request.compiler.as_deref().map(|compiler| compiler.generation)
        } else {
            None
        };
        if let Some(cached) = self.semantic_tokens.lock().expect("semantic token cache lock poisoned").get(&request.uri)
            && cached.revision == request.document.revision
            && cached.semantic_generation == semantic_generation
        {
            return CachedSemanticTokens {
                revision: cached.revision,
                semantic_generation: cached.semantic_generation,
                result_id: cached.result_id.clone(),
                data: cached.data.clone(),
            };
        }
        let data = semantic_tokens::tokens_for_request(request);
        let gen_tag = semantic_generation.map_or_else(|| "none".to_string(), |g| g.to_string());
        let result_id = format!("{}:{}:{}", request.document.revision.0, gen_tag, data.len());
        let cached = CachedSemanticTokens {
            revision: request.document.revision,
            semantic_generation,
            result_id,
            data,
        };
        self.semantic_tokens.lock().expect("semantic token cache lock poisoned").insert(
            request.uri.clone(),
            CachedSemanticTokens {
                revision: cached.revision,
                semantic_generation: cached.semantic_generation,
                result_id: cached.result_id.clone(),
                data: cached.data.clone(),
            },
        );
        cached
    }
}

fn virtual_source_text(uri: &Url) -> std::result::Result<Option<String>, Box<telos_modules::ModuleLoadError>> {
    let Some(module) = builtin_module_from_uri(uri) else {
        return Ok(None);
    };
    telos_modules::UniverseSourceProvider::new()
        .source_text(&module)
        .map(|text| Some(text.to_string()))
        .map_err(Box::new)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use std::fs;
    use std::sync::Arc;
    use tower_lsp::lsp_types::{DidChangeWatchedFilesParams, FileChangeType, FileEvent, Url};
    use tower_lsp::{LanguageServer, LspService};

    use super::super::analysis_service::{AnalysisEvent, TestBatchGate, TestScanGate};
    use super::{HintPolicy, PublicationRefresh, ServerConfig};
    use crate::workspace_scan::AnalysisMode;
    use telos_modules::SourceRevision;

    #[test]
    fn server_config_parses_nested_stable_hint_policy() {
        let settings = json!({
            "telos": {
                "inlayHints": { "types": "stable", "suppressObvious": false }
            }
        });

        let config = ServerConfig::from_json(Some(&settings));

        assert_eq!(config.inlay_hints, HintPolicy::Stable);
        assert!(!config.suppress_obvious);
    }

    #[test]
    fn virtual_source_text_serves_canonical_builtin_module() {
        let uri = Url::parse("telos://universe/object").unwrap();
        let text = super::virtual_source_text(&uri)
            .expect("canonical builtin source load must succeed")
            .expect("canonical builtin source must be available");
        assert!(!text.is_empty());
    }

    #[test]
    fn virtual_source_text_reports_missing_builtin_module_error() {
        let uri = Url::parse("telos://universe/object/object").unwrap();
        let err = super::virtual_source_text(&uri).expect_err("missing builtin module must return an error instead of None");
        assert!(err.to_string().contains("object"), "unexpected error: {err}");
    }

    #[test]
    fn virtual_source_text_ignores_non_virtual_uri() {
        let uri = Url::parse("file:///workspace/main.telos").unwrap();
        assert!(matches!(super::virtual_source_text(&uri), Ok(None)));
    }

    #[tokio::test]
    async fn canonical_class_definition_location_resolves() {
        let (service, _) = LspService::new(super::Backend::new);
        let backend = service.inner();
        let uri = Url::parse("file:///main.telos").unwrap();
        let text = "class MyClass is Object {\n}\n".to_string();
        backend.documents.open_or_update_versioned(uri.clone(), text.clone(), Some(1));
        let parse_result = telos_ast::parser::parse(&text, 0);
        let revision = SourceRevision(1);
        backend.update_semantic_for_source(&uri, revision, std::sync::Arc::from(text.as_str()), parse_result.program);
        backend.analysis.flush();

        let position = tower_lsp::lsp_types::Position { line: 0, character: 10 };
        let params = tower_lsp::lsp_types::GotoDefinitionParams {
            text_document_position_params: tower_lsp::lsp_types::TextDocumentPositionParams {
                text_document: tower_lsp::lsp_types::TextDocumentIdentifier { uri: uri.clone() },
                position,
            },
            work_done_progress_params: Default::default(),
            partial_result_params: Default::default(),
        };
        let response = backend.goto_definition(params).await.unwrap();
        assert!(response.is_some());
    }

    #[tokio::test]
    async fn completion_for_dog_dot_returns_declared_and_inherited_members() {
        let (service, _) = LspService::new(super::Backend::new);
        let backend = service.inner();
        let uri = Url::parse("file:///completion.telos").unwrap();
        let text = [
            "base class Animal() {",
            "  move() -> Unit {}",
            "}",
            "",
            "class Dog() is Animal() {",
            "  bark() -> Unit {}",
            "}",
            "",
            "let dog = Dog()",
            "dog.bark()",
            "",
        ]
        .join("\n");
        backend.documents.open_or_update_versioned(uri.clone(), text.clone(), Some(1));
        let parse_result = telos_ast::parser::parse(&text, 0);
        let revision = SourceRevision(1);
        backend.update_semantic_for_source(&uri, revision, std::sync::Arc::from(text.as_str()), parse_result.program);
        backend.analysis.flush();

        let position = tower_lsp::lsp_types::Position { line: 9, character: 4 };
        let params = tower_lsp::lsp_types::CompletionParams {
            text_document_position: tower_lsp::lsp_types::TextDocumentPositionParams {
                text_document: tower_lsp::lsp_types::TextDocumentIdentifier { uri: uri.clone() },
                position,
            },
            work_done_progress_params: Default::default(),
            partial_result_params: Default::default(),
            context: None,
        };
        let response = backend.completion(params).await.unwrap();
        let labels: Vec<String> = match response {
            Some(tower_lsp::lsp_types::CompletionResponse::List(list)) => {
                assert!(!list.is_incomplete, "completion list should be complete");
                list.items.into_iter().map(|i| i.label).collect()
            }
            Some(tower_lsp::lsp_types::CompletionResponse::Array(items)) => items.into_iter().map(|i| i.label).collect(),
            None => Vec::new(),
        };
        assert!(labels.iter().any(|l| l == "bark()"), "missing bark() in {labels:?}");
        assert!(labels.iter().any(|l| l == "move()"), "missing move() in {labels:?}");
    }

    #[test]
    fn server_config_parses_dotted_off_hint_policy() {
        let settings = json!({
            "telos.inlayHints.types": "off"
        });

        let config = ServerConfig::from_json(Some(&settings));

        assert_eq!(config.inlay_hints, HintPolicy::Off);
    }

    #[test]
    fn server_config_parses_all_hints_and_obvious_initializer_suppression() {
        let settings = json!({
            "telos": {
                "inlayHints": { "types": "all", "suppressObvious": true }
            }
        });

        let config = ServerConfig::from_json(Some(&settings));

        assert_eq!(config.inlay_hints, HintPolicy::All);
        assert!(config.suppress_obvious);
    }

    #[test]
    fn server_config_defaults_to_local_analysis() {
        let config = ServerConfig::from_json(None);

        assert_eq!(config.analysis_mode, AnalysisMode::Local);
        assert!(config.analysis_exclude.is_empty());
    }

    #[test]
    fn server_config_parses_analysis_mode_and_exclusions() {
        let settings = serde_json::json!({
            "telos": {
                "analysis": {
                    "mode": "workspace",
                    "exclude": ["**/generated/**", "fixtures"]
                }
            }
        });

        let config = ServerConfig::from_json(Some(&settings));

        assert_eq!(config.analysis_mode, AnalysisMode::Workspace);
        assert_eq!(config.analysis_exclude, ["**/generated/**", "fixtures"]);
    }

    #[test]
    fn analysis_config_diffing_ignores_presentation_settings() {
        let base = json!({
            "telos": {
                "analysis": { "mode": "local" },
                "inlayHints": { "types": "stable" }
            }
        });
        let changed_presentation = json!({
            "telos": {
                "analysis": { "mode": "local" },
                "inlayHints": { "types": "all" }
            }
        });
        let changed_analysis = json!({
            "telos": {
                "analysis": { "mode": "workspace" },
                "inlayHints": { "types": "stable" }
            }
        });

        let base_cfg = ServerConfig::from_json(Some(&base)).analysis_config();
        let presentation_cfg = ServerConfig::from_json(Some(&changed_presentation)).analysis_config();
        let analysis_cfg = ServerConfig::from_json(Some(&changed_analysis)).analysis_config();

        assert_eq!(base_cfg, presentation_cfg, "presentation changes should not affect analysis config");
        assert_ne!(base_cfg, analysis_cfg, "analysis mode changes should affect analysis config");
    }

    #[test]
    fn publication_refresh_coalesces_compatible_events_and_resets() {
        let refresh = PublicationRefresh::default();

        assert!(refresh.request());
        for _ in 0..100 {
            assert!(!refresh.request());
        }
        assert!(refresh.finished_refresh(), "publication during refresh must schedule another pass");
        assert!(!refresh.finished_refresh(), "refresh state must reset after the final pass");
        assert!(refresh.request(), "a later publication starts a fresh refresh");
        assert!(!refresh.finished_refresh());
    }

    #[test]
    fn publication_refresh_requests_during_completion_are_not_lost() {
        let refresh = Arc::new(PublicationRefresh::default());
        assert!(refresh.request());

        let during_completion = refresh.clone();
        let thread = std::thread::spawn(move || {
            assert!(!during_completion.request());
        });
        thread.join().expect("refresh request thread must complete");

        assert!(refresh.finished_refresh());
        assert!(!refresh.finished_refresh());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn construction_initialize_hover_and_inlay_do_not_wait_for_semantic_batch() {
        let (service, _socket) = LspService::new(super::Backend::new);
        let backend = service.inner();
        assert!(backend.analysis.snapshot().is_none(), "construction must not publish a source snapshot");
        assert_eq!(backend.perf_counters().snapshot().semantic_batches_started, 0);

        let gate = Arc::new(TestBatchGate::default());
        backend.analysis.install_test_batch_gate(gate.clone());
        let uri = Url::parse("file:///blocked-request.telos").unwrap();
        let source = "let value = 1\n";
        let parsed = telos_ast::parser::parse(source, 0);
        backend.documents.open_or_update(uri.clone(), source.to_string());
        backend.analysis.mark_open(uri.clone());
        let text: Arc<str> = Arc::from(source);
        backend
            .analysis
            .enqueue_file_update(uri.clone(), SourceRevision(1), text, Arc::new(parsed.program));
        gate.wait_until_before_entered();

        let initialize: tower_lsp::lsp_types::InitializeParams = serde_json::from_value(json!({
            "processId": null,
            "rootUri": null,
            "capabilities": {}
        }))
        .expect("initialize params");
        let response = backend.initialize(initialize).await.expect("initialize response");
        assert!(response.capabilities.inlay_hint_provider.is_some());
        assert!(response.capabilities.signature_help_provider.is_some());
        assert_eq!(
            backend.perf_counters().snapshot().semantic_batches_started,
            0,
            "worker remains blocked before batch start"
        );

        let hover: tower_lsp::lsp_types::HoverParams = serde_json::from_value(json!({
            "textDocument": { "uri": uri },
            "position": { "line": 0, "character": 4 }
        }))
        .expect("hover params");
        assert!(backend.hover(hover).await.is_ok());

        let inlay: tower_lsp::lsp_types::InlayHintParams = serde_json::from_value(json!({
            "textDocument": { "uri": uri },
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": 1, "character": 0 }
            }
        }))
        .expect("inlay params");
        assert!(backend.inlay_hint(inlay).await.is_ok());

        gate.release_before();
        drop(service);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn initialize_returns_before_recursive_scan_or_deep_solve() {
        let root = std::env::temp_dir().join(format!("telos-lsp-initialize-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create initialize test root");
        fs::write(root.join("closed.telos"), "class Closed { marker() {} }\n").expect("write closed source");

        let (service, _socket) = LspService::new(super::Backend::new);
        let backend = service.inner();
        let gate = Arc::new(TestScanGate::default());
        backend.analysis.install_test_scan_gate(gate.clone());
        let root_uri = Url::from_directory_path(&root).expect("root URI");
        let params: tower_lsp::lsp_types::InitializeParams = serde_json::from_value(json!({
            "processId": null,
            "rootUri": root_uri,
            "workspaceFolders": [{ "uri": root_uri, "name": "scan-test" }],
            "capabilities": {}
        }))
        .expect("initialize params");

        let response = backend.initialize(params).await.expect("initialize response");
        assert!(response.capabilities.workspace_symbol_provider.is_some());
        gate.wait_until_entered();
        let counters = backend.perf_counters().snapshot();
        assert_eq!(counters.semantic_batches_started, 0, "initialize must not wait for deep solving");
        assert_eq!(counters.workspace_files_discovered, 0, "recursive scan must remain on worker after response");

        gate.release();
        backend.analysis.flush();
        drop(service);
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn watched_file_batch_publishes_one_semantic_transaction() {
        let root = std::env::temp_dir().join(format!("telos-lsp-watched-batch-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create watched-file test root");
        let first = root.join("first.telos");
        let second = root.join("second.telos");
        fs::write(&first, "class First {}\n").expect("write first watched file");
        fs::write(&second, "class Second {}\n").expect("write second watched file");

        let (service, _socket) = LspService::new(super::Backend::new);
        let backend = service.inner();
        let mut events = backend
            .analysis_events
            .lock()
            .expect("analysis events lock poisoned")
            .take()
            .expect("event receiver");
        backend
            .did_change_watched_files(DidChangeWatchedFilesParams {
                changes: vec![
                    FileEvent {
                        uri: Url::from_file_path(&first).unwrap(),
                        typ: FileChangeType::CHANGED,
                    },
                    FileEvent {
                        uri: Url::from_file_path(&second).unwrap(),
                        typ: FileChangeType::CHANGED,
                    },
                ],
            })
            .await;

        backend.analysis.flush();
        let publications = std::iter::from_fn(|| events.try_recv().ok())
            .filter(|event| matches!(event, AnalysisEvent::Published { .. }))
            .count();
        assert_eq!(publications, 1, "watched-file batch must publish one transaction");
        assert_eq!(backend.perf_counters().snapshot().semantic_batches_published, 1);

        drop(service);
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn presentation_configuration_does_not_rebuild_semantics() {
        let (service, _socket) = LspService::new(super::Backend::new);
        let backend = service.inner();
        backend
            .did_change_configuration(tower_lsp::lsp_types::DidChangeConfigurationParams {
                settings: json!({ "telos": { "inlayHints": { "types": "all" } } }),
            })
            .await;
        backend.analysis.flush();
        let snapshot = backend.perf_counters().snapshot();
        assert_eq!(
            snapshot.semantic_batches_started, 0,
            "presentation-only configuration must not rebuild semantics"
        );
        assert!(backend.analysis.snapshot().is_none());
        drop(service);
    }
}
