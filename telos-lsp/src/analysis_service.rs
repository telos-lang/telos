//! Asynchronous semantic analysis service with latest-wins edit coalescing and background worker thread.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use telos_ast::ast::Program;
use tokio::sync::mpsc;
use tower_lsp::lsp_types::Url;

use crate::analysis_log::{AnalysisLogEvent, AnalysisLogLevel};
use crate::analysis_status::{AnalysisPhase, AnalysisStatus, AnalysisStep, StatusTracker};
use crate::perf::{PerfContext, PerfCountersHandle, PerfSpan};
use crate::publication::SemanticPublication;
use crate::source_transport::source_location_for_uri;
use crate::workspace_scan::{AnalysisMode, ExcludeMatcher, ScanBudget, WorkspaceScanState};
use telos_modules::SourceRevision;

/// Closed-file source metadata populated by the worker before it publishes
/// semantic state. Query handlers can read this cache without waiting for the
/// asynchronous event notification task.
#[derive(Clone, Debug)]
pub(crate) struct CachedSource {
    pub(crate) text: Arc<str>,
}

pub(crate) type SourceCache = Arc<RwLock<BTreeMap<Url, CachedSource>>>;

/// One live-document update waiting for canonical semantic analysis.
/// `program` is `None` when enqueued via `enqueue_raw_file_update`, so
/// parsing and recovery run on the worker thread for the winning revision only.
#[derive(Clone, Debug)]
pub(crate) struct PendingSourceUpdate {
    pub(crate) revision: SourceRevision,
    pub(crate) text: Arc<str>,
    pub(crate) program: Option<Arc<Program>>,
}

/// RAII preemption guard returned by [`AnalysisService::notify_interactive_request`].
/// Decrements `interactive_waiters` on drop so background workspace scanning
/// resumes immediately when an interactive request finishes or unwinds.
pub struct InteractiveRequestGuard<'a> {
    shared: &'a WorkerShared,
}

impl Drop for InteractiveRequestGuard<'_> {
    fn drop(&mut self) {
        self.shared.interactive_waiters.fetch_sub(1, Ordering::AcqRel);
        self.shared.condvar.notify_all();
    }
}

/// Latest workspace discovery configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceScanRequest {
    /// Filesystem roots to discover.
    pub roots: Vec<PathBuf>,
    /// Deep-analysis policy for discovered files.
    pub mode: AnalysisMode,
    /// User-configured path exclusions.
    pub excludes: Vec<String>,
}

/// Pending work batch coalesced by the worker loop before execution.
#[derive(Default)]
pub(crate) struct PendingWork {
    /// File update batch indexed by URL (latest revision wins).
    pub(crate) file_updates: BTreeMap<Url, PendingSourceUpdate>,
    /// Enqueued file removals.
    pub(crate) removals: BTreeSet<Url>,
    /// Closed-file disk refreshes waiting for worker-owned I/O and parsing.
    pub(crate) disk_refreshes: BTreeSet<Url>,
    /// Full workspace re-analysis flag.
    pub(crate) full_workspace_rebuild_requested: bool,
    /// Active execution in progress flag.
    pub(crate) is_processing: bool,
    /// Latest workspace scan request. New roots/config replace older requests.
    pub(crate) workspace_scan: Option<WorkspaceScanRequest>,
}

impl PendingWork {
    fn single_overlay(&self) -> Option<&Url> {
        if self.full_workspace_rebuild_requested
            || self.workspace_scan.is_some()
            || !self.disk_refreshes.is_empty()
            || !self.removals.is_empty()
            || self.file_updates.len() != 1
        {
            return None;
        }
        self.file_updates.keys().next()
    }

    fn is_idle(&self) -> bool {
        self.file_updates.is_empty()
            && self.removals.is_empty()
            && self.disk_refreshes.is_empty()
            && !self.full_workspace_rebuild_requested
            && !self.is_processing
            && self.workspace_scan.is_none()
    }

    #[allow(dead_code)]
    fn clear(&mut self) {
        self.file_updates.clear();
        self.removals.clear();
        self.disk_refreshes.clear();
        self.full_workspace_rebuild_requested = false;
        self.is_processing = false;
        self.workspace_scan = None;
    }
}

/// One closed-source disk refresh requested by an LSP handler.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DiskRefresh {
    /// URI to read and parse on the analysis worker.
    pub uri: Url,
}

/// Shared synchronization primitive for the analysis service worker.
pub(crate) struct WorkerShared {
    /// Monotonic epoch counter incremented on every enqueued update batch.
    pub(crate) epoch: Arc<AtomicU64>,
    /// Coalesced pending work state.
    pub(crate) pending: Mutex<PendingWork>,
    /// Condvar used to signal worker thread when new work arrives or shutdown is requested.
    pub(crate) condvar: Condvar,
    /// Nonblocking shutdown signal.
    pub(crate) shutdown: AtomicBool,
    /// Open documents whose live buffers have priority over disk discovery.
    pub(crate) open_documents: Mutex<BTreeSet<Url>>,
    /// Per-URI source epochs used to reject stale scan and refresh results.
    pub(crate) source_epochs: Mutex<BTreeMap<Url, u64>>,
    /// True while a configured workspace scan still has undiscovered work.
    pub(crate) scan_in_progress: AtomicBool,
    /// Counter set owned by the semantic database served by this worker.
    pub(crate) counters: PerfCountersHandle,
    /// Async waiter notification signaled whenever a new snapshot is published.
    pub(crate) publication_notify: Arc<tokio::sync::Notify>,
    /// Counter bumped by interactive requests so background scan chunks yield immediately.
    pub(crate) interactive_waiters: AtomicU64,
    /// Epoch-milliseconds timestamp of the last interactive overlay update for adaptive coalescing.
    pub(crate) last_interactive_ms: AtomicU64,
    /// Duration of the last completed semantic analysis batch in microseconds.
    pub(crate) last_batch_duration_us: AtomicU64,
    #[cfg(test)]
    test_batch_gate: Mutex<Option<Arc<TestBatchGate>>>,
    #[cfg(test)]
    test_scan_gate: Mutex<Option<Arc<TestScanGate>>>,
}

#[cfg(test)]
#[derive(Default)]
pub(crate) struct TestBatchGate {
    state: Mutex<TestBatchGateState>,
    condvar: Condvar,
}

#[cfg(test)]
#[derive(Default)]
struct TestBatchGateState {
    before_entered: bool,
    before_released: bool,
}

#[cfg(test)]
impl TestBatchGate {
    pub(crate) fn wait_until_before_entered(&self) {
        let mut state = self.state.lock().expect("test gate lock poisoned");
        while !state.before_entered {
            state = self.condvar.wait(state).expect("test gate condvar poisoned");
        }
    }

    pub(crate) fn release_before(&self) {
        self.state.lock().expect("test gate lock poisoned").before_released = true;
        self.condvar.notify_all();
    }

    fn wait_before(&self) {
        let mut state = self.state.lock().expect("test gate lock poisoned");
        state.before_entered = true;
        self.condvar.notify_all();
        while !state.before_released {
            state = self.condvar.wait(state).expect("test gate condvar poisoned");
        }
    }
}

#[cfg(test)]
#[derive(Default)]
pub(crate) struct TestScanGate {
    state: Mutex<TestScanGateState>,
    condvar: Condvar,
}

#[cfg(test)]
#[derive(Default)]
struct TestScanGateState {
    entered: bool,
    released: bool,
}

#[cfg(test)]
impl TestScanGate {
    pub(crate) fn wait_until_entered(&self) {
        let mut state = self.state.lock().expect("test scan gate lock poisoned");
        while !state.entered {
            state = self.condvar.wait(state).expect("test scan gate condvar poisoned");
        }
    }

    pub(crate) fn release(&self) {
        self.state.lock().expect("test scan gate lock poisoned").released = true;
        self.condvar.notify_all();
    }

