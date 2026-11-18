"""Controls for the ratified fixed-world mediation machine.

Mirrors ``formal/TypedInterceptionMachine.v`` and the P3 mutation controls of
``evidence/runs/2026-11-18-p3-ratified/mutation-controls.log``.
"""

import dataclasses
import unittest

from .core import (
    Arm,
    CallCert,
    DispatchKey,
    DispatchWorld,
    RouteEntry,
    RouteKey,
    TypeGraph,
)
from .interception import (
    ArmTransform,
    FinalityIndex,
    SiteMode,
    TypeMap,
    analyze_transformed_caller_result_representation,
    exposed_arm_id,
    proceed_select,
    result_only_selection_is_image_of_source_selection,
)
from .interception_examples import canonical_site_only_counterexample
from .interception_machine import (
    IDENTITY_PROGRAM,
    RATIFIED_RULES,
    BoundaryRejectedState,
    ContinuationRule,
    DeliveredState,
    HandlerBoundRule,
    HandlerProgram,
    HandlerState,
    MachineRules,
    MachineRun,
    MachineSpec,
    Proceed,
    ReturnLast,
    ReturnType,
    ReturnedState,
    StackContinuation,
    StackMachineState,
    StubState,
    TargetState,
    build_event,
    direct_target_results,
    event_well_formed,
    explore,
    handler_result_bound,
    program_well_typed,
    reachable_returned_results,
    run_event,
    run_stack_to_terminal,
    run_to_terminal,
    stack_state_invariant,
    stack_step,
    start_stack,
    step,
    sweep,
    well_typed_control,
)


EXPR = DispatchKey("Builder", "add", ("Expr",))
STMT = DispatchKey("Builder", "add", ("Stmt",))

M1_PROVEN_DELIVERY_AT_CHECKED_SITES = MachineRules(
    checked_delivery_tests_site=False,
)
M2_SITE_ONLY_HANDLER_BOUND = MachineRules(
    handler_bound=HandlerBoundRule.SITE_ONLY,
)
M3_CONTINUATION_AT_EXPOSED_RESULT = MachineRules(
    continuation=ContinuationRule.EXPOSED_ARM,
)
M4_PROVEN_SITE_WITHOUT_RESULT_FACT = MachineRules(
    proven_site_requires_result_fact=False,
)


def expr_arm_site_cert():
    return CallCert(
        receiver_bound="Builder",
        selector="add",
        argument_bounds=("Expr",),
        result_bound="ExprId",
    )


def claimed_expr_site_cert():
    """add(Node) -> ExprId: a caller claim no static proof supports."""

    return CallCert(
        receiver_bound="Builder",
        selector="add",
        argument_bounds=("Node",),
        result_bound="ExprId",
    )


def make_spec(
    instructions,
    *,
    example=None,
    cert=None,
    mode=SiteMode.PROVEN,
    transform=None,
    exact=EXPR,
    source_world=None,
    target_world=None,
    finality=FinalityIndex(),
):
    example = example or canonical_site_only_counterexample()
    return MachineSpec(
        source_world=source_world or example.world,
        target_world=target_world or example.world,
        site_cert=cert or example.cert,
        exact_call=exact,
        target_receiver="Builder",
        program=HandlerProgram(tuple(instructions)),
        site_mode=mode,
        transform=transform,
        finality=finality,
    )


def mapped_spec(instructions, **kwargs):
    example = canonical_site_only_counterexample()
    kwargs.setdefault("cert", example.exposed_cert)
    return make_spec(
        instructions,
        example=example,
        transform=example.arm_transform,
        **kwargs,
    )


def event_of(spec, rules=RATIFIED_RULES):
    built = build_event(spec, rules)
    assert built.ok and built.event is not None, built.reasons
    return built.event


