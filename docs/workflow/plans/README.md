# Work still to do

Start with [branch finalization](finalization-cleanup/README.md). The index below groups work by the behavior or product it changes. Each linked workspace can include designs, probes and contracts needed to finish that work. Check its remaining acceptance criteria against the current checkout before implementing an older proposal.

| Area | Outstanding work and entry points |
|---|---|
| Language | [Dispatch and reflection](language/dispatch/STATUS.md), [pattern matching](language/matching/STATUS.md), [typing](language/typing/STATUS.md), [tuple conformance and qualification](language/tuples/README.md) |
| Universe | [Collections](universe/collections/STATUS.md) and [iteration](universe/iteration/STATUS.md). Check proposed source against the shipping library before promoting tests. |
| Tooling | [CLI application platform](tooling/cli/STATUS.md), [TelosDoc expectations](tooling/expectations/README.md) |
| Documentation | [Review and promote TelosDoc source documentation](documentation/telosdoc/STATUS.md) |
| Packages | [Semantic package design](packages/telos-semantic/design/STATUS.md) and [implementation](packages/telos-semantic/implementation/README.md), [Weave](packages/weave/STATUS.md), [JSON](packages/json/README.md), [Ecom certification gaps](packages/ecom/ecom-runtime-certification.md#ordered-closure-work) |
| Performance | [Optimization by subsystem](optimization/README.md) |

[Workflow tasks](../tasks/README.md) own individual ticket state. When a plan is complete, preserve the evidence under [logs](../logs/) and move each accepted ticket to closed. Delete the completed instructions and repair their incoming links. Keep partial plans focused on outstanding criteria. Record any follow-up gate in the ticket that owns it.

[Specifications](../../spec/README.md) govern language behavior. [Implementation records](../../implementation/) retain numbered checkpoints. [Integration checkpoints](../integration/checkpoints/) describe branch-specific verification. A past test result applies to the recorded revision and configuration.
