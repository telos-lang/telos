# 07 — VS Code Extension & End-to-End Polish

**Priority:** M0 (compile/test baseline) / M1 (config alignment & `test:lsp:e2e` fix) / M6 (LSP 3.17 client upgrade, packaging, UX & E2E verification)  
**Primary Files:** `tools/telos-vscode/package.json`, `tools/telos-vscode/language-configuration.json`, `tools/telos-vscode/src/extension.ts`, `tools/telos-vscode/src/analysisStatus.ts`, `tools/telos-vscode/src/util.ts`, `tools/telos-vscode/syntaxes/telos.tmLanguage.json`

---

## 1. Manifest & Theme Integration (`package.json`)

### 1.1 `semanticTokenScopes` & `[telos]` `configurationDefaults` (`P1-13`)
`telos-lsp` emits custom semantic token type `"selector"`, but `package.json` currently declares no `semanticTokenScopes` contribution, so standard VS Code themes fall back to plain text for selector tokens. Add to `contributes`:
```json
"semanticTokenScopes": [
  {
    "language": "telos",
    "scopes": {
      "selector": ["constant.other.symbol.telos", "entity.name.function.telos"]
    }
  }
],
"configurationDefaults": {
  "[telos]": {
    "editor.semanticHighlighting.enabled": true
  }
}
```

### 1.2 Settings Schema Alignment & New M2–M5 Controls (`P1-10`)
Align existing defaults (`telos.inlayHints.suppressObvious = true` on both extension and `telos-lsp`) and add the new user-facing controls:

| Setting | Type | Default | Description |
|---|---|---:|---|
| `telos.inlayHints.types` | `"off" \| "stable" \| "all"` | `"stable"` | Existing — binding & closure type hints |
| `telos.inlayHints.suppressObvious` | `boolean` | `true` | Existing — aligned with `ServerConfig::default()` |
| `telos.inlayHints.returnTypes` | `boolean` | `false` | Show inferred return type hints on unannotated methods/functions |
| `telos.inlayHints.parameterNames` | `"off" \| "literals" \| "all"` | `"literals"` | Show call-site parameter name hints for positional arguments |
| `telos.inlayHints.chainingHints` | `boolean` | `false` | Show intermediate types on multi-line method chains |
| `telos.inlayHints.routeArm` | `boolean` | `false` | Show statically resolved typed-route arm hints at multi-arm call sites |
| `telos.completion.showOperators` | `boolean` | `false` | Include operator selectors (`+`, `==`, `[_]`) in `.` member completion (always ranked last when enabled) |

### 1.3 Dependency, Script & Metadata Hygiene (`P2-5`)
1. **Upgrade `vscode-languageclient` (`^8.1.0` -> `^9.x`):** Unlocks full LSP 3.17 client support (`inlayHint/resolve`, `CompletionItemLabelDetails`, `SignatureHelp` `LabelOffsets`, pull diagnostics readiness, cleaner virtual-document sync). Bump `engines.vscode` if required by `vscode-languageclient@9` (e.g., `^1.82.0`).
2. **Fix `test:lsp:e2e` Stale-Binary Trap:**
   - Currently `package.json` runs `cargo build --manifest-path ../../Cargo.toml -p telos-lsp && npm test` (builds **debug**), while the E2E harness launches `target/release/telos-lsp` — silently testing a stale release binary!
   - Fix `test:lsp:e2e` to build with `--profile release-fast` (or pass `TELOS_LSP_BIN` explicitly from the built binary path) so E2E tests always exercise the exact binary just compiled.
3. **Clean Dead Legacy Code (`src/util.ts`):** Remove unused pre-LSP helpers (`parseSignatureString`, `isPositionInString`, `isPositionInComment`) once confirmed unreferenced by unit tests.
4. **Update Stale Descriptions:** Refresh `telos.lsp.enabled` description (removing `"All 5 stages have landed (ADR-0056)"`) and verify `repository.url` before publishing.

---

## 2. Language Configuration Ergonomics (`language-configuration.json`) (`P2-4`)

Add three missing editor-feel rules so typing Telos feels native before LSP even responds:

1. **`onEnterRules` for TelosDoc & Block Comments:**
   - Continuing `///` (item doc) -> inserts `/// ` with matching indentation.
   - Continuing `//!` (module doc) -> inserts `//! ` with matching indentation.
   - Continuing `/** ... */` / `/* ... */` -> inserts ` * ` and closes cleanly.
   - Pressing Enter between `{|}` -> indents inner line and places closing `}` on the following line.
2. **`indentationRules`:**
   - `increaseIndentPattern`: lines ending with `{`, `(`, `[`, or `=>` (outside line comments).
   - `decreaseIndentPattern`: lines starting with `}`, `)`, or `]`.
3. **`wordPattern`:**
   - Match Telos identifiers including leading `_` (`_field`, `_`) without splitting `#selector` or mangling `::` / `.` boundaries.

---

## 3. Extension Runtime & Virtual Document Lifecycle (`src/extension.ts`)

### 3.1 Virtual `telos://universe/...` Document Sync
Already landed in `consolidation-candidate`:
- `documentSelector` includes `{ scheme: "telos", language: "telos" }`.
- `ensureVirtualTelosLanguage` forces `"telos"` language mode on open and newly opened `telos://` tabs.
- `provideTextDocumentContent` awaits `ensureLspClientLifecycle(context).startIfEnabled()` before sending `telos/sourceText`.

