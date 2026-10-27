from testkit import Harness
import toml_tests.value_test as ValueTest
import toml_tests.document_test as DocumentTest

let harness = Harness.new()
harness.register(ValueTest.suite)
harness.register(DocumentTest.suite)
harness.run