def thunk_example():
    """A non-identity argument map FA = Thunk with FR = Same."""

    graph = TypeGraph(
        types=(
            "Builder",
            "Node",
            "Expr",
            "Stmt",
            "Result",
            "ExprId",
            "StmtId",
            "ThunkNode",
            "ThunkExpr",
            "ThunkStmt",
        ),
        parents=(
            ("Expr", ("Node",)),
            ("Stmt", ("Node",)),
            ("ExprId", ("Result",)),
            ("StmtId", ("Result",)),
            ("ThunkExpr", ("ThunkNode",)),
            ("ThunkStmt", ("ThunkNode",)),
        ),
        runtime_types=(
            "Builder",
            "Expr",
            "Stmt",
            "ExprId",
            "StmtId",
            "ThunkExpr",
            "ThunkStmt",
        ),
    )
    entry = RouteEntry(
        RouteKey("Builder", "add"),
        (
            Arm("add-node", ("Node",), "Result", "b-node", "d-node"),
            Arm("add-expr", ("Expr",), "ExprId", "b-expr", "d-expr"),
            Arm("add-stmt", ("Stmt",), "StmtId", "b-stmt", "d-stmt"),
        ),
    )
    world = DispatchWorld(graph=graph, entries=(entry,))
    transform = ArmTransform(
        result_map=TypeMap(
            (("Result", "Result"), ("ExprId", "ExprId"), ("StmtId", "StmtId"))
        ),
        argument_map=TypeMap(
            (
                ("Node", "ThunkNode"),
                ("Expr", "ThunkExpr"),
                ("Stmt", "ThunkStmt"),
            )
        ),
    )
    site = CallCert("Builder", "add", ("ThunkNode",), "Result")
    exact = DispatchKey("Builder", "add", ("ThunkExpr",))
    return world, transform, site, exact


def thunk_spec(instructions, mode=SiteMode.PROVEN):
    world, transform, site, exact = thunk_example()
    return MachineSpec(
        source_world=world,
        target_world=world,
        site_cert=site,
        exact_call=exact,
        target_receiver="Builder",
        program=HandlerProgram(tuple(instructions)),
        site_mode=mode,
        transform=transform,
    )


def labeled_events(rules=RATIFIED_RULES):
    """Every event family the sweeps explore."""

    example = canonical_site_only_counterexample()
    broad_source = DispatchWorld(
        graph=example.graph,
        entries=(RouteEntry(example.source_entry.key, (example.source_entry.arms[0],)),),
    )
    families = (
        ("plain-proven-expr", make_spec((ReturnLast(),))),
        ("plain-proven-stmt", make_spec((ReturnLast(),), exact=STMT)),
        (
            "plain-proven-broad-source",
            make_spec((ReturnLast(),), source_world=broad_source),
        ),
        (
            "plain-checked-expr",
            make_spec(
                (ReturnLast(),),
                cert=claimed_expr_site_cert(),
                mode=SiteMode.CHECKED,
            ),
        ),
        (
            "plain-checked-stmt",
            make_spec(
                (ReturnLast(),),
                cert=claimed_expr_site_cert(),
                mode=SiteMode.CHECKED,
                exact=STMT,
            ),
        ),
        ("mapped-proven-expr", mapped_spec((ReturnLast(),))),
        ("mapped-proven-stmt", mapped_spec((ReturnLast(),), exact=STMT)),
        (
            "mapped-checked-source-site",
            mapped_spec(
                (ReturnLast(),),
                cert=example.cert,
                mode=SiteMode.CHECKED,
            ),
        ),
        (
            "mapped-checked-narrow-site",
            mapped_spec(
                (ReturnLast(),),
                cert=CallCert("Builder", "add", ("Node",), "BoxExprId"),
                mode=SiteMode.CHECKED,
                exact=STMT,
            ),
        ),
        ("thunk-proven", thunk_spec((ReturnLast(),))),
        ("thunk-checked", thunk_spec((ReturnLast(),), SiteMode.CHECKED)),
    )
    return tuple(
        (label, event_of(spec, rules)) for label, spec in families
    )


