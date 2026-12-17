"""Expected static rejection: the intersection requires both specialized inputs."""

from aegis.scheduling_core import ArmWorker, Job, Target
from aegis.scheduling_portable import INTERSECTION, replicate


def invalid(service: ArmWorker) -> None:
    replicate(INTERSECTION, service, service, Job(), Target())
