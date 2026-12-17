"""Small deterministic controls for weighted main-thread sample folding."""
import unittest
from attribute_samples import attribute

class AttributionTests(unittest.TestCase):
    def test_nested_inclusive_and_exclusive(self):
        source = """Call graph:
    5 Thread_1 DispatchQueue_1: com.apple.main-thread (serial)
    + 5 root
    +   3 capture_intercepted_call_inner
    +   ! 2 typing::relation::subtype
    +   ! : 1 RuntimeTypes::new
    +   1 resume_interception
    5 Thread_2 DispatchQueue_2: worker
    + 5 capture_intercepted_call_inner
Total number in stack
"""
        result = attribute(source)
        self.assertEqual(result["main_thread_samples"], 5)
        self.assertEqual(result["exclusive"], {"capture": 3, "continuation_resume": 1, "other": 1})
        self.assertEqual(result["inclusive"]["semantic_subtype"], 2)
        self.assertEqual(result["capture_exclusive_subphases"], {"subtype_adapter": 1, "subtype_other": 1, "other_capture": 1})

    def test_invalid_parent_counts(self):
        source = """Call graph:
    2 Thread_1 DispatchQueue_1: com.apple.main-thread (serial)
    + 2 root
    +   3 capture_intercepted_call_inner
Total number in stack
"""
        with self.assertRaises(ValueError):
            attribute(source)

    def test_incomplete_root(self):
        source = """Call graph:
    2 Thread_1 DispatchQueue_1: com.apple.main-thread (serial)
    + 1 root
Total number in stack
"""
        with self.assertRaises(ValueError):
            attribute(source)

if __name__ == "__main__":
    unittest.main()