    fn wait(&self) {
        let mut state = self.state.lock().expect("test scan gate lock poisoned");
        state.entered = true;
        self.condvar.notify_all();
        while !state.released {
            state = self.condvar.wait(state).expect("test scan gate condvar poisoned");
        }
    }
}

/// Events emitted by the background analysis worker thread.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AnalysisEvent {
    /// A new semantic snapshot generation was published.
    Published {
        /// Published generation counter.
        generation: u64,
        /// Editor products changed in this publication.
        effects: PublicationEffects,
    },
    /// Progress or phase status update.
    Status(AnalysisStatus),
    /// Structured log event emitted during analysis.
    Log(Box<crate::analysis_log::AnalysisLogEvent>),
    /// Intermediate batch result was discarded due to a higher epoch.
    StaleBatchDiscarded {
        /// Epoch counter at time of discard.
        epoch: u64,
    },
    /// Error encountered during worker execution.
    Error {
        /// Error description message.
        message: String,
    },
    /// A source file was shallow-indexed by progressive workspace discovery.
    WorkspaceFileIndexed {
        /// URL of the discovered file.
        uri: Url,
        /// Source text retained for closed-file LSP metadata queries.
        text: Arc<str>,
        /// Revision assigned to the cached source snapshot.
        revision: SourceRevision,
    },
    /// A worker-owned disk refresh found no source file at its URI.
    WorkspaceFileRemoved {
        /// URI removed from shallow source products.
        uri: Url,
    },
}

/// Product-level effects of one semantic publication.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PublicationEffects {
    /// Inlay values or policies may have changed.
    pub inlay_hints_changed: bool,
    /// Source occurrence/token classification may have changed.
    pub semantic_tokens_changed: bool,
    /// Compiler-owned modules whose diagnostics changed in this publication.
    pub diagnostic_modules: Arc<[telos_modules::ModuleId]>,
}

#[derive(Clone, Copy)]
enum PublicationKind {
    Interactive,
    Scan,
}

/// Commits one immutable candidate to the request-visible publication cell
/// before announcing it. Keeping this operation shared prevents a worker path
/// from emitting `Published` for a snapshot that requests cannot observe.
fn publish_snapshot(
    publication: &SemanticPublication,
    publication_notify: &tokio::sync::Notify,
    counters: &PerfCountersHandle,
    event_tx: &mpsc::UnboundedSender<AnalysisEvent>,
    snapshot: Arc<telos_semantic::SemanticSnapshot>,
    effects: PublicationEffects,
    kind: PublicationKind,
) {
    let generation = snapshot.generation;
    publication.publish(snapshot);
    publication_notify.notify_waiters();
    match kind {
        PublicationKind::Interactive => counters.semantic_batches_published.fetch_add(1, Ordering::Relaxed),
        PublicationKind::Scan => counters.scan_batches_published.fetch_add(1, Ordering::Relaxed),
    };
    let _ = event_tx.send(AnalysisEvent::Published { generation, effects });
}

/// Front-end handle for managing background semantic analysis.
pub struct AnalysisService {
    publication: Arc<SemanticPublication>,
    counters: PerfCountersHandle,
    shared: Arc<WorkerShared>,

    worker_thread: Option<JoinHandle<()>>,
}

impl AnalysisService {
    /// Coalescing interval for background and mixed batches.
    pub const DEBOUNCE_DURATION: Duration = Duration::from_millis(150);

    /// Bound the wait for one live buffer during rapid typing bursts.
    const INTERACTIVE_DELAY: Duration = Duration::from_millis(5);

    /// Idle threshold above which the first interactive edit dispatches immediately.
    const INTERACTIVE_BURST_WINDOW_MS: u64 = 50;

    /// Creates a new `AnalysisService` with a dedicated background worker thread.
    pub fn new() -> (Self, mpsc::UnboundedReceiver<AnalysisEvent>) {
        Self::new_with_source_cache(None)
    }

    /// Creates an analysis service with a worker-owned closed-source cache.
    pub(crate) fn new_with_source_cache(source_cache: Option<SourceCache>) -> (Self, mpsc::UnboundedReceiver<AnalysisEvent>) {
        let publication = Arc::new(SemanticPublication::new());
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        let counters = Arc::new(crate::perf::PerfCounters::new());
        let shared = Arc::new(WorkerShared {
            epoch: Arc::new(AtomicU64::new(0)),
            pending: Mutex::new(PendingWork::default()),
            condvar: Condvar::new(),
            shutdown: AtomicBool::new(false),
            open_documents: Mutex::new(BTreeSet::new()),
            source_epochs: Mutex::new(BTreeMap::new()),
            scan_in_progress: AtomicBool::new(false),
            counters: counters.clone(),
            publication_notify: Arc::new(tokio::sync::Notify::new()),
            interactive_waiters: AtomicU64::new(0),
            last_interactive_ms: AtomicU64::new(0),
            last_batch_duration_us: AtomicU64::new(0),
            #[cfg(test)]
            test_batch_gate: Mutex::new(None),
            #[cfg(test)]
            test_scan_gate: Mutex::new(None),
        });

        let publication_clone = publication.clone();
        let source_cache_clone = source_cache.clone();
        let shared_clone = shared.clone();
        let event_tx_clone = event_tx.clone();

        let worker_thread = thread::Builder::new()
            .name("telos-lsp-analyzer".to_string())
            .stack_size(32 * 1024 * 1024)
            .spawn(move || {
                worker_loop(publication_clone, source_cache_clone, shared_clone, event_tx_clone);
            })
            .expect("failed to spawn telos-lsp analyzer thread");

        (
            Self {
                publication,
                counters,
                shared,
                worker_thread: Some(worker_thread),
            },
            event_rx,
        )
    }

    /// Queues raw `(uri, revision, text)` immediately without parsing on the
    /// Tokio transport thread. The worker thread parses and recovers only the
    /// winning (latest non-superseded) revision.
    pub fn enqueue_raw_file_update(&self, uri: Url, revision: SourceRevision, text: Arc<str>) {
        self.bump_source_epoch(&uri);
        let mut pending = self.shared.pending.lock().expect("worker pending lock poisoned");
        if !self.accepts_revision(&pending, &uri, revision) {
            self.counters.source_updates_discarded.fetch_add(1, Ordering::Relaxed);
            return;
        }
        pending.removals.remove(&uri);
        if pending
            .file_updates
            .insert(uri, PendingSourceUpdate { revision, text, program: None })
            .is_some()
        {
            self.counters.source_updates_coalesced.fetch_add(1, Ordering::Relaxed);
        }
        self.counters.source_updates_enqueued.fetch_add(1, Ordering::Relaxed);
        self.shared.epoch.fetch_add(1, Ordering::SeqCst);
        self.shared.condvar.notify_all();
    }

