# Rejected detached-worktree harness attempt

Status: **REJECTED — not performance evidence**

The first isolation implementation created a detached worktree containing the repository root `Archon.toml`. The measured command then entered workspace discovery and failed before checking the selected package.

Representative error:

```text
error[ARCHON-WORKSPACE-MEMBER-NOT-PACKAGE]:
workspace member .../packages/universe/Archon.toml is not a valid package:
invalid package.namespace: universe is a reserved import root
```

Observed ~8–12 ms process times from that attempt were failure latency only and are intentionally discarded.

The accepted harness instead copies only the selected package/path-dependency closure into a standalone sandbox and does not copy the repository workspace manifest.
