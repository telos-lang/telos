---
id: REACTUP
category: packages
kind: program
status: PROPOSED
---

# REACTUP — Upstream support for reactive

[Reactive](../README.md) needs ordinary Telos dispatch, type mapping, static attributes, artifact transport and VM execution across module boundaries. This program assigns the unresolved cases to their existing owners. Its source of evidence is the [staged package](../pkg/README.md), [consumer fixtures](../pkg/tests/README.md) and [verification record](../STATUS.md).

| Checkpoint | Objective | Plan | State |
|---|---|---|---|
| [REACTUP.C1](CHECKPOINT.md) | Compile and execute the public surface, retain proof and lifetime guarantees across imports, and measure untracked reads | [REACTUP.C1.P1](REACTUP.C1.P1.md) | Proposed |

The current assignment ends at the reactive directory. Upstream implementation, publication of a new Universe artifact and workspace promotion require separate work. Keep decisions about the language in the language specification and use the checkpoint for the resulting implementation state.
