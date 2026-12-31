# W8. Artifact and submission

**Goal:** a reviewer can check the paper's evidence on their own machine, and the submission goes in without last-day surprises.
**Due:** artifact at M6, submission 7 April 2027. **Depends on:** W3, W4, W6.

## Tasks

### W8.1 Build the bundle
Include the Coq development, the reference model and trace oracle, the traces and manifests, the raw measurements with their analysis script, the interceptor corpus, and a pinned Telos toolchain with its matching Universe. The local driver and the committed Universe do not match today, so build and ship them as a pair.

### W8.2 Provide one entry point
A single script with three levels:

| Level | Runs |
|---|---|
| `quick` | Proof gate, model checks, and the oracle on shipped traces |
| `full` | Adds the production tests and fresh traces |
| `bench` | Adds the measurements |

Each level prints which claim each step supports.

### W8.3 Test on a clean machine
Run it on a machine or container that has never held the repository. Record the output and the platform. Fix the bundle, not the instructions.

### W8.4 Prepare the anonymous supplement
Add the proofs, the rule index, the full theorem list, and the statement of what TI-P8 uses from the first paper ([D4](../decisions.md#d4-dependence-on-the-first-paper)). Run the W7.5 anonymity scan over it, including file metadata and logs with user paths.

### W8.5 Write the data-availability statement
OOPSLA asks for this section just before the references. Say what the artifact contains, what it leaves out, and that it will go to artifact evaluation.

### W8.6 Submit
- Re-read the call for papers a week early for changes to format or policy.
- Create the HotCRP entry early, with conflicts and topics.
- Register at least one author as a Reserve Reviewer, which the call requires.
- Upload a complete version by 2 April and replace it if needed.

The author does the account, conflict and submission steps in person.

### W8.7 Plan for the response
Keep the frozen worktree and the benchmark machine setup until final notification on 13 August. Author response runs 15 to 19 June.
