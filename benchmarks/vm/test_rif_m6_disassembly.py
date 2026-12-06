"""Test conservative instruction normalization without a guest or Mach-O build."""
import runpy
from pathlib import Path
import unittest

normalize = runpy.run_path(str(Path(__file__).with_name('rif-m6-disassembly.py')))['normalized']


class NormalizeTests(unittest.TestCase):
    def test_internal_branch_is_not_erased(self):
        self.assertEqual(normalize(0x14000002, 0x1000, 0x1000, 0x1100), (0x14000002, None))
        self.assertNotEqual(normalize(0x14000002, 0x1000, 0x1000, 0x1100),
                            normalize(0x14000003, 0x1000, 0x1000, 0x1100))

    def test_external_call_keeps_opcode_and_target_record(self):
        self.assertEqual(normalize(0x94000100, 0x1000, 0x1000, 0x1100), (0x94000000, ('external_bl', 0x1400)))
        self.assertEqual(normalize(0x17ffff00, 0x1000, 0x1000, 0x1100), (0x14000000, ('external_b', 0xc00)))

    def test_adrp_keeps_destination_register(self):
        self.assertEqual(normalize(0xb000000a, 0x1234, 0x1000, 0x2000), (0x9000000a, ('adrp', 0x2000)))
        self.assertNotEqual(normalize(0xb000000a, 0x1234, 0x1000, 0x2000)[0],
                            normalize(0xb000000b, 0x1234, 0x1000, 0x2000)[0])

    def test_data_arithmetic_and_conditional_branch_remain_exact(self):
        for word in (0x91000529, 0x9124394a, 0xf9400008, 0x540000c3, 0x10000088):
            self.assertEqual(normalize(word, 0x1000, 0x1000, 0x1100), (word, None))


if __name__ == '__main__':
    unittest.main()
