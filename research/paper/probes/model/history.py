"""Seeded finite candidate-history generator; no Telos runtime is involved."""

from __future__ import annotations

import argparse
from dataclasses import replace
import json
import random
import sys

from .core import Arm, CallCert, CodeImage, DispatchWorld, MachineState
from .core import RouteEntry, RouteKey, register_code, publish
from .fixtures import base_world, route_with


def run_history(seed: int, steps: int) -> dict[str, object]:
    rng = random.Random(seed)
    initial = base_world()
    cert = CallCert("Animal", "format", ("Animal",), "Text", None, "retained-call")
    loaded = register_code(MachineState(0, initial), CodeImage("old-client", (cert,)))
    if not loaded.accepted:
        raise AssertionError(f"fixture certificate did not load: {loaded.reasons}")
    state = loaded.state
    safe = rejected = 0
    history: list[dict[str, object]] = []
    receivers = ("Animal", "Dog", "Cat")
    specialized = ("Dog", "Cat")

    for step in range(steps):
        receiver = rng.choice(receivers)
        parameter = rng.choice(specialized)
        entry = state.current.entry(receiver, "format")
        if entry is None:
            raise AssertionError("history fixture lost a route entry")
        arms = list(entry.arms)
        old = next((arm for arm in arms if arm.parameters == (parameter,)), None)
        # Force both control classes into every nontrivial seeded history; later
        # choices still vary reproducibly with the caller-provided seed.
        inject_bad_result = step == 1 or (step > 1 and bool(rng.getrandbits(1)))
        if old is None:
            proposed = Arm(
                f"special-{receiver}-{parameter}",
                (parameter,),
                "Socket" if inject_bad_result else "HtmlText",
                f"bind-{step}",
                f"body-{step}",
            )
            arms.append(proposed)
            operation = "insert-widening" if inject_bad_result else "insert-covariant"
        else:
            proposed = replace(
                old,
                result="Socket" if inject_bad_result else "HtmlText",
                binding_id=f"bind-{step}",
                body_digest=f"body-{step}",
            )
            arms[arms.index(old)] = proposed
            operation = "replace-widening" if inject_bad_result else "replace-covariant"
        candidate = route_with(state.current, receiver, "format", tuple(arms))
        result = publish(state, candidate)
        expected = not inject_bad_result
        if result.accepted != expected:
            raise AssertionError(
                f"step {step}: {operation} accepted={result.accepted}, reasons={result.reasons}"
            )
        if result.accepted:
            safe += 1
            state = result.state
        else:
            rejected += 1
            if result.state is not state:
                raise AssertionError("rejected publication changed the immutable state")
        history.append(
            {
                "step": step,
                "operation": operation,
                "accepted": result.accepted,
                "reasons": list(result.reasons),
                "epoch": state.epoch,
            }
        )
    return {
        "artifact": "seeded-metadata-history-v1",
        "status": "executed",
        "seed": seed,
        "steps": steps,
        "accepted_covariant_edits": safe,
        "rejected_widening_edits": rejected,
        "final_epoch": state.epoch,
        "history": history,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, default=314159)
    parser.add_argument("--steps", type=int, default=40)
    args = parser.parse_args(argv)
    if args.steps < 0:
        parser.error("--steps must be nonnegative")
    print(json.dumps(run_history(args.seed, args.steps), sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