class PlainInterceptionTests(unittest.TestCase):
    def test_identity_handler_delivers_target_result_at_proven_site(self):
        spec = make_spec((Proceed(), ReturnLast()))
        run = run_to_terminal(spec)

        self.assertEqual(
            run.events,
            (
                "interception_enter",
                "proceed_select",
                "target_return",
                "handler_return_last",
                "deliver_proven",
            ),
        )
        self.assertIsInstance(run.terminal, DeliveredState)
        self.assertEqual(run.terminal.result, "ExprId")
        self.assertTrue(run.invariant_holds)
        self.assertTrue(run.mediated)
        self.assertEqual(run.event.exposed, run.event.source)

    def test_states_follow_the_mechanized_control_sequence(self):
        event = event_of(make_spec((Proceed(), ReturnLast())))
        state = StubState(event, IDENTITY_PROGRAM.instructions)
        kinds = []
        while True:
            kinds.append(type(state).__name__)
            self.assertTrue(well_typed_control(state))
            outcome = step(state)
            if not outcome.advanced:
                break
            state = outcome.state
        self.assertEqual(
            kinds,
            [
                "StubState",
                "HandlerState",
                "TargetState",
                "HandlerState",
                "ReturnedState",
                "DeliveredState",
            ],
        )

    def test_proceed_can_reselect_narrower_target_than_source_arm(self):
        example = canonical_site_only_counterexample()
        broad = example.source_entry.arms[0]
        source_world = DispatchWorld(
            graph=example.graph,
            entries=(RouteEntry(example.source_entry.key, (broad,)),),
        )
        spec = make_spec(
            (Proceed(), ReturnLast()),
            example=example,
            source_world=source_world,
        )
        event = event_of(spec)
        self.assertEqual(event.source.arm_id, "add-node")
        self.assertEqual(event.source.result, "Result")

        proceeded = step(step(StubState(event, spec.program.instructions)).state)
        self.assertIsInstance(proceeded.state, TargetState)
        self.assertEqual(proceeded.state.target.arm_id, "add-expr")
        self.assertEqual(proceeded.state.target.result, "ExprId")

    def test_zero_proceed_handler_can_return_selected_arm_value(self):
        run = run_to_terminal(make_spec((ReturnType("ExprId"),)))
        self.assertIsInstance(run.terminal, DeliveredState)
        self.assertEqual(run.terminal.result, "ExprId")
        self.assertEqual(
            run.events,
            ("interception_enter", "handler_return", "deliver_proven"),
        )

    def test_handler_return_is_bounded_by_selected_arm_not_site(self):
        # StmtId <: Result (Site) but not <: ExprId (selected Arm).
        run = run_to_terminal(make_spec((ReturnType("StmtId"),)))
        self.assertIsNone(run.terminal)
        self.assertIn("HANDLER_RETURN_EXCEEDS_HANDLER_BOUND", run.refused)

    def test_replacement_arguments_outside_source_arm_are_ill_typed(self):
        run = run_to_terminal(make_spec((Proceed(("Node",)), ReturnLast())))
        self.assertIn(
            "HANDLER_PROCEED_ARGUMENTS_OUTSIDE_SOURCE_ARM",
            run.refused,
        )

    def test_empty_handler_program_is_not_typable(self):
        run = run_to_terminal(make_spec(()))
        self.assertIn("HANDLER_PROGRAM_EMPTY", run.refused)

    def test_built_events_satisfy_the_mechanized_record_fields(self):
        for label, event in labeled_events():
            with self.subTest(label=label):
                self.assertEqual(event_well_formed(event), ())

    def test_forged_proven_event_without_result_fact_is_not_well_formed(self):
        event = event_of(make_spec((ReturnLast(),)))
        forged = dataclasses.replace(
            event,
            site=dataclasses.replace(event.site, result="StmtId"),
        )
        self.assertIn(
            "EVENT_PROVEN_RESULT_FACT_MISSING",
            event_well_formed(forged),
        )


