# CLI verification receipts

These runs used the consolidation candidate at
`e253347969913233a515d227e84ec570381784a8` with uncommitted changes.
The shared Cargo target was `/Users/altunhasanli/telos-lang/.build/target`.
The binaries were rebuilt with `cargo build -p archon -p telos-cli --bins --offline -j 4`
before the source-free check.

| Receipt | Command or scope | Result |
|---|---|---|
| build.log | Cargo build of Archon and Telos binaries | 0 |
| check.log | `archon check --toolchain . --manifest-path packages/cli/Archon.toml --offline` | 0 |
| package-all.log | `archon test --toolchain . --manifest-path packages/cli/Archon.toml --offline` | 0, 40 passed |
| dispatcher_test.log | Focused dispatcher target | 40 passed |
| derive_differential_test.log | Focused derivation differential target | 40 passed |
| tooling.log | `cargo test -p telos-cli-tooling --lib --offline -j 4` | 10 passed |
| source-free-final.log | `sh docs/workflow/plans/tooling/cli/verification/source-free.sh` | 0 |
| lsp-completion.log | `cargo test -p telos-lsp --test integration cli_ --offline -j 4 -- --nocapture` | 3 passed |
| lsp-diagnostic3.log | Project-backed hover probe, with temporary worker logging | 0 tests passed, publication failed |
| clippy-tooling.log | `cargo clippy -p telos-cli-tooling --lib --offline -j 4 -- -D warnings` | 0 |
| uuid-final.log | Archon test of `packages/uuid` | 1, `Set::add` failure |
| toml-final.log | Archon test of `packages/toml` | 134, stack overflow |
| clippy.log | `cargo clippy --workspace --all-targets --offline -j 4 -- -D warnings` | 101 |

The hover probe is available as [a patch](../../lsp-hover-reproducer.patch).
Apply it in a suitable checkout and run
`cargo test -p telos-lsp --test integration cli_hover_navigation_and_edits_follow_the_current_derivation --offline -j 4 -- --nocapture`.
The diagnostic line in the receipt came from temporary logging at the
semantic publication error. That logging is absent from the working tree.
The hover, definition and edit assertions were not reached.
