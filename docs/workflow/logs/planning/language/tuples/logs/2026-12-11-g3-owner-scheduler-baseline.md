# G3 Tranche A — R1 baseline and scheduler characterization

**Checkout:** `feat/const-data` @ `c444b3e76` (222 dirty entries preserved).

## Baseline suites (all passing before production edits)

- `python3 docs/workflow/plans/language/tuples/scripts/verify_tuple_shape_calculus.py --json`: 13,659 passed.
- `python3 docs/workflow/plans/language/tuples/scripts/export_g3_production_cases.py --check`: passed.
- `cargo test -p telos-semantic --lib stable_tuple_calculus -j 2`: 5 passed.
- `cargo test -p telos-semantic --lib coverage -j 2`: 14 passed.
- `cargo test -p telos-semantic --test semantic stable_tuple_g3 -j 2`: 8 passed.
- `cargo test -p telos-semantic --test semantic type_member -j 2`: 86 passed.
- `cargo test -p telos-semantic --test semantic semantic::incremental::adts -j 2`: 16 passed, 2 ignored (existing gated tests).
- `cargo test -p telos-semantic --test semantic generated_ -j 2`: 9 passed.

## R1 characterization (`r1_characterize_early_frontier_gaps`)

Executed against `telos-semantic/tests/semantic/incremental/algebraic_owner_scheduling.rs`:

1. **Top-level alias** (`type Selected = (Int, *: Payload)::At<1>`): published permanently symbolic `"(Int, *: Payload)::[]<exact(1)>"`, `StaticDefinition(Selected)` recorded `edges=[]`.
2. **Direct data-to-data** (`data Outer(_ s: (Int, *: Payload)::At<1>)`): normalized to `"Payload"` only because `Payload` entered `early_data_shape_is_independent` and `Outer` ran in the late data phase; `DataDeclaration(Outer)` recorded `edges=[]`.
3. **Chained data-to-data** (`Outer -> Middle -> Payload`, `Outer` declared before `Middle`): `Middle` is excluded from the early frontier, so `Outer.s` published permanently symbolic `"(Int, *: Middle)::[]<exact(1)>"`.
4. **Generic header constraint** (`class C<T: Type> where T == (Int, *: Payload)::At<1>`): published symbolic `"(Int, *: Payload)::[]<exact(1)> == T"`, `edges=[]`.
5. **Type-member & generic-alias cases**: syntax/domain adjustments noted for R4 (`const data` for static-domain parameter on type member; `: Type` on generic alias parameter `Sel<T: Type>`).
