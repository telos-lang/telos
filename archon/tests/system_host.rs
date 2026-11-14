//! Integration tests for `archon system` HTTP/1.1 loopback host (`CLIT003.C2`).

use archon::system::catalog::{CatalogSourceConfig, EnvironmentCatalogState};
use archon::system::limits::HostLimits;
use archon::system::security::SYSTEM_TOKEN_COOKIE_NAME;
use archon::system::server::{SystemServerHandle, start_system_server};
use archon::system::session_manager::SessionManager;
use serde_json::{Value as JsonValue, json};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{
    build_full_universe_telosc, write_full_universe_telosc,
};
use telos_core::modules::canonical_universe::canonical_universe_program;

fn universe_path() -> &'static Path {
    static UNIVERSE: OnceLock<(Option<tempfile::TempDir>, PathBuf)> = OnceLock::new();
    &UNIVERSE
        .get_or_init(|| {
            let (directory, path) = match std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH") {
                Some(path) => (None, PathBuf::from(path)),
                None => {
                    let directory = tempfile::tempdir().expect("universe directory");
                    let path = directory.path().join("universe.telosc");
                    (Some(directory), path)
                }
            };
            if !path.is_file() {
                let program =
                    canonical_universe_program().expect("canonical universe program");
                let built = build_full_universe_telosc(program, &ValidationLimits::default())
                    .expect("build Universe");
                write_full_universe_telosc(&path, &built).expect("write Universe");
            }
            (directory, path)
        })
        .1
}

fn write_file(root: &Path, relative: &str, text: &str) {
    let file = root.join(relative);
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).expect("create parent dirs");
    }
    std::fs::write(file, text).expect("write fixture file");
}

fn write_toolchain(root: &Path) -> PathBuf {
    let dir = root.join("toolchain");
    write_file(
        &dir,
        "toolchain.toml",
        &format!(
            "id = \"test-toolchain\"\ncompatibility = \"test-compat\"\nuniverse = \"{}\"\n",
            universe_path().display()
        ),
    );
    dir
}

struct WorkspaceFixture {
    _scratch: tempfile::TempDir,
    app_manifest: PathBuf,
    demo_dir: PathBuf,
    demo_manifest: PathBuf,
    toolchain_dir: PathBuf,
    dist_dir: PathBuf,
}

fn setup_workspace_fixture() -> WorkspaceFixture {
    let scratch = tempfile::tempdir().expect("tempdir");
    let root = scratch.path();
    let toolchain_dir = write_toolchain(root);

    let alpha_src = "class Item {\n  value() -> Int { 1 }\n}\nexport Item\n";
    let beta_src = "class Item {\n  label() -> String { \"beta\" }\n}\nexport Item\n";
    let model_src = r#"trait Identifiable {
  id -> Int
}

const answer: Int = 42

export fn add(_ x: Int, _ y: Int) -> Int {
  x + y
}

base class Base {
  mut baseVal: Int
  mut _tag: String

  init Self(_ v: Int) {
    baseVal = v
    _tag = "base"
  }

  describe() -> String {
    _tag
  }

  Self.kindName() -> String {
    "Base"
  }
}

class Derived is Base {
  mut ownVal: Int

  init Self(_ v: Int, _ o: Int) {
    super(v)
    ownVal = o
  }

  describe() -> String {
    "derived"
  }

  id -> Int {
    ownVal
  }

  Self.kindName() -> String {
    "Derived"
  }
}

impl Identifiable for Derived {}

export Identifiable, answer, Base, Derived
"#;

    // 1. Standalone multi-module library package `demo` (for session & cell runtime tests)
    let runtime_helpers_src = r#"export class Spy {
  mut _next: Spy | Int
  mut tripped: Bool

  init Self() {
    _next = 0
    tripped = false
  }

  setNext(_ n: Spy) -> Unit {
    _next = n
  }

  danger -> Int {
    tripped = true
    99
  }

  toString -> String {
    tripped = true
    "spy"
  }
}

export class Node {
  mut _a: Node | Int
  mut _b: Node | Int
  mut _c: Node | Int
  mut _d: Node | Int

  init Self(_ a: Node | Int, _ b: Node | Int, _ c: Node | Int, _ d: Node | Int) {
    _a = a
    _b = b
    _c = c
    _d = d
  }
}
"#;
    write_file(
        root,
        "demo/Archon.toml",
        "[package]\nname = \"demo\"\nnamespace = \"demo\"\nversion = \"0.1.0\"\n\n[lib]\nroot = \"demo\"\n",
    );
    write_file(
        root,
        "demo/src/.telos",
        "expose .alpha\nexpose .beta\nexpose .model\nexpose .runtime_helpers\n",
    );
    write_file(root, "demo/src/alpha.telos", alpha_src);
    write_file(root, "demo/src/beta.telos", beta_src);
    write_file(root, "demo/src/model.telos", model_src);
    write_file(root, "demo/src/runtime_helpers.telos", runtime_helpers_src);

    // 2. Standalone multi-module binary package `app` whose `main` loops forever if executed
    write_file(
        root,
        "app/Archon.toml",
        "[package]\nname = \"app\"\nnamespace = \"app\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"app\"\nentry = \"app.main\"\n",
    );
    write_file(
        root,
        "app/src/.telos",
        "expose .alpha\nexpose .beta\nexpose .model\nexpose .main\n",
    );
    write_file(root, "app/src/alpha.telos", alpha_src);
    write_file(root, "app/src/beta.telos", beta_src);
    write_file(root, "app/src/model.telos", model_src);
    write_file(
        root,
        "app/src/main.telos",
        "from .alpha import Item as AlphaItem\nfrom .beta import Item as BetaItem\nfrom .model import Base, Derived, Identifiable, answer\nimport .model as model\n\nwhile true { }\n",
    );

    // 4. Static UI dist directory + an adjacent file outside dist root for traversal checks
    let dist_dir = root.join("dist");
    write_file(
        root,
        "dist/index.html",
        "<!doctype html><html><head><title>Telos System</title></head><body><script src=\"/assets/app.js\"></script></body></html>",
    );
    write_file(root, "dist/assets/app.js", "console.log('ok');");
    write_file(root, "secret.txt", "TOP_SECRET_HOST_FILE");

    WorkspaceFixture {
        demo_dir: root.join("demo"),
        app_manifest: root.join("app/Archon.toml"),
        demo_manifest: root.join("demo/Archon.toml"),
        toolchain_dir,
        dist_dir,
        _scratch: scratch,
    }
}

