# Measure the delay a programmer actually sees in VS Code

**Implementation ownership** [LSPX002](../../../../../implementation/LSPX002-lsp-performance/PROGRAM.md) owns language-server performance. This page supplies the local experiment and acceptance steps.


[Roadmap](README.md) · Begin with an unmodified release server

The existing experiment answers how quickly a client can receive a correct hint when it asks immediately after refresh. A real editor decides when to send changes, whether to request a range and when to paint the response. A fast provider can coexist with a visibly late hint. Keep the server benchmark as a control and measure the editor independently.

## First remove uncertainty about the executable

The [extension](../../../../../../tools/telos-vscode/src/extension.ts#L118) prefers a configured server, then a bundled platform binary, then a command on PATH. The [extension-host suite](../../../../../../tools/telos-vscode/src/test/suite/lsp.e2e.test.ts#L12) explicitly selects the repository's `target/release/telos-lsp` and writes that setting before activation. The [test:lsp:e2e script](../../../../../../tools/telos-vscode/package.json#L149) runs Cargo without `--release`. A successful debug build can leave a stale release executable in place. The measured binary lives in a separate release target.

For the proposed measurement suite, add a test-only absolute executable override at the point the suite selects the server. Keep the normal extension's selection policy. Fail before activation if the requested file is missing or its SHA-256 differs. Record the resolved executable and digest after selection, including after restart. Do not substitute a convenient bundled server or overwrite a developer's release binary.

Use a fresh temporary workspace and a unique short user-data directory for each session. The [current runner](../../../../../../tools/telos-vscode/src/test/runTest.ts) creates a temporary project but uses a fixed temporary user-data path. Isolate settings and caches while respecting macOS socket path limits. Record VS Code version, extension revision, platform, analysis mode, type policy, suppression setting, editor inlay-hint visibility, open files and viewport. Keep diagnostic logging comparable across arms.

## Three experiments with distinct end points

| Experiment | Start | Stop | What it establishes |
|---|---|---|---|
| Direct stdio | Writing didChange | Correct range response | Server and protocol latency under the existing driver |
| Extension host | Observed document change | First correct result delivered through the normal provider path | Editor scheduling, synchronization, analysis and provider delay |
| Visible editor | Observed input event or first frame containing the new source | First stable frame showing the correct label at the new position | User-visible delay from the stated start |

A programmatic edit starts at the document change unless the input itself is observed. Label a frame-to-frame test as such. The extension host cannot establish a paint timestamp from a resolved promise. If the environment exposes only the provider result, report that boundary and leave display latency unmeasured.

## Event capture

1. Open a fixed fixture and keep the target binding in view. Wait for the initial correct label and exact source outside the warm timing window. Confirm that the test is exercising an unsaved buffer.
2. Record the changed URI, document version, expected binding range, expected type and monotonic time in the test extension. Use fixture IDs or hashes in retained logs instead of source text.
3. In a diagnostic run, timestamp outgoing didChange, incoming refresh, outgoing range request and incoming response at a single transport boundary. A test-only stdio relay can do this if the client has no suitable hook. Preserve framing, request IDs, cancellation and backpressure. Measure the relay's overhead in a separate control.
4. Associate the current answer with its request ID and visible range. A refresh is workspace-wide. It does not identify a particular document version. Record whether another edit arrived before the response. Use server generation and exact-source checks outside the timer to investigate ambiguous events.
5. For visual evidence, capture only the prepared fixture viewport and record its frame rate. Define the stopping frame as the first correct label that remains correct on the next frame without intervening input. Record both frame numbers. At 60 frames per second, one frame spans about 16.7 ms. Report frame resolution alongside measured values.
6. Keep times in their native clock domains. Compute durations within one monotonic clock. Correlate different processes by IDs and ordering. Do not subtract an extension timestamp from a Rust process timestamp without a measured clock mapping.

The existing [semantic publication helper](../../../../../../tools/telos-vscode/src/test/suite/lsp.e2e.test.ts#L41) polls at 250 ms intervals and waits for Ready. It is useful for setup and recovery assertions. A 250 ms polling interval would obscure the target improvement. Avoid forcing a provider request in the natural-display trial. A forced request answers a separate diagnostic question.

## Scenarios that distinguish client and compiler costs

| Scenario | What to watch |
|---|---|
| Replace arithmetic with a comparison, then revert | A changed visible label, stale-label duration and time to the final correct result |
| Change only a literal while the type stays Int | Preserve the useful hint where valid. Record flicker and unnecessary requests even when there is no new label to detect. |
| Move the binding or add a multibyte character before it | Position, tooltip and any interval with a label at the old location |
| Type through malformed syntax, then complete the expression | No invented precision. Measure recovery from the last valid revision and separately from the repair edit. |
| Burst of ten edits, then natural typing with pauses | Last-input latency, stale results, cancellation rate, missing refreshes and total CPU |
| Several open files with diagnostics | Whether diagnostic sends or client scheduling delay the active file |
| Scroll the binding into view after analysis | Range-request and rendering cost with inference already complete |

Start on the small method and Semver. Add Measure and Ecom only after [publication succeeds](universe-publication.md). Keep source, edit order, viewport and settings identical across implementations. Record setup failures separately.

## How to use the result

- A long document-change-to-send interval points to editor synchronization or queued client work. Check message volume and full-document size.
- A long send-to-refresh interval with a matching stdio slowdown points back to [semantic work](body-invalidation.md) or [publication](hint-publication.md).
- A prompt refresh followed by a late range request points to client scheduling. Compare ordinary requests with a separate forced-request experiment.
- A prompt correct response followed by a late visible label calls for editor-side investigation. Confirm the viewport, policy and stale decorations before changing compiler behavior.

Report median, p95, sample count, missing answers, wrong answers and superseded edits for each boundary. Include the original event records for the slowest examples. A display claim needs display evidence.
