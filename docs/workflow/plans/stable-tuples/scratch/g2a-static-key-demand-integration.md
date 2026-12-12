# G2a remaining static-key authority — scheduling analysis

Status: implementation planning, not a completed query product.
Source audit on feat/const-data HEAD c444b3e76, December 11 2026.
Normative requirements remain specs 02, 20, 25, 27, 28 and 31.

## Source-confirmed obstacle

session.rs ~9609 constructs preliminary ModuleStaticBindings from a catalog.
Its seeds carry phase and identity but no checked initializer type/value.
Ordinary body queries start ~9930; subsequent class/function/conformance and
module body checking/convergence occur before P7 constant evaluation.
session.rs ~12827 builds source static-callable programs from already checked
ordinary callable bodies. ~12933 constructs the constant dependency graph;
~13550 installs final constant/value tables in the resolver. The following
module initializer recheck is not a recheck of all ordinary callable owners.

Thus forcing all P7 evaluation before ordinary body checking is not valid:
a key constant can depend on an authorized static call, whose executable
checked body/program is unavailable until ordinary checking. A const whose
initializer is a Symbol literal is the simple acyclic case, not a proof that
all static computations are acyclic.

The existing StaticConstantDemandDriver (static_constant_demand.rs) forces
exact checker-selected identities for type annotation Record keys, with
recursive dependency traversal and a checked result. Its force() path can
reuse current DB products. It does not currently have a general checked
ordinary callable program acquisition protocol. Its Awaiting result has
existing type-member/static-definition demand service paths in session.rs.
The ordinary ObservedCallableAnalysis (checker/body.rs ~104) retains
analysis, observations, control and budget, but does not carry the checker's
semantic_query_demands_snapshot(). DB callable publication checks exact
observations; missing StaticConstant owner at db/query.rs ~2964 becomes
SuppressedDependency. Neither eager resolver table reads nor marking a
missing constant as a runtime key solve this authority problem.

## Required implementation boundary

1. Define one query-local exact-key demand result keyed by canonical
   StaticConstantId (not source name) and owning expression site.
   Discover using checked lexical binding origin (including imports),
   distinguishing runtime shadowing, static generic parameters and local
   static definitions. Do not consume an LKG value or a stale resolver
   snapshot. Do not demand all constants by scanning syntactic names.
2. Transport unfulfilled exact-owner demand through observed body analysis
   and the DB provider/replay path without publishing incomplete checked
   construction evidence. An unready owner must not fall through to a
   Runtime classification. Track demanded identity independently of observed
   ready dependencies, so the first publication does not require a fake
   dependency fingerprint. Preserve terminal/cycle/invalid outcomes.
3. Extend session scheduling to service exact static owners at the point
   where body checks demand them. Use the existing demand driver for its
   supported acyclic leaf case, with current signature/catalog/hierarchy
   inputs and current value-store lineage. Refresh resolver constants and
   values on successful demand, then retry only the suspended owner.
   Cached bodies must revalidate previously observed value dependencies
   before reuse, including edits that change a Symbol but not its type.
4. For constants requiring checked static-callable bodies, introduce
   explicit demand edges to callable/program owners; do not treat an
   unavailable program as a static-language rejection. Use existing
   convergence/SCC machinery where compatible, with deterministic cycle
   diagnostics for constant/body/key formation cycles. This needs an
   explicit acquisition design, not a late global body replay or a
   whole-workspace P7 reorder. Module initializers, ordinary bodies,
   attribute expressions and static-body checking must use compatible
   authority. Budget/cancellation remain operational outcomes.
5. Only the successful authenticated exact value may supply a fixed
   Symbol coordinate. The durable construction product (spec 27) must
   retain owning expression, source order, checked key classifier, exact
   label and static-demand dependencies; portable validation must
   authenticate these dependencies and result shape. Runtime lowering
   must preserve key evaluation/reservation/fill ordering.

## Verification sequence

- Start with module const literal Symbol, alias and shadowed runtime
  parameter (fixtures/tuple-static-construction-keys.telos).
- Cold/warm incremental test: edit #name to #other with unchanged
  Symbol type, assert the canonical fixed label changes and actual
  dependent body invalidates; unrelated body not invalidated.
- Imported aliases and source-denied authenticated StaticConstantProduct
  must agree with source checking; reject stale/unavailable values.
- Local const, static generic dependent key, exact static call, invalid
  non-Symbol, cancellation/budget and recursive static/key-demand cycles.
- Durable checked contribution plan and source-free relocation mutation
  matrix before granting static optimization authority.

The current conservative nonliteral Symbol bound is an explicitly
incomplete implementation, not the final contract. This note does not
authorize using a cached value when available and widening otherwise.