**Phase 5–6 Follow-Up:**
- Wire an `EventEmitter<vscode.Uri>` (`onDidChange`) into `VirtualSourceProvider` and fire it for all currently open `telos://` documents whenever `telos.restartLanguageServer` completes or the server reconnects, so open Universe tabs automatically stay in sync with the new server's `presentation_sources`.
- Ensure clicking a `telos://universe/...` link inside a Hover (`@see` / `@raises` / `InlayHintLabelPart`) opens the virtual document smoothly without triggering any `didSave` or dirty-state warnings.

### 3.2 Server Binary Resolution & Diagnostics
- Standardize `resolveServerPath` precedence:
  1. Explicit `telos.lsp.serverPath` setting (validate existence and executable bit).
  2. Bundled platform binary (`bin/telos-lsp` inside VSIX, for packaged releases).
  3. Local workspace/worktree dev builds: `target/release-fast/telos-lsp`, then `target/release/telos-lsp`, then `target/debug/telos-lsp`.
  4. `telos-lsp` on `$PATH`.
- Log the resolved absolute path, file mtime, and version banner on startup in the `Telos Language Server` output channel so developers immediately know which binary is running.
- On non-zero exit or spawn failure, show a single non-spammy error toast with `"Show Output"` and `"Restart Language Server"` buttons.

---

## 4. Status Bar & Observability UX (`src/analysisStatus.ts`)

1. **Spinner Debounce (~150 ms):**
   - Keep the monotonic `(session, sequence)` reducer intact, but delay transitioning the status bar icon from `$(check) Telos: Ready` to `$(sync~spin) Telos: Analyzing...` by **150 ms**.
   - Result: Sub-150 ms warm edits never flash a distracting spinner in the status bar; only genuine cold workspace scans or heavy rebuilds show progress.
2. **`Telos: Show Server Stats` QuickPick Action:**
   - Add a `"Show Server Stats"` item to the `telos.showAnalysisStatus` QuickPick (and command `telos.showServerStats`).
   - Invokes custom LSP request `telos/serverStats` (backed by `PerfCounters::snapshot()` + `SourceIndexUpdateStats`) and prints last warm-edit latency, indexed modules, cache hit rates, and scan-unit counts to the Output channel.

---

## 5. Automated & Manual Verification Harness

### 5.1 Automated Suites (CI Gate)
1. **Rust LSP Regression & Integration Suites (`telos-lsp`):**
   - `cargo test -p telos-lsp --test ide_experience_regression` (expanded for `P0-11` `cli.telos`, `P0-12` `value.telos` + `G1`–`G11` matrix, typed routes, selector overloads, `::` completion, `"\(name.)"`, `SignatureHelp` `LabelOffsets`, TelosDoc `body_markdown`, `documentSymbol`, `codeAction`, flicker-free hints, and `P0-7` semantic token refresh).
   - `cargo test -p telos-lsp --lib`
   - `cargo test -p telos-lsp --test integration --test module_navigation --test semantic_completion`
2. **VS Code Extension Unit & Host Suites (`tools/telos-vscode`):**
   - `npm run compile && npm run lint && npm test`
   - `npm run test:lsp:e2e` (using the freshly built `--profile release-fast` binary).
   - Extension-host latency benchmark aligned with `../optimization/ide/inference/vscode-latency.md`.

### 5.2 Pre-VSIX Manual Smoke Checklist
- [ ] Open `packages/cli` (`cli.telos`, `value.telos`): status bar settles calmly to `Telos: Ready` with **zero** false `name.unresolved` or `match.analysis.blocked` diagnostics.
- [ ] `Cmd+Click` `Bool` (`value.telos:160`), `Result` / `Ok` / `Error` (`value.telos:161-162`), and `Result<Bool, String>` (`value.telos:159`) -> jumps to `telos://universe/...` with full Telos syntax highlighting.
- [ ] Inside `telos://universe/string`, `Cmd+Click` `Object` / `Comparable` -> jumps to target Universe tab -> close tab -> verify no crash or broken navigation.
- [ ] Type `str.` before a following statement and inside `"\(str.)"`: named methods appear in < 50 ms, operators do not clutter the top, signatures and TelosDoc render cleanly.
- [ ] Type `Option::` and `Result::`: variants appear immediately.
- [ ] Call an overloaded or typed-route selector `obj.handle(`: `SignatureHelp` lists all arms, highlights the active parameter accurately, and tracks labeled arguments (`to: `).
- [ ] Hover a variable, getter, `data` component, `variant`, typed-route call, and documented `class`: fenced ```` ```telos ```` signature, full TelosDoc body + directives + examples, clickable `@see` links.
- [ ] Edit a binding expression (`a + 1` -> `a < 1`): type hint updates (`: Int` -> `: Bool`) with zero blank-frame flicker on surrounding lines, and `Cmd+Click` on the `: Bool` hint jumps to `Bool`.
- [ ] Verify `Cmd+Shift+O` (Outline), `Cmd+.` (Quick Fix from `PresentedDiagnostic.fixes`), `Shift+F12` (Find References), and `F2` (Rename refuses Universe symbols).
