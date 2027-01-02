# Reusable barriers

[Design index](../README.md) · 38 · Proposed contract

## Participation

A barrier coordinates a fixed positive number of participants through repeated rounds. Each participant needs a stable registration for that barrier. Reject duplicate arrival for a generation before updating counts. A participant cannot use another barrier's token. Applications that cannot name a fixed participant set should use explicit messages or a task scope.

A successful wait returns a round identity and a leader flag. Exactly one participant, the last accepted arrival, receives the flag. A broken round reports its generation and cause. Never use an ordinary participant value as the broken sentinel.

## Generations

1. The first arrival opens the current generation. Record a participant once and prepare its wait. A barrier of size one completes immediately.
2. Earlier arrivals remain parked. The last arrival verifies every wait is still open, commits all results and advances the generation before publishing any wake. No resumed participant may see partially reset counts.
3. Cancellation or timeout winning before commitment breaks the round. Retire all existing interests and wake the other arrivals with the broken result. Late arrivals for that round must see the same break even if they were never registered as waiters.
4. Require explicit reset by the owner after a break. Start a fresh generation and invalidate old arrival rights. A delayed callback or duplicate arrival for the previous round cannot count toward the new one.
5. Cancellation after successful commitment cannot retroactively break the round. Deliver its result first. Future participation still requires an eligible participant.

Keep the failure of a broken barrier until reset or close. A successful generation may proceed before all earlier participants have resumed because each outstanding wake already carries its own result. Use the same generation safety rule as [continuations](../execution/07-authority.md).

## Cost and acceptance

Breaking the round makes participant loss observable. Silently reducing the required count could release an application before all expected state is ready. Waking N participants requires O(N) commitments and can create a burst. Split subsequent queue delivery into bounded work while retaining every committed result.

Exercise K = 1 and K = 3, cancellation one arrival before release, a duplicate arrival, reset with a late event, rapid consecutive rounds and an immediate next-round arrival by the leader. Count one leader per successful round and zero on a broken round.
