# Aegis — Telos application

A runnable comparative application for the typed-interception paper. The
workers model a deterministic compilation service; they do not compile real
programs, access a remote backend, or authenticate real users.

The default executable exercises native language facilities and explicit
typed comparison baselines. The separate native entry executes compiler-derived
result transformation and nested mediation without an explicit gateway fallback.
Nonidentity native argument mapping also executes for fixed, ground structural
source contracts; the general nominal/generic family remains a boundary.

## Run

From this directory:

```bash
bash run.sh
```

This checks and compiles the complete modular package with the existing debug
driver and canonical Universe artifact, then executes it. TELOS_COMPILER and
TELOS_UNIVERSE can select alternate existing inputs. No Cargo build or
compiler modification is performed. Build outputs are ignored.

The default executable asserts twelve scenario markers:

```text
PASS T01 native build family
PASS application explicit replication and correlated union
PASS application nonidentity argument gateway
PASS application typed retained operations
PASS application failure boundaries
PASS T06 T07 retained proceed and forwarding
PASS T09 revocation placement
PASS T04 native dispatch diamond
PASS T10 native live reselection with replacement
PASS T09 native quota and closed worker capability
PASS application explicit publication and retained body replay
PASS application erased argument and result controls
```

To exercise the actual compiler-derived mapped surface rather than the
explicit gateway:

```bash
bash run.sh native
```

This creates a temporary source snapshot with a different entry, compiles it
to build/aegis-native.telosc, and propagates the real runtime outcome. The
qualified debug compiler/artifact pair executes native replication and nested
enclosure, including generic retrieval and correlated unions. There is no fallback
handler. Expected output includes `PASS T02 T03 native transforming replication`
and `PASS T08 native nested replication and enclosure`.

To execute the native fixed-expression argument gateway:

```bash
bash run.sh native-arguments
```

The proxy maps positional and labeled arguments, checks explicitly lowered
source values before proceeding, and replicates the result across actual
workers. The selector-specific lowering bridge uses Dynamic; it is not a
generic typed LowerArguments implementation.

A separate typed-lowering implementation introduces the canonical
`LowerArguments<FA>` trait and `Transformation.lowered(using:)` helper.
`fixtures/generic-lowering-contract.telos` qualifies the generic conformance
independently of that helper. `fixtures/native-typed-lowering.telos` is the
end-to-end qualification candidate (including empty products and failure
ordering). See `evidence/typed-lowering/README.md` for the qualification
boundary. The existing application gateway is retained as the previously
qualified baseline until the native helper executes successfully. The final
native registration builds, but Universe executable admission and source-mode
checking remain blocked by Tuple issues. The domain-level fixture
\`app-typed-inputs\` independently qualifies typed deferred conversion for the
three build operations and generic retrieval, without claiming native proxy
execution. Use \`--evidence-dir\` to retain each qualification separately.

## Source organization

| Module | Responsibility |
|---|---|
| domain.telos | Disjoint requests/artifacts, Key, Pair, exact union, worker lifecycle |
| replication.telos | Explicit typed replicated service and generic result combinator |
| gateway.telos | Nonidentity exposed requests, typed routes, endpoint and ticket lowering |
| broad_gateway.telos | Broad callback contracts, optional selected-arm validation, failure controls |
| retained.telos | Typed immutable retained operation descriptors and nested transformations |
| interception.telos | Actual VM Invocation/Proceed capture, escaped recorder, forwarding and revocation |
| native_workload.telos | Native build and continuation assertions |
| scheduling.telos | Native two-dimensional overload diamond and live replacement |
| publication.telos | Explicit application registry snapshots and captured-body replay |
| authority.telos | Native quota handler and closed-surface worker capability |
| transforming.telos | Generic native TransformSend and compiler-derived mapped surface |
| native_arguments.telos | Fixed native argument mapping and checked worker gateway |
| comparison_workload.telos | Typed replication, gateway, retained, and failure-effect workloads |
| assertions.telos | Assertion helper |
| main.telos | Default executable |

Module imports use exact callable selectors. The source request family is
closed and disjoint. Backend tags remain strings; endpoint conversion
validates the allowed tags. Keys carry the synthetic artifact value, rather
than access an actual storage system.

## Comparison contracts

- Ordinary Telos sends resolve the native overload family, including sends
  from a union-typed argument and broad two-dimensional scheduling arguments.
- Explicit replication and typed gateways preserve concrete pair results.
  The broad send returns the union of homogeneous pairs, not a pair of unions.
  These handwritten alternatives are comparable to Java/Python typed
  decorators, not evidence that native transforming interception executes.
- Argument lowering performs whitespace normalization, manifest composition,
  endpoint conversion and scoped generic ticket unwrapping. A counter proves
  one lowering computation supplies both workers. Broad callback controls
  reject cross-arm source substitution before effects and result substitution
  after effects. The broad gateway deliberately returns Pair<Artifact>; it
  does not falsely manufacture a narrow static result index.
- Explicit Retained<S,A,R> preserves receiver, argument and result types.
  Capture lowers once; deferred adaptation outside replication lowers once
  per execution. Replacement, forwarding, generic retrieval and nested
  Envelope<Pair<R>> composition retain their type indices. Failure witnesses
  check both worker counts and mapper execution; no rollback or idempotency
  is implied.
- The native recorder captures actual VM-owned values, invokes typed Proceed
  inside its generic handler, and uses Dynamic for heterogeneous escape.
  Replacement and forwarding are checked by the native continuation runtime.
  Native Proceed is a fresh live target send, not old-body replay.
- The explicit World/PublishedCapture baseline models immutable application
  registry snapshots, the fixed scheduling result lattice, uniqueness,
  monotonicity, replay of a captured body and compatible live reselection.
  It rejects incompatible widening or ambiguity before execution, and a
  dishonest result after effects. It does not mutate the VM dispatch world.
- Native quota and revocation examples are receiver-local. The closed status
  capability attenuates the actual Worker and rejects its omitted administrative
  operation through Dynamic. Scope checks and quotas are illustrative, not
  transitive confinement or authentication guarantees.

## Qualification

Use Python 3.12 (the sibling comparison environment is already installed):

```bash
../../python/aegis/.venv/bin/python qualify.py --application
```

This qualifies the default executable, an isolated fourth-arm variant, and
seven application-specific static negative fixtures. The fourth-arm variant
adds VectorKernelJob/VectorKernelArtifact and its exposed request, and runs
the unchanged original scenario functions before testing the new arm.
extend_application.py applies exact source anchors only to a temporary copy,
records the source patch and per-file counts, and leaves the generic
transformer, replication, retention and publication algorithms unchanged.

To qualify the native result-mapped and nested entries:

```bash
../../python/aegis/.venv/bin/python qualify.py \
    --case app-native --case app-fourth-native \
    --case nested-interception --case nested-transforming
