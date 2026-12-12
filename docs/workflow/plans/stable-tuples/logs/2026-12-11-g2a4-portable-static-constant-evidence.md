# G2a4: Portable StaticConstant dependency evidence

Branch `feat/const-data`, starting at HEAD `c444b3e76`. G2a4 is implemented and
focused-tested at the wire-profile and source-denied package boundary. Semantic
unit regressions are authored but their test target does not compile in the
current checkout. G2a5 ordinary callable demand and replay remain open. No
staging, commits, pushes, or cleanup.

## Portable dependency contract

StaticConstant keeps wire tag 45. Its query profile now classifies it as
`AggregateDependencyEvidenceOnly`, and the semantic manifest marks it as
`AggregateDependencyEvidence` with wire authority. It is admissible as a
dependency edge, not as a reusable query root.

Export maps each StaticConstant key to its stable module and binding owner.
The closure check requires a representable owner and the current reduced-leaf
fingerprint. On import, the receiver retains only the key and fingerprint for
the edge. It validates that fingerprint against the authenticated local
authority and does not synthesize a ready StaticConstant query product.
Fingerprinting uses stable owner identity so equivalent source and imported
owners agree after relocation. Canonical image loading applies the same exact
authority check. Query-key relocation and allocation-budgeted cloning now
handle the StaticConstant variant.

The existing portable wire shape was sufficient; no schema version changed.

## Verification

- `RUSTFLAGS='' cargo test -p telos-compiler-artifact --lib static_constant_profile_is_dependency_only_and_keeps_its_wire_tag -j 2`: passed, 1 test; 70 filtered out.
- `RUSTFLAGS='' cargo test -p telos-core --test core stable_tuple_static_key_demand_reuses_source_denied_constant_owner -j 2`: passed, 1 test; 1,478 filtered out. The provider source was removed before the consumer loaded the exported artifact.
- The source-denied test first exposed two missing loader paths: exact StaticConstant query-key relocation, then allocation-budgeted key cloning. Both were added before the passing run.
- `RUSTFLAGS='' cargo test -p telos-semantic --lib static_constant_dependency_uses_immutable_fingerprint_without_local_product -j 2`: did not reach test execution. The semantic lib-test target has existing compile errors: four helper calls omit `data_semantics` in `artifact/export/checked_body_roundtrip.rs` and `artifact/export/proof.rs`, and `db/query.rs` calls a helper gated behind `perf-observability`. The new semantic negative and fingerprint-parity cases therefore remain unverified.
- `git diff --check`: passed.

No workspace or release suite ran. No schema migration was needed.

## Next work

G2a5 must route an exact static module-binding demand from nonliteral Tuple
labels through body checking and the existing session convergence path. It
must preserve Runtime behavior for shadowed bindings, handle aliases, suspend
the body until the reduced leaf is authoritative, and retry only the waiting
body. Verify an edit from `#first` to `#other` against cold analysis and check
that an unrelated body remains reusable. Keep demand ordering deterministic
and preserve existing cancellation and budget behavior. Static-callable
dependency cycles remain a separate concern unless live evidence makes them a
direct blocker.
