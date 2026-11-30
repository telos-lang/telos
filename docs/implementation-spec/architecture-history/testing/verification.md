# Testing architecture verification

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative certification requirements for the Telos NEXT testing architecture**, revised 2026-11-21.

Architecture work is incomplete until cross-layer tests establish the following.

## 1. Manifest/topology certification

1. absent [tests] derives the validated <namespace>_tests / tests effective
   world when runtime integration targets need it;
2. a collision in the derived namespace/path fails with a deterministic
   diagnostic and can be resolved by explicit [tests];
3. autotests=false suppresses inferred integration targets only;
4. multiple test-bearing production modules remain one library unit target;
5. an unreachable production source containing @test does not join the unit
   target;
6. tests/foo.telos creates exactly one normalized integration target;
7. tests/foo/.telos creates exactly one directory integration target;
8. helper modules beneath that directory do not become targets;
9. top-level helper.telos is intentionally a target rather than heuristically
   ignored;
10. source fixture subtree is not inferred as a directory integration target;
11. explicit and inferred target collisions diagnose deterministically;
12. unit variants use production visibility while integration targets retain
   external visibility.

## 2. Registration/catalog certification

13. adding @test to an already-reachable declaration needs no manifest target
   edit;
14. static enumeration succeeds without entering the program;
15. reflection descriptors cannot produce private TestEntry authority;
16. catalog ordering/identity is deterministic across hash-map/intern order;
17. supported module-function and method registrations lower through generated
   adapters without runtime discovery scans.

## 3. Identity/artifact certification

18. stable TestId survives unrelated package body rebuild changes;
19. artifact/package content digest changes without logical provenance change do
   not renumber TestId;
20. changed declaration provenance changes identity where owning rules require;
21. TestEntryId from artifact A is rejected against artifact B;
22. stale TestPlan fails closed before invocation;
23. inferred-versus-explicit provenance does not create two target identities;
24. portable artifacts contain no raw process-local pointer/VM identity as test
   identity.

## 4. Selection certification

25. --test NAME selects a target, while positional NAME remains a test text
   filter;
26. structured selector reordering yields the same selected set;
27. unknown explicit TestId errors before launch;
28. display-name changes cannot grant invocation authority;
29. static --list executes no bodies or target initialization.

## 5. Planning/protocol certification

30. direct runtime request contains selected entries, not deselected names;
31. duplicate/mismatched request entries fail before TestStarted;
32. filtered-out static tests receive no entry invocation, setup, receiver
   construction, or property generation;
33. every started selected static instance obtains exactly one terminal outcome;
34. failure before any TestStarted is classified as target/infrastructure
   failure;
35. target restart sends only pending instances and does not rerun completed
   tests.

## 6. Context/concurrency certification

36. parallel test output remains attributable to the correct TestInstance;
37. per-test deterministic seed is unchanged by scheduler order/worker count;
38. restart does not change ordinal or seed;
39. cleanup runs LIFO where containment survives;
40. cleanup failure does not erase a body failure;
41. changing in-process/VM/subprocess isolation does not change stable TestId.

## 7. Source/runtime certification

42. compile-fail discovery succeeds without a runtime artifact;
43. source and runtime tests coexist in one WorkspaceTestCatalog/TestPlan;
44. source infrastructure failure cannot be mistaken for expected compile
   failure.

## 8. Migration/reporting certification

45. existing explicit targets remain runnable while inference is introduced;
46. Suite/Harness dynamic cases remain supported without becoming static catalog
   authority;
47. DirectEntriesV2 cannot double-run the same @test through reflection;
48. structured event and legacy sentinel inputs representing equivalent outcomes
   produce equivalent reports during migration;
49. reporter choice does not change plan or execution;
50. malformed/unknown required event protocol versions fail visibly;
51. reflection/name-based static bridges are removed only after direct-entry
   parity.
