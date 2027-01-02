"""python3 scripts/test_issue_label.py: the label an issue gets, and that its text cannot choose another."""
import pathlib
import re
import unittest

from issue_label import APPS, label

FORMS = pathlib.Path(__file__).parent.parent / ".github" / "ISSUE_TEMPLATE"


class Label(unittest.TestCase):
    def test_what_was_picked(self):
        self.assertEqual(label("### What happened?\n\nIt stops.\n\n### Where?\n\nRelay\n\n### Your Mac\n\n_No response_"), "app: Relay")
        self.assertEqual(label("### Where?\r\n\r\nPatina itself (window, themes, updates, Apps)\r\n"), "app: Patina")

    def test_nothing_else_comes_out(self):
        for body in ["", "no form", "### Where?\n\nI do not know", "### Where?\n\n$(id)", "### Where?\n\nRelay; rm -rf /"]:
            self.assertEqual(label(body), "", body)

    def test_the_forms_offer_what_is_known_here(self):
        for form in ["report.yml", "idea.yml"]:
            options = re.search(r"options:\n((?: +- .+\n)+)", (FORMS / form).read_text()).group(1)
            offered = [line.strip()[2:] for line in options.splitlines()]
            self.assertEqual(offered[1:-1], APPS, form)


if __name__ == "__main__":
    unittest.main()
