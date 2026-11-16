# Semantic kernel and checker requirements (`telos-semantic`)

The checker is the only producer of dispatch evidence. The VM consumes the
evidence it lowers; it never re-derives it from runtime classes
(ARCH-LOWER-NO-RUNTIME-REINFER).

## Intrinsic identities

- **IMPL-TD-SEM-IDENTITY.** `core_surface/identity.rs` registers declaration
  identities for: `Behavioral`, `Protocol`, `CallShape`, `OneEntry`, `Responds`,
  `Understands`, `UnderstandsPattern`, `Accepts`, `Applies`, `CallSite`,
  `CallKey`, `Call`, `ArmOf`, `Intercepted`, `MappedArmOf`, `MapPack`,
  `Invocation`, `Proceed`, `Intercept`, `Transformation`, `LowerArguments`,
  `TransformSend`, `Proxy`, `Capability`, `Message`. Remove `rekey`; rename
  `interceptor`/`transformer` to the trait names above. Identities are
  `DeclarationId`s, never selector or type-name text.
  *Owners:* ARCH-SELECTOR-CANONICAL-KEY, ARCH-GEN-HANDLER-REQUIREMENT.
  *Done when:* `rg -n 'rekey|Rekey' telos-semantic telos-core` is empty.

## Call-site evidence

- **IMPL-TD-SEM-SITE-RECORD.** Every send lowered by the checker carries one
  call-site record: exact selector, caller contract `(G, A, R)` as a
  `CallKey<S, Sel, G, A>`, proof kind (`proven` or a named checked-boundary
  kind), and the fixed `G` state. The record is immutable after lowering.
  *Owners:* ARCH-SITE-CALLER-CONTRACT, ARCH-SITE-EXACT-SELECTOR,
  ARCH-SITE-PROOF-KIND, ARCH-LOWER-PHASE-ORDER, SUITE-G-PRESERVED.
- **IMPL-TD-SEM-CALL.** `CallKey<S,Sel,G,A> |= Call<S>` holds exactly when
  `S |= Applies<Sel, G, A>`; its `Result` is the applied route result. Generic
  code may assume only the projections given by `CallSite`.
- **IMPL-TD-SEM-ARM-EVIDENCE.** The checker forms declared-arm keys
  (`ArmOf<S>`) for each instantiated declared arm with that arm's declared pack
  and declared result. `Intercepted<S>` is never provable by user code: it is
  introduced only by the generated handler entry (04, IMPL-TD-GEN-DELIVER).
  `MappedArmOf<S,FA,FR>` with `Source` is introduced only by transforming
  delivery. Structural row equality never manufactures any of these
  (DSP-ARM-LAYERS).
  *Done when:* negative tests: user code cannot satisfy `Arm |= Intercepted<S>`
  or construct `Invocation`/`Transformation`.
- **IMPL-TD-SEM-TYPED-SEND.** `x.send(#sel(...), with: pack)` resolves `C` as the
  call key formed from the selector literal and the argument pack, then checks
  it like the equivalent direct send. Lowering emits the same proven send
  instruction as direct syntax (ROOT-SEALED-SEMANTICS).
- **IMPL-TD-SEM-MESSAGE-CTOR.** `Message(for:with:)` with static types lowers
  to a checked construction; when the checker proves arity/labels/slot types it
  may elide the runtime check but must still produce the same `Message`
  including `typeArguments`.

- **IMPL-TD-SEM-SELECTOR-POSITION.** A static selector parameter or
  projection (`Sel`, `Site::Sel`, `Arm::Sel`) resolves to its singleton
  selector type in a type position and is reified as the selector value in a
  value position. Accessors such as `selector` type as `Sel`/`Site::Sel`,
  never as the widened `Selector`.
  *Owners:* SEL-STATIC-POSITION.
  *Where:* `checker/expression.rs` name resolution for type parameters in
  value position; annotation resolution in `types/annotation.rs`.
  *Done when:* `let s: Site::Sel = site.selector` checks, and passing it where
  a different singleton selector is required is a compile error.
- **IMPL-TD-SEM-SITE-R.** The site record's `R` is set at lowering for every
  send: the computed `ResultFor` on a proven site, the contextual expected
  type on a checked site, `Dynamic` when the checked site has none. A record
  without `R` is a lowering bug, not a request for runtime derivation.
  *Owners:* MSG-CALLER-R-DEFAULT, MSG-CALLER-TYPED, ARCH-SITE-CALLER-CONTRACT.
  *Where:* the site-record builder of IMPL-TD-SEM-SITE-RECORD.
  *Done when:* a lowering assertion rejects an `R`-less record; a statement
  -position `Dynamic` send through dNU builds `Message<_, _, Dynamic>`.

## Surfaces and maps

- **IMPL-TD-SEM-SURFACE-OPS.** `Pick`, `Omit`, `Merge`, `Override`, `Optional`,
  `AllOptional`, `Closed`, `MapResults`, `MapArguments` are canonical type
  formation operations (one normalizer, applied before interning). The
  reserved root base is never stored per row and never mapped
  (PROT-ROOT-IMPLICIT, SURF-MAP-ROOT-STABLE).
  *Owners:* surfaces.md, ARCH-FORMATION-BEFORE-INTERN, ARCH-NO-RAW-COMPOSITE.
