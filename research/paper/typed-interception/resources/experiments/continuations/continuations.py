"""Explicit typed, replayable continuations over the Aegis source service.

A retained invocation is an immutable descriptor, not a suspended stack.
Forwarding grants the caller an explicit choice of compatible receiver; it
does not automatically carry a receiver-local gate to a different target.
"""

from collections.abc import Callable
from dataclasses import dataclass

from aegis.argument_mapping import Route, Ticket, backend, lower_ticket
from aegis.domain import Artifact, Backend, Job, Key, Pair
from aegis.scheduling_core import (
    Arm,
    ArmWorker,
    Plan,
    Target,
    select,
)
from aegis.scheduling_core import Job as ScheduleJob
from aegis.scheduling_portable import TypedArm
from aegis.services import BuildService


@dataclass(frozen=True, slots=True)
class Retained[S, A, R]:
    """Receiver, argument pack and body indexed by the retained result."""

    _receiver: S
    _arguments: A
    _body: Callable[[S, A], R]

    def proceed(self) -> R:
        """Execute on the captured receiver, repeating effects on every call."""
        return self._body(self._receiver, self._arguments)

    def with_arguments(self, replacement: A) -> "Retained[S, A, R]":
        """Create a new descriptor under the same source argument contract."""
        return Retained(self._receiver, replacement, self._body)

    def forward(self, target: S) -> R:
        """Invoke the retained body on an explicitly supplied receiver."""
        return self._body(target, self._arguments)

    def adapt_arguments[E](self, exposed: E, lower: Callable[[E], A]) -> "Retained[S, E, R]":
        """Defer lowering until replay; wrap replication to lower once per replay."""

        def body(target: S, args: E) -> R:
            return self._body(target, lower(args))

        return Retained(self._receiver, exposed, body)

    def map[U](self, mapper: Callable[[R], U]) -> "Retained[S, A, U]":
        """Apply another typed result transformation at execution time."""

        def body(target: S, args: A) -> U:
            return mapper(self._body(target, args))

        return Retained(self._receiver, self._arguments, body)

    def replicate(self, secondary: S) -> "Retained[S, A, Pair[R]]":
        """Capture a fixed secondary; forwarding changes only the primary."""

        def body(target: S, args: A) -> Pair[R]:
            return Pair(self._body(target, args), self._body(secondary, args))

        return Retained(self._receiver, self._arguments, body)


@dataclass(frozen=True, slots=True)
class BuildArgs[J: Job]:
    """Lowered source argument pack, not the exposed request."""

    job: J
    backend: Backend


@dataclass(frozen=True, slots=True)
class Envelope[T]:
    """Second result transformation retaining the inner result index."""

    value: T


def capture[E, J: Job, R: Artifact](
    route: Route[E, J, R], request: E, endpoint: str, receiver: BuildService
) -> Retained[BuildService, BuildArgs[J], R]:
    """Lower once at capture time, with no receiver execution."""
    target = backend(endpoint)
    job = route.lower(request)

    def body(service: BuildService, args: BuildArgs[J]) -> R:
        return route.source(service, args.job, args.backend)

    return Retained(receiver, BuildArgs(job, target), body)


def capture_load[T: Artifact](
    ticket: Ticket[T], receiver: BuildService
) -> Retained[BuildService, Key[T], T]:
    """Check the exposed ticket once and retain the generic source key."""
    key = lower_ticket(ticket)

    def body(service: BuildService, argument: Key[T]) -> T:
        return service.load(argument)

    return Retained(receiver, key, body)


@dataclass(frozen=True, slots=True)
class ScheduleArgs[J: ScheduleJob, T: Target]:
    """Typed two-dimensional scheduling pack."""

    job: J
    target: T


@dataclass(frozen=True, slots=True)
class Published:
    """A registry entry associates explicit runtime metadata with its body."""

    arm: Arm
    body: Callable[[ArmWorker, ScheduleJob, Target], Plan]

    def invoke(self, worker: ArmWorker, job: ScheduleJob, target: Target) -> Plan:
        """Check applicability and actual result at the erased boundary."""
        if not self.arm.applies(job, target):
            raise TypeError("inapplicable published arm")
        value = self.body(worker, job, target)
        if not isinstance(value, self.arm.result_type):
            raise TypeError("violates published result contract")
        return value


def publish(arm: Arm) -> Published:
    """Publish an ordinary selected-arm body from the prior scheduling model."""

    def body(worker: ArmWorker, job: ScheduleJob, target: Target) -> Plan:
        return worker.invoke_selected(arm, job, target)

    return Published(arm, body)


@dataclass(frozen=True, slots=True)
class World:
    """Immutable snapshot of explicit registry entries, not a VM dispatch world."""

    version: int
    entries: tuple[Published, ...]

    def resolve(self, job: ScheduleJob, target: Target) -> Published:
        """Use the prior product-order resolver before any receiver effects."""
        chosen = select(tuple(entry.arm for entry in self.entries), job, target)
        return next(entry for entry in self.entries if entry.arm == chosen)


@dataclass(frozen=True, slots=True)
class ScheduleCapture[J: ScheduleJob, T: Target, R: Plan]:
    """Typed captured arm, with an explicit alternative live execution mode."""

    arm: TypedArm[J, T, R]
    receiver: ArmWorker
    arguments: ScheduleArgs[J, T]

    def with_arguments(self, replacement: ScheduleArgs[J, T]) -> "ScheduleCapture[J, T, R]":
        """Retain the original arm index despite replacement arguments."""
        return ScheduleCapture(self.arm, self.receiver, replacement)

    def replay(self) -> R:
        """Execute the original arm, without consulting a newer registry."""
        return self.arm.invoke(self.receiver, self.arguments.job, self.arguments.target)

    def live(self, world: World, target: ArmWorker) -> R:
        """Reselect, requiring the selected result to refine the retained one."""
        job, execution_target = self.arguments.job, self.arguments.target
        chosen = world.resolve(job, execution_target)
        if not issubclass(chosen.arm.result_type, self.arm.result_type):
            raise ValueError("incompatible live result contract")
        value = chosen.invoke(target, job, execution_target)
        if not isinstance(value, self.arm.result_type):
            raise TypeError("violates retained result contract")
        return value


@dataclass(frozen=True, slots=True)
class WorldCapture:
    """Runtime-selected entry and body; precise result class retained dynamically.

    Static callers receive Plan because the actual selected index is unknown.
    Unlike ScheduleCapture, this can capture a newly published custom body.
    """

    entry: Published
    receiver: ArmWorker
    arguments: ScheduleArgs[ScheduleJob, Target]

    def replay(self) -> Plan:
        """Replay the old entry regardless of later publications."""
        return self.entry.invoke(self.receiver, self.arguments.job, self.arguments.target)

    def live(self, world: World, target: ArmWorker) -> Plan:
        """Resolve in a new world while enforcing the retained result token."""
        job, execution_target = self.arguments.job, self.arguments.target
        chosen = world.resolve(job, execution_target)
        if not issubclass(chosen.arm.result_type, self.entry.arm.result_type):
            raise ValueError("incompatible live result contract")
        result = chosen.invoke(target, job, execution_target)
        if not isinstance(result, self.entry.arm.result_type):
            raise TypeError("violates retained result contract")
        return result


def capture_selected(
    world: World, receiver: ArmWorker, job: ScheduleJob, target: Target
) -> WorldCapture:
    """Capture the actual selected entry without executing a receiver."""
    return WorldCapture(world.resolve(job, target), receiver, ScheduleArgs(job, target))
