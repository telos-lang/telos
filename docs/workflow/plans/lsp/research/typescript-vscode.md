# Comparative Research Report: TypeScript (`microsoft/vscode/extensions/typescript-language-features` + `tsserver`)

**Date:** 2026-12-23  
**Ecosystem:** `microsoft/vscode/extensions/typescript-language-features` (VS Code reference client) + `tsserver`  
**Primary Telos Parallels:** Gold-standard VS Code client ergonomics, interactive preemption of background diagnostics, overload `SignatureHelp` with `[start, end]` offsets and active-signature persistence, expandable hover verbosity (`VerboseHover`), inlay-hint redundancy suppression, programmatic `onEnterRules`, and zero-flicker semantic tokens.

---

## 1. Architecture & Interactive Preemption

- **Syntax vs. Semantic Server Capabilities (`ITypeScriptServiceClient`):**
  - Separates `ServerType.Syntax` (`ClientCapability.EnhancedSyntax`) from `ServerType.Semantic` (`ClientCapability.Semantic`) so basic navigation, folding, and syntax-level responses stay responsive before full semantic loading finishes ([typescriptServiceClient.ts](https://github.com/microsoft/vscode/blob/master/extensions/typescript-language-features/src/typescriptServiceClient.ts)).
- **Preemptive Background Interruption (`interruptGetErr`):**
  - Latency-sensitive interactive requests (`quickinfo` hover, `signatureHelp`) wrap execution in `this.client.interruptGetErr(...)` so background diagnostic checking (`geterr`) immediately yields to interactive user queries ([hover.ts](https://github.com/microsoft/vscode/blob/master/extensions/typescript-language-features/src/languageFeatures/hover.ts), [signatureHelp.ts](https://github.com/microsoft/vscode/blob/master/extensions/typescript-language-features/src/languageFeatures/signatureHelp.ts)).
  - *Telos Parallel:* Ensure `AnalysisService` background workspace scans (`WorkspaceScanState`) and whole-workspace diagnostic passes immediately yield when an interactive edit, hover, completion, or signature-help request arrives.

---

## 2. Completion Preferences, Commit Characters & Client-Side Pitfalls

- **Granular `UserPreferences` Controls:**
  - `includeCompletionsForImportStatements` and `includeCompletionsWithSnippetText` let clients opt into import-statement completion and method/call snippet insertion independently ([nvim-lspconfig#1259](https://github.com/neovim/nvim-lspconfig/issues/1259)).
- **Per-Entry `commitCharacters` Gating:**
  - Commit characters are gated per completion entry (`entry.commitCharacters`) alongside `options.checkCommitCharacters` rather than applying a blanket global list — preventing unintended acceptance when typing `.` or `(` after keywords, variable declarations, or partial labels ([sveltejs CompletionProvider.ts](https://github.com/sveltejs/language-tools/blob/master/packages/language-server/src/plugins/typescript/features/CompletionProvider.ts)).
- **`filterText` Sigil-Stripping Regression ([vscode#354625](https://github.com/microsoft/vscode/issues/354625), Dec 2026):**
  - `MyCompletionItem.getFilterText` in `extensions/typescript-language-features/src/languageFeatures/completions.ts` stripped leading `#` for private-field completions whenever `wordStart !== '#'`.
  - **Bug:** Because it didn't check `tsEntry.kind !== 'string'`, it accidentally broke string-literal completions starting with `#` (such as JSON Pointers `"#/bankDetails/bic"`).
  - *Telos Guardrail:* Whenever customizing `filterText` for Telos sigils (`#selector`, `_`, `:`), always gate transformations on `CompletionItemKind` so string/symbol/literal completions are never corrupted.

---

## 3. Hover: Expandable Verbosity & Loading Cues

- **Expandable `VerboseHover` (`+` / `-` Controls, TS >= 5.9) (`hover.ts`):**
  - Tracks `lastHoverAndLevel`, computes `verbosityLevel = Math.max(0, previousLevel + (context?.verbosityDelta ?? 0))` on `quickinfo`, and returns `canIncreaseVerbosityLevel` / `canDecreaseVerbosity` flags ([hover.ts](https://github.com/microsoft/vscode/blob/master/extensions/typescript-language-features/src/languageFeatures/hover.ts)).
  - Lets users keep default hover compact while clicking `+` to expand deeply nested type aliases, generic instantiations, or — in Telos — **full typed-route arm tables, specificity order, and discriminating slots**.
- **Fast-Path `(loading...)` Cue:**
  - When `quickinfo` responds from `ServerType.Syntax` while semantic analysis is still initializing, `hover.ts` prepends `(loading...)` to the fenced code block so users never confuse a partial syntax hover with a final semantic type.
- **Standard Markdown Layout:**
  - Renders fenced language code block first (`appendCodeblock(..., 'typescript')`), followed by `documentationToMarkdown(data.documentation, data.tags, ...)`.

---

## 4. Signature Help: Multi-Overload Reference Implementation

`extensions/typescript-language-features/src/languageFeatures/signatureHelp.ts` is the gold-standard VS Code reference for overloaded call sites ([signatureHelp.ts](https://github.com/microsoft/vscode/blob/master/extensions/typescript-language-features/src/languageFeatures/signatureHelp.ts)):

1. **Trigger & Retrigger Characters:** Registers `triggerCharacters: ['(', ',', '<']` and `retriggerCharacters: [')']` (for Telos, also add `':'` for labeled arguments).
2. **Structured Trigger Reason:** Translates `SignatureHelpTriggerKind` into explicit server reasons (`invoked`, `characterTyped`, `retrigger`).
3. **Active Signature Persistence (`SignatureHelpState`):** Preserves the user's manually selected `activeSignature` across retriggers when browsing overloads instead of resetting to overload `0` on every keystroke.
4. **Integer Offset Tuples (Never Raw Strings):** Always emits `[textIndex, textIndex + label.length]` integer tuples for `ParameterInformation.label` — avoiding VS Code's substring-matching bugs when parameter labels repeat or overlap (exact fix for Telos `P0-2`).
5. **`@param` Doc Isolation:** Filters `@param` tags out of signature-level documentation (`item.tags.filter(x => x.name !== 'param')`) so each parameter's doc displays cleanly on the active parameter without duplicating it in the signature header.
6. **Variadic / Rest Parameter Clamping:** Clamps `Math.min(info.argumentIndex, activeSignature.parameters.length - 1)` so extra arguments into a rest/pack parameter keep highlighting the variadic parameter instead of dropping the highlight.

---

## 5. Semantic Tokens Anti-Flicker Rule, Inlay-Hint Suppression & Programmatic `onEnterRules`

### 5.1 CRITICAL ANTI-FLICKER RULE (`semanticTokens.ts`)
- Checks `versionBeforeRequest !== versionAfterRequest` on every semantic-token response.
- **Never returns `null`** on a stale response — VS Code interprets `null` as *"clear all semantic tokens"*, causing an ugly full-file color flash on fast typing!
- Instead, calls `waitForDocumentChangesToEnd(document)` (400 ms idle poll) and throws `new vscode.CancellationError()`, instructing VS Code to keep the previous semantic tokens rendered until the fresh pass completes.
- Passes `{ cancelOnResourceChange: document.uri }` and caps non-delta full requests at `CONTENT_LENGTH_LIMIT = 100_000` chars.
- Compact legend: 12 token types + 6 modifiers (`async`, `declaration`, `readonly`, `static`, `local`, `defaultLibrary`), bit-packed as `(TokenType + 1) << 8 | TokenModifier`.

### 5.2 Inlay Hints: Clickable Parts & Redundancy Suppression
- **Clickable Inlay Hints (LSP 3.17):** `InlayHint.label` uses `InlayHintLabelPart[]` with per-part `location` (`Cmd+Click` jump-to-definition) and lazy `resolveInlayHint` ([vscode#129528](https://github.com/microsoft/vscode/issues/129528), [LSP 3.17 Spec](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/)).
- **Redundancy Suppression Flags (both default `false` in standard setups, [nvim-lsp-endhints](https://github.com/chrisgrieser/nvim-lsp-endhints)):**
  - `includeInlayParameterNameHintsWhenArgumentMatchesName`: suppresses `timeout: timeout` noise when the argument identifier already matches the parameter name.
  - `includeInlayVariableTypeHintsWhenTypeMatchesName`: suppresses `let user: User = ...` noise when the variable name already matches its inferred type name.

### 5.3 Programmatic `onEnterRules` (`languages.setLanguageConfiguration`)
- Registers regex-based `onEnterRules` programmatically via `languages.setLanguageConfiguration(modeId, { onEnterRules: [...] })` (historically `typescriptMain.ts#L163`), supporting clean `///` doc-comment continuation:
  ```ts
  {
    beforeText: /^\/\/\//,
    action: { indentAction: IndentAction.None, appendText: '/// ' }
  }
  ```
  ([vscode#11514](https://github.com/microsoft/vscode/issues/11514), [vscode#9281](https://github.com/microsoft/vscode/issues/9281)).

---

## 6. Concrete Telos Design Blueprint & Verification Tests

| Pattern Adopted | Target Telos Crate / File | Concrete Implementation Spec | Verification Test |
|---|---|---|---|
| Anti-flicker `RequestCancelled` on stale semantic tokens | `telos-lsp/src/semantic_tokens.rs` | Return LSP `RequestCancelled` error (never `Ok(None)`) when document revision supersedes an in-flight semantic-tokens request. | `stale_semantic_tokens_returns_cancelled_not_none` |
| 6-invariant multi-overload `SignatureHelp` | `telos-lsp/src/signature_help.rs` | Implement `[start, end]` `LabelOffsets`, `SignatureHelpState` overload persistence, `@param` filtering out of signature docs, variadic clamping, and `:` trigger for labeled arguments. | `signature_help_preserves_active_overload_and_isolates_param_docs` |
| Inlay-hint redundancy suppression | `telos-lsp/src/inlay_hints.rs` | Suppress parameter hints when argument ident matches parameter name (case-insensitive) and type hints when binding name matches nominal type name (both configurable, default `false`). | `inlay_hints_suppress_matching_arg_and_type_names` |
| Per-entry `commitCharacters` + `kind`-gated `filterText` | `telos-lsp/src/completion.rs` | Populate `commit_characters` selectively on member/callable entries (never on keywords or partial labels) and gate any `#`/`_`/`:` `filterText` normalization on `CompletionItemKind`. | `filter_text_does_not_strip_sigils_on_string_literals` |
| `VerboseHover` + `(loading...)` fast path | `telos-lsp/src/hover.rs`, `tools/telos-vscode/src/extension.ts` | Keep default typed-route hover concise; support expandable route-arm detail (`EffectiveRouteSet` table + `discriminating_slots`) and clean startup settling. | `hover_route_call_shows_concise_and_expandable_arms` |
| Programmatic `///` / `//!` `onEnterRules` | `tools/telos-vscode/src/extension.ts` | Register `languages.setLanguageConfiguration('telos', { onEnterRules })` for `/// `, `//! `, and block doc comments. | `telos_doc_comment_enter_rule_appends_prefix` |
