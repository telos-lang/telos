//! Bounded staged session registry, idle eviction, and clean VM worker disposal.

use crate::system::catalog::{CatalogSourceConfig, EnvironmentCatalogState};
use crate::system::identity::generate_random_token;
use crate::system::limits::HostLimits;
use crate::system::protocol::{
    ApiErrorCodeDto, BrowserSnapshotDto, CellResponseDto, EnvironmentCatalogDto, QueryRequestDto,
    QueryResponseDto, RuntimeSnapshotDto, SystemSessionDto,
};
use crate::system::query::{QueryError, QueryExecutionBudget, execute_query};
use crate::system::runtime_worker::RuntimeWorkerHandle;
use crate::system::static_world::StaticWorld;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct HostApiError {
    pub http_status: http::StatusCode,
    pub code: ApiErrorCodeDto,
    pub message: String,
    pub current_snapshot_version: Option<String>,
    pub current_runtime_version: Option<String>,
}

impl HostApiError {
    pub fn simple(http_status: http::StatusCode, code: ApiErrorCodeDto, message: impl Into<String>) -> Self {
        Self {
            http_status,
            code,
            message: message.into(),
            current_snapshot_version: None,
            current_runtime_version: None,
        }
    }
}

pub struct ActiveSession {
    pub session_id: String,
    pub environment_id: String,
    pub root_package_identity_key: String,
    pub static_world: Arc<StaticWorld>,
    pub runtime: Arc<RuntimeWorkerHandle>,
    pub last_touched: Mutex<Instant>,
}

impl ActiveSession {
    pub fn touch(&self) {
        if let Ok(mut guard) = self.last_touched.lock() {
            *guard = Instant::now();
        }
    }
}

struct SessionTable {
    sessions: HashMap<String, Arc<ActiveSession>>,
    pending_count: usize,
}

/// Thread-safe coordinator owning environment catalog and bounded active sessions.
pub struct SessionManager {
    limits: HostLimits,
    catalog: RwLock<Arc<EnvironmentCatalogState>>,
    table: Mutex<SessionTable>,
    _config: CatalogSourceConfig,
}

impl SessionManager {
    pub fn from_initial_catalog(
        catalog: EnvironmentCatalogState,
        config: CatalogSourceConfig,
        limits: HostLimits,
    ) -> Self {
        Self {
            limits,
            catalog: RwLock::new(Arc::new(catalog)),
            table: Mutex::new(SessionTable {
                sessions: HashMap::new(),
                pending_count: 0,
            }),
            _config: config,
        }
    }

    pub fn get_environments(&self) -> EnvironmentCatalogDto {
        self.evict_idle_sessions();
        let cat = self.catalog.read().expect("catalog lock").clone();
        cat.to_dto()
    }

    /// Replaces the live catalog (used by refresh/tests to validate `staleCatalog`).
    pub fn replace_catalog(&self, next: EnvironmentCatalogState) {
        *self.catalog.write().expect("catalog write lock") = Arc::new(next);
    }

