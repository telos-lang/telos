# Structural access, checked products and executable authority

**Implements:** specs 06–09, 12, 24–25, 26–31. Receiving validation follows 30/31; qualification follows 41.
**Gate:** G5 / ST-05, artifact qualification G6/G8.
**Anchors:** telos-ast/src/{ast,parser,lexer,structural_hash}.rs;
packages/telos-parser; checker/expression.rs, checker/associated.rs,
checker/context.rs ResolvedDispatchResult; checker/analysis.rs;
semantic artifact/{export,import,roots}.rs, db/fingerprint.rs, phase_evidence.rs;
core modules/semantic_lowering.rs, compiler/lib/{expr,associated,product_opt}.rs,
bytecode.rs, vm/dispatch.rs, artifact/{instruction,validate}.rs.

## Syntax and checker

Represent nonnegative decimal ordinal after dot as a distinct AST key
(or dedicated expression), not String property and not arbitrary numeric
literal. Preserve source ranges and syntax identity; disambiguate t.0,
t.0.1, .5 floating syntax, range/operator boundaries and line breaks
under spec 06. Audit named-only consumers (call/setter/path parsing,
desugaring/interpolation, source index and structural hashing, LSP,
self-hosted parser). Reject assignment, method invocation/reference
forms not admitted for structural ordinal. Parse large coordinate
losslessly; diagnose width/proof mismatch before conversion.

Ordinal path: recognized static Tuple receiver, shared integer facts
Guaranteed + fixed slot -> structural result. No selector dispatch.
Named path: ordinary behavior resolution first. Found even if inaccessible
is not miss; ambiguity, trait terminal, dynamic, unavailable surface and
nondefinitive empty visited-owners result do not permit fallback. Only
complete definitive miss with consumed declaration/conditional surface
dependencies enables canonical Symbol projection of fixed label.
Apply per union alternative with common slot and same label for named;
do not treat broad Dynamic or unrelated type as Tuple. No DNU for
admitted structural projection; ordinary Record policy unchanged.

## Canonical and site evidence

Reuse AssociatedResolution publication or dedicated checked table:
    StructuralProductProjection { owner_form, slot, value_type }
    StructuralSiteEvidence { receiver_site, projection, source_coordinate,
                             named_miss_authority? }
    ExplicitLookupEvidence { receiver_site, receiver_form, callable_contract,
                             static_key_or_term, payload, result_type,
                             presence_or_symbolic, fixed_slot?, recipe? }
    StaticSliceEvidence { receiver_form, operation, key, result_shape,
                          proven_transform? }

Names illustrative. A canonical projection fingerprint ignores source
spelling when owner/slot/payload identical. Site evidence retains named
definitive miss dependencies and source expression identity; adding a
getter must invalidate named site even when structural slot unchanged.
Explicit lookup is callable (safe/raise/range distinction), not synthesized
dot. Store or reconstruct checked facts from authenticated products;
do not invent identical CallableId for component. Keep dynamic lookup
site typed broad if no key proof; uninhabited/symbolic cannot grant an
executable fixed slot without later proof.

## Semantic artifact publication

Extend canonical root collection, portable schema, identity relocation,
fingerprints, semantic side-table equality, phase evidence, dependency
observations, owner/source-site validation and import/export. Record
contract revision; validate imported receiver/key/operation/payload/
presence/slot by G3 calculus with available authority. Reconstruct from
canonical portable references, never store process-local TypeId or
ExpressionId as cross-process identity. Verify whole product consistency
with checked result type and call specialization; do not accept one
self-consistent side table if it contradicts operand evidence.
Symbolic imported proof is not executable until grounded; dependency
change invalidates stale proofs. Separate source-independent canonical
projection fingerprint from site-level getter-miss invalidation.
Use fail-closed import rejection or ordinary checked recomputation if
current authority cannot be established.

## Executable lowering and validation

Current GetDataProductSlot uses u16 after unchecked cast from u32.
Do not reuse it unmodified. Add dedicated lane op or operand descriptor:
    GetTupleSlot(TupleLane, u32)
and verified owner/result recipe/site association where needed.
A fixed semantic slot means visible coordinate, not dense root index.
Initial VM path checks carrier and physical coordinate defensively,
without ordinary Invoke or label search for admitted dot. For explicit
canonical operations use the checked facts to choose fixed read plus
correct safe Option construction, guaranteed variable coordinate,
checked lookup, impossible safe None after operand evaluation, or
canonical baseline native. Raising impossible generic later
specialization preserves runtime raise. Do not remove effectful operands.
Active virtual product read requires storage/lifetime proof separately.

