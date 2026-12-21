# Proper Pack identity retirement

**Status:** Draft normative migration and deletion-gate specification.
**Depends on:** 00-ratification-and-end-state.md, 04-unit-nullary-tuple-identity.md, 14-runtime-tuple-physical-representations.md, 17-invocation-windows-and-tuple-rest-capture.md, 19-static-tuple-backing-and-views.md, 21-complete-tuple-type-reflection-shape.md, 24-runtime-tuple-type-representation-and-recipes.md, 26-portable-tuple-semantic-type-graphs.md, 28-portable-static-tuple-values-and-residuals.md, 29-portable-tuple-runtime-recipes-and-constants.md, 30-tuple-executable-instructions-and-validation.md, 31-artifact-versioning-compatibility-and-publication.md, 32-universe-tuple-surface-migration.md, 33-variadic-and-rest-producer-cutover.md.
**Owns:** Semantic identity retirement inventory, deletion prerequisites, negative authority tests and cutover gate. 31 owns historical artifact admission; 35 owns surviving private machinery.

## Definition of retirement

The final language has one proper ordered structural product, Tuple, and Unit is its zero-arity value/type. Record is a distinct unordered product. A source alias, kinded lane term, immutable backing, builder, private call layout or existential evidence carrier must not create a second proper ordered-product identity.

Retirement is semantic, not lexical. A historical wire decoder, regression fixture, migration diagnostic or private IR name may contain Pack. Conversely, a newly named Tuple node that retains distinct historical Pack equality, classifier, type test or dispatch identity violates retirement even if its name contains no Pack.

## Production identity inventory

| Layer | Source / current identities | Required result |
| --- | --- | --- |
| Recognized owners | telos-semantic/src/core_surface/identity.rs (pack declaration IDs), declarations.rs, structural.rs | No proper Pack owner recognized by canonical source or semantic derivation |
| Proper types | telos-semantic/src/types/store.rs: PackType, TypeData::Pack, PackFromPacks, pack/open_pack | Canonical Tuple/Unit and proper Tuple composition |
| Scoped types | telos-semantic/src/types/type_lambda.rs: scoped Pack forms | Canonical scoped Tuple/OpenTuple/Unit, preserving binder authority |
| Solver | telos-semantic/src/checker/inference.rs, checker/call.rs | No separate proper Pack term/materialization; preserve lane algebra |
| Public presentation | telos-semantic/src/api_surface.rs, api_surface/signature_presenter.rs | Canonical proper Tuple syntax and owner identity |
| Semantic artifact | telos-semantic/src/artifact/export.rs; types/artifact.rs; telos-compiler-artifact/src/semantic/type_store.rs | No new proper Pack graph or checked product |
| Static store | telos-semantic/src/static_value/store.rs: StaticPackBacking/StaticPackData, proper Pack value; static_eval/machine.rs | One static Tuple/Unit identity and residual algebra |
| Heap | telos-core/src/heap/object.rs, heap/pack.rs, heap/mod.rs, heap/accessors.rs, heap/trace.rs | No Object::Pack or separate proper Pack backing owner; preserve GC and views |
| Immediate values | telos-core/src/value/repr.rs: ValueTag::EmptyPack, empty_pack predicates/constructor | Unit; retain unrelated EmptyRecord/Nil/None |
| Product construction | telos-core/src/product/mod.rs: finish_pack*, finish_pack_from_spec, ProductShape::Pack, AnonymousProductKind::Pack | Tuple shape/layout, checked capacity and visible type |
| Product observation | telos-core/src/product/view.rs: PackView and pack_view_value | Representation-neutral Tuple observation |
| Runtime typing | telos-core/src/typing/membership.rs, descriptor_project.rs, descriptor_materialize.rs, environment.rs, arm_contract.rs | One proper runtime Tuple node family, full descriptor topology |
| Dispatch/bootstrap | telos-core/src/universe/core_classes.rs, universe/invariants.rs, vm/bootstrap.rs | No canonical Pack class slot/role/anchor |
| Native operations | telos-core/src/primitive/pack.rs, primitive/mod.rs, primitive/route_reflection.rs | Remove obsolete Pack owner bindings; migrate useful kernels |
| Runtime value observation | telos-core/src/vm/exactness.rs, value/render.rs, value/mod.rs | Root/view/Unit parity; no old rendering/type/equality branch |
| Reified calls | telos-core/src/vm/message.rs, vm/interception.rs, vm/selector.rs, vm/attribute.rs, vm/dispatch.rs | Canonical Tuple values at public boundaries; private transport survives |
| Runtime and compiler recipes | telos-core/src/artifact/capture.rs, materialize.rs, canonicalize.rs; modules/semantic_lowering.rs; compiler/lib/data_decl.rs, compiler/lib/expr.rs | No proper Pack construction, layout or constant in new output |
| Wire variants | telos-compiler-artifact/src/semantic/static_value.rs, semantic/type_store.rs, semantic/aggregates.rs, executable/semantic.rs, executable/constant.rs, executable/instruction.rs, attribute.rs | Version-gated canonical output; old tags reserved or legacy-only |
| Type metadata | telos-type-meta/src | No new proper Pack node or classifier, contextual lane kinds remain |
| Universe/package source | 32 inventory and resolved callers | No legacy proper value/type imports or exports in canonical surface |