    /// Signals that an interactive query (hover, completion, signature help)
    /// is waiting so background scan steps yield promptly (`interruptGetErr`).
    /// Hold the returned guard for the duration of the request.
    pub fn notify_interactive_request(&self) -> InteractiveRequestGuard<'_> {
        self.shared.interactive_waiters.fetch_add(1, Ordering::Release);
        self.shared.condvar.notify_all();
        InteractiveRequestGuard { shared: &self.shared }
    }

    /// Returns a JSON snapshot for `telos/serverStats` diagnostics.
    pub fn stats_snapshot(&self) -> serde_json::Value {
        let open_document_count = self.shared.open_documents.lock().expect("open documents lock poisoned").len();
        let scan_in_progress = self.shared.scan_in_progress.load(Ordering::Acquire);
        let last_batch_duration_us = self.shared.last_batch_duration_us.load(Ordering::Acquire);
        let interactive_waiters = self.shared.interactive_waiters.load(Ordering::Acquire);
        serde_json::json!({
            "openDocumentCount": open_document_count,
            "scanInProgress": scan_in_progress,
            "lastBatchDurationUs": last_batch_duration_us,
            "interactiveWaiters": interactive_waiters,
            "counters": self.shared.counters.snapshot(),
        })
    }

    /// Enqueues or updates a source file revision for background semantic processing.
    pub fn enqueue_file_update(&self, uri: Url, revision: SourceRevision, text: Arc<str>, program: Arc<Program>) {
        self.enqueue_file_update_with_source(uri, revision, text, program);
    }

    /// Enqueues one parsed source and its already-ingested text.
    pub(crate) fn enqueue_file_update_with_source(&self, uri: Url, revision: SourceRevision, text: Arc<str>, program: Arc<Program>) {
        self.bump_source_epoch(&uri);
        let mut pending = self.shared.pending.lock().expect("worker pending lock poisoned");
        if !self.accepts_revision(&pending, &uri, revision) {
            self.counters.source_updates_discarded.fetch_add(1, Ordering::Relaxed);
            return;
        }
        pending.removals.remove(&uri);
        if pending
            .file_updates
            .insert(
                uri,
                PendingSourceUpdate {
                    revision,
                    text,
                    program: Some(program),
                },
            )
            .is_some()
        {
            self.counters.source_updates_coalesced.fetch_add(1, Ordering::Relaxed);
        }
        self.counters.source_updates_enqueued.fetch_add(1, Ordering::Relaxed);
        self.shared.epoch.fetch_add(1, Ordering::SeqCst);
        self.shared.condvar.notify_all();
    }

    /// Enqueues one coalesced batch of source replacements.
    pub fn enqueue_file_updates(&self, updates: Vec<(Url, SourceRevision, Arc<str>, Arc<Program>)>) {
        if updates.is_empty() {
            return;
        }
        let mut pending = self.shared.pending.lock().expect("worker pending lock poisoned");
        for (uri, revision, text, program) in updates {
            self.bump_source_epoch(&uri);
            if !self.accepts_revision(&pending, &uri, revision) {
                self.counters.source_updates_discarded.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            pending.removals.remove(&uri);
            if pending
                .file_updates
                .insert(
                    uri,
                    PendingSourceUpdate {
                        revision,
                        text,
                        program: Some(program),
                    },
                )
                .is_some()
            {
                self.counters.source_updates_coalesced.fetch_add(1, Ordering::Relaxed);
            }
            self.counters.source_updates_enqueued.fetch_add(1, Ordering::Relaxed);
        }
        self.shared.epoch.fetch_add(1, Ordering::SeqCst);
        self.shared.condvar.notify_all();
    }

    fn accepts_revision(&self, pending: &PendingWork, uri: &Url, revision: SourceRevision) -> bool {
        pending.file_updates.get(uri).is_none_or(|queued| queued.revision < revision)
    }

    /// Enqueues file removal.
    pub fn enqueue_file_removal(&self, uri: Url) {
        self.enqueue_file_mutations(vec![uri], Vec::new());
    }

    /// Enqueues one coalesced batch of source removals.
    pub fn enqueue_file_removals(&self, uris: Vec<Url>) {
        if uris.is_empty() {
            return;
        }
        self.enqueue_file_mutations(uris, Vec::new());
    }

    /// Enqueues one logical batch of disk refreshes and removals.
    pub(crate) fn enqueue_file_mutations(&self, removals: Vec<Url>, refreshes: Vec<DiskRefresh>) {
        if removals.is_empty() && refreshes.is_empty() {
            return;
        }
        let mut pending = self.shared.pending.lock().expect("worker pending lock poisoned");
        for uri in removals {
            self.bump_source_epoch(&uri);
            pending.file_updates.remove(&uri);
            pending.disk_refreshes.remove(&uri);
            pending.removals.insert(uri);
            self.counters.source_updates_enqueued.fetch_add(1, Ordering::Relaxed);
        }
        for refresh in refreshes {
            self.bump_source_epoch(&refresh.uri);
            if pending.removals.contains(&refresh.uri) || is_open_source(&self.shared, &refresh.uri) {
                continue;
            }
            pending.disk_refreshes.insert(refresh.uri);
            self.counters.source_updates_enqueued.fetch_add(1, Ordering::Relaxed);
        }
        self.shared.epoch.fetch_add(1, Ordering::SeqCst);
        self.shared.condvar.notify_all();
    }

    /// Enqueues one worker-owned closed-file disk refresh.
    pub(crate) fn enqueue_disk_refresh(&self, uri: Url) {
        self.enqueue_file_mutations(Vec::new(), vec![DiskRefresh { uri }]);
    }

    /// Requests a full workspace re-analysis pass.
    pub fn request_full_workspace_rebuild(&self) {
        let mut pending = self.shared.pending.lock().expect("worker pending lock poisoned");
        pending.full_workspace_rebuild_requested = true;
        self.shared.epoch.fetch_add(1, Ordering::SeqCst);
        self.shared.condvar.notify_all();
    }

    /// Replaces pending workspace discovery with the newest configuration.
    pub fn configure_workspace(&self, request: WorkspaceScanRequest) {
        let mut pending = self.shared.pending.lock().expect("worker pending lock poisoned");
        pending.workspace_scan = Some(request);
        self.shared.scan_in_progress.store(true, Ordering::SeqCst);
        self.shared.epoch.fetch_add(1, Ordering::SeqCst);
        self.shared.condvar.notify_all();
    }

    /// Marks a document as live so disk discovery cannot overwrite its
    /// unsaved shallow index or semantic contribution.
    pub fn mark_open(&self, uri: Url) {
        self.bump_source_epoch(&uri);
        self.shared.open_documents.lock().expect("open document lock poisoned").insert(uri);
    }

    /// Allows subsequent disk discovery for a closed document.
    pub fn mark_closed(&self, uri: &Url) {
        self.bump_source_epoch(uri);
        self.shared.open_documents.lock().expect("open document lock poisoned").remove(uri);
    }

    fn bump_source_epoch(&self, uri: &Url) {
        let mut epochs = self.shared.source_epochs.lock().expect("source epoch lock poisoned");
        let next = epochs.get(uri).copied().unwrap_or_default().saturating_add(1);
        epochs.insert(uri.clone(), next);
    }

    /// Flushes and waits for all currently enqueued pending work to be processed by the worker.
    pub fn flush(&self) {
        let mut pending = self.shared.pending.lock().expect("worker pending lock poisoned");
        while (!pending.is_idle() || self.shared.scan_in_progress.load(Ordering::SeqCst)) && !self.shared.shutdown.load(Ordering::SeqCst) {
            pending = self.shared.condvar.wait(pending).expect("worker condvar wait poisoned");
        }
    }

    /// Nonblocking shutdown signal to terminate worker thread.
    pub fn shutdown(&self) {
        self.shared.shutdown.store(true, Ordering::SeqCst);
        self.shared.condvar.notify_all();
        self.shared.publication_notify.notify_waiters();
    }

    /// Waits up to `timeout` for a semantic publication whose source matches `text`.
    ///
    /// Returns immediately if the current snapshot already matches or if `timeout` elapses.
    pub async fn wait_for_exact_source(&self, uri: &Url, text: &str, timeout: Duration) -> Option<Arc<telos_semantic::SemanticSnapshot>> {
        let Ok(path) = uri.to_file_path() else {
            return self.snapshot();
        };
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let notified = self.shared.publication_notify.notified();
            if let Some(snapshot) = self.snapshot() {
                if snapshot
                    .module_for_display_path(&path)
                    .and_then(|module| snapshot.sources.get(module))
                    .is_some_and(|published| published.text.as_ref() == text)
                {
                    return Some(snapshot);
                }
            }
            if self.shared.shutdown.load(Ordering::SeqCst) {
                return self.snapshot();
            }
            let now = tokio::time::Instant::now();
            if now >= deadline {
                return self.snapshot();
            }
            if tokio::time::timeout(deadline - now, notified).await.is_err() {
                return self.snapshot();
            }
        }
    }

    /// Waits up to `timeout` for any initial canonical semantic snapshot to be published.
    ///
    /// Returns immediately if a snapshot already exists or if `timeout` elapses.
    pub async fn wait_for_snapshot(&self, timeout: Duration) -> Option<Arc<telos_semantic::SemanticSnapshot>> {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let notified = self.shared.publication_notify.notified();
            if let Some(snapshot) = self.snapshot() {
                return Some(snapshot);
            }
            if self.shared.shutdown.load(Ordering::SeqCst) {
                return self.snapshot();
            }
            let now = tokio::time::Instant::now();
            if now >= deadline {
                return self.snapshot();
            }
            if tokio::time::timeout(deadline - now, notified).await.is_err() {
                return self.snapshot();
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn install_test_batch_gate(&self, gate: Arc<TestBatchGate>) {
        *self.shared.test_batch_gate.lock().expect("test gate lock poisoned") = Some(gate);
    }

    #[cfg(test)]
    pub(crate) fn install_test_scan_gate(&self, gate: Arc<TestScanGate>) {
        *self.shared.test_scan_gate.lock().expect("test scan gate lock poisoned") = Some(gate);
    }

    /// Clones the immutable canonical publication handle for event consumers.
    pub(crate) fn publication_handle(&self) -> Arc<SemanticPublication> {
        self.publication.clone()
    }

    /// Returns the latest immutable canonical snapshot.
    pub fn snapshot(&self) -> Option<Arc<telos_semantic::SemanticSnapshot>> {
        self.publication.load()
    }

    /// Returns an opaque read-only handle to source coherence in the latest
    /// canonical semantic publication.
    pub(crate) fn semantic_publication_handle(&self) -> crate::publication::SemanticPublicationHandle {
        crate::publication::SemanticPublicationHandle::new(self.publication.clone())
    }

    /// Returns the counter set shared by this service and its semantic database.
    pub fn perf_counters(&self) -> PerfCountersHandle {
        self.counters.clone()
    }
}

impl Drop for AnalysisService {
    fn drop(&mut self) {
        self.shutdown();
        if let Some(thread) = self.worker_thread.take() {
            let _ = thread.join();
        }
    }
}

/// Worker loop running on the dedicated background thread.
fn worker_loop(
    publication: Arc<SemanticPublication>,
    source_cache: Option<SourceCache>,
    shared: Arc<WorkerShared>,
    event_tx: mpsc::UnboundedSender<AnalysisEvent>,
) {
    // Worker owns one persistent canonical semantic session. The publication
    // cell only exposes immutable snapshots to concurrent request readers.
    let mut compiler_workspace_state = CompilerWorkspaceState::default();
    let mut scanner = None;
    let mut discovered_files = BTreeSet::new();
    let mut status_tracker = StatusTracker::new(AnalysisMode::Local);
    let _ = event_tx.send(AnalysisEvent::Status(status_tracker.snapshot()));

    loop {
        let mut pending = shared.pending.lock().expect("worker pending lock poisoned");

        while !has_analysis_work(&pending) && pending.workspace_scan.is_none() && scanner.is_none() && !shared.shutdown.load(Ordering::SeqCst) {
            pending = shared.condvar.wait(pending).expect("worker condvar wait poisoned");
        }

        if shared.shutdown.load(Ordering::SeqCst) {
            break;
        }

        if let Some(request) = pending.workspace_scan.take() {
            let manifest_roots = request
                .roots
                .iter()
                .filter_map(|root| telos_modules::discover_owning_project(root).ok().flatten())
                .collect::<BTreeSet<_>>();
            let scan_roots = if manifest_roots.is_empty() {
                request.roots.clone()
            } else {
                match compiler_workspace_state
                    .session
                    .prepare_workspace_roots(&manifest_roots.iter().cloned().collect::<Vec<_>>())
                {
                    Ok(semantic_publication) => {
                        publish_snapshot(
                            &publication,
                            &shared.publication_notify,
                            &shared.counters,
                            &event_tx,
                            semantic_publication.snapshot.clone(),
                            publication_effects_from_compiler(&semantic_publication.effects),
                            PublicationKind::Scan,
                        );
                        let mut roots = compiler_workspace_state
                            .session
                            .module_session()
                            .universe()
                            .projects()
                            .iter()
                            .map(|project| project.source_root.clone())
                            .collect::<BTreeSet<_>>();
                        for root in &request.roots {
                            if telos_modules::discover_owning_project(root).ok().flatten().is_none() {
                                roots.insert(root.clone());
                            }
                        }
                        roots.into_iter().collect()
                    }
                    Err(err) => {
                        let _ = event_tx.send(AnalysisEvent::Error {
                            message: format!("workspace project preparation failed: {err}"),
                        });
                        request.roots.clone()
                    }
                }
            };
            let mut next = WorkspaceScanState::new(request.mode, ExcludeMatcher::new(&request.excludes));
            next.set_roots(scan_roots);
            scanner = Some(next);
            let status = status_tracker.increment_session(request.mode);
            let _ = event_tx.send(AnalysisEvent::Status(status.clone()));
            let _ = event_tx.send(AnalysisEvent::Log(Box::new(AnalysisLogEvent {
                session: status.session,
                sequence: status.sequence,
                level: AnalysisLogLevel::Info,
                phase: status.phase,
                event: "workspace.session.started".to_string(),
                epoch: Some(shared.epoch.load(Ordering::Acquire)),
                generation: None,
                uri: None,
                revision: None,
                batch_size: None,
                duration_ms: None,
                message: Some(format!("workspace session {} started in {:?} mode", status.session, request.mode)),
                counters: Some(shared.counters.snapshot()),
            })));
        }

        // Interactive semantic work always wins over one background scan chunk.
        if !has_analysis_work(&pending) {
            drop(pending);
            if let Some(scan) = scanner.as_mut() {
                let status = status_tracker.transition(AnalysisPhase::Indexing, Some(AnalysisStep::Discovering));
                let _ = event_tx.send(AnalysisEvent::Status(status));
                let batch = scan.step_with_counters(ScanBudget::default(), Some(&shared.counters));
                let scan_complete = !scan.has_work();
                let scan_env = ScanEnv {
                    source_cache: source_cache.as_ref(),
                    shared: &shared,
                    event_tx: &event_tx,
                    publication: &publication,
                };
                process_scan_batch(&scan_env, &mut compiler_workspace_state, scan.mode, batch, &mut discovered_files);
                let snap = shared.counters.snapshot();
                let status = status_tracker.update_counts(
                    snap.workspace_files_discovered,
                    discovered_files.len() as u64,
                    compiler_workspace_state.session.module_session().sources().len() as u64,
                );
                let _ = event_tx.send(AnalysisEvent::Status(status.clone()));
                let _ = event_tx.send(AnalysisEvent::Log(Box::new(AnalysisLogEvent {
                    session: status.session,
                    sequence: status.sequence,
                    level: AnalysisLogLevel::Verbose,
                    phase: AnalysisPhase::Indexing,
                    event: "scan.batch.completed".to_string(),
                    epoch: Some(shared.epoch.load(Ordering::Acquire)),
                    generation: None,
                    uri: None,
                    revision: None,
                    batch_size: None,
                    duration_ms: None,
                    message: Some(format!("indexed files total: {}", discovered_files.len())),
                    counters: Some(snap),
                })));
                if scan_complete {
                    scanner = None;
                    shared.scan_in_progress.store(false, Ordering::SeqCst);
                    shared.condvar.notify_all();
                }
            }
            if scanner.is_none() && status_tracker.snapshot().phase != AnalysisPhase::Ready {
                let status = status_tracker.transition(AnalysisPhase::Ready, None);
                let _ = event_tx.send(AnalysisEvent::Status(status));
            }
            continue;
        }

        // Shallow discovery feeds hover/navigation and import-closure
        // resolution. Give it one bounded turn before deep analysis of an
        // open document; otherwise a large first semantic batch can leave
        // cross-file declarations unavailable to interactive queries.
        if scanner.is_some() && !pending.file_updates.is_empty() && shared.interactive_waiters.load(Ordering::Acquire) == 0 {
            drop(pending);
            if let Some(scan) = scanner.as_mut() {
                let batch = scan.step_with_counters(ScanBudget::default(), Some(&shared.counters));
                let scan_complete = !scan.has_work();
                let scan_env = ScanEnv {
                    source_cache: source_cache.as_ref(),
                    shared: &shared,
                    event_tx: &event_tx,
                    publication: &publication,
                };
                process_scan_batch(&scan_env, &mut compiler_workspace_state, scan.mode, batch, &mut discovered_files);
                let snap = shared.counters.snapshot();
                let status = status_tracker.update_counts(
                    snap.workspace_files_discovered,
                    discovered_files.len() as u64,
                    compiler_workspace_state.session.module_session().sources().len() as u64,
                );
                let _ = event_tx.send(AnalysisEvent::Status(status));
                if scan_complete {
                    scanner = None;
                    shared.scan_in_progress.store(false, Ordering::SeqCst);
                    shared.condvar.notify_all();
                }
            }
            continue;
        }

        let is_first_time = compiler_workspace_state.session.last_snapshot().is_none() || pending.full_workspace_rebuild_requested;

        if !is_first_time {
            let interactive = pending.single_overlay().is_some_and(|uri| is_open_source(&shared, uri));
            if interactive {
                let now_ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as u64;
                let prev_ms = shared.last_interactive_ms.swap(now_ms, Ordering::AcqRel);
                let in_burst = now_ms.saturating_sub(prev_ms) <= AnalysisService::INTERACTIVE_BURST_WINDOW_MS;
                if in_burst {
                    pending = shared
                        .condvar
                        .wait_timeout_while(pending, AnalysisService::INTERACTIVE_DELAY, |pending| {
                            !shared.shutdown.load(Ordering::SeqCst) && pending.single_overlay().is_some()
                        })
                        .expect("worker condvar wait_timeout poisoned")
                        .0;
                }
            } else {
                pending = shared
                    .condvar
                    .wait_timeout(pending, AnalysisService::DEBOUNCE_DURATION)
                    .expect("worker condvar wait_timeout poisoned")
                    .0;
            }
        }

        // Process pending work batch
        if has_analysis_work(&pending) && !shared.shutdown.load(Ordering::SeqCst) {
            // Take snapshot of work batch under lock
            let batch_epoch = shared.epoch.load(Ordering::SeqCst);

            pending.is_processing = true;
            let mut file_updates = std::mem::take(&mut pending.file_updates);
            let mut removals = std::mem::take(&mut pending.removals);
            let disk_refreshes = std::mem::take(&mut pending.disk_refreshes);
            let _full_rebuild = pending.full_workspace_rebuild_requested;
            pending.full_workspace_rebuild_requested = false;

            if file_updates.len() == 1 {
                status_tracker.set_current_uri(file_updates.keys().next().cloned());
            } else {
                status_tracker.set_current_uri(None);
            }
            let status = status_tracker.transition(AnalysisPhase::Analyzing, Some(AnalysisStep::FlowAnalysis));
            let _ = event_tx.send(AnalysisEvent::Status(status.clone()));
            let _ = event_tx.send(AnalysisEvent::Log(Box::new(AnalysisLogEvent {
                session: status.session,
                sequence: status.sequence,
                level: AnalysisLogLevel::Info,
                phase: AnalysisPhase::Analyzing,
                event: "semantic.batch.started".to_string(),
                epoch: Some(batch_epoch),
                generation: None,
                uri: status_tracker.snapshot().current_uri,
                revision: None,
                batch_size: Some(file_updates.len() as u32),
                duration_ms: None,
                message: Some("semantic batch started".to_string()),
                counters: Some(shared.counters.snapshot()),
            })));

            // Release lock during heavy semantic execution
            let batch_started = std::time::Instant::now();
            drop(pending);

            #[cfg(test)]
            if let Some(gate) = shared.test_batch_gate.lock().expect("test gate lock poisoned").clone() {
                gate.wait_before();
            }

            shared.counters.semantic_batches_started.fetch_add(1, Ordering::Relaxed);
            let _span = PerfSpan::start_with_context_and_counters(
                "semantic_batch",
                PerfContext {
                    generation: compiler_workspace_state.session.last_snapshot().map(|snapshot| snapshot.generation),
                    epoch: Some(batch_epoch),
                },
                shared.counters.clone(),
            );

            let mut latest_generation = compiler_workspace_state.session.last_snapshot().map_or(0, |snapshot| snapshot.generation);
            let scan_env = ScanEnv {
                source_cache: source_cache.as_ref(),
                shared: &shared,
                event_tx: &event_tx,
                publication: &publication,
            };
            let mut delta = DiskRefreshDelta {
                file_updates: &mut file_updates,
                removals: &mut removals,
            };
            refresh_disk_sources(&scan_env, disk_refreshes, &mut delta);
            let batch = file_updates;
            let cancel = telos_semantic::CancellationToken::for_epoch(shared.epoch.clone(), batch_epoch);
            let cancelled = || shared.shutdown.load(Ordering::SeqCst) || cancel.is_cancelled();
            let _span = PerfSpan::start_with_context_and_counters(
                "semantic_solve_flow_publish",
                PerfContext {
                    generation: Some(latest_generation),
                    epoch: Some(batch_epoch),
                },
                shared.counters.clone(),
            );
            let mut mutations = Vec::new();
            for uri in removals {
                if let Some(source) = source_location_for_uri(&uri) {
                    mutations.push(telos_modules::WorkspaceSourceBatchMutation::RemoveSourceAt { source });
                }
            }
            for (uri, update) in batch {
                let Some(source) = source_location_for_uri(&uri) else { continue };
                let recovered_program = update.program.unwrap_or_else(|| {
                    let parsed = telos_ast::parser::parse(&update.text, 0);
                    let program = crate::backend::semantic_recovery_parse(&update.text, &parsed)
                        .map(|recovered| recovered.program)
                        .unwrap_or(parsed.program);
                    Arc::new(program)
                });
                mutations.push(telos_modules::WorkspaceSourceBatchMutation::SetOverlay {
                    source,
                    text: update.text,
                    revision: update.revision,
                    recovered_program: Some(recovered_program),
                });
            }
            let publication_result = compiler_workspace_state.session.apply_module_mutations_with_cancel(mutations, &cancel);
            shared
                .last_batch_duration_us
                .store(batch_started.elapsed().as_micros() as u64, Ordering::Release);
            if cancel.is_cancelled() {
                shared.counters.semantic_cancellation_requested.fetch_add(1, Ordering::Relaxed);
            }
            let mut effects = PublicationEffects::default();
            let mut publication_failed = false;
            let mut candidate_snapshot = None;
            match publication_result {
                Ok(publication_result) => {
                    latest_generation = publication_result.snapshot.generation;
                    if !cancelled() {
                        effects = publication_effects_from_compiler(&publication_result.effects);
                        candidate_snapshot = Some(publication_result.snapshot);
                    }
                }
                Err(telos_semantic::SemanticWorkspaceUpdateError::Semantic(telos_semantic::SemanticUpdateFailure::Cancelled)) if cancelled() => {
                    // A newer buffer superseded the work. The stale-batch event
                    // below accounts for it without reporting an IDE error.
                    shared.counters.semantic_cancellation_observed.fetch_add(1, Ordering::Relaxed);
                    publication_failed = true;
                }
                Err(err) => {
                    publication_failed = true;
                    let _ = event_tx.send(AnalysisEvent::Error {
                        message: format!("module mutation application failed: {err:?}"),
                    });
                    let _ = event_tx.send(AnalysisEvent::Log(Box::new(AnalysisLogEvent {
                        session: status_tracker.snapshot().session,
                        sequence: status_tracker.snapshot().sequence,
                        level: AnalysisLogLevel::Error,
                        phase: AnalysisPhase::Analyzing,
                        event: "semantic.batch.error".to_string(),
                        epoch: Some(batch_epoch),
                        generation: None,
                        uri: None,
                        revision: None,
                        batch_size: None,
                        duration_ms: None,
                        message: Some(format!("batch for epoch {batch_epoch} encountered infrastructure error: {err:?}")),
                        counters: Some(shared.counters.snapshot()),
                    })));
                }
            }

            // Epoch staleness check: if newer edits were enqueued during execution, discard intermediate result as stale
            let current_epoch = shared.epoch.load(Ordering::SeqCst);
            let discard_stale = || {
                shared.counters.stale_batches_discarded.fetch_add(1, Ordering::Relaxed);
                let _ = event_tx.send(AnalysisEvent::StaleBatchDiscarded { epoch: batch_epoch });
                let _ = event_tx.send(AnalysisEvent::Log(Box::new(AnalysisLogEvent {
                    session: status_tracker.snapshot().session,
                    sequence: status_tracker.snapshot().sequence,
                    level: AnalysisLogLevel::Info,
                    phase: AnalysisPhase::Analyzing,
                    event: "semantic.batch.cancelled".to_string(),
                    epoch: Some(batch_epoch),
                    generation: None,
                    uri: None,
                    revision: None,
                    batch_size: None,
                    duration_ms: None,
                    message: Some(format!("batch for epoch {} cancelled or superseded by {}", batch_epoch, current_epoch)),
                    counters: Some(shared.counters.snapshot()),
                })));
            };
            if publication_failed || cancelled() || current_epoch > batch_epoch {
                discard_stale();
            } else if let Some(candidate_snapshot) = candidate_snapshot {
                publish_snapshot(
                    &publication,
                    &shared.publication_notify,
                    &shared.counters,
                    &event_tx,
                    candidate_snapshot,
                    effects,
                    PublicationKind::Interactive,
                );
                status_tracker.set_generation(latest_generation);
                let status = status_tracker.transition(AnalysisPhase::Publishing, None);
                let _ = event_tx.send(AnalysisEvent::Status(status));
                let snap = shared.counters.snapshot();
                status_tracker.update_counts(
                    snap.workspace_files_discovered,
                    discovered_files.len() as u64,
                    compiler_workspace_state.session.module_session().sources().len() as u64,
                );
                let _ = event_tx.send(AnalysisEvent::Log(Box::new(AnalysisLogEvent {
                    session: status_tracker.snapshot().session,
                    sequence: status_tracker.snapshot().sequence,
                    level: AnalysisLogLevel::Info,
                    phase: AnalysisPhase::Publishing,
                    event: "snapshot.published".to_string(),
                    epoch: Some(batch_epoch),
                    generation: Some(latest_generation),
                    uri: None,
                    revision: None,
                    batch_size: None,
                    duration_ms: None,
                    message: Some(format!("published snapshot generation {latest_generation}")),
                    counters: Some(snap),
                })));
            } else {
                discard_stale();
            }

            // Re-acquire lock and notify any flush callers
            pending = shared.pending.lock().expect("worker pending lock poisoned");
            pending.is_processing = false;
            let scanner_active = shared.scan_in_progress.load(Ordering::SeqCst) || pending.workspace_scan.is_some();
            let pending_newer_work = has_analysis_work(&pending);
            let final_status = finish_status_after_batch(&mut status_tracker, scanner_active, pending_newer_work);
            let _ = event_tx.send(AnalysisEvent::Status(final_status));
            shared.condvar.notify_all();
        }
    }
}

fn finish_status_after_batch(tracker: &mut StatusTracker, scanner_active: bool, pending_newer_work: bool) -> AnalysisStatus {
    if pending_newer_work {
        tracker.transition(AnalysisPhase::Analyzing, Some(AnalysisStep::FlowAnalysis))
    } else if scanner_active {
        tracker.transition(AnalysisPhase::Indexing, Some(AnalysisStep::Discovering))
    } else {
        tracker.transition(AnalysisPhase::Ready, None)
    }
}

fn has_analysis_work(pending: &PendingWork) -> bool {
    !pending.file_updates.is_empty() || !pending.removals.is_empty() || !pending.disk_refreshes.is_empty() || pending.full_workspace_rebuild_requested
}

#[derive(Debug)]
struct CompilerWorkspaceState {
    session: telos_semantic::SemanticWorkspaceSession,
}

impl Default for CompilerWorkspaceState {
    fn default() -> Self {
        static NEXT_WORKSPACE_ID: AtomicU64 = AtomicU64::new(2);
        let workspace_id = telos_semantic::identity::WorkspaceId::from_raw(NEXT_WORKSPACE_ID.fetch_add(1, Ordering::Relaxed));
        let workspace_budget = telos_semantic::db::QueryBudget::interactive_default();
        let session = match telos_semantic::canonical_image::canonical_universe_formal_image() {
            Ok(image) => telos_semantic::SemanticWorkspaceSession::from_image(workspace_id, Arc::clone(image)),
            Err(_) => telos_semantic::SemanticWorkspaceSession::with_workspace(workspace_id),
        }
        .with_query_budget(workspace_budget);
        Self { session }
    }
}

pub(crate) fn builtin_module_from_uri(uri: &Url) -> Option<telos_modules::ModuleId> {
    telos_modules::universe_module_from_uri(uri.as_str())
}

fn publication_effects_from_compiler(effects: &telos_semantic::SemanticPublicationEffects) -> PublicationEffects {
    PublicationEffects {
        inlay_hints_changed: !effects.formal_changed.is_empty() || !effects.advisory_changed.is_empty(),
        semantic_tokens_changed: !effects.source_index_changed.is_empty(),
        diagnostic_modules: Arc::from(effects.diagnostics_changed.iter().cloned().collect::<Vec<_>>()),
    }
}

fn source_epoch(shared: &WorkerShared, uri: &Url) -> u64 {
    shared
        .source_epochs
        .lock()
        .expect("source epoch lock poisoned")
        .get(uri)
        .copied()
        .unwrap_or_default()
}

fn is_open_source(shared: &WorkerShared, uri: &Url) -> bool {
    shared.open_documents.lock().expect("open document lock poisoned").contains(uri)
}

struct ScanEnv<'a> {
    source_cache: Option<&'a SourceCache>,
    shared: &'a WorkerShared,
    event_tx: &'a mpsc::UnboundedSender<AnalysisEvent>,
    publication: &'a SemanticPublication,
}

