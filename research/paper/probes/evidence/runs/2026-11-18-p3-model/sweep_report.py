"""Exhaustive mediation-machine sweep for the 2026-11-18 P3 model run.

Usage (from research/paper/probes):
    python3 -I evidence/runs/2026-11-18-p3-model/sweep_report.py

Explores every handler program ``Proceed^k ; (Return r | ReturnLast)`` with
k < 3 over the eleven event families of ``model.test_interception_machine``
under the ratified rules and under each mutant rule set.  Exit status 0 means:
the ratified sweep has no finding and every mutant has at least one.
"""

import sys
from pathlib import Path

PROBES = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(PROBES))

from model.interception import FinalityIndex, SiteMode  # noqa: E402
from model.interception_examples import (  # noqa: E402
    canonical_site_only_counterexample,
)
from model.interception_machine import (  # noqa: E402
    IDENTITY_PROGRAM,
    RATIFIED_RULES,
    build_event,
    event_well_formed,
    explore,
    sweep,
)
from model.test_interception_machine import (  # noqa: E402
    M1_PROVEN_DELIVERY_AT_CHECKED_SITES,
    M2_SITE_ONLY_HANDLER_BOUND,
    M3_CONTINUATION_AT_EXPOSED_RESULT,
    M4_PROVEN_SITE_WITHOUT_RESULT_FACT,
    STMT,
    claimed_expr_site_cert,
    labeled_events,
    make_spec,
    mapped_spec,
    pre_ratification_final_bypass_run,
)
from model.interception_machine import Proceed, ReturnLast, ReturnType  # noqa: E402


def report(name, rules, events):
    result = sweep(events, rules, max_length=3)
    labels = sorted({finding.label for finding in result.findings})
    print(
        f"{name}: events={result.events} programs={result.programs} "
        f"admitted={result.admitted} states={result.states} "
        f"transitions={result.transitions} delivered={result.delivered} "
        f"rejected={result.rejected} findings={len(result.findings)} "
        f"kinds={sorted(result.kinds())}"
    )
    print(f"  killed_on={labels}")
    if result.findings:
        first = result.findings[0]
        state = first.violation.state
        print(
            f"  first={first.label} program={first.program.instructions} "
            f"kind={first.violation.kind} step={first.violation.detail} "
            f"state={type(state).__name__}:{getattr(state, 'result', getattr(state, 'last', None))}"
        )
    return result


def main():
    ok = True
    events = labeled_events()
    print("event families:", ", ".join(label for label, _ in events))
    for label, event in events:
        failures = event_well_formed(event)
        if failures:
            ok = False
            print(f"  {label} not well formed: {failures}")

    ratified = report("RATIFIED", RATIFIED_RULES, events)
    ok = ok and ratified.ok and ratified.rejected > 0
    proven_rejected = sum(
        sweep(((label, event),), RATIFIED_RULES).rejected
        for label, event in events
        if event.mode is SiteMode.PROVEN
    )
    print(f"  proven-site boundary rejections={proven_rejected}")
    ok = ok and proven_rejected == 0

    for name, rules in (
        ("M1 proven delivery at checked sites", M1_PROVEN_DELIVERY_AT_CHECKED_SITES),
        ("M2 site-only FR(Site.Result) handler bound", M2_SITE_ONLY_HANDLER_BOUND),
        ("M3 continuation typed at exposed result", M3_CONTINUATION_AT_EXPOSED_RESULT),
    ):
        mutant = report(name, rules, labeled_events(rules))
        ok = ok and not mutant.ok

    spec = make_spec(
        (Proceed(), ReturnLast()),
        cert=claimed_expr_site_cert(),
        exact=STMT,
    )
    ratified_build = build_event(spec)
    print(f"M4 proven site without result fact: ratified build ok={ratified_build.ok} reasons={ratified_build.reasons}")
    m4_event = build_event(spec, M4_PROVEN_SITE_WITHOUT_RESULT_FACT).event
    m4 = explore(m4_event, IDENTITY_PROGRAM, M4_PROVEN_SITE_WITHOUT_RESULT_FACT)
    print(
        f"  mutant event well_formed={event_well_formed(m4_event)} "
        f"violations={[(v.kind, type(v.state).__name__, getattr(v.state, 'result', None)) for v in m4.violations]}"
    )
    ok = ok and not ratified_build.ok and not m4.ok

    example = canonical_site_only_counterexample()
    finality = FinalityIndex.all_arms_final(example.world)
    plain = pre_ratification_final_bypass_run(
        make_spec((ReturnType("ExprId"),), finality=finality)
    )
    mapped = pre_ratification_final_bypass_run(
        mapped_spec((ReturnType("BoxExprId"),), finality=finality)
    )
    print(
        "M5 pre-ratification final bypass: "
        f"plain mediated={plain.mediated} invariant={plain.invariant_holds}; "
        f"mapped mediated={mapped.mediated} invariant={mapped.invariant_holds} "
        f"delivered={mapped.terminal.result}"
    )
    ok = ok and not plain.mediated and not mapped.invariant_holds

    print("SWEEP", "PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