struct TestHost {
    _rt: tokio::runtime::Runtime,
    handle: Option<SystemServerHandle>,
    manager: Arc<SessionManager>,
    addr: SocketAddr,
    token: String,
    origin: String,
    host_header: String,
}

impl TestHost {
    fn start(
        manifest_path: &Path,
        toolchain_dir: &Path,
        dist_dir: Option<PathBuf>,
        limits: HostLimits,
    ) -> Self {
        let config = CatalogSourceConfig {
            manifest_path: Some(manifest_path.to_path_buf()),
            toolchain: Some(toolchain_dir.to_path_buf()),
            target_dir: None,
            registry: None,
            locked: false,
            offline: true,
        };
        let catalog = EnvironmentCatalogState::discover(&config, 1).expect("discover catalog");
        let max_body = limits.max_request_body_bytes;
        let manager = Arc::new(SessionManager::from_initial_catalog(
            catalog, config, limits,
        ));
        let token = "tok_test_0123456789abcdef0123456789abcdef".to_string();

        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let handle = rt.block_on(async {
            start_system_server(
                0,
                Arc::clone(&manager),
                token.clone(),
                max_body,
                &[],
                dist_dir,
            )
            .await
            .expect("start loopback test server")
        });
        let addr = handle.local_addr();
        let host_header = format!("127.0.0.1:{}", addr.port());
        let origin = format!("http://{host_header}");
        Self {
            _rt: rt,
            handle: Some(handle),
            manager,
            addr,
            token,
            origin,
            host_header,
        }
    }

    fn raw_request(
        &self,
        method: &str,
        path: &str,
        host_header: &str,
        extra_headers: &[(&str, &str)],
        body: &[u8],
    ) -> RawHttpResponse {
        let mut stream = TcpStream::connect(self.addr).expect("connect test host");
        stream
            .set_read_timeout(Some(Duration::from_secs(20)))
            .expect("read timeout");

        let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {host_header}\r\n");
        let mut has_content_length = false;
        for (k, v) in extra_headers {
            if k.eq_ignore_ascii_case("content-length") {
                has_content_length = true;
            }
            req.push_str(&format!("{k}: {v}\r\n"));
        }
        if !body.is_empty() && !has_content_length {
            req.push_str(&format!("Content-Length: {}\r\n", body.len()));
        }
        req.push_str("Connection: close\r\n\r\n");

        stream
            .write_all(req.as_bytes())
            .expect("write request head");
        if !body.is_empty() {
            let _ = stream.write_all(body);
        }
        let _ = stream.flush();

        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut header_end: Option<usize> = None;
        let mut expected_total: Option<usize> = None;
        let mut is_chunked = false;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if header_end.is_none()
                        && let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n")
                    {
                        let body_start = pos + 4;
                        header_end = Some(body_start);
                        let head = String::from_utf8_lossy(&buf[..pos]);
                        if let Some(content_len) = head.lines().find_map(|line| {
                            let (name, val) = line.split_once(':')?;
                            name.trim()
                                .eq_ignore_ascii_case("content-length")
                                .then(|| val.trim().parse::<usize>().ok())
                                .flatten()
                        }) {
                            expected_total = Some(body_start + content_len);
                        } else {
                            is_chunked = head.lines().any(|line| {
                                line.split_once(':').is_some_and(|(name, val)| {
                                    name.trim().eq_ignore_ascii_case("transfer-encoding")
                                        && val.to_ascii_lowercase().contains("chunked")
                                })
                            });
                        }
                    }
                    if let Some(total) = expected_total
                        && buf.len() >= total
                    {
                        break;
                    }
                    if is_chunked
                        && let Some(body_start) = header_end
                        && (buf[body_start..] == *b"0\r\n\r\n"
                            || buf[body_start..].ends_with(b"\r\n0\r\n\r\n"))
                    {
                        break;
                    }
                }
                Err(err)
                    if matches!(
                        err.kind(),
                        std::io::ErrorKind::Interrupted | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    if let Some(total) = expected_total
                        && buf.len() >= total
                    {
                        break;
                    }
                    continue;
                }
                Err(err)
                    if matches!(
                        err.kind(),
                        std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
                    ) && (expected_total.is_some_and(|total| buf.len() >= total)
                        || (is_chunked
                            && header_end.is_some_and(|s| {
                                buf[s..] == *b"0\r\n\r\n" || buf[s..].ends_with(b"\r\n0\r\n\r\n")
                            }))) =>
                {
                    break;
                }
                Err(err) => panic!("read full response: {err}"),
            }
        }
        parse_raw_response(&buf)
    }

    fn api_get(&self, path: &str, cookie: Option<&str>) -> RawHttpResponse {
        let cookie_val = cookie
            .map(str::to_string)
            .unwrap_or_else(|| format!("{SYSTEM_TOKEN_COOKIE_NAME}={}", self.token));
        self.raw_request(
            "GET",
            path,
            &self.host_header,
            &[("Cookie", &cookie_val)],
            b"",
        )
    }

    fn api_post(&self, path: &str, cookie: Option<&str>, payload: &JsonValue) -> RawHttpResponse {
        let cookie_val = cookie
            .map(str::to_string)
            .unwrap_or_else(|| format!("{SYSTEM_TOKEN_COOKIE_NAME}={}", self.token));
        let body = serde_json::to_vec(payload).expect("serialize JSON request");
        self.raw_request(
            "POST",
            path,
            &self.host_header,
            &[
                ("Cookie", &cookie_val),
                ("Origin", &self.origin),
                ("Content-Type", "application/json"),
            ],
            &body,
        )
    }

    fn api_delete(&self, path: &str, cookie: Option<&str>) -> RawHttpResponse {
        let cookie_val = cookie
            .map(str::to_string)
            .unwrap_or_else(|| format!("{SYSTEM_TOKEN_COOKIE_NAME}={}", self.token));
        self.raw_request(
            "DELETE",
            path,
            &self.host_header,
            &[("Cookie", &cookie_val), ("Origin", &self.origin)],
            b"",
        )
    }
}