struct DiskRefreshDelta<'a> {
    file_updates: &'a mut BTreeMap<Url, PendingSourceUpdate>,
    removals: &'a mut BTreeSet<Url>,
}

fn refresh_disk_sources(env: &ScanEnv<'_>, refreshes: BTreeSet<Url>, delta: &mut DiskRefreshDelta<'_>) {
    for uri in refreshes {
        let ticket = env.shared.epoch.load(Ordering::Acquire);
        let source_ticket = source_epoch(env.shared, &uri);
        if is_open_source(env.shared, &uri) {
            continue;
        }
        let Ok(path) = uri.to_file_path() else {
            delta.removals.insert(uri);
            continue;
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            if env.shared.epoch.load(Ordering::Acquire) != ticket || source_epoch(env.shared, &uri) != source_ticket || is_open_source(env.shared, &uri) {
                continue;
            }
            if let Some(cache) = env.source_cache {
                cache.write().expect("closed source cache lock poisoned").remove(&canonical_uri(&uri));
            }
            delta.removals.insert(uri.clone());
            let _ = env.event_tx.send(AnalysisEvent::WorkspaceFileRemoved { uri });
            continue;
        };
        let parse = telos_ast::parser::parse(&text, 0);
        if env.shared.epoch.load(Ordering::Acquire) != ticket || source_epoch(env.shared, &uri) != source_ticket || is_open_source(env.shared, &uri) {
            continue;
        }
        let source_text: Arc<str> = Arc::from(text.as_str());
        let program = Arc::new(
            crate::backend::semantic_recovery_parse(&text, &parse)
                .map(|recovered| recovered.program)
                .unwrap_or(parse.program),
        );
        let revision = SourceRevision(1);
        if let Some(cache) = env.source_cache {
            cache
                .write()
                .expect("closed source cache lock poisoned")
                .insert(canonical_uri(&uri), CachedSource { text: Arc::from(text.clone()) });
        }
        let _ = env.event_tx.send(AnalysisEvent::WorkspaceFileIndexed {
            uri: uri.clone(),
            text: source_text.clone(),
            revision,
        });
        delta.file_updates.insert(
            uri,
            PendingSourceUpdate {
                revision,
                text: source_text,
                program: Some(program),
            },
        );
    }
}

