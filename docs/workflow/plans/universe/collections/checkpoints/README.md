# Checkpoint index

> [T0234 — Track source-first Universe collection migration](../../../../tasks/open/universe.collection-modernization.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Checkpoints are semantic/evidence boundaries. Implementers may decompose each into small edits, but verification should prove the checkpoint as a coherent unit.

| Checkpoint | Objective | Depends on |
| --- | --- | --- |
| C00 | baseline/evidence closure | none |
| C01 | stable ordering evidence contract | C00 |
| C02 | reusable node-storage substrate | C00; C01 may run partly in parallel |
| C03 | correct source BTreeMap reference | C01, C02 reference path |
| C04 | mutable peer + freeze + BTreeSet reuse | C03 |
| C05 | compiler/VM performance assistance | C03/C04 baselines |
| C06 | ecosystem polish, docs, benchmark acceptance | C04/C05 |

Do not collapse C01 into implementation cleanup: it owns a language/runtime semantic dependency.

Every checkpoint record should maintain:

- current HEAD;
- scoped files touched;
- decisions consumed;
- deviations from this plan;
- commands run;
- raw evidence paths;
- failures/blockers;
- exit-criteria status.

A checkpoint may be marked **blocked** without weakening its exit conditions.
