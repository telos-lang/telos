# Boundary A r2 schema inventory

Scope: frozen foundational recovery `7a108773155fd33f737ceec52e7d81f4e3866af2`, derived from observed committed HEAD plus dirty foundational files. The candidate changes no wire schema or semantic proof ABI.

| Surface | Source authority | Current source | Admission concern |
|---|---|---|---|
| Container | telos-compiler-artifact/src/header.rs | 2 | Existing container unchanged |
| Model / stable identity | telos-type-meta/src/header.rs; artifact header | 2 / 1 | Distinguish source and published artifact |
| Metadata | telos-type-meta/src/header.rs | TM29 | Range values and exact-type exclusions; hostile schema witness |
| Native catalog | telos-native-meta/src/universe.rs; generated catalog | 2 | Catalog fingerprint is independent of schema version |
| Static value graph | telos-compiler-artifact/src/semantic/static_value.rs | V6 | Range leaf; older graph schemas cannot carry it |
| Type graph | telos-compiler-artifact/src/semantic/type_store.rs | V13 | No new allocation by this workstream |
| Semantic world | telos-compiler-artifact/src/semantic/world.rs | V73 | V70 scalar candidates; V71 Range; V72 whole-constant authority; V73 checked pack obligations |
| Executable | telos-compiler-artifact/src/executable/{mod,compatibility,image}.rs | max V47 | V46 scalar candidates; V47 checked pack environments; feature-gated emission |
| Portable bytecode | same | ABI21 | V45–V47 carry ABI21; old pinned artifact contains ABI20 |
| Module / semantic / query ABI | telos-compiler-artifact/src/header.rs | 3 / 5 / 6 | Source contracts unchanged by P1–P3 |

Pinned Universe SHA-256: b5ac6ea6828ccd9a981582b7465b093cad0036598f8a8536c26cee77ad0b02da; metadata schema 28, portable ABI20. Older inspector reports current portable ABI1, inconsistent with source's explicit V45–V47 pairing; do not use the inspector's CURRENT column as schema authority. Historical Range receipt records NativeCatalogFingerprintMismatch when loading the pinned artifact. Independently, fresh bootstrap failed SemanticAnalysisFailed(Blocked(UnknownType(InferenceBlocked))). These are distinct failures. The first cannot be repaired by changing a schema number or substituting a header. The second must be investigated through semantic session publication. No schema allocations or artifact compatibility bypasses authorized here.

Relevant tests: schema_v29_static_range_roundtrip_and_hostile_controls; v73_checked_pack_obligations_round_trip_and_validate; stable_tuple_v46_scalar_arguments_survive_source_free_package; stable_tuple_v47_checked_pack_forwarding_survives_source_free_package. The last test includes stripping the checked attachment as a negative. Source-denied runtime gates are contingent on a freshly admitted Universe.