fn process_scan_batch(
    env: &ScanEnv<'_>,
    identity: &mut CompilerWorkspaceState,
    mode: AnalysisMode,
    files: Vec<crate::workspace_scan::DiscoveredFile>,
    discovered_files: &mut BTreeSet<Url>,
) {
    #[cfg(test)]
    if let Some(gate) = env.shared.test_scan_gate.lock().expect("test scan gate lock poisoned").clone() {
        gate.wait();
    }

    let batch_epoch = env.shared.epoch.load(Ordering::Acquire);
    let mut semantic_files = Vec::new();
    for discovered in files {
        let ticket = env.shared.epoch.load(Ordering::Acquire);
        let source_ticket = source_epoch(env.shared, &discovered.uri);
        if is_open_source(env.shared, &discovered.uri) {
            env.shared.counters.scan_results_discarded_for_open_document.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&discovered.path) else {
            continue;
        };
        if env.shared.epoch.load(Ordering::Acquire) != ticket
            || source_epoch(env.shared, &discovered.uri) != source_ticket
            || is_open_source(env.shared, &discovered.uri)
        {
            if is_open_source(env.shared, &discovered.uri) {
                env.shared.counters.scan_results_discarded_for_open_document.fetch_add(1, Ordering::Relaxed);
            } else {
                env.shared.counters.scan_results_discarded_as_stale.fetch_add(1, Ordering::Relaxed);
            }
            continue;
        }
        let _span = PerfSpan::start_with_context_and_counters(
            "workspace_source_parse",
            PerfContext {
                generation: identity.session.last_snapshot().map(|snapshot| snapshot.generation),
                epoch: Some(env.shared.epoch.load(Ordering::Acquire)),
            },
            env.shared.counters.clone(),
        );
        let parse = telos_ast::parser::parse(&text, 0);
        let source_text: Arc<str> = Arc::from(text.as_str());
        let program = Arc::new(
            crate::backend::semantic_recovery_parse(&text, &parse)
                .map(|recovered| recovered.program)
                .unwrap_or(parse.program),
        );
        let revision = SourceRevision(1);
        if let Some(cache) = env.source_cache {
            cache
                .write()
                .expect("closed source cache lock poisoned")
                .insert(canonical_uri(&discovered.uri), CachedSource { text: source_text.clone() });
        }
        discovered_files.insert(canonical_uri(&discovered.uri));
        env.shared.counters.workspace_files_discovered.fetch_add(1, Ordering::Relaxed);
        env.shared.counters.workspace_files_parsed.fetch_add(1, Ordering::Relaxed);
        let _ = env.event_tx.send(AnalysisEvent::WorkspaceFileIndexed {
            uri: discovered.uri.clone(),
            text: source_text.clone(),
            revision,
        });
        // Publish discovered disk sources through the canonical session in
        // both modes. Local mode limits scheduling policy; it must not create
        // a second shallow semantic world for imported declarations.
        // Skip files that sit outside an enclosing Archon.toml package's `src/`
        // root (tests/probes/benchmarks/examples, including nested negative-test
        // fixtures with their own src-less Archon.toml) or belong to the
        // built-in `universe` package when scanning the compiler monorepo root.
        // Such files stay indexed in `source_cache` without poisoning the
        // canonical workspace semantic mutation batch.
        if !should_skip_scan_semantic_file(&discovered.path) {
            semantic_files.push((discovered.uri, revision, source_text, program));
        }
    }
    if !semantic_files.is_empty() {
        // Do not let a scan candidate cross a newer interactive update. The
        // worker session may derive the candidate, but only a still-current
        // candidate may become request-visible.
        if env.shared.epoch.load(Ordering::Acquire) != batch_epoch {
            env.shared.counters.scan_results_discarded_as_stale.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let _span = PerfSpan::start_with_context_and_counters(
            "scan_semantic_publish",
            PerfContext {
                generation: identity.session.last_snapshot().map(|snapshot| snapshot.generation),
                epoch: Some(env.shared.epoch.load(Ordering::Acquire)),
            },
            env.shared.counters.clone(),
        );
        let batch_uris: Vec<String> = semantic_files.iter().map(|(uri, ..)| uri.to_string()).collect();
        let mutations = semantic_files.into_iter().filter_map(|(uri, revision, text, program)| {
            let source = source_location_for_uri(&uri)?;
            Some(telos_modules::WorkspaceSourceBatchMutation::SetDiskSnapshot {
                source,
                text,
                revision: telos_modules::SourceRevision(revision.0),
                recovered_program: Some(program),
            })
        });
        let publication = if mode == AnalysisMode::Local {
            // Local mode still indexes and links every discovered module, but
            // has no open-document deep frontier in this scan batch. Open
            // files are submitted through the interactive path below.
            identity.session.apply_module_mutations_with_deep_modules(mutations, BTreeSet::new())
        } else {
            identity.session.apply_module_mutations(mutations)
        };
        match classify_scan_semantic_publication(publication, batch_epoch, env.shared.epoch.load(Ordering::Acquire)) {
            ScanSemanticPublication::Current(publication) => {
                let effects = publication_effects_from_compiler(&publication.effects);
                publish_snapshot(
                    env.publication,
                    &env.shared.publication_notify,
                    &env.shared.counters,
                    env.event_tx,
                    publication.snapshot,
                    effects,
                    PublicationKind::Scan,
                );
            }
            ScanSemanticPublication::Stale => {
                env.shared.counters.scan_results_discarded_as_stale.fetch_add(1, Ordering::Relaxed);
            }
            ScanSemanticPublication::Failed(error) => {
                let sample = batch_uris.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
                let suffix = if batch_uris.len() > 3 {
                    format!(" (+{} more)", batch_uris.len() - 3)
                } else {
                    String::new()
                };
                let _ = env.event_tx.send(AnalysisEvent::Error {
                    message: format!("workspace scan semantic publication failed: {error} [files: {sample}{suffix}]"),
                });
            }
        }
    }
}

/// Returns `true` when `path` should stay in `source_cache` without entering
/// the canonical workspace semantic mutation batch:
/// 1. Any ancestor `Archon.toml` package has a `src/` directory and `path`
///    sits outside that `src/` directory (e.g. `tests/`, `benchmarks/`,
///    `probes/`, `examples/`, or nested `probes/fail/*` fixtures that carry
///    their own `src/`-less `Archon.toml`).
/// 2. An enclosing `Archon.toml` declares the built-in `universe` package
///    (`name = "universe"`), which is already loaded by the compiler's Universe
///    bootstrap and would otherwise collide as a user `ResolvedProjectId`.
fn should_skip_scan_semantic_file(path: &std::path::Path) -> bool {
    for dir in path.ancestors().skip(1) {
        let manifest_path = dir.join(telos_modules::MANIFEST_FILE_NAME);
        if !manifest_path.is_file() {
            continue;
        }
        let src_dir = dir.join("src");
        if src_dir.is_dir() && !path.starts_with(&src_dir) {
            return true;
        }
        if is_builtin_universe_manifest(&manifest_path) {
            return true;
        }
    }
    false
}

fn is_builtin_universe_manifest(manifest_path: &std::path::Path) -> bool {
    let Ok(contents) = std::fs::read_to_string(manifest_path) else {
        return false;
    };
    let mut in_package_section = false;
    for raw_line in contents.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_package_section = line == "[package]";
            continue;
        }
        if in_package_section
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "name"
            && value.trim().trim_matches('"') == "universe"
        {
            return true;
        }
    }
    false
}