- **IMPL-TD-SEM-MAP-WF.** `TransformedSurface<S, FA, FR>` is admitted only when
  the mapped surface is a well-formed protocol under the route-set rules
  (mapped packs distinct, every required meet arm present). Ground code
  proves it by computation; generic code must carry the requirement in a
  `where` clause. Ill-formed maps are compile errors at the `transforming`
  call, never at stub activation. Symbolic constructions require the
  `TransformedSurface<S,FA,FR> |= Protocol` premise unless the trivial case
  (identity `FA`, covariant `FR`) applies; the checker discharges the premise
  at each ground instantiation.
  Conditional source arms map to conditional exposed arms with the same
  guard.
  *Owners:* XFORM-ADMISSION-GROUND, XFORM-ADMISSION-PREMISE,
  XFORM-ADMISSION-TRIVIAL, XFORM-FORMATION, XFORM-COND-PRESERVED, route-sets.md,
  ARCH-VERIFY-XFORM-ADMISSION.
- **IMPL-TD-SEM-MAP-RECIPE.** `Type -> Type` arguments are represented as
  canonical intensional recipes (alias declaration identity plus fixed
  arguments, or a canonical lambda form) per `type-map-recipes.md`. Two maps
  are the same map iff their recipes are identical; no extensional comparison.
  Generic code over a map whose recipe is not closed at reification time is
  rejected.
  *Owners:* DSP-TYPE-MAP-INTENSIONAL, TMAP-*.
- **IMPL-TD-SEM-MAPPACK.** `MapPack<P, F>` normalizes slotwise over positional,
  labeled and rest slots, preserving labels and order. Identity recipes
  normalize away for symbolic `P`, `T` and `S` (TMAP-IDENTITY); a non-identity
  map over a symbolic pack stays a normal form (TMAP-MAPPACK-SYMBOLIC).

- **IMPL-TD-SEM-MAP-VARIANCE.** A recipe's variance in its map parameter is
  computed by the declaration-variance checker over the normalized recipe
  expression. A recipe that is a type parameter (or reaches one in an
  unconstrained position) has no known variance and is never treated as
  covariant; such `FR` cannot use XFORM-ADMISSION-TRIVIAL.
  *Owners:* TMAP-VARIANCE, XFORM-ADMISSION-TRIVIAL.
  *Where:* `types/variance.rs` (reuse; no recipe-local variance logic).
  *Done when:* `transforming<S, Identity, FR>` with type-parameter `FR` and no
  admission premise is rejected; with `FR = Future` it is accepted.
- **IMPL-TD-SEM-XFORM-ADMISSION.** The `TransformedSurface<S,FA,FR> |=
  Protocol` premise of the native `Proxy.transforming` signature is an
  ordinary `where` obligation, discharged by exactly one of: (1) computation
  when `S`, `FA`, `FR` are concrete; (2) an in-scope premise when generic;
  (3) XFORM-ADMISSION-TRIVIAL (identity `FA`, concrete covariant `FR`, per
  IMPL-TD-SEM-MAP-VARIANCE). No other path discharges it. Artifact admission
  re-runs path (1) for every concrete instantiation it materializes; a
  failure is a load failure of the artifact, never a deferred stub error.
  *Owners:* XFORM-ADMISSION-GROUND, XFORM-ADMISSION-PREMISE,
  XFORM-ADMISSION-TRIVIAL, ARCH-VERIFY-XFORM-ADMISSION,
  ARCH-ART-ROUTE-ADMISSION-AUTHORITY.
  *Done when:* one positive and one negative test per discharge path, plus an
  artifact whose concrete instantiation fails admission and is rejected at
  load.

## Mediation inference

- **IMPL-TD-SEM-PROXY-INFER.** Implement the two inference orders exactly:
  - ordinary `Proxy(...)`: explicit `S`, then the contextual result type, then
    the target's viewer-relative surface at the creating call site. Handler
    conformances only validate the chosen `S`; they never infer it.
  - `Proxy.transforming`: `S` is explicit or the target's viewer-relative
    surface; the expected transformed result never reverse-infers `S`.
    `FA`/`FR` are explicit, else the one visible applicable
    `TransformSend<S,FA,FR>` conformance; several applicable pairs are an
    error that the expected result does not disambiguate. No inverse row
    unification.
  A `Dynamic` target is rejected whether or not `S` is explicit; creation
  never emits a runtime target check (PROXY-TARGET-NOT-DYNAMIC).
  *Owners:* DSP-INFERENCE-DETERMINISTIC, PROXY-S-INFERENCE-ORDER,
  PROXY-S-NOT-FROM-HANDLER, PROXY-S-INFERENCE-VIEWER, PROXY-TARGET-PROOF,
  PROXY-TARGET-NOT-DYNAMIC,
  XFORM-S-INFERENCE-ORDER, XFORM-MAP-INFERENCE, XFORM-MAP-AMBIGUOUS,
  XFORM-NO-INVERSE-INFERENCE, XFORM-CONSTRUCTION-TYPED.
  *Done when:* negatives exist for: handler-only conformance not choosing `S`,
  expected result not choosing transforming `S`, ambiguous map pairs with an
  expected result present, and a `Dynamic` target with and without explicit
  `S` for `Proxy(...)`, `Proxy.transforming` and `Capability.attenuate`.
