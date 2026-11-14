//! Local-only HTTP/1.1 loopback server for Archon System.

use crate::system::assets::serve_static_asset;
use crate::system::identity::{is_valid_session_id, is_valid_uuid};
use crate::system::protocol::{
    ApiErrorBodyDto, ApiErrorCodeDto, ApiErrorInnerDto, CreateSessionRequestDto,
    EvaluateCellRequestDto, QueryRequestDto,
};
use crate::system::security::{
    SecurityPolicy, build_auth_cookie_header, validate_request_headers,
};
use crate::system::session_manager::{HostApiError, SessionManager};
use bytes::Bytes;
use http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use http::{HeaderValue, Method, Request, Response, StatusCode};
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::convert::Infallible;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::oneshot;

/// Running HTTP server handle bound strictly to a loopback socket.
pub struct SystemServerHandle {
    local_addr: SocketAddr,
    process_token: String,
    shutdown_tx: Option<oneshot::Sender<()>>,
    join_handle: Option<tokio::task::JoinHandle<()>>,
}

impl SystemServerHandle {
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    pub fn port(&self) -> u16 {
        self.local_addr.port()
    }

    pub fn process_token(&self) -> &str {
        &self.process_token
    }

    pub async fn shutdown(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.await;
        }
    }
}

impl Drop for SystemServerHandle {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

#[derive(Clone)]
struct ServerState {
    manager: Arc<SessionManager>,
    policy: Arc<SecurityPolicy>,
    dist_dir: Option<PathBuf>,
    auth_cookie_header: String,
}

/// Starts the Archon System HTTP/1.1 server on loopback address `127.0.0.1:<port>`.
pub async fn start_system_server(
    port: u16,
    manager: Arc<SessionManager>,
    process_token: String,
    max_request_body_bytes: usize,
    extra_allowed_origins: &[String],
    dist_dir: Option<PathBuf>,
) -> io::Result<SystemServerHandle> {
    let bind_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let listener = TcpListener::bind(bind_addr).await?;
    let local_addr = listener.local_addr()?;

    let mut policy = SecurityPolicy::for_loopback_port(
        local_addr.port(),
        process_token.clone(),
        max_request_body_bytes,
    );
    for origin in extra_allowed_origins {
        policy.allow_extra_origin(origin.clone());
    }

    let auth_cookie_header = build_auth_cookie_header(&process_token);
    let state = Arc::new(ServerState {
        manager,
        policy: Arc::new(policy),
        dist_dir,
        auth_cookie_header,
    });

    let (shutdown_tx, mut shutdown_rx) = oneshot::channel::<()>();
    let join_handle = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = &mut shutdown_rx => {
                    break;
                }
                accept_res = listener.accept() => {
                    let Ok((stream, _peer)) = accept_res else {
                        break;
                    };
                    let conn_state = Arc::clone(&state);
                    tokio::spawn(async move {
                        let io = TokioIo::new(stream);
                        let svc = service_fn(move |req| {
                            let req_state = Arc::clone(&conn_state);
                            async move { Ok::<_, Infallible>(handle_request(req_state, req).await) }
                        });
                        let _ = http1::Builder::new()
                            .serve_connection(io, svc)
                            .await;
                    });
                }
            }
        }
    });

    Ok(SystemServerHandle {
        local_addr,
        process_token,
        shutdown_tx: Some(shutdown_tx),
        join_handle: Some(join_handle),
    })
}