Portable instruction handling includes opcode numbering, operand encoding
and decoding, materializer, stack effects, disassembler, validation,
optimizer and source map. Stack-effect check is not sufficient to
authorize an unchecked type read. For a source-free artifact, either
validate receiver dataflow/recipe and corresponding semantic proof at
the exact instruction/site, or emit a checked carrier/type validation
path. A guarded load with only bounds check cannot by itself prove the
promised payload classifier for a malicious receiver. Distinguish trusted
internal generation vs artifact load trust model; verify portable proof
before relying on it. No unchecked narrowing, no arbitrary legacy
opcode reinterpretation. Version schema as needed.

## Acceptance

tuple-structural-projection, tuple-union-receivers, tuple-lookup,
tuple-evaluation-order, tuple-slicing; negative immutable-ordinal,
unstable-ordinal, reordered-union-projection.
Additional parser and semantic tests for decimal boundary/float/chain,
non-Tuple/Dynamic, union common vs different slot, getter introduced/
removed in incremental edit, ambiguity/inaccessibility/conditional
terminal, selector-shaped explicit label access. Check canonical
projection fingerprint equivalence vs distinct site dependencies.
Executable assertions: no Invoke/DNU/label scan for admitted dot;
operand >65535 preserved or diagnostic, malformed slot/payload/receiver/
operation/revision rejected; source-free artifact import and generic
substitution. Observe optimizer off/on equality of checked products
and effect/error order. Reuse Rust artifact mutation harness rather
than rely on source expectation directives for executable proof.

## Exact checked-product and executable integration

### Lexer and AST change choice

Current parser parse_property_name returns String. Spec 06 explicitly
requires context-sensitive postfix dot vs leading-dot Float. Implement
a dedicated postfix ordinal token/key (or a Dot + constrained ordinal
token pair), not a parser reinterpretation of Float(.5). Lexer state
tracks expression-ending token and same logical statement; do not
inspect semantic type. After a postfix dot, consume the maximal
decimal digit run and reject invalid ordinal grammar/overflow without
turning a suffix into method syntax. Leading zero rule and digit span
must survive both parser paths. In ordinary expression-start context
.5 remains Float. Test t.0.1, t.0..2, x + .5, newline then .5,
t.00, t.0e1, t.0<T>, t.0(...), t.0 = rhs and trailing closures.
Coordinate encoding u32 is an executable limit, not a reason to
truncate source decimal text. If ordinals outside encoded domain
cannot address any valid fixed component, report semantic coordinate
diagnostic; retain exact digit span.

Prefer dedicated GetOrdinalExpr if changing GetPropertyExpr.property
would leak ordinal into hundreds of named selector consumers.
If using PropertyKey enum, force exhaustive handling in setter,
method-call/trailing closure, path extraction, structural_hash,
printer, source map and LSP. Keep synthesized interpolation getter
named. No optional-send extension.

### Semantic publication schema

AssociatedResolution in checker/associated.rs:35 includes
owner_form, lookup_owner: DeclarationId, family and kind. The existing
DataExpansionField variant lacks canonical lane information and
assumes an associated lookup owner. Union structural proof may not
have an ordinary behavioral owner. A dedicated sparse Tuple site
product is preferred if extending AssociatedResolution requires
fabricating a lookup_owner or family. If a canonical recognized
Tuple owner is valid in the existing schema, extend variant and
validate accordingly; no synthesized component CallableId.

~~~rust
// Proposed source products. Names are illustrative.
enum TupleSiteEvidence {
    Structural {
        receiver: ExpressionId,
        projection: StructuralProductProjection,
        source: StructuralCoordinate,
        named_miss: Option<DefinitiveBehavioralMiss>,
    },
    Explicit(CheckedTupleCall),
    Slice(CheckedTupleSlice),
}
struct StructuralProductProjection {
    owner_form: TypeId,
    slot: TupleSlotCoordinate,
    value_type: TypeId,
}
~~~

Use existing ExpressionAnalysis sparse product/AnalysisMap and
canonical owner/site identifiers. The site product must include
actual operand expression binding, not just receiver type and
slot. Named miss proof is an assertion about the ordinary dispatch
resolution trace and consumed surface revisions in the active
viewer/generic environment, not just a boolean or empty visit list.
ResolvedDispatchResult::Missing with unavailable owner is insufficient.
Union proof requires all inhabited applicable branches' definitive
misses; no ordinary behavior on one branch is discarded to force
a structural common slot. Preserve generic bound evidence.

