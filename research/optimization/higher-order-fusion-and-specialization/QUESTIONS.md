# Research questions

1. What is the actual Telos closure creation, capture/upvalue, invocation and lifetime path?
2. Which exact target proofs and executable entries already exist, and which can be reused for higher-order values?
3. How do upstream compilers distinguish known targets from available capture values and eliminate allocation without changing sharing?
4. How do specialization algorithms handle recursion, partial application, escaping functions, code growth and separate compilation?
5. What are the normative eager/lazy collection and iterator contracts? Which effects, exceptions, divergence, mutation, identity and cleanup constrain fusion?
6. Which collection operations are canonical and overridable? How can resolved identity and verified contracts authorize fusion?
7. Can stream state and fold accumulators consume IASR leaves without per-element materialization?
8. Which costs remain in compiled Telos versus equivalent handwritten loops and upstream implementations?

## R001 follow-up

- How can a Telos context-independent direct block entry preserve canonical activation without Closure/Block allocation? Which context components can be omitted by proof?
- How do capture cells, nonlocal return and fiber roots affect explicit capture parameters?
- How much of T0070/T0022 has actually landed, and can T0047 trusted cursor paths be reused by future fusion?
- How does Flambda export closure facts, bound recursion/duplication and emit native allocation-free direct calls? Which tests verify this?

## R005 follow-up

- Which Telos collection APIs are eager, lazy, resumable or overridable? Can internal consumer-passing reductions preserve their actual contracts?
- Can T0047 cursor paths support dynamic callbacks without repeated Option/tuple materialization and exact callbacks without closure activation overhead?
- Which existing generic compilation interfaces can specialize on callback identity/layout without unrestricted type monomorphization?
- What is the cost of a specialized source loop vs next protocol including error cleanup, roots and reentry? Which code-size and compiler budgets are needed?

## R002 / M3 follow-up

- Can Telos reuse existing semantic callable identities to form bounded finite target sets without a whole-program closed-world assumption?
- Which existing compiler product is the correct carrier for `Exact / Finite / Unknown` target facts, and how are those facts invalidated across package artifacts?
- Can singleton-target lazy `Iter` pipelines be lowered directly through T0070/T0022 authority without materializing adapter classes or callback Blocks?
- Which adapter/source states can IASR virtualize, especially `_done`, `_remaining`, source cursor state and product accumulators?
- Which lazy iterator operations are suspension/reentry-safe to fuse when callbacks yield, throw or perform non-local return?
- What structural costs remain today per element: adapter allocation, `next` activation, Option operations, callback activation, environment materialization and terminal-frame overhead?
- Do current source-free artifacts expose enough callable-body/capture summary information for cross-package HOF specialization, or is a new compact optimization summary required?

## M4 admission / identity follow-up

- What is the smallest same-package nested-block identity projection that can connect advisory SourceSiteId to the compiler-generated block template without changing dispatch CallableId?
- Should a future portable HOF block identity be stable enclosing callable + body-local ordinal, a checked-body fingerprint, or remain absent with cross-package specialization limited to declared callables?
- Which advisory confidence/status combinations may only nominate optimization versus formally authorize it? Prefer reuse of formal semantic products rather than upgrading advisory evidence.
- Can existing control-flow/advisory binding propagation preserve Callable/Union facts through if/match/local bindings once block identity exists, or are targeted join fixes needed?
- Does direct consumer-passing specialization eliminate FilterIter's internal pull loop cleanly, or does a Yield/Skip/Done internal stepper produce materially better IR/bytecode for zip/flatMap/nested adapters?