async fn handle_request(state: Arc<ServerState>, req: Request<Incoming>) -> Response<Full<Bytes>> {
    let path = req.uri().path().to_string();
    let method = req.method().clone();

    if let Err(rejection) =
        validate_request_headers(&state.policy, &method, &path, req.headers())
    {
        return json_response(rejection.status, &rejection.to_error_body());
    }

    if path.starts_with("/_telos/system/v1") {
        return handle_api_request(state, req).await;
    }

    if let Some(asset_resp) = serve_static_asset(
        state.dist_dir.as_deref(),
        &method,
        &path,
        &state.auth_cookie_header,
    ) {
        return asset_resp;
    }

    if method == Method::GET || method == Method::HEAD {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header(CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"))
            .header(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"))
            .body(Full::new(Bytes::from_static(
                b"Telos System UI assets not built (apps/telos-system/dist missing).",
            )))
            .expect("valid fallback response");
    }

    api_error_response(HostApiError::simple(
        StatusCode::METHOD_NOT_ALLOWED,
        ApiErrorCodeDto::InvalidRequest,
        "Method not allowed.",
    ))
}

async fn handle_api_request(state: Arc<ServerState>, req: Request<Incoming>) -> Response<Full<Bytes>> {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let max_body = state.policy.max_request_body_bytes;

    if path == "/_telos/system/v1/environments" && method == Method::GET {
        return json_response(StatusCode::OK, &state.manager.get_environments());
    }

    if path == "/_telos/system/v1/sessions" && method == Method::POST {
        let body: CreateSessionRequestDto = match read_json_body(req, max_body).await {
            Ok(v) => v,
            Err(resp) => return resp,
        };
        return match state
            .manager
            .create_session(&body.environment_id, &body.root_package_identity_key)
        {
            Ok(session) => json_response(StatusCode::CREATED, &session),
            Err(err) => api_error_response(err),
        };
    }

    if let Some(rest) = path.strip_prefix("/_telos/system/v1/sessions/") {
        let (session_id, subroute) = match rest.split_once('/') {
            Some((id, sub)) => (id, Some(sub)),
            None => (rest, None),
        };
        if !is_valid_session_id(session_id) {
            return api_error_response(HostApiError::simple(
                StatusCode::BAD_REQUEST,
                ApiErrorCodeDto::InvalidRequest,
                "Malformed session identifier.",
            ));
        }

        match (method, subroute) {
            (Method::GET, Some("browser")) => {
                return match state.manager.get_browser(session_id) {
                    Ok(snapshot) => json_response(StatusCode::OK, &snapshot),
                    Err(err) => api_error_response(err),
                };
            }
            (Method::POST, Some("queries")) => {
                let query_req: QueryRequestDto = match read_json_body(req, max_body).await {
                    Ok(v) => v,
                    Err(resp) => return resp,
                };
                return match state.manager.query(session_id, query_req) {
                    Ok(res) => json_response(StatusCode::OK, &res),
                    Err(err) => api_error_response(err),
                };
            }
            (Method::POST, Some("cells")) => {
                let cell_req: EvaluateCellRequestDto = match read_json_body(req, max_body).await {
                    Ok(v) => v,
                    Err(resp) => return resp,
                };
                if !is_valid_uuid(&cell_req.request_id) {
                    return api_error_response(HostApiError::simple(
                        StatusCode::BAD_REQUEST,
                        ApiErrorCodeDto::InvalidRequest,
                        "Cell requestId must be a valid UUID.",
                    ));
                }
                return match state
                    .manager
                    .evaluate_cell(
                        session_id,
                        cell_req.request_id,
                        cell_req.expected_runtime_version,
                        cell_req.source,
                    )
                    .await
                {
                    Ok(res) => json_response(StatusCode::OK, &res),
                    Err(err) => api_error_response(err),
                };
            }
            (Method::GET, Some("runtime")) => {
                return match state.manager.get_runtime(session_id).await {
                    Ok(runtime) => json_response(StatusCode::OK, &runtime),
                    Err(err) => api_error_response(err),
                };
            }
            (Method::DELETE, None) => {
                return match state.manager.close_session(session_id) {
                    Ok(()) => Response::builder()
                        .status(StatusCode::NO_CONTENT)
                        .header(CACHE_CONTROL, HeaderValue::from_static("no-store"))
                        .header(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"))
                        .body(Full::new(Bytes::new()))
                        .expect("valid no-content response"),
                    Err(err) => api_error_response(err),
                };
            }
            _ => {}
        }
    }

    api_error_response(HostApiError::simple(
        StatusCode::NOT_FOUND,
        ApiErrorCodeDto::InvalidRequest,
        format!("Unknown system API endpoint `{path}`."),
    ))
}

async fn read_json_body<T: DeserializeOwned>(
    req: Request<Incoming>,
    max_bytes: usize,
) -> Result<T, Response<Full<Bytes>>> {
    if let Some(len_header) = req
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<usize>().ok())
        && len_header > max_bytes
    {
        return Err(api_error_response(HostApiError::simple(
            StatusCode::PAYLOAD_TOO_LARGE,
            ApiErrorCodeDto::ResourceLimit,
            format!("Request body exceeds maximum allowed {max_bytes} bytes."),
        )));
    }

    let limited = Limited::new(req.into_body(), max_bytes);
    let collected = match limited.collect().await {
        Ok(c) => c,
        Err(_) => {
            return Err(api_error_response(HostApiError::simple(
                StatusCode::PAYLOAD_TOO_LARGE,
                ApiErrorCodeDto::ResourceLimit,
                format!("Request body exceeds maximum allowed {max_bytes} bytes."),
            )));
        }
    };
    let bytes = collected.to_bytes();
    serde_json::from_slice::<T>(&bytes).map_err(|err| {
        api_error_response(HostApiError::simple(
            StatusCode::BAD_REQUEST,
            ApiErrorCodeDto::InvalidRequest,
            format!("Invalid JSON request payload: {err}"),
        ))
    })
}

fn api_error_response(error: HostApiError) -> Response<Full<Bytes>> {
    let body = ApiErrorBodyDto {
        error: ApiErrorInnerDto {
            code: error.code,
            message: error.message,
            current_snapshot_version: error.current_snapshot_version,
            current_runtime_version: error.current_runtime_version,
        },
    };
    json_response(error.http_status, &body)
}

fn json_response<T: Serialize>(status: StatusCode, payload: &T) -> Response<Full<Bytes>> {
    let bytes = serde_json::to_vec(payload).unwrap_or_else(|_| {
        br#"{"error":{"code":"internal","message":"Response serialization failed."}}"#.to_vec()
    });
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, HeaderValue::from_static("application/json; charset=utf-8"))
        .header(CACHE_CONTROL, HeaderValue::from_static("no-store"))
        .header(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"))
        .body(Full::new(Bytes::from(bytes)))
        .expect("valid json response")
}