    /// Staged session creation: checks quotas & builds static world before claiming active slot.
    pub fn create_session(
        &self,
        environment_id: &str,
        root_package_identity_key: &str,
    ) -> Result<SystemSessionDto, HostApiError> {
        self.evict_idle_sessions();
        let cat = self.catalog.read().expect("catalog lock").clone();

        // Reserve a staged pending slot without holding lock during analysis.
        {
            let mut guard = self.table.lock().expect("session table lock");
            if guard.sessions.len() >= self.limits.max_active_sessions {
                return Err(HostApiError::simple(
                    http::StatusCode::TOO_MANY_REQUESTS,
                    ApiErrorCodeDto::ResourceLimit,
                    "Maximum active system sessions reached.",
                ));
            }
            if guard.pending_count >= self.limits.max_pending_sessions {
                return Err(HostApiError::simple(
                    http::StatusCode::TOO_MANY_REQUESTS,
                    ApiErrorCodeDto::ResourceLimit,
                    "Too many concurrent session creations in progress.",
                ));
            }
            guard.pending_count += 1;
        }

        let _pending_guard = PendingReleaseGuard { table: &self.table };

        let env_entry = cat.find_environment(environment_id).ok_or_else(|| {
            let looks_stale = environment_id.starts_with("env_");
            if looks_stale {
                HostApiError::simple(
                    http::StatusCode::CONFLICT,
                    ApiErrorCodeDto::StaleCatalog,
                    "Environment catalog generation has changed; reload environments.",
                )
            } else {
                HostApiError::simple(
                    http::StatusCode::BAD_REQUEST,
                    ApiErrorCodeDto::InvalidRequest,
                    "Unknown environmentId.",
                )
            }
        })?;

        let root_pkg = env_entry
            .resolve_root_package(root_package_identity_key)
            .ok_or_else(|| {
                let looks_stale = root_package_identity_key.starts_with("catpkg_");
                if looks_stale {
                    HostApiError::simple(
                        http::StatusCode::CONFLICT,
                        ApiErrorCodeDto::StaleCatalog,
                        "Package catalog generation has changed; reload environments.",
                    )
                } else {
                    HostApiError::simple(
                        http::StatusCode::BAD_REQUEST,
                        ApiErrorCodeDto::InvalidRequest,
                        "Unknown rootPackageIdentityKey.",
                    )
                }
            })?;

        let session_id = generate_random_token("sess");
        let static_world = StaticWorld::build_for_root(env_entry, root_pkg, &session_id)
            .map_err(|e| {
                HostApiError::simple(
                    http::StatusCode::INTERNAL_SERVER_ERROR,
                    ApiErrorCodeDto::Internal,
                    format!("Failed to analyze package closure: {e}"),
                )
            })?;

        let cwd = env_entry
            .graph
            .nodes
            .get(root_pkg.node_index)
            .map(|n| n.root_dir.clone())
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let runtime = Arc::new(
            RuntimeWorkerHandle::spawn(
                cwd,
                Arc::clone(&env_entry.toolchain.universe),
                self.limits.clone(),
                Arc::clone(&static_world.runtime_links),
            )
            .map_err(|e| {
                HostApiError::simple(
                    http::StatusCode::INTERNAL_SERVER_ERROR,
                    ApiErrorCodeDto::Internal,
                    format!("Failed to initialize session VM: {e}"),
                )
            })?,
        );
        let snapshot_version = static_world.snapshot_version.clone();
        let runtime_version = runtime.initial_runtime_version().to_string();

        let session = Arc::new(ActiveSession {
            session_id: session_id.clone(),
            environment_id: environment_id.to_string(),
            root_package_identity_key: static_world.root_package_identity_key.clone(),
            static_world,
            runtime,
            last_touched: Mutex::new(Instant::now()),
        });

        let dto = SystemSessionDto {
            session_id: session_id.clone(),
            environment_id: environment_id.to_string(),
            root_package_identity_key: session.root_package_identity_key.clone(),
            snapshot_version,
            runtime_version,
        };

        let mut guard = self.table.lock().expect("session table lock");
        if guard.sessions.len() >= self.limits.max_active_sessions {
            return Err(HostApiError::simple(
                http::StatusCode::TOO_MANY_REQUESTS,
                ApiErrorCodeDto::ResourceLimit,
                "Maximum active system sessions reached.",
            ));
        }
        guard.sessions.insert(session_id, session);
        Ok(dto)
    }

    pub fn get_browser(&self, session_id: &str) -> Result<BrowserSnapshotDto, HostApiError> {
        let session = self.lookup_session(session_id)?;
        Ok(session.static_world.browser_snapshot.clone())
    }