class ExposedArmSelectionTests(unittest.TestCase):
    def test_mapped_handler_bound_is_exposed_arm_not_mapped_site(self):
        example = canonical_site_only_counterexample()
        spec = mapped_spec((Proceed(), ReturnType("BoxExprId")))
        event = event_of(spec)

        self.assertEqual(event.exposed.arm_id, exposed_arm_id("add-expr"))
        self.assertEqual(event.exposed.result, "BoxExprId")
        self.assertEqual(event.source.arm_id, "add-expr")
        self.assertEqual(event.source.result, "ExprId")
        self.assertEqual(handler_result_bound(event), "BoxExprId")
        self.assertEqual(
            event.exposed.result,
            example.mapping.apply(event.source.result),
        )
        self.assertNotEqual(
            handler_result_bound(event),
            example.mapping.apply(example.cert.result_bound),
        )

        run = run_to_terminal(spec)
        self.assertIsInstance(run.terminal, DeliveredState)
        self.assertEqual(run.terminal.result, "BoxExprId")
        self.assertTrue(run.invariant_holds)

    def test_exposed_selection_is_image_of_source_selection_for_identity_fa(self):
        example = canonical_site_only_counterexample()
        for exact in example.exposed_cert.domain(example.graph):
            with self.subTest(arguments=exact.arguments):
                self.assertTrue(
                    result_only_selection_is_image_of_source_selection(
                        example.surface,
                        exact,
                    )
                )

    def test_continuation_result_is_typed_at_source_arm(self):
        event = event_of(mapped_spec((Proceed(), ReturnLast())))
        typing = program_well_typed(
            event,
            None,
            (Proceed(), ReturnLast()),
        )
        self.assertFalse(typing.ok)
        self.assertIn("HANDLER_RETURN_LAST_EXCEEDS_HANDLER_BOUND", typing.reasons)

        run = run_to_terminal(mapped_spec((Proceed(), ReturnLast())))
        self.assertIsNone(run.terminal)
        self.assertIn("HANDLER_RETURN_LAST_EXCEEDS_HANDLER_BOUND", run.refused)

    def test_identity_program_typable_iff_source_result_below_exposed(self):
        for label, event in labeled_events():
            if event.proceed_arguments(Proceed()) is None:
                # Under a non-identity FA the identity program must lower
                # the caller arguments explicitly; see the thunk test.
                continue
            with self.subTest(label=label):
                typable = program_well_typed(
                    event,
                    None,
                    IDENTITY_PROGRAM.instructions,
                ).ok
                self.assertEqual(
                    typable,
                    event.graph.is_subtype(
                        event.source.result,
                        event.exposed.result,
                    ),
                )

    def test_proven_mapped_site_must_be_on_exposed_surface(self):
        example = canonical_site_only_counterexample()
        proven = run_to_terminal(
            mapped_spec((ReturnType("BoxExprId"),), cert=example.cert)
        )
        self.assertIsNone(proven.terminal)
        self.assertIn("RESULT_WIDENING", proven.refused)

        checked = run_to_terminal(
            mapped_spec(
                (ReturnType("BoxExprId"),),
                cert=example.cert,
                mode=SiteMode.CHECKED,
            )
        )
        self.assertIsInstance(checked.terminal, BoundaryRejectedState)
        self.assertEqual(checked.terminal.result, "BoxExprId")
        self.assertTrue(checked.invariant_holds)

    def test_nonidentity_argument_map_needs_explicit_source_arguments(self):
        world, _, _, exact = thunk_example()
        event = event_of(thunk_spec((ReturnLast(),)))
        self.assertEqual(event.exposed.arguments, ("ThunkExpr",))
        self.assertEqual(event.source.arguments, ("Expr",))
        self.assertEqual(event.source.arm_id, "add-expr")

        # XFORM-NO-SOURCE-PRESELECT: the mapped caller value cannot select a
        # source arm; only the exposed route set admits it.
        self.assertFalse(
            proceed_select(
                world,
                event.source,
                target_receiver="Builder",
                arguments=exact.arguments,
            ).ok
        )

        bare = run_to_terminal(thunk_spec((Proceed(), ReturnLast())))
        self.assertIn("HANDLER_PROCEED_NEEDS_SOURCE_ARGUMENTS", bare.refused)

        lowered = run_to_terminal(
            thunk_spec((Proceed(("Expr",)), ReturnLast()))
        )
        self.assertIsInstance(lowered.terminal, DeliveredState)
        self.assertEqual(lowered.terminal.result, "ExprId")

    def test_inadmissible_mapped_route_set_refuses_proxy_construction(self):
        example = canonical_site_only_counterexample()
        collapsing = ArmTransform.result_only(
            TypeMap(
                (
                    ("Result", "BoxExprId"),
                    ("ExprId", "BoxResult"),
                    ("StmtId", "BoxStmtId"),
                )
            )
        )
        run = run_to_terminal(
            make_spec(
                (ReturnLast(),),
                example=example,
                cert=example.exposed_cert,
                transform=collapsing,
            )
        )
        self.assertIn("XFORM_EXPOSED_ROUTE_SET_NOT_ADMITTED", run.refused)


