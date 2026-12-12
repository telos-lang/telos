# G4 W3.9 — Independent endpoint obligation and hostile admission

## Failure reproduced

W3.8 authenticates the hidden receiver through the accepted covering implementation definition. The general mandatory-publication census also used that predicate to discover precise calls. Removing both the covering substitution and the observation therefore removed the census's discovery premise. The direct relocated-snapshot replay regression reproduced acceptance of this combination. The actual forged container was already rejected by the portable CallableDefinition query fingerprint, so this is an independent validator gap, not a demonstrated successful hostile artifact load.

## Correction

`telos-semantic/src/core_surface/tuple_calls.rs::validate_canonical_tuple_endpoint_obligations` derives the obligation from a canonical Tuple instance getter's published dependent Option<At<0/-1>> return contract. It verifies the exact At declaration and key, the presence of its callable analysis, the unique ready and clean mandatory symbolic lookup observation, and exact literal/signed-literal key provenance. Legacy broad endpoint contracts do not claim this obligation. The existing replay separately authenticates covering binder mapping, receiver, symbolic calculus and result publication.

Canonical Universe executable admission calls the census before normal semantic replay in `telos-core/src/artifact/validate.rs`. Canonical Tuple-module relowering calls it before reconstructing relocated sites in `telos-core/src/modules/semantic_lowering.rs`. No wire schema, source signature, native catalog or runtime carrier construction changes.

The first implementation mistakenly applied the census in the generic local observation replay. Generated package snapshots retain canonical signature tables but not upstream executable body analyses. Seven package integration tests caught that ownership mistake. Corrected the call sites to require the census only at canonical Universe executable ownership boundaries; ordinary package replay retains its original local-body/prefix contract.

## Qualification

Two new tests in `telos-core/tests/core/language/data_e2e.rs`:

- `stable_tuple_g4_endpoint_artifact_rejects_forgery`: original reassembled container admits under source denial; rejects missing executable descriptor, RequiredSymbolic downgrade, complete observation erasure, missing covering substitution, incorrect implementation target head, combined covering/observation/descriptor removal, and swapping actual first/last method installations while preserving their prototype labels and send sites. The three definition mutations reject at the earlier portable query fingerprint; do not count these as direct semantic replay proof.
- `stable_tuple_g4_endpoint_semantic_replay_rejects_erasure`: starts from the admitted snapshot and exercises the canonical obligation census plus semantic replay directly, independently of transport fingerprints. Rejects missing covering substitution, erased observation, their combination (previously accepted), same-kind declaration binder substituted in the covering implementation signature, and missing endpoint body analysis. No forged receipt or production validator bypass.

Final source-denied combined suite: 15/15, 48.98 s, `RUST_MIN_STACK=33554432`, `TELOS_TEST_G4_ARTIFACT` and `TELOS_TEST_FULL_TELOSC_PATH` set to the repository artifact, `TELOS_DENY_SOURCE_BOOTSTRAP=1`. Initial incorrect-scope run 8/15; corrected run passed all seven affected package cases. Both new hostile tests passed. `git diff --check` passed. Isolated cold build before final call-site scoping was byte-identical to W3.8 artifact (SHA-256 `6f0b3d3e158890033b9aa03e1bf43edbe96bd6cbbdabc5b7e5e499ef342c71b1`); final producer refresh result is recorded below.

Logs: `/tmp/telos-endpoint-{hostile7,replay7,replay8,strict-suite8,strict-suite9,build8,publish9}`.

## Next implementation boundary

Endpoint slice is now independently defended in debug. G4 remains partial: the public Symbol get, typed raising Int/Symbol subscript and Range envelope/result ABI remain unimplemented. The public labelAt wrapper already rejects negative coordinates; its private rawLabelAt primitive still uses the end-relative normalizer. Direct native migration must preserve canonical IndexError and remove the obsolete private wrapper only after checking all consumers. Prioritize typed Symbol get as the next substantial shared checked-result vertical slice, including labeled-only bounds and Option<Never> misses. General expression producers, external const keys and large direct integer literal operands also remain open. G5 terminal conditional projection is qualified; general joins, captured producers, module initializers and getter dependency invalidation remain open. No release qualification performed.

## Final publication

The final scoped validator build and supported repository Universe ensure completed successfully, semantic producer generation `e9df679ff4d8ae23db03b71c14df83e09221f18d83df6a93090fe28c4c8107cd`. The refreshed repository artifact is byte-identical to the isolated build and the previous W3.8 artifact. Only the producer generation changed; no schema or payload migration was necessary. No release build or commit was performed.