impl Drop for TestHost {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            self._rt.block_on(handle.shutdown());
        }
    }
}

struct RawHttpResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl RawHttpResponse {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn body_str(&self) -> &str {
        std::str::from_utf8(&self.body).expect("utf-8 response body")
    }

    fn json(&self) -> JsonValue {
        serde_json::from_slice(&self.body).expect("JSON response body")
    }
}

fn parse_raw_response(raw: &[u8]) -> RawHttpResponse {
    let sep = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("HTTP header separator");
    let head = std::str::from_utf8(&raw[..sep]).expect("utf-8 HTTP headers");
    let body = raw[sep + 4..].to_vec();

    let mut lines = head.split("\r\n");
    let status_line = lines.next().expect("status line");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .expect("status code token")
        .parse::<u16>()
        .expect("numeric HTTP status");

    let mut headers = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    RawHttpResponse {
        status,
        headers,
        body,
    }
}

fn extract_cookie_pair(set_cookie: &str) -> String {
    set_cookie
        .split(';')
        .next()
        .expect("cookie name=value")
        .trim()
        .to_string()
}

fn create_session_json(host: &TestHost, cookie: Option<&str>) -> JsonValue {
    let envs = host.api_get("/_telos/system/v1/environments", cookie);
    assert_eq!(envs.status, 200, "GET /environments: {}", envs.body_str());
    let envs_json = envs.json();
    let env = &envs_json["environments"][0];
    let env_id = env["environmentId"].as_str().unwrap();
    let pkg_key = env["packages"][0]["identityKey"]
        .as_str()
        .unwrap();

    let created = host.api_post(
        "/_telos/system/v1/sessions",
        cookie,
        &json!({
            "environmentId": env_id,
            "rootPackageIdentityKey": pkg_key,
        }),
    );
    assert_eq!(
        created.status,
        201,
        "POST /sessions failed: {}",
        created.body_str()
    );
    created.json()
}

fn fake_uuid(n: u32) -> String {
    format!("00000000-0000-4000-8000-{n:012}")
}

#[test]
fn security_matrix_enforces_loopback_host_origin_cookie_csp_limits_and_traversal() {
    let fx = setup_workspace_fixture();
    let mut limits = HostLimits::default();
    limits.max_request_body_bytes = 256;

    let host = TestHost::start(
        &fx.demo_manifest,
        &fx.toolchain_dir,
        Some(fx.dist_dir.clone()),
        limits,
    );

    // 1. HTML entry sets API-scoped HttpOnly SameSite=Strict cookie, no-store, nosniff, and strict CSP.
    let root_resp = host.raw_request("GET", "/", &host.host_header, &[], b"");
    assert_eq!(root_resp.status, 200);
    assert!(root_resp.header("access-control-allow-origin").is_none());
    assert_eq!(root_resp.header("cache-control"), Some("no-store"));
    assert_eq!(root_resp.header("x-content-type-options"), Some("nosniff"));
    let csp = root_resp
        .header("content-security-policy")
        .expect("CSP header on index.html");
    assert!(csp.contains("default-src 'none'"), "csp={csp}");
    assert!(csp.contains("script-src 'self'"), "csp={csp}");
    let set_cookie = root_resp
        .header("set-cookie")
        .expect("Set-Cookie header on index.html");
    assert!(set_cookie.contains("HttpOnly"), "set_cookie={set_cookie}");
    assert!(
        set_cookie.contains("SameSite=Strict"),
        "set_cookie={set_cookie}"
    );
    assert!(
        set_cookie.contains("Path=/_telos/system/v1"),
        "set_cookie={set_cookie}"
    );
    let cookie = extract_cookie_pair(set_cookie);

    // 2. `localhost:<port>` and foreign Host headers are rejected (`403 invalidHost`).
    let localhost_host = format!("localhost:{}", host.addr.port());
    let bad_localhost = host.raw_request(
        "GET",
        "/_telos/system/v1/environments",
        &localhost_host,
        &[("Cookie", &cookie)],
        b"",
    );
    assert_eq!(bad_localhost.status, 403);
    assert_eq!(bad_localhost.json()["error"]["code"], "invalidHost");

    let bad_evil = host.raw_request(
        "GET",
        "/_telos/system/v1/environments",
        &format!("evil.test:{}", host.addr.port()),
        &[("Cookie", &cookie)],
        b"",
    );
    assert_eq!(bad_evil.status, 403);
    assert_eq!(bad_evil.json()["error"]["code"], "invalidHost");

    // 3. Foreign Origin, `Origin: null`, and missing Origin on mutating requests -> `403 forbiddenOrigin`.
    let bad_origin = host.raw_request(
        "POST",
        "/_telos/system/v1/sessions",
        &host.host_header,
        &[
            ("Cookie", &cookie),
            ("Origin", "http://evil.example"),
            ("Content-Type", "application/json"),
        ],
        b"{}",
    );
    assert_eq!(bad_origin.status, 403);
    assert_eq!(bad_origin.json()["error"]["code"], "forbiddenOrigin");

    let null_origin = host.raw_request(
        "POST",
        "/_telos/system/v1/sessions",
        &host.host_header,
        &[
            ("Cookie", &cookie),
            ("Origin", "null"),
            ("Content-Type", "application/json"),
        ],
        b"{}",
    );
    assert_eq!(null_origin.status, 403);
    assert_eq!(null_origin.json()["error"]["code"], "forbiddenOrigin");

    let missing_origin_post = host.raw_request(
        "POST",
        "/_telos/system/v1/sessions",
        &host.host_header,
        &[("Cookie", &cookie), ("Content-Type", "application/json")],
        b"{}",
    );
    assert_eq!(missing_origin_post.status, 403);
    assert_eq!(
        missing_origin_post.json()["error"]["code"],
        "forbiddenOrigin"
    );

    let missing_origin_delete = host.raw_request(
        "DELETE",
        "/_telos/system/v1/sessions/sess_abcdef1234567890",
        &host.host_header,
        &[("Cookie", &cookie)],
        b"",
    );
    assert_eq!(missing_origin_delete.status, 403);
    assert_eq!(
        missing_origin_delete.json()["error"]["code"],
        "forbiddenOrigin"
    );

    // 4. Cross-site Sec-Fetch-Site rejected even with valid cookie and Host.
    let cross_site = host.raw_request(
        "GET",
        "/_telos/system/v1/environments",
        &host.host_header,
        &[("Cookie", &cookie), ("Sec-Fetch-Site", "cross-site")],
        b"",
    );
    assert_eq!(cross_site.status, 403);
    assert_eq!(cross_site.json()["error"]["code"], "forbiddenOrigin");

    // 5. Missing/wrong session credential rejected.
    let no_cred = host.raw_request(
        "GET",
        "/_telos/system/v1/environments",
        &host.host_header,
        &[],
        b"",
    );
    assert_eq!(no_cred.status, 403);
    assert_eq!(no_cred.json()["error"]["code"], "forbiddenOrigin");

    let wrong_cred = host.raw_request(
        "GET",
        "/_telos/system/v1/environments",
        &host.host_header,
        &[("Cookie", &format!("{SYSTEM_TOKEN_COOKIE_NAME}=wrong_token"))],
        b"",
    );
    assert_eq!(wrong_cred.status, 403);
    assert_eq!(wrong_cred.json()["error"]["code"], "forbiddenOrigin");

    // 6. Non-JSON POST -> `415 invalidRequest`.
    let non_json = host.raw_request(
        "POST",
        "/_telos/system/v1/sessions",
        &host.host_header,
        &[
            ("Cookie", &cookie),
            ("Origin", &host.origin),
            ("Content-Type", "text/plain"),
        ],
        b"hello",
    );
    assert_eq!(non_json.status, 415);
    assert_eq!(non_json.json()["error"]["code"], "invalidRequest");

    // 7. Oversized JSON body -> `413 resourceLimit`.
    let big_payload = vec![b'a'; 512];
    let oversized = host.raw_request(
        "POST",
        "/_telos/system/v1/sessions",
        &host.host_header,
        &[
            ("Cookie", &cookie),
            ("Origin", &host.origin),
            ("Content-Type", "application/json"),
        ],
        &big_payload,
    );
    assert_eq!(oversized.status, 413);
    assert_eq!(oversized.json()["error"]["code"], "resourceLimit");

    // 8. Unknown API route -> `404` JSON `invalidRequest`.
    let unknown_api = host.api_get("/_telos/system/v1/does-not-exist", Some(&cookie));
    assert_eq!(unknown_api.status, 404);
    assert_eq!(unknown_api.json()["error"]["code"], "invalidRequest");
    assert!(unknown_api.header("access-control-allow-origin").is_none());

    // 9. Path traversal rejected cleanly with 404 without leaking adjacent files.
    for bad_path in ["/assets/../../../secret.txt", "/assets/%2e%2e/secret.txt"] {
        let traversal = host.raw_request("GET", bad_path, &host.host_header, &[], b"");
        assert_eq!(traversal.status, 404, "path={bad_path}");
        assert!(!traversal.body_str().contains("TOP_SECRET_HOST_FILE"));
        assert!(!traversal.body_str().contains("assets not built"));
        assert!(traversal.header("access-control-allow-origin").is_none());
    }
}

