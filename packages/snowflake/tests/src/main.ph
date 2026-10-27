from testkit import Harness
import snowflake_tests.layout_test as LayoutTest
import snowflake_tests.typed_test as TypedTest
import snowflake_tests.conversion_test as ConversionTest

let harness = Harness.new()
harness.register(LayoutTest.suite)
harness.register(TypedTest.suite)
harness.register(ConversionTest.suite)
harness.run
