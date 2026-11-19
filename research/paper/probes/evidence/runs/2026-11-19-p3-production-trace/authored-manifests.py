"""Authored schema-3 manifests for the P3 production-trace fixtures.

Types, modes, proceed counts and stack links come from the fixture source and
the ratified suite. Arm identity labels use the production display form
(`Holder.selector`, generated proxy classes as `Proxy<T>`).
"""
import json, sys
from pathlib import Path

def key(sel, args, result, arm=None):
    k = {"selector": sel, "generic": None, "arguments": args, "result": result}
    if arm:
        k["arm_id"] = arm
    return k

def call(sel, args, result, arm, receiver, mode="proven", site_result=None,
         parent=None, parent_proceed=None, proceeds=1, final=False, bounds=None,
         claim="exact", exact_args=None):
    source = key(sel, args, result, arm)
    spec = {
        "site": key(sel, args, site_result or result),
        "site_mode": mode,
        "exposed_arm": source,
        "source_arm": source,
        "transform": None,
        "exact_call": {"receiver": receiver, "selector": sel, "generic": None, "arguments": exact_args or args},
        "parent_invocation_id": parent,
        "parent_proceed_id": parent_proceed,
        "expected_proceed_count": proceeds,
        "caller_result_bounds": bounds or [site_result or result],
        "caller_representation_claim": claim,
    }
    if final:
        spec["target_final"] = True
    return spec

def manifest(universe, pairs, calls):
    return {"schema_version": 3, "template_only": False, "type_universe": universe,
            "subtype_pairs": pairs, "calls": calls}

M = {
    "plain": manifest(["Target", "Int"], [], {
        "call1": call("twice(_)", ["Int"], "Int", "Target.twice(_)", "Target"),
    }),
    "stacked": manifest(["Target", "Proxy<Target>", "Int"], [], {
        "call1": call("twice(_)", ["Int"], "Int", "Proxy<Target>.twice(_)", "Proxy<Target>"),
        "call2": call("twice(_)", ["Int"], "Int", "Target.twice(_)", "Target",
                      parent="call1", parent_proceed="call1/proceed1"),
    }),
    "final-route": manifest(["Target", "Int"], [], {
        "call1": call("audit()", [], "Int", "Target.audit()", "Target", final=True),
    }),
    # INT-CHECKED-SITE-RESULT: `let bad: Int = leaked.pick(false)` through a
    # Dynamic receiver is a checked site with caller R = Int; the handler's
    # String result is inside the arm and must be rejected at the boundary.
    # The exact call carries the evaluated argument's exact type: `false`
    # is `False`, a member of the declared `Bool` lane.
    "checked-reject": manifest(["Target", "Int", "String", "Bool", "False", "Int | String"],
        [["Int", "Int | String"], ["String", "Int | String"], ["False", "Bool"]], {
        "call1": call("pick(_)", ["Bool"], "Int | String", "Target.pick(_)", "Target",
                      mode="checked", site_result="Int",
                      bounds=["Int | String"], claim="safe", exact_args=["False"]),
    }),
}

out = Path(sys.argv[1])
for name, m in M.items():
    (out / f"{name}.manifest.json").write_text(json.dumps(m, indent=2) + "\n")
