"""Bounded offline search for a sequential explanation of complete histories.

NOT RUN. Abstract publication/registration object only: world compatibility is
an independently supplied oracle. No attempt to prove the implementation's
memory model, actual certificate checker, or histories beyond the input bound.
"""
import argparse
import json
from pathlib import Path


def check_history(doc, max_states=100000):
    if doc.get("schema") != 1 or doc.get("complete") is not True:
        return {"status": "inconclusive", "reason": "unsupported or incomplete history"}
    operations = doc["operations"]
    if not operations:
        return {"status": "inconclusive", "reason": "empty history"}
    ids = [op["id"] for op in operations]
    if len(set(ids)) != len(ids):
        raise ValueError("duplicate operation identity")
    for op in operations:
        if not isinstance(op["start"], int) or not isinstance(op["end"], int) or op["start"] >= op["end"]:
            raise ValueError("invalid invocation/response interval")
        if op["kind"] not in {"capture", "register", "publish"}:
            raise ValueError("unsupported operation kind")
    worlds = doc["worlds"]
    initial = (doc["initial_world"], doc["initial_generation"], frozenset(doc["initial_dependencies"]))
    if not worlds[initial[0]]["valid"] or not initial[2] <= frozenset(worlds[initial[0]]["satisfies"]):
        raise ValueError("initial state violates the abstract registry invariant")
    predecessors = {op["id"]: frozenset(x["id"] for x in operations if x["end"] < op["start"])
                    for op in operations}
    explored, exhausted = 0, False
    failed = set()

    def transition(state, op):
        world, generation, dependencies = state
        if op["kind"] == "capture":
            return state, {"world": world, "generation": generation}
        if op.get("expected_generation", generation) != generation:
            return state, {"status": "stale", "generation": generation}
        merged = dependencies | frozenset(op.get("add_dependencies", []))
        target = op["world"] if op["kind"] == "publish" else world
        if target not in worlds:
            raise ValueError("unknown candidate world")
        candidate = worlds[target]
        if not candidate["valid"] or not merged <= frozenset(candidate["satisfies"]):
            return state, {"status": "rejected", "generation": generation}
        new = (target, generation + 1, merged)
        return new, {"status": "accepted", "generation": generation + 1}

    def search(state, done, path):
        nonlocal explored, exhausted
        if len(done) == len(operations):
            return path
        key = (state, done)
        if key in failed:
            return None
        explored += 1
        if explored > max_states:
            exhausted = True
            return None
        for op in operations:
            oid = op["id"]
            if oid in done or not predecessors[oid] <= done:
                continue
            next_state, expected = transition(state, op)
            if expected != op["observed"]:
                continue
            answer = search(next_state, done | {oid}, path + [oid])
            if answer is not None:
                return answer
        failed.add(key)
        return None

    witness = search(initial, frozenset(), [])
    if witness is not None:
        return {"status": "linearizable", "order": witness, "explored_states": explored}
    return {"status": "inconclusive" if exhausted else "nonlinearizable",
            "explored_states": explored, "reason": "state budget exhausted" if exhausted else "no legal sequential order"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("history", type=Path)
    parser.add_argument("--max-states", type=int, default=100000)
    args = parser.parse_args()
    if args.max_states < 1:
        parser.error("--max-states must be positive")
    try:
        verdict = check_history(json.loads(args.history.read_text()), args.max_states)
    except (ValueError, TypeError, KeyError, RecursionError) as error:
        verdict = {"status": "inconclusive", "reason": str(error)}
    print(json.dumps(verdict, sort_keys=True))
    raise SystemExit({"linearizable": 0, "nonlinearizable": 1, "inconclusive": 2}[verdict["status"]])


if __name__ == "__main__":
    main()
