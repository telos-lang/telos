//! Dedicated OS thread worker owning one session's live VM and interactive state.

use crate::system::identity::RuntimeIdentityTable;
use crate::system::limits::HostLimits;
use crate::system::protocol::{
    ApiErrorCodeDto, CellResponseDto, CellResultDto, DiagnosticDto, RuntimeSnapshotDto,
    SourceRangeDto,
};
use crate::system::runtime_projection::{inspect_runtime_passive, project_cell_value_passive};
use crate::system::static_world::RuntimeStaticLinks;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::time::Instant;
use telos_core::error::VmResourceTermination;
use telos_core::modules::canonical_artifact::LoadedUniverseArtifact;
use telos_core::value::Value;
use telos_core::vm::execution_control::{ExecutionBudget, ExecutionCancellation};
use telos_interactive::{CellDiagnosticPhase, CellOutcome, InteractiveFailure, InteractiveSession};
use tokio::sync::oneshot;

#[derive(Debug, Clone)]
pub struct WorkerConflictError {
    pub code: ApiErrorCodeDto,
    pub message: String,
    pub current_runtime_version: String,
}

#[derive(Clone)]
struct CachedCellEntry {
    expected_runtime_version: String,
    source: String,
    response: CellResponseDto,
}

enum WorkerCommand {
    EvaluateCell {
        request_id: String,
        expected_runtime_version: String,
        source: String,
        cancellation: ExecutionCancellation,
        reply: oneshot::Sender<Result<CellResponseDto, WorkerConflictError>>,
    },
    InspectRuntime {
        reply: oneshot::Sender<RuntimeSnapshotDto>,
    },
    Shutdown,
}

pub struct RuntimeWorkerHandle {
    tx: Sender<WorkerCommand>,
    join: Option<JoinHandle<()>>,
    initial_runtime_version: String,
}

