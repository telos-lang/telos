# Tasks 1–10 implementation status

| Task | Status | Primary files |
|---|---|---|
| 1. Package shell / executable boundary | Implemented | `../README.md`, `../golden/main.telos` |
| 2. Primitive domain model | Implemented | `../domain/identity.telos`, `money.telos`, `user.telos`, `payment.telos`, `event.telos`, `order.telos` |
| 3. Static order states | Implemented | `../domain/order.telos` |
| 4. Executable transitions | Implemented | `../domain/order.telos`, `../golden/smoke.telos` |
| 5. HTTP static domains | Implemented | `../http/http.telos` |
| 6. Parameterized retry static values | Implemented | `../domain/payment.telos`, `../golden/smoke.telos` |
| 7. Higher-kinded effect contract | Implemented | `../effect/effect.telos` |
| 8. `TestFx<T>` | Implemented | `../effect/test_fx.telos` |
| 9. Associated-type interfaces | Implemented | `application/*.telos` |
| 10. Deterministic fixtures | Implemented | `testing/*.telos`, `../golden/smoke.telos` |

## Added by the tasks 11–20 checkpoint

The package now also includes row-polymorphic middleware (`**R` / `...`), the result-indexed command algebra and interpreter, and checkout application composition through persistence of `Order<Paid>`.

Tasks 21–30 now add event publication, Fiber execution, tuple/sequence pack probes, the complete runner, and final type witnesses. Reflection and build/persistence certification remain in Tasks 31–38.

No compile-time type-test branching is present.