class SiteModeTests(unittest.TestCase):
    def test_checked_site_delivers_after_boundary_check(self):
        run = run_to_terminal(
            make_spec(
                (Proceed(), ReturnLast()),
                cert=claimed_expr_site_cert(),
                mode=SiteMode.CHECKED,
            )
        )
        self.assertEqual(run.events[-1], "deliver_checked")
        self.assertIsInstance(run.terminal, DeliveredState)
        self.assertEqual(run.terminal.result, "ExprId")

    def test_checked_site_rejection_is_still_inside_exposed_arm(self):
        run = run_to_terminal(
            make_spec(
                (Proceed(), ReturnLast()),
                cert=claimed_expr_site_cert(),
                mode=SiteMode.CHECKED,
                exact=STMT,
            )
        )
        self.assertEqual(run.events[-1], "boundary_reject")
        self.assertIsInstance(run.terminal, BoundaryRejectedState)
        rejected = run.terminal
        graph = rejected.event.graph
        self.assertEqual(rejected.result, "StmtId")
        self.assertTrue(
            graph.is_subtype(rejected.result, rejected.event.exposed.result)
        )
        self.assertFalse(
            graph.is_subtype(rejected.result, rejected.event.site.result)
        )
        self.assertTrue(run.invariant_holds)

    def test_proven_construction_of_claimed_site_is_refused(self):
        run = run_to_terminal(
            make_spec(
                (Proceed(), ReturnLast()),
                cert=claimed_expr_site_cert(),
                exact=STMT,
            )
        )
        self.assertIsNone(run.terminal)
        self.assertIn("RESULT_WIDENING", run.refused)

    def test_proven_events_never_boundary_reject(self):
        proven = tuple(
            (label, event)
            for label, event in labeled_events()
            if event.mode is SiteMode.PROVEN
        )
        report = sweep(proven)
        self.assertTrue(report.ok, report.findings[:3])
        self.assertGreater(report.delivered, 0)
        self.assertEqual(report.rejected, 0)


class RatifiedSweepTests(unittest.TestCase):
    def test_preservation_progress_termination_over_all_programs(self):
        report = sweep(labeled_events(), max_length=3)
        self.assertTrue(report.ok, report.findings[:3])
        self.assertEqual(report.events, 11)
        self.assertGreater(report.admitted, 0)
        self.assertGreater(report.delivered, 0)
        self.assertGreater(report.rejected, 0)

    def test_every_terminal_is_inside_arm_and_site_or_checked_rejection(self):
        for label, event in labeled_events():
            for program in (
                IDENTITY_PROGRAM,
                HandlerProgram((ReturnType(event.exposed.result),)),
            ):
                if not program_well_typed(
                    event, None, program.instructions
                ).ok:
                    continue
                checked = explore(event, program)
                with self.subTest(label=label, program=program):
                    self.assertTrue(checked.ok, checked.violations)
                    for state in checked.terminals:
                        graph = event.graph
                        self.assertTrue(
                            graph.is_subtype(state.result, event.exposed.result)
                        )
                        if isinstance(state, DeliveredState):
                            self.assertTrue(
                                graph.is_subtype(state.result, event.site.result)
                            )
                        else:
                            self.assertIs(event.mode, SiteMode.CHECKED)

    def test_identity_handler_is_transparent_for_plain_events(self):
        for label, event in labeled_events():
            if not event.plain:
                continue
            with self.subTest(label=label):
                self.assertEqual(
                    reachable_returned_results(event, IDENTITY_PROGRAM),
                    direct_target_results(event),
                )
                self.assertTrue(direct_target_results(event))