```

To qualify the fixed native argument-mapping subset:

```bash
../../python/aegis/.venv/bin/python qualify.py \
    --case app-native-arguments --case nonidentity-fixed --case nonidentity-nested
```

To include every independent native language probe:

```bash
../../python/aegis/.venv/bin/python qualify.py --characterize
```

The strict mode (without --characterize) fails if known native blockers
remain. Unexpected outcomes fail in either mode. A resolved blocker requires
reviewing its expected outcome, rather than being silently accepted.
Independent fixtures retain the original native witnesses, including the
upstream DUAL_BUILDER regression, missing meet, structural protocol probes,
nonidentity native mapping, nested ordinary and transforming interception,
and the selected-arm mixed-result runtime rejection.

The harness snapshots all application modules and selected fixture inputs,
records SHA-256 hashes of each tested package, compiler and Universe artifact,
and checks for changed inputs at the end. Evidence files include
inputs-application.json, results-application.json, qualified-*.log,
application-fourth-arm.patch, and application-fourth-arm-changes.json.
The earlier monolithic characterization is archived in
evidence/initial-characterization/.

## Native witness coverage and remaining boundaries

| ID | Application coverage | Native status |
|---|---|---|
| T01 | Three disjoint build arms and generic retrieval | Executed |
| T02 | Exact result union on explicit and native mapped services | Executed |
| T03 | Generic native Replicate<S> and explicit counterpart | Executed |
| T04 | Complete native scheduling diamond | Executed; missing meet statically rejected |
| T05 | Typed nonidentity gateway and broad validation | Fixed structural native mapping executed; generic lowering and nominal families remain outstanding |
| T06 | Native typed handler activation and escaped continuation | Executed; escaping recorder uses Dynamic |
| T07 | Native replacement/forwarding plus typed descriptor negatives | Executed |
| T08 | Nested explicit compositions and native Pair/Envelope composition | Native ordinary and result-transforming stacks executed |
| T09 | Native quota, closed Worker status and revocation | Executed |
| T10 | Native live replacement plus explicit old-body/publication comparison | Actual VM world mutation not qualified |
| T11 | Static typed controls and runtime cross-arm argument/result controls | Native selected-arm mixed-result runtime rejection executed |
| T12 | Isolated fourth-arm workload across explicit and native result-mapped baselines | Executed |

The obsolete CallSite associated-type indices were corrected after Pack
retirement. Nominal overload stubs now retain grounded source-owned arm
contracts for nested selection. Selected-arm result enforcement is retained;
the upstream mixed-pair negative reaches that boundary and is rejected. The structural overload
protocol and result-diamond probes remain rejected; the executable uses a
compiler-derived surface and nominal result classes with union parents.

The focused native results and input hashes are retained in
`evidence/native-closure/`. Generic/rest overload-stack coverage beyond these
witnesses, general nonidentity mapping, actual dispatch-world mutation,
and performance comparison remain distinct qualification targets. Fixed-map
qualification evidence is retained in `evidence/argument-map/`. Nominal,
method-generic, rest and symbolic transformed-alias sources are not yet
admitted for nonidentity maps. The generic typed LowerArguments/lowered(using:)
bridge is under executable qualification; the general heterogeneous Aegis
gateway is outstanding.