Lowering consumes the site product; a fixed explicit subscript
and structural dot may share physical kernel, but retain distinct
semantic result/error/callable identity. For guaranteed variable
index, no single fixed-coordinate claim. For safe absence evaluate
receiver/key, then produce correct specialized None (04).

### Portable evidence and validation steps

1. Export portable owner-qualified site identity and stable type,
   callable/static argument references. Add type roots for receiver,
   payload, result, dependent terms and any label identity.
2. Import and relocate all roots and expression sites; validate
   canonical kinds and operation revision. Site must correspond
   to actual expression and operand relationship, not merely
   an existing unrelated expression of the same TypeId.
3. Recompute or verify shape facts under current canonical
   receiver/key authority; require exact declared slot/presence/
   payload. Validate named miss dependency against current
   consumed declaration surfaces and viewer. If incomplete reject
   or recompute ordinary checked source with authority, not trust.
4. Verify agreement with ExpressionAnalysis.knowledge,
   CallSpecialization and exact route/operation. Verify symbolic
   dependencies and ground recipe requirements.
5. Executable import validates recipe and instruction correspondence
   plus actual operand dataflow, or uses a checked load that verifies
   actual receiver/value classifier. A type-valid semantic table
   alone cannot authorize arbitrary executable stack contents.

Existing files: semantic artifact/export.rs, import.rs, roots.rs,
db/fingerprint.rs, phase_evidence.rs; core artifact/instruction.rs
currently converts GetDataProductSlot(u16) to
PortableInstructionV1::GetDataProductSlot { operand0 } and back.
Extend executable schema in actual compiler-artifact owning crate,
not only VM enum. Bump version/contract revision; test old opcode
not misdecoded. Stable fingerprint excludes local TypeIds, includes
canonical type/label/order/operation revision. Keep site dependencies
separate from canonical projection fingerprint.

### Baseline executable instruction

~~~rust
// Proposed representation; choose inline operand or verified table.
enum TupleLane { Positional, Labeled }
struct TupleSlotOperand {
    lane: TupleLane,
    index: u32,
}
// Bytecode::GetTupleSlot { slot: TupleSlotOperand, proof: ... }
~~~

If using an operand table, verify table index width and owner recipe
and reuse deduplicated immutable descriptors. Initial checked VM
instruction reads receiver, validates tuple carrier and visible
coordinate, loads via 06 kernel. Never fall back to DNU or label
search on invalid proof. Trusted semantic slot unavailable is an
internal invariant violation; malformed executable receiver is an
artifact/VM authority failure. For untrusted artifact execution
that has not proved dataflow, verify payload type too or reject.
Do not conflate invalid physical storage with IndexError/None.
For ordinary compiled code with validated operand authority, no
extra user-level lookup failure; physical checks remain defensive.
The existing GetDataProductSlot path can remain for Record/nominal
data until separately migrated. Avoid changing Record policy as
part of new opcode.

Update bytecode opcode table/name, operand encode/decode, portable
instruction conversion, stack effect, verifier, disassembler,
compiler/lib/associated and expr, optimizer, VM dispatch and
source mapping. New instruction consumes one receiver and produces
one Value; effect validation is necessary but insufficient.
Test coordinate >65535 explicitly with synthetic shape metadata
or a large actual shape under resource limits; reject invalid
u32 conversion rather than allocate enormous source.

### Incremental and adversarial qualification

Construct two equivalent accesses t.1 and t.name to same L(0).
Require equal canonical structural projection fingerprints but
distinct resolution site dependencies. Introduce/remove applicable
getter while receiver unchanged; named access invalidates and
resolves behavior, ordinal remains stable. Also mutate conditional
inherent availability and viewer/inaccessibility; do not convert
terminal ambiguity or access-denied into structural fallback.

Portable mutation cases: wrong receiver site, wrong type, wrong
key, wrong operation/arm, same payload different slot, same slot
different label, forged Guaranteed on Conditional, forged named
miss, stale declaration revision, wrong generic environment,
wrong specialized Option recipe, truncated operand, mismatched
stack producer. Use ordinary artifact mutation harness and
validate before execution; check intended rejection reason.
Current artifact-roundtrip provider/consumer covers legitimate
source and installed artifact, not forged table proofs.

### Reconciled projection scope

Retain common-coordinate dot admission, behavioral-first resolution, and rejection of differently ordered union label projections. Explicit Symbol lookup remains available with guaranteed presence but no fixed slot. Test t.0.1 as two ordinal accesses and t.0.call(...) as ordinary invocation on the projected callable, alongside leading-dot Float and numeric literal cases (06). No new optional ordinal syntax.