class MutationControlTests(unittest.TestCase):
    """Model equivalents of mutation-controls.log M1-M4 plus the bypass rule.

    A mutant is rejected when the ratified reference invariant
    (``well_typed_control`` with fixed Returned/Delivered/BoundaryRejected
    conditions) finds a preservation or terminal violation.
    """

    def assert_killed(self, rules, expected_labels):
        ratified = sweep(labeled_events(rules), RATIFIED_RULES)
        self.assertTrue(ratified.ok)
        report = sweep(labeled_events(rules), rules)
        self.assertFalse(report.ok)
        self.assertTrue(
            report.kinds() <= {"PRESERVATION", "TERMINAL_ILL_TYPED"},
            report.kinds(),
        )
        self.assertEqual(
            {finding.label for finding in report.findings},
            set(expected_labels),
        )
        return report

    def test_m1_proven_delivery_at_checked_sites_is_rejected(self):
        report = self.assert_killed(
            M1_PROVEN_DELIVERY_AT_CHECKED_SITES,
            {
                "plain-checked-stmt",
                "mapped-checked-source-site",
                "mapped-checked-narrow-site",
            },
        )
        for finding in report.findings:
            self.assertIsInstance(finding.violation.state, DeliveredState)
            if finding.violation.kind == "PRESERVATION":
                self.assertEqual(finding.violation.detail, "deliver_unchecked")

    def test_m2_site_only_handler_bound_is_rejected(self):
        report = self.assert_killed(
            M2_SITE_ONLY_HANDLER_BOUND,
            {
                "plain-proven-expr",
                "plain-proven-stmt",
                "plain-checked-stmt",
                "mapped-proven-expr",
                "mapped-proven-stmt",
                "mapped-checked-source-site",
                "mapped-checked-narrow-site",
                "thunk-proven",
                "thunk-checked",
            },
        )
        self.assertTrue(
            any(
                isinstance(finding.violation.state, ReturnedState)
                and finding.violation.state.result == "BoxResult"
                for finding in report.findings
            )
        )

    def test_m3_continuation_typed_at_exposed_result_is_rejected(self):
        report = self.assert_killed(
            M3_CONTINUATION_AT_EXPOSED_RESULT,
            {
                "mapped-proven-expr",
                "mapped-proven-stmt",
                "mapped-checked-source-site",
                "mapped-checked-narrow-site",
            },
        )
        self.assertTrue(
            any(
                isinstance(finding.violation.state, HandlerState)
                and finding.violation.detail == "target_return"
                for finding in report.findings
            )
        )

    def test_m4_proven_site_without_result_fact_is_rejected(self):
        spec = make_spec(
            (Proceed(), ReturnLast()),
            cert=claimed_expr_site_cert(),
            exact=STMT,
        )
        self.assertFalse(build_event(spec).ok)
        event = event_of(spec, M4_PROVEN_SITE_WITHOUT_RESULT_FACT)
        self.assertIs(event.mode, SiteMode.PROVEN)
        self.assertIn("EVENT_PROVEN_RESULT_FACT_MISSING", event_well_formed(event))

        checked = explore(event, IDENTITY_PROGRAM)
        self.assertFalse(checked.ok)
        self.assertTrue(
            any(
                isinstance(violation.state, DeliveredState)
                and violation.state.result == "StmtId"
                for violation in checked.violations
            )
        )

    def test_m5_pre_ratification_final_bypass_is_rejected(self):
        example = canonical_site_only_counterexample()
        finality = FinalityIndex.all_arms_final(example.world)

        plain = pre_ratification_final_bypass_run(
            make_spec((ReturnType("ExprId"),), finality=finality)
        )
        self.assertFalse(plain.mediated)

        mapped = pre_ratification_final_bypass_run(
            mapped_spec((ReturnType("BoxExprId"),), finality=finality)
        )
        self.assertFalse(mapped.mediated)
        self.assertFalse(mapped.invariant_holds)
        self.assertEqual(mapped.terminal.result, "ExprId")


def pre_ratification_final_bypass_run(spec):
    """Mutant: the removed ``Step_StubFinal`` rule, for controls only.

    It classifies the ordinary entry-target selection by finality and returns
    the target result directly to the caller, skipping the handler.
    """

    event = event_of(spec)
    selected = proceed_select(
        spec.target_world,
        event.source,
        target_receiver=spec.target_receiver,
        arguments=event.proceed_arguments(Proceed()),
    )
    assert selected.ok and selected.target_arm is not None
    route = RouteKey(spec.target_receiver, event.source.selector)
    if not spec.finality.is_final(route, selected.target_arm.arm_id):
        return run_to_terminal(spec)
    delivered = DeliveredState(event, selected.target_arm.result)
    return MachineRun(
        event,
        delivered,
        ("final_bypass", "target_return_to_caller"),
        well_typed_control(delivered),
        2,
    )


