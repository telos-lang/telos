# G1d — production differential oracle and scoped Tuple preservation

Status: IMPLEMENTED / focused-tested. Full G1 remains open.
Worktree feat/const-data. Preserve concurrent changes.

## 1. Production oracle

- Independent Python subtyping fixtures (12) and exact original generated
  grid (169), plus 144 mixed-lane cases. Export is deterministic; concrete
  membership expectations use the independent member() witness evaluator,
  not the production algorithm. Reference subtyping still passes 181/181.
- 41 shape descriptions, 161 concrete values, 325 relation cases and 1,278
  deduplicated membership expectations. Shared Rust fixture reader, corpus
  under telos-semantic/tests so the tests are not dependent on plan retention.
- Production bounded semantic relation: 325/325 definitive cases PASS.
- Production runtime subtype: 325 x 4 base/overlay directions PASS.
- Production runtime value membership: 1,278 x 2 representations PASS.
- Total 4,181 actual decisions. A nondefinitive outcome is not a refutation.
  This is finite disjoint-atom differential evidence, not an unbounded proof.
  Exact Symbol encoding, unconstrained vs typed Any identity, and forged
  or unresolved targets require separate coverage (prior focused tests).

## 2. Scoped Tuple preservation

- Source lowering previously resolved and discarded typed remainder
  constraints. Added distinct ScopedTypeData::OpenTuple with shared lane
  storage but distinct semantic tag/identity, source kind checking, duplicate
  fixed labels/tails, canonical scoped Unit and literal Never normalization.
- Full beta reduction uses fallible proper Tuple formation; free capture and
  partial substitution preserve independent tails and normalize bottom.
- Metadata export now emits the existing ScopedTypeNode::OpenTuple form.
  Compiler root/parameter/row visitors, display, identity and export
  reachability traverse both tails. Open inference remains explicit
  unsupported rather than falsely closed; G2b solver representation pending.
- Binary graph adds append-only tag 28, type graph V12 and semantic world V56.
  Older versions carrying the new tag are rejected, existing versions
  remain readable subject to canonical topology. Shared budgeted scoped
  topology checks in decoded/direct graph import paths reject duplicate
  labels, late positionals, closed OpenTuple, empty closed Tuple and free
  literal Never tails. Runtime metadata validator enforces corresponding
  scoped canonical rules.
- Initial semantic focused suite 10/10 PASS (includes full and partial
  beta, graph encode/decode/relocation, V11 rejection, forged ordering
  rejection, scoped runtime metadata validation).
- First compile needed the new TupleFormation beta error mapped at the
  application boundary. Fixed; no unchecked panic on beta formation.
- Direct/scoped bottom annotation regression passes before/after binding.
- Shared semantic-world validation now also checks scoped Tuple topology
  using the caller allocation budget. V3 encode/decode explicitly reject
  the V56-only node; V56 current-world round-trip, V55 version rejection,
  V3 encoder rejection and noncanonical closed-open rejection pass.

## 3. Verification

Completed focused and adjacent tests (126 distinct Rust tests; earlier
10-test focused run overlaps the annotation suite in one scoped annotation
case, so only nine additional distinct tests):
- semantic integration stable_tuple filter: 10/10 initial.
- semantic integration foundations::type_annotations: 80/80, including
  both scoped and direct bottom regression tests.
- telos-core library stable_tuple: 4/4, including the rerun of all 3,856
  runtime differential decisions.
- telos-type-meta schema_compat: 30/30.
- telos-compiler-artifact library semantic::type_store::tests: 2/2.
- telos-compiler-artifact round_trip_test stable_tuple_semantic_world_v56:
  1/1, after the additional enclosing-world boundary changes.
- Python deterministic corpus check and independent 181-case oracle PASS.
- git diff --check PASS.

The broader run used the existing target after an unrelated workspace
check released the Cargo lock. No external check was interrupted. Earlier
unrelated semantic library-test blockers and structural Universe identity
failure were not repaired or rerun here. Tests used the source annotation
AST entry, not a full textual-source parser/execution qualification.

## 4. Remaining gate seams

- Contextual kind validation of scoped wire binders, all raw interning and
  overlay publication paths, and deep static-application normalization audit.
- Source-free end-to-end semantic-world execution and corruption probes;
  wire round-trip alone is not execution proof.
- Open Tuple inference representation (G2b), exact Symbol key authority,
  and projection evidence (later gates) remain incomplete.
- No public Tuple API, executable open-slot authority, legacy Pack removal,
  full workspace qualification, or GC stress certification in this slice.

Compatibility choice: bump binary type graph and semantic-world schemas
because scoped open Tuple has a new append-only wire discriminant. Preserve
the existing metadata schema because its scoped OpenTuple node already
exists. Reject legacy encodings carrying the new form; do not silently
flatten or coerce it. No staging or commits.
