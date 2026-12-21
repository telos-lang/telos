# Verification matrix

| Dimension | Persistent Map | Mutable Map | Set peers | Storage substrate |
| --- | ---: | ---: | ---: | ---: |
| empty/singleton | ✓ | ✓ | ✓ | ✓ |
| insert new | ✓ | ✓ | ✓ | ✓ |
| replace Equal | ✓ | ✓ | n/a | n/a |
| representative preservation | ✓ | ✓ | ✓ | n/a |
| root split | ✓ | ✓ | ✓ | n/a |
| deep split | ✓ | ✓ | ✓ | n/a |
| leaf delete | ✓ | ✓ | ✓ | ✓ |
| borrow left/right | ✓ | ✓ | ✓ | n/a |
| merge | ✓ | ✓ | ✓ | n/a |
| root collapse | ✓ | ✓ | ✓ | n/a |
| lookup hit/miss | ✓ | ✓ | ✓ | n/a |
| lower/upper bound | ✓ | ✓ | ✓ | n/a |
| sorted iteration | ✓ | ✓ | ✓ | iteration only |
| range iteration | ✓ | ✓ | ✓ | n/a |
| old versions unchanged | ✓ | n/a | ✓ | frozen only |
| fail-fast mutation | n/a | ✓ | mutable set | builder if exposed |
| exhausted iterator | n/a | ✓ | ✓ | if applicable |
| freeze/thaw alias safety | ✓ | ✓ | ✓ | ✓ |
| GC through payload | ✓ | ✓ | ✓ | ✓ |
| resource limit | ✓ | ✓ | ✓ | ✓ |
| DispatchWorld publication | ✓ | ✓ | ✓ | n/a |
| artifact round trip | ✓ | ✓ | ✓ | if serialized |
| static evaluation | if supported | n/a | if supported | if supported |
| optimizer off/on equivalence | ✓ | ✓ | ✓ | ✓ |
| property operation sequences | ✓ | ✓ | ✓ | focused |
| exhaustive small state | ✓ | ✓ | ✓ | ✓ |

## Test ownership

Preferred locations once implementation begins:

- Universe collection behavior: package/Universe test location established by current testing conventions.
- Runtime storage mechanics: `telos-core` Rust unit/integration tests.
- Semantic evidence: `telos-semantic` tests.
- Compiler lowering/optimization: compiler tests with optimization toggle where available.
- End-to-end package behavior: Telos `@test` packages.
- Property testing: Hypothesis package integration.
- Performance: central `docs/perf` / benchmark harness.

Do not place permanent correctness tests under `docs/workflow/plans`; probes here are research artifacts only.
