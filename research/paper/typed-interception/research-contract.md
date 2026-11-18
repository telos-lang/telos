# Typed-interception research contract

## Research question

Given a statically typed structural surface whose selector may denote a runtime-selected overload/route arm, what invocation evidence is necessary and sufficient for typed interception that can transform results without erasing operation types?

The paper's focus is not “proxies can be typed.” The focal claim is a precise failure mode of caller-site-only result transformation and a constructive repair based on runtime-arm evidence.

## Negative claim

Let a static call site cover selected arm results `R1 ... Rn`; let the site's result be their static join/bound `R`; let a structural result mapping apply type constructor/operator `F` armwise. The transformed route family has armwise result obligations `F(Ri)`. Their exact semantic envelope is

`join_i F(Ri)`.

A handler parameterized only by the static site may be typed to return `F(R)`. For that one handler type to be valid for every runtime-selected arm, it must satisfy:

`F(R) <: join_i F(Ri)`.

This statement is about selected-arm/armwise surface preservation. A production compiler may expose a concrete caller Result wider than the exact envelope. Such broad packaging does not rescue Site-only handler typing: the handler must still satisfy the selected transformed Arm result. Conversely, broad caller packaging is not itself unsound when the handler remains Arm-indexed.

When `R = join_i Ri`, a non-join-preserving `F` supplies a counterexample. The paper must give both:

1. a minimal concrete witness accepted by the modeled transform discipline; and
2. the abstract finite-join characterization.

Do not use a witness whose transformed route set would already fail Telos route-result monotonicity. That would demonstrate an invalid mapped surface, not the interception bug.

## Positive claim

The positive mechanism carries two call keys:

- **Site** — the caller's static key, including exact selector, fixed ground generic descriptor, static argument pack, and static result bound;
- **Arm** — the actual declared runtime-selected arm for that same selector/generic instantiation.

The runtime/compiler may construct `Invocation<S,Site,Arm>` only when:

1. both keys are valid calls over the source surface;
2. selectors are identical and exact;
3. ground generic descriptors are identical;
4. the arm is the actual selected arm for the invocation;
5. `Arm::Result <: Site::Result` when Site is a proven `Call<S>`; a checked `CallSite<S>` gets no such fact and relies on the outer boundary check;
6. the invocation capability cannot be source-forged.

An interceptor returns `Arm::Result`. A transformer returns the selected exposed arm's `ExposedArm::Result = FR<ExposedArm::Source::Result>`, where `ExposedArm` is selected in the admitted exposed route set and its source arm comes from the mapping derivation (ratified 2026-11-16; no Rekey). The concrete caller Result may be a safe supertype of the armwise semantic envelope; it must never replace the Arm-indexed handler bound.

## Scope of the first positive theorem

Included:

- finite route sets;
- one receiver surface;
- uniform argument and result mapping (exposed-arm selection, source-arm projection);
- proven and checked call sites;
- ordinary same-surface interception;
- generated route stubs;
- target reselection by `Proceed`;
- fixed-world semantics;
- ground generic descriptors;
- exact selectors;
- stack composition;
- finality as a non-mediation property (final routes are intercepted; no bypass).

Extension lemmas / implementation probes:

- symbolic rest declarations with exact incoming selectors;
- generic inference before key construction;
- lazy message/argument views;
- escape promotion;
- no-erasure reflection;
- live-world escaped `Proceed`.

Excluded initially:

- `MapArguments`/argument-changing surfaces until source/target-site typing is specified;
- full relational parametricity in the presence of reified types;
- arbitrary authority/capability semantics beyond the no-forgery/opacity boundary;
- a proof of the whole Telos type system;
- exceptions/effects unless modeled explicitly.

## Transparency claim boundary

The paper may prove fixed-world no-op transparency. It must not claim unconditional equivalence to a direct send across arbitrary publication schedules. If a handler begins in world W0 and invokes `Proceed` after W1 is published, P1 intentionally allows the target send to observe W1. The correct live-world statement is type safety/refinement, not identical target selection to a direct send captured earlier.

## Novelty threats

Highest-risk prior-art questions:

1. typed around advice / StrongAspectJ and related aspect calculi;
2. Join Point Interfaces and work combining join-point polymorphism with multiple dispatch;
3. effect handlers with typed operation indices;
4. trustworthy proxies/chaperones;
5. Haskell/GADT/HKD natural transformations over operation algebras.

The novelty audit must ask whether prior work simultaneously provides: caller-static site distinct from runtime-selected overload arm; result-transforming interception indexed by the selected arm; automatically derived indices for structural/open surfaces; no erasure to a universal message type; and composition across runtime route selection.

If prior work already proves the same result, narrow or withdraw the novelty claim.

## Success criteria

The paper is research-ready only when the negative result, positive preservation theorem, compiler/runtime construction correspondence, key/finality/rest probes, mutation suite, and at least the no-op allocation claim have reproducible evidence. See [paper-requirements.md](paper-requirements.md).