enum ScanSemanticPublication<T> {
    Current(T),
    Stale,
    Failed(String),
}

fn classify_scan_semantic_publication<T>(
    publication: Result<T, telos_semantic::SemanticWorkspaceUpdateError>,
    batch_epoch: u64,
    current_epoch: u64,
) -> ScanSemanticPublication<T> {
    match publication {
        Ok(publication) if current_epoch == batch_epoch => ScanSemanticPublication::Current(publication),
        Ok(_) => ScanSemanticPublication::Stale,
        Err(error) => ScanSemanticPublication::Failed(format!("{error:?}")),
    }
}

fn canonical_uri(uri: &Url) -> Url {
    uri.to_file_path()
        .ok()
        .and_then(|path| {
            path.canonicalize().ok().or_else(|| {
                let file_name = path.file_name()?.to_owned();
                let parent = path.parent()?.canonicalize().ok()?;
                Some(parent.join(file_name))
            })
        })
        .and_then(|path| Url::from_file_path(path).ok())
        .unwrap_or_else(|| uri.clone())
}

#[cfg(test)]
mod scan_publication_tests {
    use super::{ScanSemanticPublication, classify_scan_semantic_publication};
    use telos_semantic::{SemanticUpdateFailure, SemanticWorkspaceUpdateError};