#[test]
fn catalog_replace_and_session_limits_and_close_lifecycle() {
    let fx = setup_workspace_fixture();
    let mut limits = HostLimits::default();
    limits.max_active_sessions = 1;

    let host = TestHost::start(
        &fx.demo_manifest,
        &fx.toolchain_dir,
        None,
        limits,
    );

    // 1. Discover environment and create first session (`201`).
    let envs = host.api_get("/_telos/system/v1/environments", None).json();
    let env_id = envs["environments"][0]["environmentId"].as_str().unwrap().to_string();
    let pkg_key = envs["environments"][0]["packages"][0]["identityKey"]
        .as_str()
        .unwrap()
        .to_string();

    let s1 = host.api_post(
        "/_telos/system/v1/sessions",
        None,
        &json!({
            "environmentId": env_id,
            "rootPackageIdentityKey": pkg_key,
        }),
    );
    assert_eq!(s1.status, 201);
    let session1_id = s1.json()["sessionId"].as_str().unwrap().to_string();

    // 2. Second session exceeds `max_active_sessions` -> `429 resourceLimit`.
    let s2_over = host.api_post(
        "/_telos/system/v1/sessions",
        None,
        &json!({
            "environmentId": env_id,
            "rootPackageIdentityKey": pkg_key,
        }),
    );
    assert_eq!(s2_over.status, 429);
    assert_eq!(s2_over.json()["error"]["code"], "resourceLimit");

    // 3. Closing session 1 returns `204` and subsequent queries fail with `404 unknownSession`.
    let del = host.api_delete(&format!("/_telos/system/v1/sessions/{session1_id}"), None);
    assert_eq!(del.status, 204);

    let after_del = host.api_get(&format!("/_telos/system/v1/sessions/{session1_id}/browser"), None);
    assert_eq!(after_del.status, 404);
    assert_eq!(after_del.json()["error"]["code"], "unknownSession");

    // 4. Replace catalog -> using stale `environmentId` returns `409 staleCatalog`.
    let next_config = CatalogSourceConfig {
        manifest_path: Some(fx.demo_manifest.clone()),
        toolchain: Some(fx.toolchain_dir.clone()),
        target_dir: None,
        registry: None,
        locked: false,
        offline: true,
    };
    let next_catalog =
        EnvironmentCatalogState::discover(&next_config, 2).expect("discover updated catalog");
    host.manager.replace_catalog(next_catalog);

    let stale_cat = host.api_post(
        "/_telos/system/v1/sessions",
        None,
        &json!({
            "environmentId": env_id,
            "rootPackageIdentityKey": pkg_key,
        }),
    );
    assert_eq!(stale_cat.status, 409);
    assert_eq!(stale_cat.json()["error"]["code"], "staleCatalog");

    // 5. Using the new catalog generation creates a session successfully (`201`).
    let s2 = create_session_json(&host, None);
    assert!(s2["sessionId"].as_str().unwrap().starts_with("sess-"));
}

