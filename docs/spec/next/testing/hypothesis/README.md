# Hypothesis for Telos NEXT

Status: **candidate library specification for `packages/hypothesis`**, revised 2026-11-20.

This subtree specifies property-based testing on top of the common Telos
testing architecture in [`../`](../README.md).

The parent subtree owns registration, `TestId`, source identity, catalogs,
assertions, runtime events, isolation, reflection, and Archon planning.
Hypothesis owns strategies, generation, assumptions, search, shrinking,
replay/persistence, classification, and stateful/model-based testing.

## 1. Principal rule

> A property is an ordinary typed Telos callable. Its parameter types determine
> the default generation obligations; attributes register/configure it; the
> compiler validates the wiring; Hypothesis performs generation, replay,
> search, and shrinking; the common runtime and Archon execute and report it.

## 2. Existing kernel retained

The active package already establishes:

- concrete `ChoiceProvider` / `ChoiceProviderFactory<P>`;
- `DrawData<P>` with `P |= ChoiceProvider`;
- immutable defensive `Example` choice tapes;
- scripted, replay, and seeded providers;
- `Strategy<T>`;
- `PropertySpec<T,S>`;
- bounded search;
- primitive Integer/Index/Boolean shrinking;
- same-origin failure checking;
- final verification replays;
- separate existing counters for generated examples, shrink evaluations,
  accepted shrinks, discards, and verification replays.

The target design extends this kernel rather than replacing it with an erased
generator interface or value-local `shrink(value)` methods.

## 3. Documents

| Document | Focus |
|---|---|
| [developer-api.md](developer-api.md) | intended property-testing source surface |
| [model.md](model.md) | property/search semantics and phases |
| [strategies.md](strategies.md) | primitive choices and strategy composition |
| [arbitrary.md](arbitrary.md) | valid Telos `Arbitrary` API and derivation |
| [properties.md](properties.md) | `@property`, options, examples, strategy overrides |
| [generation.md](generation.md) | replayable examples and deterministic streams |
| [assumptions-and-budgets.md](assumptions-and-budgets.md) | `assume`, health and precise counters |
| [shrinking.md](shrinking.md) | spans, complexity and generalized passes |
| [replay-and-persistence.md](replay-and-persistence.md) | versioned replay and counterexample DB |
| [classification.md](classification.md) | labels, coverage, collection and targeting |
| [stateful.md](stateful.md) | generated programs/model testing |
| [integration.md](integration.md) | testing/Archon/reflection/proxy integration |
| [migration.md](../../../../implementation-spec/architecture-history/testing/hypothesis-migration.md) | staged package implementation plan |

## 4. Core invariants

| ID | Rule |
|---|---|
| HYP-TYPED-PIPELINE | provider/strategy constraints remain statically typed through generation |
| HYP-PARAMETER-SCHEMA | property parameters define default generation obligations |
| HYP-ARBITRARY-DEFAULT | `Arbitrary` supplies a default strategy without replacing `Strategy<T>` |
| HYP-REPLAY-CHOICES | reproducibility is based on recorded generation decisions |
| HYP-FULL-CONSUMPTION | compatible replay consumes the complete expected decision trace |
| HYP-DISCARD-DISTINCT | assumption rejection is neither pass nor failure |
| HYP-SPAN-STRUCTURAL | spans describe semantic structure over recorded choices |
| HYP-SHRINK-REPLAY | candidate shrinking is validated by replay |
| HYP-SHRINK-SAME-FAILURE | accepted shrinking preserves semantic failure identity |
| HYP-SHRINK-PROGRESS | accepted shrinking strictly reduces deterministic complexity |
| HYP-DETERMINISTIC-STREAM | generation does not depend on unrelated scheduling/order |
| HYP-REPLAY-VERSIONED | replay/persistence data carries compatibility versions/fingerprints |
| HYP-NO-SECOND-RUNNER | properties execute through the common testing runtime |

## 5. Non-goals

Hypothesis does not own project scheduling, process isolation, reflection-based
test discovery, compiler diagnostic testing, or a separate mocking/runner
kernel.
