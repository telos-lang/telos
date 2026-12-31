# Runnable examples

From the [package directory](../README.md), run `"$ARCHON" run --example proxy_cart --locked --offline`. Substitute any target below.

| Target | What to check |
|---|---|
| [m1_verify](m1_verify.telos) | Original 16 core, graph and ownership checks. The larger [test suite](../tests/README.md) runs through Archon's test runner. |
| [counter_diamond](counter_diamond.telos) | The observer sees `[13, 10]`. An equal parity projection suppresses the middle update. |
| [proxy_cart](proxy_cart.telos) | Two subscript writes produce two watcher events. Changing a different key leaves the book subtotal at 30. |
| [readonly_confinement](readonly_confinement.telos) | A concrete reader capability sees the new value 4 and rejects an erased setter. |
| [transform_pricing_pipeline](transform_pricing_pipeline.telos) | A service returns a lazy computed price. The tax signal changes the final result to 112. |
| [attr_nominal_profile](attr_nominal_profile.telos) | A batched rename changes one profile to Augusta Ada Lovelace. A later direct assignment changes the name once more. Both source fields use `@reactive`. |
| [ecom_checkout_showcase](ecom_checkout_showcase.telos) | A single action changes quantity and coupon together. The receipt sees only 1500 and 4250 cents. |

The [status record](../../STATUS.md) lists the read-only view, forwarding and argument-lowering contracts that remain open.
