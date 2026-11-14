//! Host, Origin, Fetch-Metadata, process-local cookie, and content-type guards.

use crate::system::protocol::{ApiErrorBodyDto, ApiErrorCodeDto, ApiErrorInnerDto};
use http::header::{COOKIE, CONTENT_TYPE, HOST, ORIGIN};
use http::{HeaderMap, Method, StatusCode};

pub const SYSTEM_TOKEN_COOKIE_NAME: &str = "telos_system_token";
pub const SYSTEM_TOKEN_HEADER_NAME: &str = "x-telos-system-token";

/// Configuration for local-host request validation.
#[derive(Debug, Clone)]
pub struct SecurityPolicy {
    pub allowed_hosts: Vec<String>,
    pub allowed_origins: Vec<String>,
    pub process_token: String,
    pub max_request_body_bytes: usize,
}

impl SecurityPolicy {
    pub fn for_loopback_port(port: u16, process_token: String, max_request_body_bytes: usize) -> Self {
        Self {
            allowed_hosts: vec![format!("127.0.0.1:{port}")],
            allowed_origins: vec![format!("http://127.0.0.1:{port}")],
            process_token,
            max_request_body_bytes,
        }
    }

    pub fn allow_extra_origin(&mut self, origin: String) {
        if let Some(rest) = origin
            .strip_prefix("http://")
            .or_else(|| origin.strip_prefix("https://"))
        {
            let host = rest.split('/').next().unwrap_or(rest).to_string();
            if !host.is_empty() && !self.allowed_hosts.contains(&host) {
                self.allowed_hosts.push(host);
            }
        }
        if !self.allowed_origins.contains(&origin) {
            self.allowed_origins.push(origin);
        }
    }
}

/// Error produced when a request violates HTTP security policy.
#[derive(Debug, Clone)]
pub struct SecurityRejection {
    pub status: StatusCode,
    pub code: ApiErrorCodeDto,
    pub message: String,
}

impl SecurityRejection {
    pub fn to_error_body(&self) -> ApiErrorBodyDto {
        ApiErrorBodyDto {
            error: ApiErrorInnerDto {
                code: self.code,
                message: self.message.clone(),
                current_snapshot_version: None,
                current_runtime_version: None,
            },
        }
    }
}

/// Validates Host, Origin, Sec-Fetch-Site, and (for `/_telos/system/v1/*`) credential & JSON headers.
pub fn validate_request_headers(
    policy: &SecurityPolicy,
    method: &Method,
    path: &str,
    headers: &HeaderMap,
) -> Result<(), SecurityRejection> {
    // 1. Exact Host authority check (prevents DNS rebinding).
    let host = headers
        .get(HOST)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .ok_or_else(|| SecurityRejection {
            status: StatusCode::BAD_REQUEST,
            code: ApiErrorCodeDto::InvalidHost,
            message: "Missing or invalid Host header.".to_string(),
        })?;
    if !policy.allowed_hosts.iter().any(|allowed| allowed.eq_ignore_ascii_case(host)) {
        return Err(SecurityRejection {
            status: StatusCode::FORBIDDEN,
            code: ApiErrorCodeDto::InvalidHost,
            message: format!("Host `{host}` is not an allowed loopback authority."),
        });
    }

    // 2. Origin check when present (reject foreign origins and `null`).
    if let Some(origin_val) = headers.get(ORIGIN) {
        let origin = origin_val
            .to_str()
            .map(str::trim)
            .map_err(|_| SecurityRejection {
                status: StatusCode::FORBIDDEN,
                code: ApiErrorCodeDto::ForbiddenOrigin,
                message: "Malformed Origin header.".to_string(),
            })?;
        if !policy.allowed_origins.iter().any(|allowed| allowed == origin) {
            return Err(SecurityRejection {
                status: StatusCode::FORBIDDEN,
                code: ApiErrorCodeDto::ForbiddenOrigin,
                message: format!("Origin `{origin}` is forbidden."),
            });
        }
    }

    // 3. Fetch metadata guard: deny cross-site requests and require same-origin for API calls.
    let is_api = path.starts_with("/_telos/system/v1");
    if let Some(sec_site) = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok()) {
        let site = sec_site.trim();
        let allowed = if is_api {
            site == "same-origin" || site == "none"
        } else {
            site == "same-origin" || site == "same-site" || site == "none"
        };
        if !allowed {
            return Err(SecurityRejection {
                status: StatusCode::FORBIDDEN,
                code: ApiErrorCodeDto::ForbiddenOrigin,
                message: format!("Cross-site request (`Sec-Fetch-Site: {site}`) rejected."),
            });
        }
    }

    if !is_api {
        return Ok(());
    }

    // 4. Reject Originless state-changing API calls (CSRF protection) and require
    // the process-local token cookie or header on all API routes.
    if (*method == Method::POST || *method == Method::DELETE) && headers.get(ORIGIN).is_none() {
        return Err(SecurityRejection {
            status: StatusCode::FORBIDDEN,
            code: ApiErrorCodeDto::ForbiddenOrigin,
            message: "Origin header is required on mutating API requests.".to_string(),
        });
    }
    let has_valid_cookie = extract_cookie(headers, SYSTEM_TOKEN_COOKIE_NAME)
        .is_some_and(|token| constant_time_eq(token.as_bytes(), policy.process_token.as_bytes()));
    let has_valid_header = headers
        .get(SYSTEM_TOKEN_HEADER_NAME)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|token| {
            constant_time_eq(token.trim().as_bytes(), policy.process_token.as_bytes())
        });

    if !has_valid_cookie && !has_valid_header {
        return Err(SecurityRejection {
            status: StatusCode::FORBIDDEN,
            code: ApiErrorCodeDto::ForbiddenOrigin,
            message: "Missing or invalid local system session credential.".to_string(),
        });
    }

    // 5. Strict JSON Content-Type check on POST requests.
    if method == Method::POST {
        let content_type = headers
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !is_json_media_type(content_type) {
            return Err(SecurityRejection {
                status: StatusCode::UNSUPPORTED_MEDIA_TYPE,
                code: ApiErrorCodeDto::InvalidRequest,
                message: "Expected `Content-Type: application/json`.".to_string(),
            });
        }
    }

    Ok(())
}

pub fn build_auth_cookie_header(token: &str) -> String {
    format!("{SYSTEM_TOKEN_COOKIE_NAME}={token}; HttpOnly; SameSite=Strict; Path=/_telos/system/v1")
}

fn is_json_media_type(header_value: &str) -> bool {
    let media_type = header_value
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    media_type == "application/json"
        || (media_type.starts_with("application/") && media_type.ends_with("+json"))
}

fn extract_cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    for value in headers.get_all(COOKIE) {
        let Ok(raw) = value.to_str() else {
            continue;
        };
        for pair in raw.split(';') {
            let trimmed = pair.trim();
            if let Some((k, v)) = trimmed.split_once('=')
                && k.trim() == name
            {
                return Some(v.trim());
            }
        }
    }
    None
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
