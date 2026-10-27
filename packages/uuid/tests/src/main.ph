from testkit import Harness
import uuid_tests.representation_test as RepresentationTest
import uuid_tests.sha1_test as Sha1Test
import uuid_tests.generation_test as GenerationTest
import uuid_tests.typed_test as TypedTest

let harness = Harness.new()
harness.register(RepresentationTest.suite)
harness.register(Sha1Test.suite)
harness.register(GenerationTest.suite)
harness.register(TypedTest.suite)
harness.run
