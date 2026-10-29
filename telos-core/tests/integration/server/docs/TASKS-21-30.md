# Tasks 21–30 implementation status

| Task | Status | Primary files |
|---|---|---|
| 21. Publish `OrderPaid` | Implemented | `../application/checkout.telos`, `../application/command.telos`, `../testing/golden_executor.telos` |
| 22. Construct typed response | Implemented | `../application/checkout.telos` |
| 23. Connect middleware to handler | Implemented | `../application/pipeline.telos` |
| 24. Canonical deterministic fixtures | Implemented | `../testing/golden_fixtures.telos`, `../testing/fixtures.telos` |
| 25. Typed spies and runtime trace | Implemented | `../testing/trace.telos`, repository/event fixtures, `../application/checkout.telos`, `../application/pipeline.telos` |
| 26. Golden runner | Implemented | `../golden/run.telos`, `../golden/report.telos` |
| 27. Execute through `Fiber` | Implemented | `../golden/main.telos` |
| 28. Tuple-pack coverage | Implemented | `../golden/tuple_pack.telos`, `../negative/tuple_pack_mismatch.telos` |
| 29. Sequence-pack coverage | Implemented | `../golden/sequence_pack.telos`, `../negative/sequence_pack_mismatch.telos` |
| 30. Explicit type witnesses | Implemented | `../golden/type_witnesses.telos`, `../golden/assertions.telos`, `../negative/wrong_final_type_witness.telos` |

## Full positive path

```text
RawRequest
  -> requestContext
  -> attachRequestId (**R)
  -> decodeCheckoutRoute (**R)
  -> authenticate (**R; `...` for inspection)
  -> decodeJson<CheckoutRequest> (**R)
  -> checkoutHandler
  -> Command::LoadDraft
  -> Order<Draft>
  -> submit
  -> Order<Submitted>
  -> PaymentGateway<TestFx, Count(3)>
  -> pay
  -> Order<Paid>
  -> Command::SavePaid
  -> Order<Paid>
  -> Command::PublishPaid
  -> ()
  -> Response<Ok, CheckoutView>
  -> TestReport
  -> Fiber<TestReport>
```

## Runtime oracle

The canonical trace is typed as `List<TraceEvent>` and must equal:

```text
RequestIdentified(req-0001)
RouteDecoded(ord-123)
Authenticated(usr-001)
BodyDecoded
DraftLoaded(ord-123)
Submitted(ord-123)
PaymentAuthorized(ord-123)
Paid(ord-123)
Saved(ord-123)
Published(ord-123)
Responded
```

The repository call spy must record exactly `FindDraft(ord-123)` followed by `SavePaid(ord-123)`, and the event publisher must record exactly one `OrderPaid` value.

## Pack coverage

The package now deliberately contains all three named rest domains:

```text
*T      sequence rest
**R     structural record row
***S    heterogeneous tuple shape
```

They are represented by separate probes and separate expected-failure fixtures. No compile-time compile-time type-test branching branching is used; runtime type refinement remains expressed with `is` where needed.