    #[test]
    fn failed_scan_is_reported_and_never_classified_as_current() {
        let failure = SemanticWorkspaceUpdateError::Semantic(SemanticUpdateFailure::Cancelled);
        let result = classify_scan_semantic_publication::<()>(Err(failure), 7, 7);
        assert!(matches!(result, ScanSemanticPublication::Failed(_)));
    }

    #[test]
    fn a_committed_scan_is_still_discarded_after_epoch_supersession() {
        let result = classify_scan_semantic_publication::<()>(Ok(()), 7, 8);
        assert!(matches!(result, ScanSemanticPublication::Stale));
    }
}

#[cfg(test)]
mod interactive_tests {
    use super::*;

    #[test]
    fn superseded_overlay_publishes_only_the_latest_revision_without_an_error() {
        let (service, mut events) = AnalysisService::new();
        let gate = Arc::new(TestBatchGate::default());
        service.install_test_batch_gate(gate.clone());
        let uri = Url::parse("file:///superseded-overlay.telos").unwrap();
        service.mark_open(uri.clone());
        let enqueue = |version, text: &str| {
            let program = telos_ast::parser::parse(text, 0).program;
            service.enqueue_file_update(uri.clone(), SourceRevision(version), Arc::from(text), Arc::new(program));
        };
        enqueue(1, "let value = 1\n");
        gate.wait_until_before_entered();
        let latest = "let value = true\n";
        enqueue(2, latest);
        gate.release_before();
        service.flush();

        let mut discarded = 0;
        let mut published = 0;
        while let Ok(event) = events.try_recv() {
            match event {
                AnalysisEvent::Published { .. } => published += 1,
                AnalysisEvent::StaleBatchDiscarded { .. } => discarded += 1,
                AnalysisEvent::Error { message } => panic!("unexpected analysis error: {message}"),
                AnalysisEvent::Log(log) => assert_ne!(log.event, "semantic.batch.error"),
                _ => {}
            }
        }
        assert_eq!((discarded, published), (1, 1));
        assert!(
            service
                .semantic_publication_handle()
                .contains_exact_source(&uri.to_file_path().unwrap(), latest)
        );
    }

