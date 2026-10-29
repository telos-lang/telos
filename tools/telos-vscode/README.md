# Telos VS Code

Telos language support through `telos-lsp`: diagnostics, semantic
completion, hover, definition/references, semantic tokens, and standard LSP
inlay hints.

## Language server

Server resolution order:

1. `telos.lsp.serverPath` when configured.
2. A bundled binary at `server/<platform>-<architecture>/telos-lsp`.
3. `telos-lsp` on `PATH` for development.

Commands:

- `Telos: Restart Language Server`
- `Telos: Show Language Server Output`

The client synchronizes the `telos` configuration section and watches
`**/*.telos`, so normal source and hint-policy changes reach the server without a
manual restart.