This inventory is a set of known boundaries, not a closed list of every call site. Re-run the candidate census against the cutover revision; classify each remaining path with the decision procedure in 35. Include generated native registries, compiler macros and self-hosted code in the final audit. The companion lexical inventory does not assert that every matching token is a proper Pack dependency.

## Storage transfer is not identity retention

The current finish_pack in product/mod.rs validates label uniqueness, emits EmptyPack for two empty lanes, constructs ProductShape::Pack and an AnonymousProductKind::Pack descriptor, then allocates a Pack root. Its slice path composes visible ranges into the root and allocates a Pack slice.

These are useful mechanisms, but both construction and observation are currently tied to a proper Pack owner. Transfer the backing/range/layout mechanisms to canonical Tuple under 14/15. Do not preserve the old Pack product descriptor as hidden runtime type authority. Validate widths and additions before publication; existing unchecked host casts are not target behavior.

A correct dense Tuple baseline may precede optimized shared Tuple views. Where an unmigrated consumer already relies on shared immutable backing, preserve its semantic contents and lifetime; qualify the eventual performance contract separately. No requirement to retain a second proper identity to preserve allocation behavior.

## Deletion sequence

R1 — Close canonical shape and inference prerequisites (G1, G2). Ensure proper Tuple and Unit formation, both tails, exact Symbols and checked lane extraction. No conversion through a lossy temporary proper Pack.

R2 — Establish canonical typed operation and projection authority (G3–G5). Introduce new checked products, native results, and versioned lowering where necessary. Preserve source diagnostics and effects. Verify that Unit behavior is complete, including empty safe/raising operations.

R3 — Migrate proper static values, reflection topology and runtime recipes. Transfer static backing and residuals (19/20/28), complete descriptor shape (21), native materialization and metadata projection (24/29). Audit attributes, structural surface terms and source-free products. New proper Tuple reflection must not require constructing a Pack as a visible intermediate result.

R4 — Migrate rest binding and call consumers (33), then coherent Universe/native/package vertical slices (32). The order of individual R3/R4 slices may interleave where dependencies allow. A new checked Tuple result must never receive a legacy Pack under a supposedly compatible declaration. Dense capture and dense reflection suffice for correctness; optional physical optimizations are not semantic retirement prerequisites.

R5 — Freeze canonical proper Pack emission. Route every canonical source producer to Tuple/Unit. Audit canonical type/metadata graph export, static values, native bindings, reflection and executable capture. Gate historical inputs according to 31; reject/rebuild incompatible products. At the publication boundary, no new proper Pack is reachable.

