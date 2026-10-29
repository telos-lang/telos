from testkit import Harness
import nanoid_tests.basic_test as BasicTest
import nanoid_tests.alphabets_test as AlphabetsTest
import nanoid_tests.boundaries_test as BoundariesTest
import nanoid_tests.error_handling_test as ErrorHandlingTest
import nanoid_tests.distribution_test as DistributionTest
import nanoid_tests.typed_ids_test as TypedIdsTest

let harness = Harness.new()
harness.register(BasicTest.suite)
harness.register(AlphabetsTest.suite)
harness.register(BoundariesTest.suite)
harness.register(ErrorHandlingTest.suite)
harness.register(DistributionTest.suite)
harness.register(TypedIdsTest.suite)
harness.run
