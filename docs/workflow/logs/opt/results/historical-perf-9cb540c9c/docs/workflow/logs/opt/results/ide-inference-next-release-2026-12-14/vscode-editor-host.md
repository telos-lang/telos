# VS Code extension-host sample

Date: 2026-12-14, local session

The extension host was run once with each preserved LSP binary, using VS Code
1.150.0 on macOS arm64. Both sessions used extension version 0.0.1, local
analysis mode, stable type hints, `suppressObvious: true`, and editor inlay
hints enabled. The runner created a fresh project and user-data directory for
each run. It checked the absolute server path and SHA-256 before extension
activation and again after a language-server restart.

| Arm | LSP binary SHA-256 | Natural document-change-to-provider-result |
|---|---|---:|
| Control | `fda914555be2401ad3d55cb3b5a5d709dffda0c6a61fc0510a1bf67248f541d3` | 227.066666 ms |
| Candidate | `ac576c51af5e2f9e5d46a708f16a9955ccd5c84452cf3c12b722c8b8e566876f` | 222.115583 ms |

These are one sample per arm from separate, serialized test runs on the final
extension-test source revision. Each started with
`: Int` and received `: Bool` at line 2, character 17 for the same fixture
hash, `69cdf1c944bde6c660372071308202dff22878e2340030093a565a5e1b8f795e`.
The first natural provider request returned no hints about 42 ms after the
document-change mark. The next request returned the current Bool hint. The
4.95 ms difference between these samples does not establish a latency change.

The event clock is the extension host's monotonic clock. The starting event is
VS Code's `onDidChangeTextDocument` callback; the ending event is the normal
inlay-hint middleware result delivered to VS Code. The trace does not measure
the outgoing LSP `didChange`, the server's commit point, refresh transport, or
the frame that paints the hint. Visible-editor latency remains unmeasured.

Each `npm test` run reported 12 passing tests and the same two completion
failures. The declared/inherited-member test omitted `bark`; the live-edit test
omitted the initial `meow` completion. The candidate and control reported the
same labels and failed at the same assertions, so these are baseline failures
for this measurement. Both runs also logged the host's
`policy-context-unavailable` MCP warning and an invalid semantic-token length.

The full runner output was kept under `/tmp` during the run. The essential
provider traces are:

```text
control:  change 108764426148875 ns; empty result 108764470537333 ns; Bool result 108764653215541 ns
candidate: change 108686154568833 ns; empty result 108686197117666 ns; Bool result 108686376684416 ns
```

The timestamps above are diagnostic evidence, not cross-process timestamps.
The extension-host source files are fingerprinted in
`VSCODE-SOURCE-SHA256SUMS`.