#[test]
fn static_world_zero_execution_duplicate_names_queries_and_products() {
    let fx = setup_workspace_fixture();
    // Point the host at `app`, whose `main.telos` runs `while true { }` at top level.
    let host = TestHost::start(
        &fx.app_manifest,
        &fx.toolchain_dir,
        None,
        HostLimits::default(),
    );

    // 1. Session creation & GET /browser finish promptly with zero VM execution.
    let sess = create_session_json(&host, None);
    let session_id = sess["sessionId"].as_str().unwrap();
    let snap_ver = sess["snapshotVersion"].as_str().unwrap();

    let browser_resp = host.api_get(&format!("/_telos/system/v1/sessions/{session_id}/browser"), None);
    assert_eq!(browser_resp.status, 200);
    let browser = browser_resp.json();
    assert_eq!(browser["snapshotVersion"], snap_ver);

    let decls = browser["declarations"].as_array().unwrap();
    let modules = browser["modules"].as_array().unwrap();
    let packages = browser["packages"].as_array().unwrap();
    let members = browser["members"].as_array().unwrap();
    let products = browser["artifactProducts"].as_array().unwrap();

    // 2. Duplicate leaf names (`demo.alpha::Item` and `demo.beta::Item`) have distinct identity keys.
    let alpha_mod = modules
        .iter()
        .find(|m| m["path"].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect::<Vec<_>>() == ["alpha"])
        .expect("demo.alpha module")["identityKey"]
        .as_str()
        .unwrap();
    let beta_mod = modules
        .iter()
        .find(|m| m["path"].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect::<Vec<_>>() == ["beta"])
        .expect("demo.beta module")["identityKey"]
        .as_str()
        .unwrap();
    let alpha_item = decls
        .iter()
        .find(|d| d["name"] == "Item" && d["moduleIdentityKey"] == alpha_mod)
        .expect("alpha::Item");
    let beta_item = decls
        .iter()
        .find(|d| d["name"] == "Item" && d["moduleIdentityKey"] == beta_mod)
        .expect("beta::Item");
    assert_ne!(alpha_item["identityKey"], beta_item["identityKey"]);
    assert_ne!(alpha_mod, beta_mod);

    // 3. Locate `Base`, `Derived`, their metaclasses, `Identifiable`, `answer`, `add`, and overriding `describe`.
    let base_decl = decls.iter().find(|d| d["name"] == "Base" && d["kind"] == "class").expect("Base class");
    let derived_decl = decls.iter().find(|d| d["name"] == "Derived" && d["kind"] == "class").expect("Derived class");
    let ident_trait = decls.iter().find(|d| d["name"] == "Identifiable" && d["kind"] == "trait").expect("Identifiable trait");
    let fn_add = decls.iter().find(|d| d["name"] == "add" && d["kind"] == "function").expect("add fn");
    let const_answer = decls.iter().find(|d| d["name"] == "answer" && d["kind"] == "constant").expect("answer const");

    let base_meta_key = browser["relations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["kind"] == "metaclassOf" && r["sourceIdentityKey"] == base_decl["identityKey"])
        .map(|r| r["targetIdentityKey"].as_str().unwrap().to_string())
        .or_else(|| {
            decls
                .iter()
                .find(|d| d["name"] == "Base class" && d["kind"] == "metaclass")
                .map(|d| d["identityKey"].as_str().unwrap().to_string())
        })
        .expect("Base metaclass identityKey");
    let derived_meta_key = browser["relations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["kind"] == "metaclassOf" && r["sourceIdentityKey"] == derived_decl["identityKey"])
        .map(|r| r["targetIdentityKey"].as_str().unwrap().to_string())
        .or_else(|| {
            decls
                .iter()
                .find(|d| d["name"] == "Derived class" && d["kind"] == "metaclass")
                .map(|d| d["identityKey"].as_str().unwrap().to_string())
        })
        .expect("Derived metaclass identityKey");

    let base_describe = members
        .iter()
        .find(|m| m["ownerIdentityKey"] == base_decl["identityKey"] && m["name"] == "describe")
        .expect("Base#describe");
    let derived_describe = members
        .iter()
        .find(|m| m["ownerIdentityKey"] == derived_decl["identityKey"] && m["name"] == "describe")
        .expect("Derived#describe");
    assert_eq!(
        derived_describe["parentIdentityKey"].as_str(),
        base_describe["identityKey"].as_str(),
        "two-pass projection must populate Derived#describe.parentIdentityKey"
    );

    let queries_url = format!("/_telos/system/v1/sessions/{session_id}/queries");

    // 4. Stale snapshot version -> `409 staleSnapshot`.
    let stale_q = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "semantic",
            "expectedSnapshotVersion": "snap_wrong_version",
            "query": {
                "kind": "declarationLookup",
                "declarationIdentityKey": derived_decl["identityKey"],
            }
        }),
    );
    assert_eq!(stale_q.status, 409);
    let stale_json = stale_q.json();
    assert_eq!(stale_json["error"]["code"], "staleSnapshot");
    assert_eq!(stale_json["error"]["currentSnapshotVersion"], snap_ver);

    // 5. Unknown key, callable key (`fn_`), constant key (`const_`), and `contains` relation -> `400 invalidRequest`.
    for bad_query in [
        json!({
            "kind": "declarationLookup",
            "declarationIdentityKey": "decl_missing_key",
        }),
        json!({
            "kind": "declarationLookup",
            "declarationIdentityKey": fn_add["identityKey"],
        }),
        json!({
            "kind": "declarationLookup",
            "declarationIdentityKey": const_answer["identityKey"],
        }),
        json!({
            "kind": "memberLookup",
            "memberIdentityKey": "mem_missing_key",
        }),
        json!({
            "kind": "relationCheck",
            "relationKind": "contains",
            "sourceIdentityKey": base_decl["identityKey"],
            "targetIdentityKey": derived_decl["identityKey"],
        }),
        json!({
            "kind": "relationCheck",
            "relationKind": "classInheritance",
            "sourceIdentityKey": fn_add["identityKey"],
            "targetIdentityKey": base_decl["identityKey"],
        }),
        json!({
            "kind": "relationCheck",
            "relationKind": "memberOverride",
            "sourceIdentityKey": derived_decl["identityKey"],
            "targetIdentityKey": base_decl["identityKey"],
        }),
        json!({
            "kind": "conformanceCheck",
            "typeIdentityKey": derived_decl["identityKey"],
            "traitIdentityKey": base_decl["identityKey"],
        }),
    ] {
        let resp = host.api_post(
            &queries_url,
            None,
            &json!({
                "kind": "semantic",
                "expectedSnapshotVersion": snap_ver,
                "query": bad_query,
            }),
        );
        assert_eq!(resp.status, 400, "expected 400 for query={bad_query}: {}", resp.body_str());
        assert_eq!(resp.json()["error"]["code"], "invalidRequest");
    }

    // 6. Valid semantic queries preserve distinctness of relations (`classInheritance` != `metaclassInheritance`).
    let q_class_inh = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "semantic",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "relationCheck",
                "relationKind": "classInheritance",
                "sourceIdentityKey": derived_decl["identityKey"],
                "targetIdentityKey": base_decl["identityKey"],
            }
        }),
    );
    assert_eq!(q_class_inh.status, 200);
    assert_eq!(q_class_inh.json()["outcome"], "known");
    assert_eq!(q_class_inh.json()["value"]["holds"], true);

    let q_class_reversed = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "semantic",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "relationCheck",
                "relationKind": "classInheritance",
                "sourceIdentityKey": base_decl["identityKey"],
                "targetIdentityKey": derived_decl["identityKey"],
            }
        }),
    );
    assert_eq!(q_class_reversed.json()["value"]["holds"], false);

    let q_meta_inh = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "semantic",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "relationCheck",
                "relationKind": "metaclassInheritance",
                "sourceIdentityKey": derived_meta_key,
                "targetIdentityKey": base_meta_key,
            }
        }),
    );
    assert_eq!(q_meta_inh.json()["outcome"], "known");
    assert_eq!(q_meta_inh.json()["value"]["holds"], true);

    let q_class_as_meta_inh = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "semantic",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "relationCheck",
                "relationKind": "metaclassInheritance",
                "sourceIdentityKey": derived_decl["identityKey"],
                "targetIdentityKey": base_decl["identityKey"],
            }
        }),
    );
    assert_eq!(q_class_as_meta_inh.json()["value"]["holds"], false);

    let q_override = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "semantic",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "relationCheck",
                "relationKind": "memberOverride",
                "sourceIdentityKey": derived_describe["identityKey"],
                "targetIdentityKey": base_describe["identityKey"],
            }
        }),
    );
    assert_eq!(q_override.json()["outcome"], "known");
    assert_eq!(q_override.json()["value"]["holds"], true);

    let q_conf_true = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "semantic",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "conformanceCheck",
                "typeIdentityKey": derived_decl["identityKey"],
                "traitIdentityKey": ident_trait["identityKey"],
            }
        }),
    );
    assert_eq!(q_conf_true.json()["outcome"], "known");
    assert_eq!(q_conf_true.json()["value"]["conforms"], true);

    let q_conf_false = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "semantic",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "conformanceCheck",
                "typeIdentityKey": base_decl["identityKey"],
                "traitIdentityKey": ident_trait["identityKey"],
            }
        }),
    );
    assert_eq!(q_conf_false.json()["outcome"], "known");
    assert_eq!(q_conf_false.json()["value"]["conforms"], false);

    // 7. Artifact product inspection: `known` for root package, `unavailable` for dep (`util`), `400` for unknown key.
    let sem_prod = products
        .iter()
        .find(|p| p["kind"] == "semanticSnapshot")
        .expect("semanticSnapshot product");
    let root_pkg_key = sess["rootPackageIdentityKey"].as_str().unwrap();
    let q_prod_ok = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "artifact",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "productInspection",
                "packageIdentityKey": root_pkg_key,
                "productIdentityKey": sem_prod["identityKey"],
            }
        }),
    );
    assert_eq!(q_prod_ok.status, 200);
    assert_eq!(q_prod_ok.json()["outcome"], "known");
    assert_eq!(q_prod_ok.json()["value"]["value"]["hasErrors"], false);

    assert!(
        packages.iter().any(|p| p["name"] == "app"),
        "root package app must be in browser packages"
    );
    let other_pkg_key = modules
        .iter()
        .map(|m| m["packageIdentityKey"].as_str().unwrap())
        .find(|k| *k != root_pkg_key)
        .expect("non-root packageIdentityKey (universe)");
    let q_prod_dep = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "artifact",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "productInspection",
                "packageIdentityKey": other_pkg_key,
                "productIdentityKey": sem_prod["identityKey"],
            }
        }),
    );
    assert_eq!(q_prod_dep.status, 200);
    assert_eq!(q_prod_dep.json()["outcome"], "unavailable");

    let q_prod_bad = host.api_post(
        &queries_url,
        None,
        &json!({
            "kind": "artifact",
            "expectedSnapshotVersion": snap_ver,
            "query": {
                "kind": "productInspection",
                "packageIdentityKey": root_pkg_key,
                "productIdentityKey": "prod_missing",
            }
        }),
    );
    assert_eq!(q_prod_bad.status, 400);
    assert_eq!(q_prod_bad.json()["error"]["code"], "invalidRequest");
}

