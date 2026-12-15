"""Check the sync inventory with synthetic git tree IDs."""

import io
import unittest
from contextlib import redirect_stdout

import upstream_delta


def inventory(old, new):
    output = io.StringIO()
    with redirect_stdout(output):
        upstream_delta.report_changes(old, new)
    return output.getvalue()


class InventoryTests(unittest.TestCase):
    def test_review_follows_parent_across_trees_and_removals(self):
        old = {
            "ClipOnly3": {"LinuxVST/src": "1", "MacAU": "2"},
            "Mackity": {"LinuxVST/src": "3", "MacSignedAU": "4"},
            "Slew4": {"MacAU": "5"},
        }
        new = {
            "ClipOnly3": {"LinuxVST/src": "6", "MacAU": "7"},
            "Mackity": {"LinuxVST/src": "3", "MacSignedAU": "8"},
        }
        report = inventory(old, new)
        self.assertIn("ClipOnly3\tVST -> VST\tLinuxVST/src, MacAU\tReview rsClipOnly3Mod", report)
        self.assertIn("Mackity\tVST -> VST\tMacSignedAU\tReview rsMadoggy", report)
        self.assertIn("Slew4\tAU -> absent\tMacAU\tReview rsSlew4Mod", report)
        self.assertEqual(report.count("Review rs"), 3)
        self.assertIn("LinuxVST/src: 2 -> 2", report)

    def test_unchanged_parents_and_similar_names_have_no_review(self):
        old = {"Slew4": {"MacAU": "1"}}
        new = {**old, "Slew": {"MacAU": "2"}}
        report = inventory(old, new)
        self.assertNotIn("Review rs", report)
        self.assertIn("Slew\tabsent -> AU\tMacAU", report)


if __name__ == "__main__":
    unittest.main()
