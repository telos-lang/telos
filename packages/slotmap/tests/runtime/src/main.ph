from testkit import Harness
import slotmap_tests.basic_test as BasicTest
import slotmap_tests.dense_test as DenseTest

let harness = Harness.new()
harness.register(BasicTest.suite)
harness.register(DenseTest.suite)
harness.run
