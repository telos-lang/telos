# Telos Buildwork — A0 Implementation Baseline Rebase Plan

**Document status:** execution-ready plan; not evidence that A0 has been executed  
**Program:** BUILDWORK-UPGRADE  
**Work package:** A0 — Rebase Buildwork implementation baseline  
**Prepared:** 2026-11-07  
**Repository:** [`telos-lang/telos`](https://github.com/telos-lang/telos)  
**Observed default-branch commit for planning:** [`c578b21e24ac1d19e81bfd741ac7f99decf219b0`](https://github.com/telos-lang/telos/commit/c578b21e24ac1d19e81bfd741ac7f99decf219b0) (must be re-verified by the executing agent; do not confuse this observation with a locally frozen execution baseline)  
**Authority:** current [`docs/spec/README.md`](https://github.com/telos-lang/telos/blob/main/docs/specs/README.md); Buildwork ratification is **future-proposal ratification**, not adoption into the present language.

> **Mandate:** Produce one revision-pinned, internally consistent and evidence-backed execution baseline for the full structural upgrade. **A0 contains no production language/compiler/runtime implementation, no semantic adoption, and no silent redesign of ratified Buildwork.** It prepares decisions and evidence for A1 and B0–B10.

---

## 1. Why A0 exists

Buildwork has a proposed 10-step implementation order in [`docs/work/history/buildwork/README.md`](https://github.com/telos-lang/telos/blob/main/docs/work/history/buildwork/README.md), but its earlier [`P0 requirements analysis`](https://github.com/telos-lang/telos/blob/main/docs/work/history/buildwork/telos-buildwork-p0-requirements-analysis.md) and [`P0 implementation plan`](https://github.com/telos-lang/telos/blob/main/docs/work/history/buildwork/telos-buildwork-p0-implementation-plan.md) were authored against historical baselines. The current P0 architecture [checkpoint](https://github.com/telos-lang/telos/blob/main/docs/implementation/BUILDWORK-P0/C1-architecture/CHECKPOINT.md) says `BLOCKED`, `IN_PROGRESS / PARTIAL`, and `UNVERIFIED`; specifically, runtime/specification adoption and relevant tests had not been completed at that checkpoint. Its [baseline inventory](https://github.com/telos-lang/telos/blob/main/docs/implementation/BUILDWORK-P0/C1-architecture/baseline-inventory.md) is explicitly a **term-search inventory**, not an audited consumer map.

The ratified proposal progressed through **BW-174** in the version inspected for this plan. Newer decisions revise earlier ones. One prominent example: BW-171/172 change the proposed sum tower to `SumData`, while BW-173/174 reclaim `Enum` as a distinct discrete-value trait with explicit `deriving Enum`. Other consequential developments affect dispatch worlds, conditional certificates, route-set semantics, reified type identity, authority-sensitive reflection, composite Hash witnesses, Dynamic generic inference and conversion evidence.

A0 must therefore distinguish:

1. **Current normative behavior** in `docs/specs`.
2. **Future proposed behavior** settled within Buildwork, subject to supersession.
3. **Present implementation behavior** established by actual source/tests.
4. **Planned or advisory behavior** described in P0 plans, checkpoint consultations and probes.
5. **Unknown status** where the repository has not been inspected or tests not run.

Do not collapse these into one “current specification.”

### 1.1 Definition of success

A new agent, given only A0 outputs and the frozen repository revision, must be able to determine **which semantics are active in the future proposal, where current normative adoption belongs, which code seams are implicated, exactly which prerequisites block each migration stage, and what tests currently pass or fail** without conducting another unbounded design survey.

### 1.2 Explicit exclusions

A0 must **not**:

- implement `DispatchWorld`, conditional certificates, `Hash` witnesses, new descriptors, route sets, proxies or any B-stage feature;
- edit Rust or Telos production source, `Cargo.toml`, bootstrap artifacts or build products;
- rewrite `docs/specs` to adopt the future language (that is A1/B-stage work);
- rewrite ratified Buildwork rules to make apparent conflicts disappear;
- declare unresolved semantic problems closed merely because a document says “ratified”;
- declare tests passing from earlier notes or the existence of a test name;
- delete or overwrite historical P0 documents, checkpoints or evidence;
- change working-tree state destructively (`reset`, `clean`, `stash`, broad formatting, branch deletion).

A0 may create a **new documentation-only program directory**, produce evidence from non-mutating inspections, and run agreed baseline tests/benchmarks with outputs directed to separate evidence paths.

---

## 2. Input corpus and authority hierarchy

### 2.1 Required primary inputs

| Input | Required use | Authority status |
|---|---|---|
| `docs/spec/README.md` and owned current specifications | Determine present semantics and one-owner policy | Current normative (subject to their own explicit draft/proposed status) |
| `docs/work/history/buildwork/README.md` | Proposed principles, document registry, 10-stage order, BW decision ledger and amendment list | Future proposal index |
| `docs/work/history/buildwork/ratified/*.md` | Extract final active proposed invariants, amendments and open items | Ratified **within** future proposal |
| `docs/work/history/buildwork/proto/**` | Proposed proto work and its dependencies | Future proposal/proto material; check individual statuses |
| `docs/work/history/buildwork/probes/**` | Identify experiments, hypotheses and evidence gaps | Informative, not decisions |
| `docs/work/history/buildwork/telos-buildwork-p0-requirements-analysis.md` | Extract seven P0 findings and historical evidence | Historical requirements analysis |
| `docs/work/history/buildwork/telos-buildwork-p0-implementation-plan.md` | Reconcile its milestones/tasks against current decisions | Historical implementation plan |
| `docs/work/history/buildwork/telos-buildwork-ratified-p1-spec-fixes-guide.md` and related P1/P2 documents | Discover superseded assumptions and prior consistency work | Historical guidance, not automatic current authority |
| `docs/implementation/BUILDWORK-P0/C1-architecture/{CHECKPOINT.md,baseline-inventory.md,dispatch-world-amendment.md,conditional-dispatch-amendment.md}` | Preserve real blocker and proof/ownership concerns | Advisory/checkpoint evidence |
| Compiler, checker, VM, bootstrap, artifacts, Universe, packages, tests and benchmarks | Establish actual implementation seams and empirical baseline | Implementation evidence, not independent semantic authority |

### 2.2 Source handling rules

- Record **repository commit**, blob SHA (or digest), path and revision-qualified URL for every source used to assert a finding. A `main` URL is convenient for navigation but does **not** freeze provenance.
- Treat each current document's status label separately. “Present in `docs/specs`” does not make a subsection marked Proposed automatically implemented or accepted.
- Record provenance as `normative-current`, `proposed-ratified`, `historical-plan`, `checkpoint-advisory`, `probe`, `source-observation`, `test-observation`, or `inference`.
- An editorial discrepancy is an item in the reconciliation ledger, **not** permission for an A0 agent to decide language semantics.
- Where current sources contradict the prior A0 assumptions, update the plan evidence and flag a discrepancy. Do not quietly preserve the old claim.

---

## 3. Deliverable contract

Create the new directory:

```text
docs/implementation/BUILDWORK-UPGRADE/
├── README.md                         # program entry point; links the frozen A0 corpus
├── A0/
│   ├── CHECKPOINT.md                  # task ledger, status, exact tested baseline
│   ├── BASELINE.md                    # branch/SHA/environment/source manifest
│   ├── SOURCE-MANIFEST.md             # every material input and immutable identity
│   ├── DECISION-LEDGER.md             # active/superseded/amended BW decisions
│   ├── INVARIANT-INDEX.md             # one active statement and owner per invariant ID
│   ├── P0-RECONCILIATION.md            # previous P0 units classified and relocated
│   ├── AUTHORITY-ADOPTION-MAP.md       # future proposal → current spec owner(s)
│   ├── IMPLEMENTATION-SEAMS.md        # audited compiler/VM/Universe/artifact code paths
│   ├── DEPENDENCY-GRAPH.md            # stage DAG, gates and cutover dependencies
│   ├── BLOCKERS.md                    # A1, B-stage, nonblocking, deferred decisions
│   ├── VERIFICATION-BASELINE.md       # commands, result IDs, failures, perf baseline
│   ├── EXECUTION-PLAN.md              # updated program sequence A1/B0–B10/C
│   ├── TRACEABILITY.md                # decision → owner → seam → phase → test
│   └── evidence/
│       ├── commands.md               # command log, machine/host context
│       ├── inventories/              # bounded rg/source-search results
│       ├── tests/                    # raw logs and digests, when run
│       └── benchmarks/               # raw reports and reproducibility notes
└── ...                                # future A1/B-stage work added separately
```

**Modification permission:** New A0 documents and a single new program index only. If repository conventions require a small link in a pre-existing implementation index, make a separate, narrowly scoped documentation-only change; do **not** edit the old `BUILDWORK-P0` checkpoint in place. Preserve the original P0 plan as historical input; the new program index should say that it supersedes the old plan **for execution**, not for historical facts.

Every tabular ledger must define its schema at the top and include `UNVERIFIED` / `UNKNOWN` as first-class states. Empty cells are not evidence.

---

## 4. Execution ordering and work packages

| ID | Work package | Depends on | Principal output | Exit gate |
|---|---|---|---|---|
| A0.00 | Repository safety and baseline freeze | — | `BASELINE.md`, `CHECKPOINT.md` | G0 |
| A0.01 | Source corpus and document manifest | A0.00 | `SOURCE-MANIFEST.md` | G1 |
| A0.02 | BW decision/supersession normalization | A0.01 | `DECISION-LEDGER.md` | G2 |
| A0.03 | Invariant index and cross-document consistency | A0.02 | `INVARIANT-INDEX.md` | G3 |
| A0.04 | P0/P1/P2 historical-plan reconciliation | A0.02–03 | `P0-RECONCILIATION.md` | G4 |
| A0.05 | Current semantic authority and adoption map | A0.01–03 | `AUTHORITY-ADOPTION-MAP.md` | G5 |
| A0.06 | Source-level implementation seam audit | A0.00–01 | `IMPLEMENTATION-SEAMS.md` | G6 |
| A0.07 | Current test, artifact and performance baseline | A0.00, A0.06 | `VERIFICATION-BASELINE.md` | G7 |
| A0.08 | Blocker classification and A1 interface contracts | A0.03–07 | `BLOCKERS.md` | G8 |
| A0.09 | Whole-program phase DAG, migration/retirement | A0.04–08 | `DEPENDENCY-GRAPH.md` | G9 |
| A0.10 | Traceability, revised execution and QA | A0.02–09 | `TRACEABILITY.md`, `EXECUTION-PLAN.md`, README, final checkpoint | G10 |

A0.05 and A0.06 may run in parallel after source freeze. A0.07 should begin as soon as execution-safe build commands are known, but its final interpretation waits for the code seam audit. A0.08–A0.10 are synthesis steps and should not be started based on provisional ledgers alone.

---

## 5. A0.00 — Safe baseline freeze

### Procedure

1. Inspect worktree, branch, head, remotes and repository configuration **before any work**. Treat unrelated dirty/untracked changes as owned by someone else.
2. Identify the exact commit to analyze. Prefer a clean isolated worktree for read-only inspection if the user/local agent permits; otherwise explicitly record dirty overlays and distinguish HEAD facts from working-tree facts.
3. Capture toolchain, target triple, OS, Rust/Cargo versions, configured wrappers, thread/job settings, relevant environment flags and available disk space; redact secrets and account paths from distributable logs.
4. Record the precise document manifest at that commit, rather than trusting timestamps printed inside old docs.
5. Initialize `CHECKPOINT.md` as `NOT STARTED`/`IN PROGRESS`, with all work packages, owner, status, evidence path, blockers and next action.
6. Establish read-only inspection and output isolation. Do not regenerate tracked artifacts during A0 unless a baseline test explicitly demands it, and then only in a disposable worktree/output directory.

**Suggested non-mutating commands (first verify execution environment):**

```bash
git status --short --branch
git rev-parse HEAD
git branch --show-current
git log -1 --format='%H%n%cI%n%s'
git remote -v
rustc --version
cargo --version
rg --files docs/buildwork docs/specs docs/implementation/BUILDWORK-P0
```

**Gate G0:** A0 outputs are tied to an exact SHA; local dirty state and environmental limitations are disclosed. A successful tool run on a different SHA cannot be silently attached to this baseline.

---

## 6. A0.01 — Source manifest and authority census

### Procedure

1. Inventory all documents indexed in Buildwork README and compare with the actual `ratified/`, `probes/`, `proto/`, `considering/` and root Buildwork directories; record extra/missing files without presuming omission is intentional.
2. For each document capture path, status marker, blob/digest, last materially relevant amendment if explicitly recorded, source ownership assertions, dependency links, implementation sections, open/deferred sections and known tests/probes.
3. Inventory `docs/spec/README.md` ownership table and statuses of its referenced current specs. Do not infer current authority from Buildwork linkage.
4. Inventory all existing `BUILDWORK-P0` checkpoint documents and related P0/P1/P2 analysis guides, preserving the exact baseline to which each refers.
5. Create a source relationship graph for `ratified/` references to other ratified documents, current specs, TDR/ADR decisions and active probes.

**Output schema:** `source_id | exact path | commit/blob | source class | status as written | owner(s) claimed | references | gaps | evidence link`.

**Gate G1:** The current proposal corpus is exhaustively inventoried against the frozen tree; source statuses are clearly separated from implementation status.

---

## 7. A0.02 — Normalize the BW decision and supersession graph

### Procedure

1. Extract **every BW decision row** from `docs/work/history/buildwork/README.md` in order; retain the original wording, date, rule IDs and references.
2. Extract the README's explicit *Supersession and amendments* section. Search ratified documents for “superseded,” “amends,” “replaces,” “withdrawn,” “deferred,” “formerly,” “not adopted,” and matching invariant IDs.
3. Model **decisions and invariant statements as different objects**. One BW decision can amend several invariants; one invariant can be clarified by several BW decisions.
4. Preserve the original decision history; compute a **final active proposed rule** per semantic topic by traversing explicit amendment relationships. If two claims remain irreconcilable, record `CONFLICT` rather than inventing an implicit supersession.
5. Mark still-open topics separately from active ratified rules. A ratified rule can have an implementation prerequisite that remains unresolved.
6. Cross-check decisions named in ratified text against the ledger. Missing BW IDs or references are discrepancies.

**Required ledger fields:**

```text
BW-ID | source/date | affected invariant IDs | original claim | current status
superseded-by/amended-by | final active proposed formulation | owner document
open qualification | target phase | evidence links | reviewer
```

**Mandatory regression cases for the ledger:**

- BW-091 / BW-093 → BW-171 / BW-172: `SumData`, `Sum`, `Product`, inheritance-versus-conformance.
- BW-112 → BW-173 / BW-174: `Step` withdrawal, new `Enum`, explicit deriving.
- BW-161 amended by BW-171: Bool sum placement and Nil non-value status.
- BW-149–156: DispatchWorld, uniform conditional contracts, set-level Dynamic `G`, compositional Hash, target-effective finality, generated proxy identity, exact Method/BoundMethod identity and caller Site/selected Arm.
- BW-133–137, BW-160: descriptor canonicalization, identity and bounds.
- BW-166–169: route relation/admission limits; result-independent `G`; `Message` state; admitted reflected descriptors.
- BW-121 and later conversion decisions: `From` purity, termination, non-raising, `as`/send agreement and orphan rules.
- Authority/privacy, family provenance, ProjectIdentity scope and exact subtype/viewer behavior.

**Gate G2:** Every BW row has a state; every explicit supersession edge has endpoints; the final `SumData`/`Enum` model is not conflated with older `Enum`-tower language.

---

## 8. A0.03 — Invariant index and consistency matrix

Extract every uppercase invariant label from the active ratified documents. For each ID, record:

```text
Invariant ID
Primary active definition (path:lines)
Cross-references/secondary mentions
Superseded definitions
Prerequisites (other invariant IDs)
Cross-feature tensions
Status: CONSISTENT / CONFLICT / OPEN / UNVERIFIED
Proposed owner of current-spec adoption
Implementation stage
```

**High-priority consistency axes:**

- one send → one captured world → exact receiver → conditional guards → effective route → fixed `G` → least arm → checks;
- caller-site `Message<A,R>` versus selected exact `Arm`, without rewriting caller evidence;
- `TypeDescriptor.of(v)` exact ground type versus authority-filtered metadata projection;
- `SumData` inheritance versus sealed/non-inherited `Sum` and `Product` conformance;
- `Hash` key-equivalence witness versus `==`, `===`, SameValueZero, and nested data;
- current surface visibility versus public reflection versus privileged capability provenance;
- `Never` bottom law versus vacuous trait conformance without runtime surface;
- `From` route admission versus no result-side `G` inference and its effect/termination proof obligations;
- `Method.bind` exact implementation versus `BoundMethodFamily` snapshot versus live Family.

**Important:** A0 identifies contradictions and records what the current ratified text actually says. A0 does not silently resolve conflicts through type-theory intuition. If a conflict is genuinely left open, it becomes an A1 or later phase decision with precise conflicting anchors.

**Gate G3:** Every active invariant has one primary Buildwork definition or an explicitly unresolved ownership conflict; no `CONFLICT` is mistaken for `CLOSED`.

---

## 9. A0.04 — Reconcile historical P0/P1/P2 work

### Inputs

- `telos-buildwork-p0-requirements-analysis.md` (seven P0 issues: conditional dispatch; Hash composition; proxy finality; generated proxy exact type; world publication; exact Method.bind; Dynamic `G`).
- `telos-buildwork-p0-implementation-plan.md` (Phase 0–10, M1–M8, implementation ordering).
- `BUILDWORK-P0/C1-architecture/CHECKPOINT.md`, `dispatch-world-amendment.md`, `conditional-dispatch-amendment.md`, `baseline-inventory.md`.
- P1 ratified spec fix guide, P2 closure change spec and current ratified documents.

### Reconciliation states

`RETAIN`, `AMEND`, `DESIGN-RATIFIED-IMPLEMENTATION-PENDING`, `SUPERSEDED`, `MOVE-TO-A1`, `MOVE-TO-Bx`, `DEFER`, `REQUIRES-NEW-DECISION`, `UNVERIFIED`.

For **every** numbered P0 implementation item and every material checkpoint blocker record:

```text
old unit/requirement | source anchor | old baseline | current active semantics
classification | why | target stage | prerequisite | evidence | planned verification
```

### Required judgments

- **P0 Phase 0:** reconcile into A0, without repeating an old incomplete inventory as a finished audit.
- **P0 Phase 1 DispatchWorld:** separate semantic design and ownership contract (A1) from runtime substrate implementation (later B3/B7). Preserve GC-rooting, transaction boundary, initializer visibility, fiber/native re-entry, safe publication, loaded contract compatibility and old-world leases as genuine blockers.
- **P0 Phase 2 conditional dispatch:** require *uniform static contract certification over admissible exact runtime subtypes*, not merely passing the current static proof into runtime lowering. Semantic closure in A1, compiler/runtime realization with surfaces and typed dispatch.
- **P0 Phase 3 Dynamic `G`:** retain one set-level, argument-driven fixation before arm choice; include later BW-167/168/169 admission and message-state refinements. Schedule implementation with route sets.
- **P0 Phase 4 Hash:** preserve independent key-witness lane; stage public conformance/collections with surfaces/traits and kernel work as dependencies allow.
- **P0 Phases 5–6 proxy/finality/reification:** retain semantics but postpone executable proxy machinery until exact descriptors, surfaces, world-finality and interception exist.
- **P0 Phase 7 Method.bind:** retain exact arm identity; account for current BoundMethod rules already present and future `Method<H,Sel,F>` representation.
- **Old P0 non-goals:** re-check against current ratified results; some have since become ratified proposed semantics or explicit later-stage prerequisites. A0 must not blindly import the old non-goal set.
- **P1/P2 guides:** record what was actually integrated into current ratified source at frozen revision; distinguish *instructions to edit* from verified resulting text.

**Gate G4:** No historical P0 milestone remains an unowned parallel execution plan; each is relocated with a defensible reason and corresponding exit test.

---

## 10. A0.05 — Map canonical current-spec adoption ownership

Use the owner table and one-concept/one-owner rule in `docs/spec/README.md`. Produce a **proposal-to-current-adoption matrix**; do not edit the current normative specifications during A0.

### Initial owner candidates — must verify against exact current text

| Future concept | Proposed current owner | Supporting spec(s) / consultation needed |
|---|---|---|
| Class tower, strata and exactness | `objects/class-model.md`, `objects/values.md` | `product/model.md`, `universe.md`, `objects/enums.md` |
| `intrinsic type`, `Never`, `Meta`, type-test forms | `typing/type-values.md`, `type-level-domains.md` | `type-members.md`, `typing/type-tests.md` |
| Reified ground type/one relation | `typing/runtime-reflection.md` | `typing/type/type.reflection-pattern.md`, `typing/type-tests.md` |
| Canonical descriptor formation | type-algebra owner to determine (likely `typing/type/*`) | runtime reflection; artifact schema; no duplicate relation authority |
| Selector identity/shape | `callables/selectors.md`, `callables/arguments.md` | structural products and field keys |
| **Surfaces/protocols** | **A0 must nominate one new canonical owner or one clearly designated existing owner** | `objects/traits.md`, `objects/impl.md`, `callables/dispatch.md`, `generic-constraints.md` |
| Conditional availability/certification | `objects/impl.md` + designated surface owner | `generic-constraints.md`, `objects/traits.md`, `associated-types.md` |
| **DispatchWorld observable send coherence** | `callables/dispatch.md` | `callables/families.md`, `callables/methods.md`, `callables/reflection.md` |
| **DispatchWorld VM ownership/publication** | `vm/vm-execution-model.md` or new VM owner | GC roots, heap, artifact/update lifecycle |
| Route sets / typed dispatch / Dynamic `G` | `callables/dispatch.md` + designated surface owner | `callables/methods.md`, `callables/arguments.md`, `typing/runtime-reflection.md` |
| Hash/key evidence | `objects/traits.md`, `numeric-types.md` | `collections/map.md`, `collections/set.md`, `product/model.md` |
| Methods/families/snapshots | `callables/methods.md`, `callables/bound-methods.md`, `callables/families.md` | `callables/reflection.md` |
| Proxy finality/interception/authority | `callables/dispatch.md` or new proxy/interception owner **to decide** | `callables/reflection.md`, `source-declarations.md` |
| Reflection observation authority | `typing/runtime-reflection.md` plus designated authority owner | source access/visibility owner, `callables/reflection.md` |
| Portable certificate/type/route identities | existing artifact owner to identify | `vm/`, `telos-compiler-artifact/`, loader |
| Error model, `final`, associated trait evidence | current errors, declarations and trait owners to inventory | `objects/traits.md`, `source-declarations.md`, `universe.md` |

### Required extra output

For each planned adoption, record:

```text
Future invariant IDs
Current owner and status
Existing current rule being replaced
Dependency on other adoptions
Whether a new owner document is necessary
What may be adopted at A1 vs B-stage
Expected compatibility/migration note
```

**Non-negotiable:** `docs/specs` remains authoritative until explicit adoption. A0 records a **proposed owner** only; it is not adoption.

**Gate G5:** Every cross-cutting invariant has a proposed current-spec owner; surfaces, DispatchWorld runtime-vs-language split, and reflection authority have explicit ownership proposals rather than ambiguous multi-owner duplication.

---

## 11. A0.06 — Audit current code and semantic consumers

Do not claim that grep hits prove complete semantics. Build a consumer graph by reading implementations, callers, tests and artifact paths. Include direct and indirect paths, not just declarations.

### 11.1 Required code seams

| Investigation | Candidate files / concepts to inspect | Questions to answer |
|---|---|---|
| World/versioning | `telos-core/src/vm/dispatch.rs`, `telos-core/src/heap/class.rs`, `VM::install_method_binding`, inline caches | Who mutates behavior? What is actually atomic? Can caches mix generations? |
| GC and roots | `telos-core/src/heap/trace.rs`, VM roots/frames/fibers/native re-entry | What currently keeps methods alive? How would candidate/old-world leases be rooted? |
| Class/impl registration | class finalization, bootstrap, native/generated installers, impl-linkage | Why is `FinalizeClass` insufficient? What are logical publication units? |
| Conditional selection | `ConditionalDispatchSelection`, `ConditionalSelectedCallCapability`, checker impl applicability | What evidence exists, where is it lost, can an exact subtype refute static evidence? |
| Reified generics and relation | semantic type arenas, runtime `TypeDescriptor`, `TestOf`, type tests, generic frame args | What is retained exactly? Can source-typed values recover ground specialization? |
| Method/family/reflection | `Method`, `BoundMethod`, `MethodFamily`, `Behavior`, reflection/native bridge | Which values are exact/frozen today, which do live lookup? |
| Route and selector form | AST/parser, selector encoding, method dictionary exact/rest fallback | Which syntax/selector representations are current and which future? |
| Hash keys | `ordered_hash.rs`, numeric comparisons/hashes, collection natives | Where is SameValueZero special-cased? Do composites use key witnesses? |
| Proxy and finality | current proxy/forward paths and native method dispatch | Is target exact finality available under protocol views? |
| Artifacts | `telos-compiler-artifact`, capture/validate/load/Universe | Which semantic IDs are durable? Which schema fields need migrations? |
| Universe bootstrap | `packages/universe/src`, `artifacts/universe.telosc` | Which proposed types/syntax depend on bootstrap staging? |
| Tooling and diagnostics | compiler error formatting, LSP/reflection queries | Which consumers assume old class roots/selectors/descriptors? |

### 11.2 Classification

Each discovered seam must be labelled:

- `REUSABLE-CANONICAL` — one legitimate existing authority;
- `REUSABLE-WITH-EXTENSION` — correct foundation but missing future evidence;
- `TRANSITIONAL-BRIDGE` — temporary compatibility support, with deletion phase;
- `CONFLICTING-AUTHORITY` — duplicates/disagrees with intended semantic owner;
- `MISSING` — nothing implemented;
- `UNVERIFIED` — observed reference with incomplete behavior audit.

**Seam row:** `component | exact source location | observed behavior | evidence (code/test) | target invariant | classification | phase | deletion/compatibility requirement`.

### 11.3 Example targeted searches

```bash
rg -n --glob '*.rs' 'world_version|install_method_binding|FinalizeClass|inline.cache|cache_generation' telos-core telos-semantic
rg -n 'ConditionalDispatchSelection|ConditionalSelectedCallCapability|conditional.*impl' telos-semantic telos-core
rg -n --glob '*.rs' 'same_value_zero|ordered_hash|hash|key_equiv' telos-core telos-semantic
rg -n 'BoundMethod|MethodFamily|TypeDescriptor|TypeId' telos-core telos-semantic telos-compiler-artifact
rg -n 'UniverseKey|universe.telosc|capture|artifact' telos-core telos-compiler-artifact packages/universe
```

The exact paths and patterns should be adjusted to the frozen tree; do not present a search result as an exhaustive call graph without reading consumers.

**Gate G6:** Every foundation subsystem has identified ownership and at least one evidence-backed source seam, or an explicit `NOT FOUND/UNVERIFIED` entry with follow-up path. The P0 checkpoint's GC-rooting and initializer gaps remain visible, not accidentally marked implemented.

---

## 12. A0.07 — Verification, artifact and performance baseline

### Test strategy

1. Enumerate **actual available commands** from Cargo manifests, project scripts and existing CI/config; do not invent CLI flags.
2. Run the least costly, representative gates in a safe isolated tree and then broader gates where resources permit. Clearly distinguish `PASS`, `FAIL`, `TIMEOUT`, `NOT RUN`, `BLOCKED BY BASELINE`, `ENVIRONMENT FAILURE`.
3. Record command, revision, environment variables that affect semantics, exit code, wall time, log path, output digest, diagnostic count and sample failure IDs.
4. Distinguish source-driven Universe diagnostics from committed-artifact bootstrap behavior. A passing artifact-based gate does not establish source-compilable Universe.
5. Inspect artifact schema/version and whether source-free capture/reload tests exist; record actual results or `NOT RUN`.
6. Capture **performance before modification**, especially class lookup/VM dispatch; use `scripts/bench.sh vm` and Wren comparison lanes as available and appropriate. Record warmup, host load, sample counts and variance. Do not invent thresholds or timings.
7. Capture at least one ordinary send, reflected/exact callable, hash lookup, generic send and error/unwind baseline if the existing benchmark/test corpus has them. Mark missing benchmarks as gaps for A1/B-stage certification.

### Suggested discovery and commands (confirm in source before execution)

```bash
cargo metadata --no-deps --format-version 1
cargo check -j 2 --workspace
cargo test -j 2 --workspace
scripts/bench.sh vm
scripts/bench.sh wren
```

These are **candidate baseline commands**, not evidence they were executed for this plan. Use bounded concurrency in resource-constrained worktrees; record `RUST_TEST_THREADS` and bootstrap env if set.

### Report schema

`Gate ID | command | commit | environment | status | exit code | duration | logs | known failing cases | relevance to phase`.

For failures, identify whether they appear pre-existing at the frozen baseline. If a command cannot run, record the cause and a precise future reproduction step; do not substitute speculation for a measured baseline.

**Gate G7:** Baseline test/performance evidence is reproducible and candid about unrun/blocked gates; artifact-source and committed-artifact gates are not conflated.

---

## 13. A0.08 — Blocker classification and the A1 handoff

### Blocker classes

- `A1-FOUNDATIONAL`: changes the semantic validity of the shared architecture; prevents freezing B3/B6/B7 design.
- `B0`–`B10-PHASE`: must close before a named later stage but does not necessarily stop independent early work.
- `NONBLOCKING-API`: ergonomic or API detail that can remain explicitly open without silently changing behavior.
- `DEFERRED`: outside this upgrade, with a written boundary.
- `INVESTIGATION-ONLY`: hypothesis needing a probe/measurement, not necessarily a semantic decision.

### Mandatory A1 foundational issues

**A1-W — world coherence, ownership and publication**

- One captured world per send; immutable published behavior; live nested sends, Proceed and virtual families; frozen exact methods and snapshots.
- Logical update/transaction boundary beyond individual class finalization.
- Staged candidate visibility during initializers, native re-entry and user code; arbitrary initializer side effects cannot be presumed rollback-safe.
- Current/candidate/in-flight/old-world GC rooting and lease release across unwind, suspension and re-entry.
- Compatibility evidence for loaded static contracts and conditional certificates; reject unknown updates.
- Migration of lookup, rest lookup, reflection, proxy finality, sacred-selector optimizations and all world-sensitive caches to one authority.
- Clear semantic owner (`callables/dispatch`) and VM owner (`vm/...`) without duplicating definitions.

**A1-C — uniform conditional static-contract certification**

- Certificate for contract `C` of static `T` over **all admissible exact** `S <: T`, including future specializations.
- Coherent handling of covariance, conformance, associated types, negative positions, fallback coverage, overrides, generic bounds and access.
- Sound `PROVEN / REFUTED / UNKNOWN`; unsupported/unknown is **not proof**.
- Proof-product identity/dependencies; artifacts, incremental invalidation and loaded-world compatibility.
- Exact-runtime canonical guard recipes that run no arbitrary Telos user code and never rerun the source solver.
- Typed/Dynamic/effective reflection agreement on the same exact receiver, arguments and world.
- `Option<Never>::None` inhabited case, absent-guard fallback, terminal miss versus present-entry/no-arm `TypeError`.
- Explicit migration warning: this **narrows** currently accepted static-evidence-based programs.

### Typical later-stage blockers, not automatically A1

- Full `intrinsic type`/`Never`/class tower syntax and artifact bootstrap: B0–B2.
- Canonical descriptor factory, retained exact specializations, stable artifact IDs: B3 (A1 may lock required interface).
- Structural selectors and selector literal adoption: B4.
- Private variant/shape observation and viewer authority: B5/B8.
- Surface operator type algebra, row constraints and proof implementation: B6.
- Route inference/admission, Dynamic `G`, `From` purity/termination evidence: B7 (may require a specifically named prior semantic decision).
- Callable rest-pack reflection roundtrip and exact family/provenance representation: B8.
- Proxy generated identity/finality and interpolation/forward: B9.
- Live proto/performance: B10.

### Blocker record contract

`ID | exact conflicting statements/evidence | affected invariant(s) | class | earliest blocking phase | required decision/proof | owner | tests | acceptance`.

**Gate G8:** Every unresolved item has one class, reason and earliest blocking phase. The A1 handoff contains the two foundational architecture problem statements with explicit proof obligations; it does not claim those decisions have been implemented.

---

## 14. A0.09 — Rebuild the whole-program dependency DAG

Do **not** turn the README's chronological list directly into hard sequential dependencies. Model actual prerequisites, including cross-cutting lanes and necessary joins.

### Starting DAG (subject to A0 audit)

```text
A0 (revision-pinned reconciliation)
 │
 ├─ A1 (world + conditional certification architecture/spec ownership)
 │
 └─ B0 source-enabling syntax and mechanical renames
      └─ B1 errors
          └─ B2 Any/Object/Value/Data/SumData tower

[A1 + B2] ── hard architectural join ──> B3 exact reification + descriptors
                                       └─ B4 selectors as data
                                           └─ B5 variants + reflection authority
                                               └─ B6 surfaces + certified contracts
                                                   └─ B7 typed dispatch + worlds + route sets
                                                       └─ B8 methods/families/reflection
                                                           └─ B9 interception/proxies
                                                               └─ B10 Proto/Live
                                                                   └─ C cleanup/certification

Hash/key-witness lane: kernel substrate after B2, public conformance/collections
integration by B6/B7 as required; joins before final certification.

Ellipsis: after Data/nullary artifact portability; not silently omitted.
Reflection metadata: data snapshots after tower/reification; callable/attribute
reflection later. `From` behind route-set and effect/termination evidence gates.
```

**Review note:** This is a proposed starting dependency graph, not a ratified implementation DAG. In particular, A1 may run parallel to B0–B2, but no later artifact/dispatch architecture may be frozen against unresolved A1 interfaces.

### Required matrix

For each phase: `prerequisites | normative adoption owner | source seam | migration boundary | primary implementation products | test gates | perf/artifact gates | bridges introduced | bridges retired | blockers`.

Identify **atomic cutovers**, especially:

- tower parent/stratum changes and `===` semantics;
- canonical descriptor creation and persistent artifact encoding;
- selectors exact-vs-rest representation;
- static surface/certificate publication;
- making one `DispatchWorld` the executable authority;
- old Method/family/reflection API retirement;
- Proxy generated-type/finality cutover;
- committed Universe/artifact version migrations.

**Gate G9:** The DAG contains no unjustified cycle; every hard dependency has a semantic or compilation rationale; each introduced compatibility bridge has a concrete retirement phase or a tracked unresolved decision.

---

## 15. A0.10 — Traceability, independent QA and handoff

### 15.1 Traceability matrix

At minimum, include one row per active invariant involved in the upgrade:

```text
active BW decision / invariant
  → future proposal owner
  → current normative owner / adoption phase
  → source implementation seam
  → code migration phase
  → verification gate
  → artifact/compatibility consequences
  → retirement/rollback boundary
```

All paths are revision-pinned; absent links must be `UNKNOWN` with a next action, not blank.

### 15.2 Independent audit checklist

Have a reviewer different from the primary inventory author check:

- random spot sample of BW decisions against the original README and ratified documents;
- all supersession edges mentioning `SumData`, `Enum`, Dynamic `G`, `From`, `Never`, Hash and proxies;
- current-spec owner list against `docs/spec/README.md`;
- at least one implementation seam and caller per major subsystem;
- a reproducible attempt at one baseline gate, without claiming an unrun gate passed;
- that the old P0 checkpoint's two blockers are preserved and correctly classified;
- that no code, `docs/specs`, ratified proposal text or old historical checkpoint changed as a side effect.

### 15.3 Final checkpoint

`A0/CHECKPOINT.md` must report:

- `Status: COMPLETE` **only** if G0–G10 pass; otherwise `BLOCKED/PARTIAL` and exact open gates;
- frozen baseline commit, working-tree state, toolchain and evidence digests;
- links to every deliverable, cross-document conflict and unverified source claim;
- A1 handoff, including world and conditional certificate decision packs;
- B0/B1/B2 independent start conditions;
- exact next action, not a generic “continue implementation.”

**Gate G10:** Every substantive conclusion is traceable; unresolved uncertainty is visible; deliverables can be used without reconstructing the old P0 plan. No production changes occurred.

---

## 16. Guardrails and failure policy

### Do not conflate stages of certainty

| State | What it proves | What it does not prove |
|---|---|---|
| `RATIFIED-IN-BUILDWORK` | Future proposal decided this semantic rule | Current language adopted or compiler implements it |
| `ADOPTED-IN-DOCS-SPECS` | Current normative contract now says this | Runtime implementation passed tests |
| `SOURCE-OBSERVED` | A specific code path exists/behaves as read | No alternate path exists |
| `TEST-PASSED` | Named test passed at specified SHA/environment | Whole feature is complete |
| `CHECKPOINT-CLOSED` | Explicit stage gates discharged | Unrelated later-stage gates passed |

### Escalation conditions

A0 stops synthesis of an affected branch of the plan (but may continue independent inventory) if:

1. the frozen working tree cannot be identified;
2. different active ratified statements contradict each other and no explicit amendment decides between them;
3. an artifact/VM assumption is based on stale historical source rather than frozen source;
4. a current-spec owner cannot be nominated without changing semantic authority;
5. test output is unavailable but a milestone claims verified completion;
6. a circular phase dependency cannot be broken without a new language decision;
7. documentation-only changes would require modifying production source to remain syntactically valid.

Escalate with a **minimal, evidence-backed question** (conflicting anchors, consequences, recommended options), not a generic request to redesign the whole architecture.

### No destructive repository work

Never `git reset --hard`, `git clean -fd`, stash someone else's changes, delete branches, or regenerate tracked outputs just to obtain a clean A0 report. In a dirty tree, distinguish committed data, working-tree overlays and generated files by provenance. Do not commit or push without the implementer's normal review/authorization workflow.

---

## 17. Completion checklist — machine-auditable

- [ ] **G0** Exact SHA/branch/toolchain/worktree status recorded; source baseline frozen.
- [ ] **G1** Every Buildwork README document and current-spec owner inventoried with exact identity.
- [ ] **G2** All BW decision rows normalized; supersessions and current proposed rules explicit.
- [ ] **G3** Active invariant IDs indexed, conflicts and open questions preserved.
- [ ] **G4** Every historical P0 item relocated or consciously retained; no competing active P0 execution plans.
- [ ] **G5** Every critical future rule mapped to a proposed present `docs/specs` owner; surfaces/world split explicit.
- [ ] **G6** VM/compiler/semantic/Universe/artifact consumers audited beyond grep, with evidence links and classification.
- [ ] **G7** Actual test/artifact/performance baseline recorded, with honest `NOT RUN`/fail/blocked entries.
- [ ] **G8** All open items classified by earliest blocker; A1-W and A1-C handoffs are complete.
- [ ] **G9** Program DAG, joins, migration cutovers and bridge deletion points recorded.
- [ ] **G10** Traceability and independent QA pass; final A0 checkpoint and execution index linked.
- [ ] Documentation-only change scope verified (`git diff --name-only`, untracked inspection).
- [ ] No `docs/specs` adoption, production source mutation, artifact regeneration or code implementation claimed under A0.
- [ ] No result recorded as verified solely from a historical checkpoint or proposal.

---

## 18. Recommended issue/agent assignment

Run A0 as one documentation/evidence integration effort with parallel bounded audits, not as independent agents rewriting the whole architecture.

| Agent/workstream | Assignment | Must not do |
|---|---|---|
| A0 lead | Baseline, ledgers, final DAG, checkpoints, integration | Invent resolutions while merging |
| Proposal analyst | BW supersession graph, invariant index, conflicts | Treat ratified as current normative |
| Spec authority analyst | One-owner/adoption matrix against `docs/specs` | Edit current semantics |
| Implementation archaeologist | Compiler/VM/GC/artifact/Universe seams and call sites | Modify production code |
| Verification runner | Safe tests/benchmarks, raw evidence and environment | Claim baseline PASS on skipped commands |
| Independent reviewer | Sample provenance, consistency and closure gates | Substitute personal design preference for evidence |

Suggested commits (if the implementation agent's workflow permits):

1. `docs(buildwork): freeze A0 source and verification baseline`
2. `docs(buildwork): normalize BW decisions and reconcile P0`
3. `docs(buildwork): map spec ownership and source implementation seams`
4. `docs(buildwork): publish A0 blocker map and execution DAG`
5. `docs(buildwork): certify A0 traceability and checkpoint`

These are logical changesets, not a mandate to commit on a shared or dirty branch.

---

## 19. Immediate A0 handoff instruction

> Inspect the frozen `telos-lang/telos` revision and produce **only** the A0 evidence and planning artifacts specified above. Start with `git status` and `git rev-parse HEAD`. Read the current Buildwork README, all referenced ratified documents, the historic P0 analysis/plan/checkpoint and `docs/spec/README.md`; then construct the decision supersession graph, current-spec ownership map and audited code seam inventory. Run representative baseline gates under resource limits and preserve raw logs. Keep every unknown explicit, never rewrite language semantics in A0, and do not delete or overwrite historical P0 evidence. Publish a new execution plan with a verified dependency DAG and A1-W/A1-C blocker handoffs. Mark A0 complete only when G0–G10 pass.

---

## 20. Source anchors used to prepare this plan

These links are navigational; the executing agent must pin each to its **own frozen SHA** and capture blob IDs in `SOURCE-MANIFEST.md`.

1. [Buildwork README, decision log, proposed order and authority warning](https://github.com/telos-lang/telos/blob/main/docs/work/history/buildwork/README.md).
2. [P0 architecture closure requirements](https://github.com/telos-lang/telos/blob/main/docs/work/history/buildwork/telos-buildwork-p0-requirements-analysis.md).
3. [Historical P0 implementation plan](https://github.com/telos-lang/telos/blob/main/docs/work/history/buildwork/telos-buildwork-p0-implementation-plan.md).
4. [P0 architecture checkpoint](https://github.com/telos-lang/telos/blob/main/docs/implementation/BUILDWORK-P0/C1-architecture/CHECKPOINT.md).
5. [P0 dispatch-world implementation amendment](https://github.com/telos-lang/telos/blob/main/docs/implementation/BUILDWORK-P0/C1-architecture/dispatch-world-amendment.md).
6. [P0 conditional dispatch amendment](https://github.com/telos-lang/telos/blob/main/docs/implementation/BUILDWORK-P0/C1-architecture/conditional-dispatch-amendment.md).
7. [P0 baseline term inventory](https://github.com/telos-lang/telos/blob/main/docs/implementation/BUILDWORK-P0/C1-architecture/baseline-inventory.md).
8. [Current specification authority and semantic ownership](https://github.com/telos-lang/telos/blob/main/docs/specs/README.md).
9. [Current ratified route-set proposal](https://github.com/telos-lang/telos/blob/main/docs/work/history/buildwork/ratified/route-sets.md).
10. [Current ratified surfaces proposal](https://github.com/telos-lang/telos/blob/main/docs/work/history/buildwork/ratified/surfaces.md).
11. [Current ratified reification proposal](https://github.com/telos-lang/telos/blob/main/docs/spec/lang/reflection/runtime-typing.md).
12. [Current ratified class tower](https://github.com/telos-lang/telos/blob/main/docs/work/history/buildwork/ratified/class-tower.md).
13. [Current ratified descriptor canonicalization](https://github.com/telos-lang/telos/blob/main/docs/spec/lang/reflection/descriptor-canonicalization.md).
14. [Current ratified reflection authority](https://github.com/telos-lang/telos/blob/main/docs/spec/lang/reflection/authority.md).
15. [VM benchmark driver](https://github.com/telos-lang/telos/blob/main/scripts/bench.sh).

**Planning-source observation (not A0 execution evidence):** The default branch was queried at `c578b21e24ac1d19e81bfd741ac7f99decf219b0` on 2026-11-07; `docs/work/history/buildwork/README.md`, `docs/spec/README.md`, and the P0 checkpoint were fetched both by default branch and that commit and matched at the blob level. The executing agent must independently confirm its starting SHA and all other material inputs.