R6 — Delete the old proper owner and implementation. Remove the Universe declaration/class and proper aliases/views once consumers have migrated; remove recognized semantic owner, proper type variants, proper static value branches, heap/constant/bytecode producers, native bindings, metadata/materialization branches and value tag. Historical readers may keep isolated decoding structures where explicitly supported; they must not install the old class or publish its value/type. Remove obsolete native anchor and bootstrap role coherently. Preserve private builders, kinded terms and unrelated packing as classified in 35.

R7 — Qualify the new authority and release. Build replacement Universe and dependent closures from authoritative sources, independently validate source-denied artifacts, exercise runtime/static/semantic parity and hostile input, and qualify any claimed physical improvements. Supersede accepted language-wide Pack rules separately; do not silently rewrite historical decision records.

A stage is complete only when its actual producers and consumers agree. Do not delete old constructors simply to make Rust compilation enumerate missing references if the canonical replacement is not yet expressive enough.

## Negative authority contract

The following must be impossible in the final canonical publication path:

| Attempt | Required outcome |
| --- | --- |
| Declare/resolve a second recognized proper Pack owner | No canonical owner; deprecated source syntax only if explicitly retained before final removal |
| Construct zero-length legacy carrier | Unit on canonical construction; incompatible old artifact rejected |
| Inject Pack type or static value into a new world | Reject unless explicitly migrated under 31 before publication |
| Return Pack from new Tuple native | Native/result authority violation; never relabel the value |
| Instantiate Pack through scoped substitution or call-key projection | Canonical proper Tuple or ordinary failure; never new Pack identity |
| Project legacy reflection descriptor into canonical type | Explicitly authorized migration only, otherwise reject |
| Execute old proper Pack construction opcode under new authority | Reject incompatible schema/ABI before execution |
| Expose builder or kinded lane as second guest product | Reject invalid operation or perform checked canonical reification |
| Compare Unit with hidden empty carrier | No hidden proper empty carrier exists |

Test both positive absence of emission and hostile attempts to manufacture the retired identity. A successful grep or absence of a heap allocation counter is not evidence of absence of proper semantic Pack.

## Final retirement ledger

Each classified producer/consumer row records stable owner or variant, semantic role, source path, migration target, prerequisites, actual implementation revision, verification command/results, artifact compatibility disposition and deletion status. Suggested statuses: identified, migrated, qualified, retired, retained-private, retained-legacy-reader, blocked. Retained-private and retained-legacy-reader require explicit justification and negative authority tests where relevant. No open proper identity row is compatible with final retirement.

Audit legacy error strings and docs after semantics, not before. Historical tests should either verify rejected legacy artifacts/aliases or be migrated to the new semantics. Do not weaken assertions merely because the historical output said Pack.

## Qualification

- Compile/check canonical source using every constructor, empty shape, variadic capture and type-member operation; inspect actual canonical semantic graph and static store.
- Test native returns, reflection descriptor round trip, Message/Selector/Invocation, both rest capture paths, attributes and structural surface products.
- Inspect new artifacts for prohibited proper tags, owner references, native anchors and construction opcodes across nested and auxiliary pools.
- Validate fresh Universe/bootstrap, fresh VM installation and source-denied package closure. Test old supported and incompatible artifact versions, forged old tags under new headers, rollback and no hidden publication.
- Verify ordinary equality/hash/exactness/rendering, runtime membership and type descriptors for Unit, root/view and metadata-backed values where implemented.
- Record fixed-call allocation baseline, and independently qualify view/window/lazy optimizations as required by their owning specs. Do not claim these are achieved by Pack deletion.

G1 focused qualification and G2a literal-prefix evidence are prerequisites, not evidence of R5/R6 completion. Full workspace/release and package qualification remain open. No production deletion is performed by this specification.