    #[test]
    fn notify_interactive_request_and_stats_snapshot_reflect_state() {
        let (service, _events) = AnalysisService::new();
        let uri = Url::parse("file:///stats.telos").unwrap();
        service.mark_open(uri);
        {
            let _guard = service.notify_interactive_request();
            let stats = service.stats_snapshot();
            assert_eq!(stats["openDocumentCount"].as_u64(), Some(1));
            assert_eq!(stats["interactiveWaiters"].as_u64(), Some(1));
            assert_eq!(stats["scanInProgress"].as_bool(), Some(false));
            assert!(stats["lastBatchDurationUs"].is_u64());
            assert!(stats["counters"].is_object());
        }
        let after = service.stats_snapshot();
        assert_eq!(after["interactiveWaiters"].as_u64(), Some(0));
    }

    #[test]
    fn open_document_wins_over_disk_refresh() {
        let (service, _events) = AnalysisService::new();
        let uri = Url::parse("file:///open-precedence.telos").unwrap();
        service.mark_open(uri.clone());
        service.enqueue_disk_refresh(uri.clone());
        let pending = service.shared.pending.lock().expect("pending lock");
        assert!(!pending.disk_refreshes.contains(&uri), "open document must suppress queued disk refresh");
    }

    #[test]
    fn skip_scan_semantic_file_excludes_nested_srcless_fixtures_and_builtin_universe() {
        let root = std::env::temp_dir().join(format!("telos-lsp-scan-filter-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);

        // Normal package with src/ and nested src-less negative-test fixture
        let pkg = root.join("packages/measure");
        let pkg_src_file = pkg.join("src/units.telos");
        let probe_fail_dir = pkg.join("prototypes/law-table/probes/fail/invalid-fallback");
        let probe_fail_file = probe_fail_dir.join("main.telos");
        std::fs::create_dir_all(pkg_src_file.parent().unwrap()).unwrap();
        std::fs::create_dir_all(&probe_fail_dir).unwrap();
        std::fs::write(pkg.join("Archon.toml"), "[package]\nname = \"measure\"\n").unwrap();
        std::fs::write(&pkg_src_file, "class Units {}\n").unwrap();
        std::fs::write(probe_fail_dir.join("Archon.toml"), "[package]\nname = \"invalid-fallback\"\n").unwrap();
        std::fs::write(&probe_fail_file, "class Bad {}\n").unwrap();

        // Built-in universe package inside monorepo
        let universe = root.join("packages/universe");
        let universe_file = universe.join("src/diagnostic/type_error.telos");
        std::fs::create_dir_all(universe_file.parent().unwrap()).unwrap();
        std::fs::write(universe.join("Archon.toml"), "[package]\nname = \"universe\"\nnamespace = \"universe\"\n").unwrap();
        std::fs::write(&universe_file, "class TypeError {}\n").unwrap();

        assert!(
            !super::should_skip_scan_semantic_file(&pkg_src_file),
            "normal package src file must be included"
        );
        assert!(
            super::should_skip_scan_semantic_file(&probe_fail_file),
            "nested src-less fixture inside outer package with src/ must be skipped"
        );
        assert!(
            super::should_skip_scan_semantic_file(&universe_file),
            "built-in universe package must be skipped during workspace scan"
        );

        let _ = std::fs::remove_dir_all(&root);
    }
}