class SiteOnlyOperationalTests(unittest.TestCase):
    """Operational TI-N1 (TypedInterceptionSiteOnlyMachine.v)."""

    def test_site_only_bound_admits_mixed_box_that_arm_bound_rejects(self):
        example = canonical_site_only_counterexample()
        event = event_of(mapped_spec((ReturnType("BoxResult"),)))
        program = (ReturnType("BoxResult"),)

        self.assertTrue(
            program_well_typed(event, None, program, M2_SITE_ONLY_HANDLER_BOUND).ok
        )
        self.assertFalse(program_well_typed(event, None, program).ok)

        # Run anyway: the proven site delivers the mixed box unchecked.
        run = run_event(event, HandlerProgram(program))
        self.assertEqual(run.events[-1], "deliver_proven")
        self.assertEqual(run.terminal.result, "BoxResult")
        self.assertFalse(run.invariant_holds)

        # BoxResult is outside every exposed arm result the site can reach.
        analysis = analyze_transformed_caller_result_representation(
            example.surface,
            example.exposed_cert,
            "BoxResult",
        )
        self.assertEqual(analysis.semantic_bounds, ("BoxExprId", "BoxStmtId"))
        self.assertIn("BoxResult", analysis.spurious_types)


class FinalRouteNegativeControlTests(unittest.TestCase):
    """FINAL-INHERITANCE-ONLY / PROXY-FINAL-MEDIATED (former bypass controls)."""

    def test_final_target_arm_still_enters_handler(self):
        example = canonical_site_only_counterexample()
        finality = FinalityIndex(((example.source_entry.key, "add-expr"),))
        spec = make_spec((ReturnType("ExprId"),), finality=finality)

        run = run_to_terminal(spec)
        self.assertTrue(run.mediated)
        self.assertIn("handler_return", run.events)
        self.assertIsInstance(run.terminal, DeliveredState)

    def test_finality_metadata_does_not_change_any_run(self):
        example = canonical_site_only_counterexample()
        finality = FinalityIndex.all_arms_final(example.world)
        cases = (
            make_spec((Proceed(), ReturnLast())),
            make_spec((Proceed(), ReturnLast()), exact=STMT),
            mapped_spec((Proceed(), ReturnType("BoxExprId"))),
            make_spec(
                (Proceed(), ReturnLast()),
                cert=claimed_expr_site_cert(),
                mode=SiteMode.CHECKED,
                exact=STMT,
            ),
        )
        for spec in cases:
            with self.subTest(spec=spec.exact_call):
                plain = run_to_terminal(spec)
                final = run_to_terminal(
                    dataclasses.replace(spec, finality=finality)
                )
                self.assertTrue(final.mediated)
                self.assertEqual(plain.events, final.events)
                self.assertEqual(
                    type(plain.terminal),
                    type(final.terminal),
                )
                self.assertEqual(plain.terminal.result, final.terminal.result)

    def test_final_target_more_specific_than_source_arm_is_mediated(self):
        example = canonical_site_only_counterexample()
        broad = example.source_entry.arms[0]
        source_world = DispatchWorld(
            graph=example.graph,
            entries=(RouteEntry(example.source_entry.key, (broad,)),),
        )
        spec = make_spec(
            (Proceed(), ReturnLast()),
            example=example,
            source_world=source_world,
            finality=FinalityIndex(((example.source_entry.key, "add-expr"),)),
        )
        run = run_to_terminal(spec)
        self.assertTrue(run.mediated)
        self.assertEqual(run.event.source.arm_id, "add-node")
        self.assertIn("proceed_select", run.events)
        self.assertEqual(run.terminal.result, "ExprId")

    def test_mapped_final_route_is_transformed_not_returned_raw(self):
        example = canonical_site_only_counterexample()
        finality = FinalityIndex.all_arms_final(example.world)
        run = run_to_terminal(
            mapped_spec((Proceed(), ReturnType("BoxExprId")), finality=finality)
        )
        self.assertTrue(run.mediated)
        self.assertEqual(run.terminal.result, "BoxExprId")
        self.assertTrue(run.invariant_holds)