impl RuntimeWorkerHandle {
    pub fn spawn(
        cwd: PathBuf,
        universe: Arc<LoadedUniverseArtifact>,
        limits: HostLimits,
        static_links: Arc<RuntimeStaticLinks>,
    ) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel::<WorkerCommand>();
        let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), String>>(1);
        let initial_runtime_version = "rt_1".to_string();
        let rv_clone = initial_runtime_version.clone();

        let join = thread::Builder::new()
            .name("archon-system-vm".to_string())
            .stack_size(32 * 1024 * 1024)
            .spawn(move || {
                let mut session = match InteractiveSession::start_with_universe(cwd, universe) {
                    Ok(session) => {
                        let _ = init_tx.send(Ok(()));
                        session
                    }
                    Err(err) => {
                        let _ = init_tx.send(Err(err.to_string()));
                        return;
                    }
                };
                let mut identities = RuntimeIdentityTable::new();
                let mut runtime_seq: u64 = 1;
                let mut runtime_version = rv_clone;
                let mut last_value: Option<Value> = None;

                let mut idempotency_order: VecDeque<String> = VecDeque::new();
                let mut idempotency_map: HashMap<String, CachedCellEntry> = HashMap::new();

                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        WorkerCommand::Shutdown => break,
                        WorkerCommand::InspectRuntime { reply } => {
                            let snap = inspect_runtime_passive(
                                &session.vm,
                                session.module,
                                last_value,
                                &runtime_version,
                                &mut identities,
                                &limits,
                                &static_links,
                            );
                            let _ = reply.send(snap);
                        }
                        WorkerCommand::EvaluateCell {
                            request_id,
                            expected_runtime_version,
                            source,
                            cancellation,
                            reply,
                        } => {
                            // 1. Check idempotency cache first.
                            if let Some(cached) = idempotency_map.get(&request_id) {
                                if cached.expected_runtime_version == expected_runtime_version
                                    && cached.source == source
                                {
                                    let _ = reply.send(Ok(cached.response.clone()));
                                } else {
                                    let _ = reply.send(Err(WorkerConflictError {
                                        code: ApiErrorCodeDto::RequestIdConflict,
                                        message: "requestId was reused with a different payload or runtime version."
                                            .to_string(),
                                        current_runtime_version: runtime_version.clone(),
                                    }));
                                }
                                continue;
                            }

                            // 2. Enforce expectedRuntimeVersion precondition.
                            if expected_runtime_version != runtime_version {
                                let _ = reply.send(Err(WorkerConflictError {
                                    code: ApiErrorCodeDto::StaleRuntime,
                                    message: "Session runtime version has advanced.".to_string(),
                                    current_runtime_version: runtime_version.clone(),
                                }));
                                continue;
                            }

                            // 3. Execute cell synchronously under strict cooperative VM budget.
                            let budget = ExecutionBudget {
                                max_steps: Some(limits.cell_max_steps),
                                max_allocated_bytes: Some(limits.cell_max_allocated_bytes),
                                deadline: Some(Instant::now() + limits.cell_timeout),
                            };
                            let outcome = session.eval_bounded(&source, budget, cancellation);
                            identities.prune_collected(|obj| session.vm.heap.try_get(obj).is_some());

                            runtime_seq += 1;
                            runtime_version = format!("rt_{runtime_seq}");

                            let response = match outcome {
                                CellOutcome::Unit => {
                                    last_value = None;
                                    CellResponseDto::Succeeded {
                                        runtime_version: runtime_version.clone(),
                                        result: CellResultDto::Unit,
                                        diagnostics: Vec::new(),
                                    }
                                }
                                CellOutcome::Value(val) => {
                                    last_value = Some(val);
                                    let projected = project_cell_value_passive(
                                        &session.vm,
                                        val,
                                        &mut identities,
                                        &limits,
                                    );
                                    CellResponseDto::Succeeded {
                                        runtime_version: runtime_version.clone(),
                                        result: CellResultDto::Value { value: projected },
                                        diagnostics: Vec::new(),
                                    }
                                }
                                CellOutcome::Failed(failure) => {
                                    let module_ref = session.vm.heap.try_get(session.module).and_then(|o| match o {
                                        telos_core::heap::Object::Module(m) => Some(m.as_ref()),
                                        _ => None,
                                    });
                                    let diag = failure.to_diagnostic(&source, module_ref);
                                    let diag_dto = DiagnosticDto {
                                        severity: "error".to_string(),
                                        code: phase_code(diag.phase).to_string(),
                                        message: diag.message,
                                        range: diag.span.map(|s| SourceRangeDto {
                                            start: s.start,
                                            end: s.end,
                                        }),
                                    };
                                    match failure {
                                        InteractiveFailure::Resource(VmResourceTermination::Cancelled) => {
                                            CellResponseDto::Cancelled {
                                                runtime_version: runtime_version.clone(),
                                                diagnostics: vec![diag_dto],
                                            }
                                        }
                                        InteractiveFailure::Resource(_) => {
                                            CellResponseDto::BudgetExceeded {
                                                runtime_version: runtime_version.clone(),
                                                diagnostics: vec![diag_dto],
                                            }
                                        }
                                        _ => CellResponseDto::Failed {
                                            runtime_version: runtime_version.clone(),
                                            diagnostics: vec![diag_dto],
                                        },
                                    }
                                }
                            };

                            // Record idempotent result with bounded FIFO eviction.
                            while idempotency_order.len() >= limits.max_cell_idempotency_entries {
                                if let Some(oldest) = idempotency_order.pop_front() {
                                    idempotency_map.remove(&oldest);
                                }
                            }
                            idempotency_order.push_back(request_id.clone());
                            idempotency_map.insert(
                                request_id,
                                CachedCellEntry {
                                    expected_runtime_version,
                                    source,
                                    response: response.clone(),
                                },
                            );

                            let _ = reply.send(Ok(response));
                        }
                    }
                }
            })
            .map_err(|err| format!("spawn system runtime worker thread: {err}"))?;

        match init_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                tx,
                join: Some(join),
                initial_runtime_version,
            }),
            Ok(Err(err)) => {
                let _ = join.join();
                Err(err)
            }
            Err(_) => {
                let _ = join.join();
                Err("system runtime worker exited during VM startup".to_string())
            }
        }
    }

    pub fn initial_runtime_version(&self) -> &str {
        &self.initial_runtime_version
    }

    pub async fn evaluate_cell(
        &self,
        request_id: String,
        expected_runtime_version: String,
        source: String,
    ) -> Result<Result<CellResponseDto, WorkerConflictError>, ()> {
        let (tx, rx) = oneshot::channel();
        let cancellation = ExecutionCancellation::new();
        let cancel_guard = CancelOnDrop(cancellation.clone());
        if self
            .tx
            .send(WorkerCommand::EvaluateCell {
                request_id,
                expected_runtime_version,
                source,
                cancellation,
                reply: tx,
            })
            .is_err()
        {
            return Err(());
        }
        match rx.await {
            Ok(res) => {
                std::mem::forget(cancel_guard);
                Ok(res)
            }
            Err(_) => Err(()),
        }
    }

    pub async fn inspect_runtime(&self) -> Result<RuntimeSnapshotDto, ()> {
        let (tx, rx) = oneshot::channel();
        if self
            .tx
            .send(WorkerCommand::InspectRuntime { reply: tx })
            .is_err()
        {
            return Err(());
        }
        rx.await.map_err(|_| ())
    }

    pub fn shutdown(mut self) {
        let _ = self.tx.send(WorkerCommand::Shutdown);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for RuntimeWorkerHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(WorkerCommand::Shutdown);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

struct CancelOnDrop(ExecutionCancellation);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

fn phase_code(phase: CellDiagnosticPhase) -> &'static str {
    match phase {
        CellDiagnosticPhase::Parse => "E_PARSE",
        CellDiagnosticPhase::Dependency => "E_DEPENDENCY",
        CellDiagnosticPhase::Compile => "E_COMPILE",
        CellDiagnosticPhase::Runtime => "E_RUNTIME",
        CellDiagnosticPhase::Resource => "E_RESOURCE",
        CellDiagnosticPhase::Fatal => "E_FATAL",
    }
}
