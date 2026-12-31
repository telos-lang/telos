# Five worked examples

These independent fixtures adapt the five supplied examples to the [ratified design](decisions.md#ratification-register). They give expected observations for future tests. The snippets omit unrelated imports and application services. Postfix `?` and generated conversions have a separate delivery gate, G8.

## 1. A framing parser with a reusable location

A text parser can satisfy `ParseFailure.position`. A binary packet has no inherent line or column, so give it a separate grouping capability.

```telos
from universe.diagnostic.attributes import error
from universe.diagnostic.error import Error
from universe.text.format import Display
from universe.text.writer import TextWriter

export data ByteSpan(offset: Int, length: Int) deriving (Eq, Hash)

impl Display for ByteSpan {
  format(_ writer: any TextWriter) -> Unit {
    writer.write("bytes \(self.offset:#08x)..\(self.offset + self.length:#08x)")
  }
}

export trait BinaryParseFailure where Self |= Error {
  span -> ByteSpan
}

@error("invalid frame at \(span)", cause: #inner)
export data Spanned<E>(span: ByteSpan, inner: E) where E |= Error

impl<E> BinaryParseFailure for Spanned<E> where E |= Error {}

export data WireError {
  @error("needed \(needed) bytes, found \(remaining)", code: "E_WIRE_001")
  UnexpectedEof(needed: Int, remaining: Int)

  @error("expected magic \(expected:#010x), got \(actual:#010x)",
         code: "E_WIRE_002", help: "check protocol v3 and big-endian framing")
  BadMagic(expected: Int, actual: Int)

  @error("unsupported version \(version), expected \(minimum)..\(maximum)",
         code: "E_WIRE_003")
  UnsupportedVersion(version: Int, minimum: Int, maximum: Int)

  @error("computed checksum \(computed:#08x), declared \(declared:#08x)",
         code: "E_WIRE_004")
  ChecksumMismatch(computed: Int, declared: Int)

  @error("invalid UTF-8 payload", code: "E_WIRE_005", convert: true)
  InvalidUtf8(_ failure: Utf8Error)
}

fn checkMagic(_ actual: Int) -> Result<Unit, Spanned<WireError>> {
  if actual != 0x54454c4f {
    return Result::Error(Spanned(
      span: ByteSpan(offset: 0, length: 4),
      inner: WireError::BadMagic(expected: 0x54454c4f, actual: actual)
    ))
  }
  Result::Ok(())
}
```

`checkMagic(42)` returns a failure and writes nothing. Its `.get()` raises `Spanned<WireError>`. A handler for `BinaryParseFailure` can read `span` through the component witness. A handler for `WireError` alone does not intercept the outer type. `findSource<WireError>()` retrieves the inner case. A reporter renders

```text
error[E_WIRE_002]: invalid frame at bytes 0x000000..0x000004
  caused by: expected magic 0x54454c4f, got 0x0000002a
  help: check protocol v3 and big-endian framing
```

Keep `span` as a component. Writing a getter that calls itself can introduce accidental recursion. A real decoder guards `buf.size` before reading bytes. Byte readers and checksum calculations belong to the protocol package.

## 2. A shared HTTP payload and conditional Display

A product avoids repeating request metadata. The absence of a template on the product tells the checker to require an explicit Display.

```telos
export data HttpErrorKind {
  DnsLookupFailed
  ConnectionRefused
  TlsHandshakeFailed
  TimedOut
  TooManyRedirects
  BadStatus
  DecodeFailed
} deriving Eq

@error(cause: #underlying)
export data HttpError(
  kind: HttpErrorKind,
  method: String,
  host: String,
  status: Option<Int>,
  retryDelay: Option<Duration>,
  underlying: Option<AnyError>
)

impl Display for HttpError {
  format(_ writer: any TextWriter) -> Unit {
    writer.write("\(self.method) \(self.host): ")
    match self.kind {
      HttpErrorKind::DnsLookupFailed => writer.write("DNS lookup failed")
      HttpErrorKind::ConnectionRefused => writer.write("connection refused")
      HttpErrorKind::TlsHandshakeFailed => writer.write("TLS handshake failed")
      HttpErrorKind::TimedOut => writer.write("request timed out")
      HttpErrorKind::TooManyRedirects => writer.write("too many redirects")
      HttpErrorKind::BadStatus => writer.write("unexpected status")
      HttpErrorKind::DecodeFailed => writer.write("response decoding failed")
    }
    if let Option::Some(code) = self.status {
      writer.write(" (HTTP \(code))")
    }
  }
}

impl RetryableError for HttpError {
  isRetryable -> Bool {
    match self.kind {
      HttpErrorKind::TimedOut => true
      HttpErrorKind::ConnectionRefused => true
      HttpErrorKind::BadStatus => match self.status {
        Option::Some(429) => true
        Option::Some(503) => true
        _ => false
      }
      _ => false
    }
  }
  retryAfter -> Option<Duration> = self.retryDelay
}
```

Only store a sanitized host here. URLs can contain tokens. The retry policy is illustrative and the caller must still decide whether the operation is safe to repeat. `Option::None` terminates the chain. A present error keeps its type. Hashing the kind requires a separate implementation under the [current sum rules](../../../../spec/lang/traits/derivation.md). No Eq or Hash promise is made for the existential payload.

## 3. Convert when unambiguous, wrap explicitly otherwise

```telos
export data PaymentError {
  @error("card declined", code: "E_PAY_DECLINED",
         help: "choose another payment method")
  Declined

  @error("payment gateway unavailable", code: "E_PAY_GATEWAY", convert: true)
  GatewayUnavailable(_ failure: HttpError)
}

@error("only \(available) units of \(sku) remain", code: "E_INV_STOCK")
export data InventoryError(sku: String, available: Int)

export data CheckoutError {
  @error.forward(convert: true)
  Payment(_ failure: PaymentError)

  @error.forward(convert: true)
  Inventory(_ failure: InventoryError)

  @error("writing the receipt for \(orderId)", code: "E_CHK_RECEIPT", cause: #io)
  ReceiptWriteFailed(orderId: String, io: IoError)

  @error("writing the audit entry for \(orderId)", code: "E_CHK_AUDIT", cause: #io)
  AuditLogFailed(orderId: String, io: IoError)
}

fn checkout(_ id: String) -> Result<Unit, CheckoutError> {
  reserve(id)?
  charge(id)?
  writeReceipt(id).mapErr(|io| {
    CheckoutError::ReceiptWriteFailed(orderId: id, io: io)
  })?
  writeAudit(id).mapErr(|io| {
    CheckoutError::AuditLogFailed(orderId: id, io: io)
  })
}
```

Here `reserve` and `charge` return results carrying `InventoryError` and `PaymentError` respectively. `writeReceipt` and `writeAudit` each return `Result<Unit, IoError>`. An unqualified `writeAudit(id)?` has no conversion. The fix must ask the author to select the right context. An HTTP failure two layers down does not automatically convert to checkout by chaining the two opted-in conversions.

For a declined payment, `eprintError` shows the decline once with `E_PAY_DECLINED` and its hint. Both `CheckoutError` and `PaymentError` remain discoverable. For a failed write, `findSource<IoError>()` can distinguish `StorageFull` without matching a string. This example concerns error mapping only. It does not authorize retrying a charge.

## 4. An application boundary with one report

Assume application helpers return typed results for file reading and manifest parsing. `findEnv` returns an Option. Resolve ordinary failures close to their context and choose the process status once.

```telos
from universe.diagnostic.report import (Fallible, Context, check..., bail...)
from universe.diagnostic.render import (ErrorFormatOptions, eprintError..., formatError...)

export data ManifestError {
  @error("unknown environment \(name)", code: "E_CFG_MISSING_ENV",
         help: "add [env.\(name)] to deploy.toml or select another environment")
  UnknownEnvironment(name: String)

  @error("port \(port) is outside 1..65535", code: "E_CFG_INVALID_PORT")
  InvalidPort(port: Int)
}

fn loadTarget(_ name: String) -> Fallible<DeployTarget> {
  check(not name.isEmpty, || { "environment name must not be empty" })?
  let raw = readManifest().withContext(|| { "reading deploy.toml" })
    .withHelp("run telos deploy init")?
  let manifest = parseManifest(raw).withContext(|| { "parsing deploy.toml" })?
  let target = manifest.findEnv(name)
    .okOrElse(|| { ManifestError::UnknownEnvironment(name: name) })
    .withContext(|| { "selecting deployment target" })?
  if target.port < 1 or target.port > 65535 {
    return bail(ManifestError::InvalidPort(port: target.port))
  }
  let path = target.artifactPath.context("missing artifact path")?
  Result::Ok(DeployTarget(name: name, port: target.port, artifact: path))
}

fn runDeploy(_ name: String, verbose: Bool) -> Int {
  match loadTarget(name) {
    Result::Ok(target) => {
      print("Deploying \(target.name)")
      0
    }
    Result::Error(report) => {
      let options = if verbose { ErrorFormatOptions.verbose }
                    else { ErrorFormatOptions.default }
      eprintError(report, options: options)
      writeAuditLine(formatError(report, options: ErrorFormatOptions.inline))
      if report.has<ManifestError>() { 2 } else { 1 }
    }
  }
}
```

Assume `writeAuditLine` writes to a separate application sink and owns its own failure policy. A successful read never invokes the lazy context body. An absent environment remains distinguishable from a missing artifact because the former gets a domain value via `okOrElse`. The exit codes are application choices, independent of Telos tooling exit codes.

Without postfix propagation the same local transformation is ordinary control flow. It does not require an unwinding bridge.

```telos
let raw = match readManifest().withContext(|| { "reading deploy.toml" })
    .withHelp("run telos deploy init") {
  Result::Ok(text) => text
  Result::Error(report) => { return Result::Error(report) }
}
```

## 5. Redacted Debug, a plugin class and two ways to handle a raise

Keep raw credentials out of the public failure whenever possible. The following legacy boundary requires a private reference value. An explicit Debug witness controls every inspection of it.

```telos
export trait AuthFailure where Self |= Error {
  realm -> String
}

@error("session expired for \(realm)", code: "E_AUTH_EXPIRED",
       help: "sign in again to \(realm)")
data TokenExpired(realm: String, rawToken: String)

impl AuthFailure for TokenExpired {}

impl Debug for TokenExpired {
  debugFormat(_ formatter: DebugFormatter) -> Unit {
    formatter.struct("TokenExpired")
      .field("realm", self.realm)
      .fieldToken("rawToken", "<redacted>", DebugToken::Keyword)
      .finish()
  }
}

export class NativeAuthPluginError is BaseError {
  _plugin: String
  _nativeCode: Int

  init Self(plugin: String, nativeCode: Int) {
    super(ErrorDetails(
      summary: "authentication plugin \(plugin) failed",
      code: Option::Some("E_AUTH_PLUGIN"),
      hint: Option::None,
      underlying: Option::None
    ))
    _plugin = plugin
    _nativeCode = nativeCode
  }

  realm -> String = _plugin
  nativeCode -> Int = _nativeCode
}

impl Display for NativeAuthPluginError {}
impl Error for NativeAuthPluginError {}
impl AuthFailure for NativeAuthPluginError {}

fn verifySession(_ token: String) -> Result<String, AnyError> {
  let verify = || {
    if expired(token) {
      throw TokenExpired(realm: "production", rawToken: token)
    }
    "authenticated"
  }
  let guarded = || {
    verify.on(AuthFailure) |error, raised| {
      auditRealm(error.realm, raised.origin)
      "guest"
    }
  }
  guarded.attempt()
}
```

An expired token yields `Result::Ok("guest")` because the inner handler recovered. An unrelated ordinary raise yields `Result::Error`. Calling `verify.attemptRaised()` instead captures the original occurrence before recovery. To log an occurrence and let its caller decide, use `raised.rethrow()` in the handler. To begin a new occurrence, use `error.raise()`.

Add a sentinel credential in the test harness, never in the source label passed to `dbg`. Check direct interpolation, `epprint`, `pformat`, `dbg`, a containing Result, erased values, verbose and JSON output. Debug redaction governs presentation. It does not make a public data component confidential or disable ordinary field access.
