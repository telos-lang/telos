# P17 — Retention, unloading, and world reclamation

**Status:** NOT RUN. Abstract Python executable-root ownership plus a bounded hazard-protected capture/reclamation race model are authored. Production immutable-world leases now have GC-visible weak retirement/reclamation for the current single-threaded VM; executable/certificate-owner lifetime, concurrent memory-order proof, and runtime retention instrumentation remain required.

## Hypothesis

A world may stop being current while an in-flight send still needs it. A body may disappear from current tables while a frame, closure, callback, exact method, frozen family, or escaped continuation can still execute it. Its live-send dependencies remain obligations until that executable reachability ends.

## Production immutable-world lifetime increment

The production VM now closes the gap between Rust-side `Arc<DispatchWorld>`
leases and the Telos tracing collector. Publication replaces the current world
atomically at the VM level and records a `Weak<DispatchWorld>` retirement row
**only** when the replaced world has another strong `Arc` owner. That external
owner is an in-flight send or a fiber-owned bilateral dispatch lease. During
root enumeration, every retired weak row that still upgrades is traced exactly
like the current world, so its captured method, route-head, and route-arm
handles remain live even after mutable class dictionaries have moved on.

The retirement row itself does not keep the historical world alive. Once the
last external `Arc` lease drops, the `DispatchWorld` contents and shared-row
references are released automatically; the stale weak record retains only its
small control block until a later publication prunes expired rows. This is a
lease/rooting scheme for the **current single-threaded VM**, not the paper
model's future concurrent hazard-pointer implementation. It removes the
use-after-GC hole for published-over synchronous sends and suspended bilateral
operations without claiming a multithreaded memory-order proof.

## Current model artifact

The Python model represents loaded code and escaped executable references as
explicit `RetentionOwner` values. Owners root body identities, live-send
dependencies, and optionally historical worlds. `publish_retained` validates a
candidate against the union of dependencies owned by all reachable roots, while
`collect_unreachable` removes only bodies/worlds no longer reachable from the
current projected world or retained owners.

The authored controls in `model/test_retention_model.py` cover the central
semantic lifetime case: unload the public owner of an old caller, retain an
exact handle to it, reject a result-widening candidate while the handle remains,
release the handle, then permit the candidate and reclaim the no-longer-rooted
body. Frozen-family ownership separately keeps W0 retired-but-live across W1
publication until the snapshot is released.

This is an ownership model, not a claim about Python GC or Telos GC. Weak
references, cycles, native roots, and allocator failure remain outside it.

The separate `model/reclamation.py` state machine now covers the narrow
lease-acquisition/reclamation race. It specifies hazard publication before
pinning, prevents reclaim while a hazard or lease exists, and enumerates all
six order-preserving interleavings against publication/reclamation. The
deliberately broken reclaimer ignores hazards and therefore exposes the
`protect W0 → publish W1 → reclaim W0 → pin W0` use-after-reclaim control.
Authored tests also require an established lease to defer reclamation until
release. None was executed in this continuation.

This is still not a production concurrency proof: the model is sequentially
consistent and does not establish concrete atomic operations, fences, ABA
prevention, allocator reuse behavior, or integration with the runtime GC.

## Controlled cases

For each root kind, retain only that root, remove the current table entry, publish repeatedly, and trigger the runtime's supported collection boundary. Invoke/resume the root and verify exact body validity plus safe nested live sends. Then release the root and establish whether reclamation occurs according to the documented policy. A conservative retain-until-restart implementation is safe but must report retained memory honestly.

Create an old body B that requires `normalize() -> Text`. Remove B's public entry but retain an exact handle. Attempt `normalize() -> Socket`; rejection must persist while the handle can execute. After proving no frame/handle/callback can reach B, repeat. Acceptance may now become possible if no other obligation conflicts. This is a semantic test of certificate lifetime, not just reference counts.

Exercise world-owned caches, weak caches, shared immutable tables, failed candidate builders, exceptions during body activation, cycles among closures/handles, and native roots. Trigger publication/retirement exactly between pointer acquisition and lease retention to test the acquire/reclaim race. Do not assume per-send reference counting: the specification requires a safe lease, not one chosen representation.

## Evidence and controls

Record root census, reachable code IDs, certificate-owner IDs, world leases, retired/current state, retained bytes, and collection events. A test-only premature certificate deletion should enable the incompatible history and be detected. A test-only strong cache reference should expose excess retention after all intended roots are gone.

Memory tooling must follow the eventual implementation: an address sanitizer can find invalid access, a concurrency checker can explore acquisition races, and an allocation census can characterize retention. None is selected or run here. A successful stress run does not prove lifetime safety; a manual ownership proof and focused model are still required for nonlocal rooting.

## Acceptance

No reachable executable reference may outlive its body or required metadata. No active obligation may disappear early. Reclamation claims require unreachable worlds to be collected under the stated policy; bounded-memory claims must include intentionally retained frozen handles. Save minimal histories and raw memory curves. Distinguish safe conservative retention from a leak and from use-after-free; they are different outcomes.