#[test]
fn cell_eval_idempotency_conflict_budget_recovery_and_passive_runtime_inspection() {
    let fx = setup_workspace_fixture();
    let mut limits = HostLimits::default();
    limits.cell_max_steps = 50_000;
    limits.cell_max_allocated_bytes = 32 * 1024;
    limits.cell_timeout = Duration::from_secs(3);

    // Note: session cwd resolves `demo` manifest cleanly so cells can `from demo.model import Derived`.
    let _ = fx.demo_dir.as_path();
    let host = TestHost::start(&fx.demo_manifest, &fx.toolchain_dir, None, limits);

    let sess = create_session_json(&host, None);
    let session_id = sess["sessionId"].as_str().unwrap();
    let rt1 = sess["runtimeVersion"].as_str().unwrap().to_string();
    assert_eq!(rt1, "rt_1");

    let browser = host
        .api_get(&format!("/_telos/system/v1/sessions/{session_id}/browser"), None)
        .json();
    let decls = browser["declarations"].as_array().unwrap();
    let members = browser["members"].as_array().unwrap();
    let base_decl_key = decls
        .iter()
        .find(|d| d["name"] == "Base" && d["kind"] == "class")
        .unwrap()["identityKey"]
        .as_str()
        .unwrap();
    let derived_decl_key = decls
        .iter()
        .find(|d| d["name"] == "Derived" && d["kind"] == "class")
        .unwrap()["identityKey"]
        .as_str()
        .unwrap();
    let base_val_mem_key = members
        .iter()
        .find(|m| m["ownerIdentityKey"] == base_decl_key && m["name"] == "_baseVal")
        .expect("Base#_baseVal static field member")["identityKey"]
        .as_str()
        .unwrap();
    let own_val_mem_key = members
        .iter()
        .find(|m| m["ownerIdentityKey"] == derived_decl_key && m["name"] == "_ownVal")
        .expect("Derived#_ownVal static field member")["identityKey"]
        .as_str()
        .unwrap();

    let cells_url = format!("/_telos/system/v1/sessions/{session_id}/cells");
    let runtime_url = format!("/_telos/system/v1/sessions/{session_id}/runtime");

    // 1. Cell state persistence and `_` binding.
    let c1 = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(1),
            "expectedRuntimeVersion": "rt_1",
            "source": "let mut acc = 10\nacc = acc + 5\nacc",
        }),
    );
    assert_eq!(c1.status, 200, "c1: {}", c1.body_str());
    let c1_json = c1.json();
    assert_eq!(c1_json["outcome"], "succeeded");
    assert_eq!(c1_json["result"]["value"]["scalar"]["value"], "15");
    let rt2 = c1_json["runtimeVersion"].as_str().unwrap().to_string();

    let c2 = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(2),
            "expectedRuntimeVersion": rt2,
            "source": "acc = acc + _\nacc",
        }),
    );
    assert_eq!(c2.status, 200, "c2: {}", c2.body_str());
    let c2_json = c2.json();
    assert_eq!(c2_json["result"]["value"]["scalar"]["value"], "30");
    let rt3 = c2_json["runtimeVersion"].as_str().unwrap().to_string();

    // 2. Stale expectedRuntimeVersion -> `409 staleRuntime`.
    let stale_rt = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(3),
            "expectedRuntimeVersion": "rt_1",
            "source": "1 + 1",
        }),
    );
    assert_eq!(stale_rt.status, 409);
    let stale_json = stale_rt.json();
    assert_eq!(stale_json["error"]["code"], "staleRuntime");
    assert_eq!(stale_json["error"]["currentRuntimeVersion"], rt3);

    // 3. Idempotency: exact retry returns cached result without re-executing stateful increment.
    let c3 = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(4),
            "expectedRuntimeVersion": rt3,
            "source": "acc = acc + 1\nacc",
        }),
    );
    assert_eq!(c3.status, 200);
    let c3_json = c3.json();
    assert_eq!(c3_json["result"]["value"]["scalar"]["value"], "31");
    let rt4 = c3_json["runtimeVersion"].as_str().unwrap().to_string();

    let c3_retry = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(4),
            "expectedRuntimeVersion": rt3,
            "source": "acc = acc + 1\nacc",
        }),
    );
    assert_eq!(c3_retry.status, 200);
    assert_eq!(c3_retry.json(), c3_json);

    // Reusing `fake_uuid(4)` with different payload -> `409 requestIdConflict`.
    let conflict = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(4),
            "expectedRuntimeVersion": rt4,
            "source": "acc + 100",
        }),
    );
    assert_eq!(conflict.status, 409);
    assert_eq!(conflict.json()["error"]["code"], "requestIdConflict");

    // Verify `acc` incremented only once (31).
    let c4 = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(5),
            "expectedRuntimeVersion": rt4,
            "source": "acc",
        }),
    );
    let c4_json = c4.json();
    assert_eq!(c4_json["result"]["value"]["scalar"]["value"], "31");
    let rt5 = c4_json["runtimeVersion"].as_str().unwrap().to_string();

    // 4. Infinite loop -> `budgetExceeded`, and next valid cell succeeds.
    let loop_cell = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(6),
            "expectedRuntimeVersion": rt5,
            "source": "while true { }",
        }),
    );
    assert_eq!(loop_cell.status, 200);
    let loop_json = loop_cell.json();
    assert_eq!(loop_json["outcome"], "budgetExceeded");
    let rt6 = loop_json["runtimeVersion"].as_str().unwrap().to_string();

    let after_loop = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(7),
            "expectedRuntimeVersion": rt6,
            "source": "acc + 1",
        }),
    );
    assert_eq!(after_loop.status, 200);
    let after_loop_json = after_loop.json();
    assert_eq!(after_loop_json["outcome"], "succeeded");
    assert_eq!(after_loop_json["result"]["value"]["scalar"]["value"], "32");
    let rt7 = after_loop_json["runtimeVersion"].as_str().unwrap().to_string();

    // 5. Allocation loop -> `budgetExceeded`, and next valid cell succeeds.
    let alloc_cell = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(8),
            "expectedRuntimeVersion": rt7,
            "source": "let mut s = \"abcdefgh\"\nwhile true { s = s + s }",
        }),
    );
    assert_eq!(alloc_cell.status, 200);
    let alloc_json = alloc_cell.json();
    assert_eq!(alloc_json["outcome"], "budgetExceeded");
    let rt8 = alloc_json["runtimeVersion"].as_str().unwrap().to_string();

    // 6. Populate live cyclic objects, side-effecting getter/`toString`, and package class `Derived` instance.
    let setup_rt = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(9),
            "expectedRuntimeVersion": rt8,
            "source": r#"from demo.model import Derived