class StackTests(unittest.TestCase):
    def outer(self, instructions=(Proceed(), ReturnLast()), **kwargs):
        return make_spec(instructions, **kwargs)

    def inner(self, instructions=(Proceed(), ReturnLast()), **kwargs):
        kwargs.setdefault("cert", expr_arm_site_cert())
        return make_spec(instructions, **kwargs)

    def test_two_layer_stack_unwinds_inner_result_to_outer_handler(self):
        built = start_stack((self.outer(), self.inner()))
        self.assertTrue(built.ok, built.reasons)
        state = built.state
        self.assertTrue(stack_state_invariant(state))
        self.assertEqual(state.events[1].site.result, state.events[0].source.result)

        events = []
        while True:
            outcome = stack_step(state)
            if not outcome.advanced:
                break
            events.append(outcome.event)
            state = outcome.state
            self.assertTrue(stack_state_invariant(state))

        self.assertEqual(
            events,
            [
                "interception_enter",
                "stack_proceed_enter_inner",
                "interception_enter",
                "proceed_select",
                "target_return",
                "handler_return_last",
                "deliver_proven",
                "stack_return_to_outer_handler",
                "handler_return_last",
                "deliver_proven",
            ],
        )
        self.assertIsInstance(state.active, DeliveredState)
        self.assertEqual(state.depth, 0)
        self.assertEqual(state.continuations, ())
        self.assertEqual(state.active.result, "ExprId")

    def test_three_layer_stack_unwinds_through_every_suspended_handler(self):
        run = run_stack_to_terminal(
            (self.outer(), self.inner(), self.inner())
        )
        self.assertTrue(run.invariant_holds)
        self.assertIsInstance(run.terminal.active, DeliveredState)
        self.assertEqual(run.terminal.active.result, "ExprId")
        self.assertEqual(run.terminal.continuations, ())
        self.assertEqual(run.events.count("stack_proceed_enter_inner"), 2)
        self.assertEqual(run.events.count("stack_return_to_outer_handler"), 2)
        self.assertEqual(run.events.count("interception_enter"), 3)

    def test_inner_site_must_be_outer_source_arm_not_original_site(self):
        run = run_stack_to_terminal(
            (self.outer(), self.inner(cert=canonical_site_only_counterexample().cert))
        )
        self.assertIsNone(run.terminal)
        self.assertIn("STACK_ARGUMENTS_NOT_OUTER_ARM", run.refused)
        self.assertIn("STACK_RESULT_NOT_OUTER_ARM", run.refused)

    def test_inner_site_must_not_reconstruct_generic(self):
        cert = dataclasses.replace(
            expr_arm_site_cert(),
            generic_descriptor="re-inferred",
        )
        run = run_stack_to_terminal((self.outer(), self.inner(cert=cert)))
        self.assertIn("STACK_GENERIC_NOT_OUTER_ARM", run.refused)

    def test_inner_site_must_be_proven(self):
        run = run_stack_to_terminal(
            (self.outer(), self.inner(mode=SiteMode.CHECKED))
        )
        self.assertIn("STACK_INNER_SITE_NOT_PROVEN", run.refused)

    def test_same_surface_stack_refuses_transformed_layers(self):
        example = canonical_site_only_counterexample()
        run = run_stack_to_terminal(
            (
                self.outer(),
                self.inner(
                    (ReturnType("BoxExprId"),),
                    transform=example.arm_transform,
                ),
            )
        )
        self.assertIn("STACK_TRANSFORMED_HANDOFF_OUT_OF_SCOPE", run.refused)

    def test_stack_proceed_arguments_must_match_inner_exact_call(self):
        run = run_stack_to_terminal(
            (
                self.outer((Proceed(("Expr",)), ReturnLast())),
                self.inner((ReturnType("ExprId"),), exact=STMT),
            )
        )
        self.assertIn("STACK_EXACT_ARGUMENTS_NOT_PROCEED_ARGUMENTS", run.refused)

    def test_forged_inner_delivery_wider_than_outer_source_arm_breaks_invariant(self):
        built = start_stack((self.outer(), self.inner()))
        state = built.state
        outer_event, inner_event = state.events
        forged = StackMachineState(
            events=state.events,
            depth=1,
            active=DeliveredState(inner_event, "Result"),
            continuations=(
                StackContinuation(0, outer_event, (ReturnLast(),)),
            ),
        )
        self.assertFalse(stack_state_invariant(forged))


if __name__ == "__main__":
    unittest.main()
