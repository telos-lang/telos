# A mailbox built from ordinary tasks

[Design index](../README.md) · 40 · Proposed contract

## An application library as a design test

Use a bounded [channel](34-channels.md), a [scope](../universe/29-scopes.md) and a reply per question to implement a service that owns mutable state. The service receives one command at a time. Ordinary clients keep only a sender. No privileged scheduler class is required.

```telos
data CounterMessage {
  Add(_ amount: Int)
  Read(_ answer: CompletionSource<Int>)
  Stop
}
```

The service owns a receive endpoint and an explicit close right. A client creates a private completion source, sends its producer side in `Read` and returns the observation to its caller. For an untrusted client, wrap the source as a restricted single-use reply or validate duplicate attempts. The queue retains ordinary references. Hiding access to the service state is an application boundary.

## Observable trace

1. With capacity two, enqueue `Add(4)` and `Read(r1)`. A subsequent `Add(3)` waits for space.
2. The handler commits the first receive and records four. The freed slot admits the waiting addition. The second receive settles `r1` with four before the third changes state.
3. A timed-out observer detaches from `r1` independently. A second observer can still read four. After the third command a fresh read returns seven.
4. On stop, close admission, settle any committed but unanswered questions with an explicit service-closed failure, drain or classify remaining commands and join the service. Reject future sends with their original payload.

A handler that waits for an answer from the same serial mailbox can block its own only consumer. Split the request into separate messages or ask a different supervised task to obtain the answer. Do not reenter the handler on wake because that would expose partially updated state.

## Failure and cost

A raised handler failure must settle the in-flight reply and reject outstanding accepted requests before the supervisor considers a restart. Track accepted producer handles until settlement so no caller waits forever. Restarting a service cannot imply replay of an already committed side effect. Require an application decision for replay.

Serialization simplifies state ownership but a slow handler delays all later messages. Test a failing handler, a cancelled sender, a stop with a full queue and a subscriber losing interest. Account for every committed question as answered, failed or explicitly withdrawn and every blocked send as admitted or refused.
