# Design Rationale & Architectural Vision (`reactive`)

- **Status:** Active design documentation (staged in `docs/workflow/plans/packages/reactive/design/`)
- **Purpose:** Explains the *why* behind the normative rules in [../spec/](../spec/README.md): the developer experience `reactive` is built to cultivate, the engineering habits its type system and runtime deliberately enforce, and the design alternatives that were weighed and rejected.

---

## Documents

| Document | Focus |
|---|---|
| [vision-and-ergonomics.md](vision-and-ergonomics.md) | Vision for idiomatic reactive programming in Telos, how the API enforces sound architectural habits (unidirectional dataflow, pure derivations, explicit ownership, capability confinement), and how `reactive` complements `packages/state`. |
| [propagation-and-ownership.md](propagation-and-ownership.md) | Algorithmic & systems rationale for 3-color push-pull propagation, generational `SlotMap` arenas, explicit `ReactiveScope` LIFO ownership, `peek()` freshness, abnormal `batch` unwind, and cooperative fiber boundaries. |
| [proxy-and-capability-design.md](proxy-and-capability-design.md) | Deep rationale for 5-way `SelectorKind` interception, `PROXY-TARGET-PROOF`-compliant `reactive` vs. `forward`-backed `observable`, shallow-by-default proxying, `Capability.attenuate` read-only confinement, and `ProxyOptions`. |
| [architecture-decisions.md](architecture-decisions.md) | Compendium of architectural decision records (ADRs) across transforming proxies, ATTR001 attributes, equality policies, and future extensions. |