- **IMPL-TD-SEM-PROXY-EVIDENCE.** A checked `Proxy(...)`, `Proxy.transforming`
  or `Capability.attenuate` call lowers to a generation instruction that
  carries the generated-type recipe inputs as canonical semantic values:
  mode, `S`, `FA`, `FR`, handler requirement identity. It never carries the
  target's class.

- **IMPL-TD-SEM-PROXY-NO-DYNAMIC.** Ordinary, transforming and attenuating
  creation reject a target whose static type is `Dynamic`, with or without
  explicit `S`. The checker emits no runtime target check and no checked
  boundary for creation.
  *Owners:* PROXY-TARGET-NOT-DYNAMIC.
  *Done when:* three negative tests (one per constructor, explicit `S`) and a
  lowering assertion that creation has no checked-boundary kind.
- **IMPL-TD-SEM-PROXY-NOT-CONST.** The const evaluator treats a send whose
  receiver is a generated stub, or whose receiver is known only through a
  structural `S`, as not const-eligible; const evaluation needs a nominal
  receiver.
  *Owners:* PROXY-NOT-CONST, ARCH-SURFACE-NO-FINAL-CONST-IDENTITY.
  *Where:* the const-eligibility check (locate with
  `rg -n -i 'const' telos-semantic/src/checker`; `prover/vc.rs` is the only
  current hit for const evaluation).
  *Done when:* a `const` initializer sending through a proxy of a const-capable
  class is a compile error.

## Root set and route admission

- **IMPL-TD-SEM-ROOT-VALIDATE.** Reject any declaration that adds an arm to,
  overrides or specializes `class`, `send(_, with)` or `methodFor(_)`. For
  `toString`, `==(_)`, `!=(_)`, `matches(_)`, `doesNotUnderstand(_)`, reject any
  arm that changes the universal call domain or the caller-visible result.
  Reservedness keys on exact selector identity.
  *Owners:* ROOT-SEALED, ROOT-CONTRACT-STABLE, ROOT-RESERVED-SET.
- **IMPL-TD-SEM-NO-OVERLOAD.** No `overload` keyword or marker exists in the
  lexer, parser, checker, artifacts or diagnostics. Coexisting arms are governed
  only by route-set admission.
- **IMPL-TD-SEM-ADMISSION-ONE.** Route admission (`checker/route_formation.rs`)
  and runtime selection share `route_kernel.rs`; no checker-local applicability
  or ordering logic.
  *Owners:* ARCH-STATIC-RUNTIME-AGREE, ARCH-ONE-BEHAVIOR-MODEL.

## `understands`

- **IMPL-TD-SEM-UNDERSTANDS.** `x understands sel` narrows `x` with
  `Understands<sel>` evidence using the viewer-relative `Resolve`; a selector
  pattern RHS narrows with `UnderstandsPattern<P>::Surface`. It lowers to a
  world-guarded runtime query against the captured world, never a routed send.
  Narrowing applies only where the static surface lets presence imply a route.
  *Owners:* SURF-UNDERSTANDS-INTRINSIC, ARCH-VERIFY-UNDERSTANDS-WORLD,
  ARCH-VERIFY-UNDERSTANDS-SEALED.

## Checked boundaries

- **IMPL-TD-SEM-BOUNDARY-CATALOGUE.** Each checked boundary kind in
  `checked-boundaries.md` is one enum variant in the lowered site record. The
  checker emits a boundary only at a catalogued construct; any other place
  where typed evidence is missing is a compile error.
  *Owners:* SUITE-BOUNDARIES-CLOSED, ARCH-CHECKED-CATALOGUE-CLOSED.

## Forwarding

- **IMPL-TD-SEM-FORWARD.** Parse and check `forward T to member` inside a class.
  It expands at compile time into ordinary class methods for `T::Surface`'s
  required non-reserved entries that the class does not itself declare, each a
  proven send to the member. No proxy, handler or creator authority is
  involved.
  A member whose static type is `Dynamic` is rejected; a forwarded selector
  that the class inherits is a conflict unless the class declares it.
  *Owners:* forwarding.md, FORWARD-MEMBER-STATIC, FORWARD-INHERITED-CONFLICT,
  ARCH-GEN-FORWARD-CLASS-BEHAVIOR, ARCH-GEN-FORWARD-PROVEN,
  ARCH-GEN-FORWARD-NO-PROXY-AUTH.
  *Done when:* negative tests for a `Dynamic` member and for an inherited
  selector without a local declaration.
