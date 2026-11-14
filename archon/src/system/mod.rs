//! Archon System local host: semantic browser, query engine, and bounded runtime server.

pub mod assets;
pub mod catalog;
pub mod identity;
pub mod limits;
pub mod protocol;
pub mod query;
pub mod runtime_projection;
pub mod runtime_worker;
pub mod security;
pub mod server;
pub mod session_manager;
pub mod static_projection;
pub mod static_world;

use crate::cli::{ArchonError, SystemArgs};
use crate::system::assets::locate_dist_dir;
use crate::system::catalog::{CatalogSourceConfig, EnvironmentCatalogState};
use crate::system::identity::generate_random_token;
use crate::system::limits::HostLimits;
use crate::system::server::start_system_server;
use crate::system::session_manager::SessionManager;
use std::sync::Arc;

/// Runs `archon system`: discovers the workspace catalog, binds a loopback HTTP host, and blocks until Ctrl+C.
pub fn run_system_command(
    args: SystemArgs,
    open_browser_fn: fn(&str) -> Result<(), ArchonError>,
) -> Result<(), ArchonError> {
    let config = CatalogSourceConfig {
        manifest_path: args.manifest_path.clone(),
        toolchain: args.toolchain.clone(),
        target_dir: args.target_dir.clone(),
        registry: args.registry.clone(),
        locked: args.locked,
        offline: args.offline,
    };
    let catalog = EnvironmentCatalogState::discover(&config, 1)?;
    let limits = HostLimits::default();
    let max_body = limits.max_request_body_bytes;
    let manager = Arc::new(SessionManager::from_initial_catalog(
        catalog,
        config,
        limits,
    ));

    let dist_dir = locate_dist_dir(args.ui_dist.as_deref());
    let process_token = generate_random_token("tok");

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|err| ArchonError::Run(format!("failed to start async runtime: {err}")))?;

    rt.block_on(async move {
        let handle = start_system_server(
            args.port,
            manager,
            process_token,
            max_body,
            &args.allow_origin,
            dist_dir,
        )
        .await
        .map_err(|err| ArchonError::Run(format!("failed to bind Telos System host: {err}")))?;

        let url = format!("http://127.0.0.1:{}/", handle.port());
        println!("Telos System listening at {url}");
        if args.open {
            let _ = open_browser_fn(&url);
        }

        let _ = tokio::signal::ctrl_c().await;
        handle.shutdown().await;
        Ok(())
    })
}
