// Explicit registration: every suite is listed here and run by the harness.
from testkit import Harness
import parse_tests.core.basic_test as BasicTest
import parse_tests.core.choice_test as ChoiceTest
import parse_tests.core.errors_test as ErrorsTest
import parse_tests.core.list_source_snapshot_test as ListSourceSnapshotTest
import parse_tests.core.recursion_test as RecursionTest
import parse_tests.core.repeat_test as RepeatTest
import parse_tests.core.semantic_test as SemanticTest
import parse_tests.core.sequence_test as SequenceTest
import parse_tests.core.source_test as SourceTest
import parse_tests.expr.operators_test as OperatorsTest
import parse_tests.clients.dsl_test as DslTest
import parse_tests.clients.toml_test as TomlTest
import parse_tests.clients.mini_toml_test as MiniTomlTest

let harness = Harness.new()
harness.register(BasicTest.suite)
harness.register(ChoiceTest.suite)
harness.register(ErrorsTest.suite)
harness.register(ListSourceSnapshotTest.suite)
harness.register(RecursionTest.suite)
harness.register(RepeatTest.suite)
harness.register(SemanticTest.suite)
harness.register(SequenceTest.suite)
harness.register(SourceTest.suite)
harness.register(OperatorsTest.suite)
harness.register(DslTest.suite)
harness.register(TomlTest.suite)
harness.register(MiniTomlTest.suite)
harness.run