from demo.runtime_helpers import Spy
let nodeA = Spy()
let nodeB = Spy()
nodeA.setNext(nodeB)
nodeB.setNext(nodeA)
let joined = Derived(10, 20)
joined"#,
        }),
    );
    assert_eq!(setup_rt.status, 200, "setup_rt: {}", setup_rt.body_str());
    let setup_json = setup_rt.json();
    assert_eq!(setup_json["outcome"], "succeeded", "setup_json={setup_json}");
    let rt9 = setup_json["runtimeVersion"].as_str().unwrap().to_string();

    // Inspect runtime snapshot 1.
    let rt_snap1 = host.api_get(&runtime_url, None);
    assert_eq!(rt_snap1.status, 200);
    let snap1_json = rt_snap1.json();

    // Verify neither getter `danger` nor `toString` ran during passive inspection.
    let check_side_effect = host.api_post(
        &cells_url,
        None,
        &json!({
            "requestId": fake_uuid(10),
            "expectedRuntimeVersion": rt9,
            "source": "nodeA.tripped or nodeB.tripped",
        }),
    );
    assert_eq!(check_side_effect.status, 200);
    let cse_json = check_side_effect.json();
    assert_eq!(cse_json["outcome"], "succeeded", "cse={cse_json}");
    assert_eq!(cse_json["result"]["value"]["scalar"]["type"], "bool");
    assert_eq!(cse_json["result"]["value"]["scalar"]["value"], false);

    // Inspect runtime snapshot 2 to confirm stable runtimeIdentityKeys across snapshots.
    let snap2_json = host.api_get(&runtime_url, None).json();

    let classes1 = snap1_json["loadedClasses"].as_array().unwrap();
    let derived_cls1 = classes1
        .iter()
        .find(|c| c["displayName"] == "Derived")
        .expect("Derived in loadedClasses");
    assert_eq!(
        derived_cls1["declarationIdentityKey"].as_str(),
        Some(derived_decl_key),
        "runtime Derived class must carry canonical declarationIdentityKey"
    );
    let base_cls1 = classes1
        .iter()
        .find(|c| c["displayName"] == "Base")
        .expect("Base in loadedClasses");
    assert_eq!(
        base_cls1["declarationIdentityKey"].as_str(),
        Some(base_decl_key),
        "runtime Base class must carry canonical declarationIdentityKey"
    );

    let objects1 = snap1_json["objects"].as_array().unwrap();
    let joined_obj1 = objects1
        .iter()
        .find(|o| o["displayName"] == "Derived")
        .expect("joined Derived object in runtime snapshot");
    let slots = joined_obj1["ownDataSlots"].as_array().unwrap();
    let base_slot = slots
        .iter()
        .find(|s| s["name"] == "_baseVal")
        .expect("inherited _baseVal slot");
    assert_eq!(base_slot["memberIdentityKey"].as_str(), Some(base_val_mem_key));
    assert_eq!(base_slot["value"]["scalar"]["value"], "10");

    let own_slot = slots
        .iter()
        .find(|s| s["name"] == "_ownVal")
        .expect("own _ownVal slot");
    assert_eq!(own_slot["memberIdentityKey"].as_str(), Some(own_val_mem_key));
    assert_eq!(own_slot["value"]["scalar"]["value"], "20");

    // Cyclic `Spy` objects present and terminated cleanly without infinite recursion.
    let spy_count = objects1.iter().filter(|o| o["displayName"] == "Spy").count();
    assert_eq!(spy_count, 2, "both cyclic Spy nodes should appear once");

    // Key stability check across consecutive runtime snapshots.
    let derived_cls2 = snap2_json["loadedClasses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["displayName"] == "Derived")
        .unwrap();
    let joined_obj2 = snap2_json["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["displayName"] == "Derived")
        .unwrap();
    assert_eq!(
        derived_cls1["runtimeIdentityKey"],
        derived_cls2["runtimeIdentityKey"]
    );
    assert_eq!(
        joined_obj1["runtimeIdentityKey"],
        joined_obj2["runtimeIdentityKey"]
    );
}

#[test]
fn runtime_truncation_limits_set_explicit_flags() {
    let fx = setup_workspace_fixture();
    let mut limits = HostLimits::default();
    limits.runtime_max_objects = 2;
    limits.runtime_max_slots_per_object = 3;
    limits.runtime_max_depth = 1;

    let host = TestHost::start(&fx.demo_manifest, &fx.toolchain_dir, None, limits);
    let sess = create_session_json(&host, None);
    let session_id = sess["sessionId"].as_str().unwrap();

    let cell = host.api_post(
        &format!("/_telos/system/v1/sessions/{session_id}/cells"),
        None,
        &json!({
            "requestId": fake_uuid(99),
            "expectedRuntimeVersion": "rt_1",
            "source": r#"from demo.runtime_helpers import Node
let root = Node(
  Node(Node(1, 0, 0, 0), Node(2, 0, 0, 0), Node(3, 0, 0, 0), Node(4, 0, 0, 0)),
  Node(Node(5, 0, 0, 0), Node(6, 0, 0, 0), Node(7, 0, 0, 0), Node(8, 0, 0, 0)),
  Node(Node(9, 0, 0, 0), Node(10, 0, 0, 0), Node(11, 0, 0, 0), Node(12, 0, 0, 0)),
  Node(Node(13, 0, 0, 0), Node(14, 0, 0, 0), Node(15, 0, 0, 0), Node(16, 0, 0, 0))
)
root"#,
        }),
    );
    assert_eq!(cell.status, 200, "cell: {}", cell.body_str());
    assert_eq!(
        cell.json()["outcome"],
        "succeeded",
        "cell={}",
        cell.body_str()
    );

    let rt = host.api_get(&format!("/_telos/system/v1/sessions/{session_id}/runtime"), None);
    assert_eq!(rt.status, 200);
    let rt_json = rt.json();
    let trunc = &rt_json["truncation"];
    assert_eq!(trunc["slotLimitReached"], true, "trunc={trunc} rt={rt_json}");
    assert_eq!(trunc["depthLimitReached"], true, "trunc={trunc} rt={rt_json}");
    assert_eq!(trunc["objectLimitReached"], true, "trunc={trunc} rt={rt_json}");
}