    pub fn query(
        &self,
        session_id: &str,
        request: QueryRequestDto,
    ) -> Result<QueryResponseDto, HostApiError> {
        let session = self.lookup_session(session_id)?;
        let budget = QueryExecutionBudget::new(self.limits.query_timeout, self.limits.query_max_ops);
        execute_query(&session.static_world, request, budget).map_err(|err| match err {
            QueryError::StaleSnapshot {
                current_snapshot_version,
            } => HostApiError {
                http_status: http::StatusCode::CONFLICT,
                code: ApiErrorCodeDto::StaleSnapshot,
                message: "Expected snapshotVersion does not match session snapshot.".to_string(),
                current_snapshot_version: Some(current_snapshot_version),
                current_runtime_version: None,
            },
            QueryError::InvalidRequest { message } => HostApiError::simple(
                http::StatusCode::BAD_REQUEST,
                ApiErrorCodeDto::InvalidRequest,
                message,
            ),
        })
    }

    pub async fn evaluate_cell(
        &self,
        session_id: &str,
        request_id: String,
        expected_runtime_version: String,
        source: String,
    ) -> Result<CellResponseDto, HostApiError> {
        if source.len() > self.limits.max_cell_source_bytes {
            return Err(HostApiError::simple(
                http::StatusCode::PAYLOAD_TOO_LARGE,
                ApiErrorCodeDto::ResourceLimit,
                "Cell source exceeds maximum allowed byte size.",
            ));
        }
        let session = self.lookup_session(session_id)?;
        let res = session
            .runtime
            .evaluate_cell(request_id, expected_runtime_version, source)
            .await
            .map_err(|()| {
                HostApiError::simple(
                    http::StatusCode::SERVICE_UNAVAILABLE,
                    ApiErrorCodeDto::HostUnavailable,
                    "Session runtime worker stopped.",
                )
            })?;
        res.map_err(|conflict| HostApiError {
            http_status: http::StatusCode::CONFLICT,
            code: conflict.code,
            message: conflict.message,
            current_snapshot_version: None,
            current_runtime_version: Some(conflict.current_runtime_version),
        })
    }

    pub async fn get_runtime(&self, session_id: &str) -> Result<RuntimeSnapshotDto, HostApiError> {
        let session = self.lookup_session(session_id)?;
        session.runtime.inspect_runtime().await.map_err(|()| {
            HostApiError::simple(
                http::StatusCode::SERVICE_UNAVAILABLE,
                ApiErrorCodeDto::HostUnavailable,
                "Session runtime worker stopped.",
            )
        })
    }

    pub fn close_session(&self, session_id: &str) -> Result<(), HostApiError> {
        let removed = {
            let mut guard = self.table.lock().expect("session table lock");
            guard.sessions.remove(session_id)
        };
        match removed {
            Some(session) => {
                drop(session);
                Ok(())
            }
            None => Err(HostApiError::simple(
                http::StatusCode::NOT_FOUND,
                ApiErrorCodeDto::UnknownSession,
                "Unknown session identifier.",
            )),
        }
    }

    pub fn active_session_count(&self) -> usize {
        self.table.lock().expect("session table lock").sessions.len()
    }

    fn lookup_session(&self, session_id: &str) -> Result<Arc<ActiveSession>, HostApiError> {
        self.evict_idle_sessions();
        let guard = self.table.lock().expect("session table lock");
        let session = guard.sessions.get(session_id).cloned().ok_or_else(|| {
            HostApiError::simple(
                http::StatusCode::NOT_FOUND,
                ApiErrorCodeDto::UnknownSession,
                "Unknown or closed session identifier.",
            )
        })?;
        session.touch();
        Ok(session)
    }

    pub fn evict_idle_sessions(&self) {
        let now = Instant::now();
        let ttl = self.limits.session_idle_ttl;
        let mut guard = self.table.lock().expect("session table lock");
        guard.sessions.retain(|_, sess| {
            let elapsed = sess
                .last_touched
                .lock()
                .map(|t| now.saturating_duration_since(*t))
                .unwrap_or_default();
            elapsed < ttl
        });
    }
}

struct PendingReleaseGuard<'a> {
    table: &'a Mutex<SessionTable>,
}

impl Drop for PendingReleaseGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.table.lock() {
            guard.pending_count = guard.pending_count.saturating_sub(1);
        }
    }
}
