"""Matched Aegis replication: direct pair versus typed decorator."""
import sys
from time import perf_counter_ns

from aegis.domain import Backend, Expression, Pair
from aegis.mediation.decorator import Decorator
from aegis.mediation.validated import replicate
from aegis.services import Worker


def run(mode: str, n: int, report: bool) -> None:
    a, b = Worker("A"), Worker("B")
    replica = Decorator(a, b)
    checked = replicate(a, b)
    x, yy = Expression("x"), Expression("yy")
    checksum = 0
    start = perf_counter_ns()
    for i in range(n):
        job = x if i % 2 == 0 else yy
        if mode == "direct-pair":
            result = Pair(a.build(job, Backend.LOCAL), b.build(job, Backend.LOCAL))
        elif mode == "typed-replication":
            result = replica.build(job, Backend.LOCAL)
        elif mode == "checked-dynamic":
            result = checked.build(job, Backend.LOCAL)
        else:
            raise ValueError(mode)
        checksum += (
            len(result.first.source) + len(result.second.source)
            + len(result.first.worker) + len(result.second.worker)
        )
    elapsed = perf_counter_ns() - start
    if (a.calls, b.calls, checksum) != (n, n, 16 * n + 2 * (n // 2)):
        raise AssertionError("mismatched work")
    if report:
        print("RESULT", mode, n, elapsed, checksum, a.calls, b.calls)


def main() -> None:
    n, warmup, rounds = map(int, sys.argv[1:])
    modes = ("direct-pair", "typed-replication", "checked-dynamic")
    for i in range(3):
        for j in range(len(modes)):
            run(modes[(i + j) % len(modes)], warmup, False)
    for i in range(rounds):
        for j in range(len(modes)):
            run(modes[(i + j) % len(modes)], n, True)


if __name__ == "__main__":
    main()
