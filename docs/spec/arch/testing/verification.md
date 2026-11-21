# Testing architecture verification

Status: **authoritative certification requirements for the Telos NEXT testing architecture**, established 2026-11-21.

Architecture work is incomplete until cross-layer tests establish the following.

## 1. Topology certification

1. multiple test-bearing modules in one production library yield one library
   unit-test target;
2. an unreachable physical source file containing @test does not join the unit
   target;
3. a conventional single-file integration root produces one integration target;
4. helper modules beneath a directory integration root do not become targets;
5. explicit and inferred target collisions diagnose deterministically;
6. unit variants use the production module world and intended internal
   visibility;
7. integration targets retain external package visibility.

## 2. Registration/catalog certification

8. adding @test to an already-reachable declaration needs no manifest target
   edit;
9. static test enumeration succeeds without entering the program;
10. reflection descriptors cannot produce private TestEntry authority;
11. catalog ordering/identity is deterministic across hash-map/intern order;
12. module-function and supported method registrations lower through generated
   adapters without runtime discovery scans.

## 3. Identity/artifact certification

13. stable TestId survives unrelated package body rebuild changes;
14. changed logical declaration provenance changes identity where owning identity
   rules require it;
15. TestEntryId from artifact A is rejected against artifact B;
16. stale TestPlan fails closed before invocation;
17. portable artifacts contain no raw process-local pointer/VM identity as test
   identity.

## 4. Planning/execution certification

18. filtered-out static tests receive no entry invocation or setup;
19. static --list executes no test bodies;
20. every started selected static test obtains exactly one terminal outcome;
21. target timeout/crash is attributed to the actual in-flight test;
22. restart does not rerun already completed tests;
23. changing isolation from in-process to VM/subprocess does not change TestId.

## 5. Source/runtime certification

24. compile-fail discovery succeeds without a runtime artifact;
25. source and runtime tests coexist in one WorkspaceTestCatalog/TestPlan;
26. source infrastructure failure cannot be mistaken for expected compile
   failure.

## 6. Reporting certification

27. structured event and legacy sentinel inputs that represent equivalent
   outcomes produce equivalent reports during migration;
28. reporter choice does not change plan or execution;
29. malformed/unknown required event protocol versions fail visibly rather than
   being counted as passing user output.

## 7. Migration certification

30. existing explicit test targets remain runnable while convention-based
   discovery is introduced;
31. Suite/Harness dynamic cases remain supported without becoming static catalog
   authority;
32. removal of reflection/name-based static bridges occurs only after direct
   TestEntry execution reaches parity.
