#!/usr/bin/env python3
"""The label of the app an issue is about, from what was picked under "Where?" in the form.

Reads the text of the issue from BODY and prints the label, or nothing. Anyone can write that text, so only
a name on the list below ever comes out. .github/workflows/label.yml puts it on the issue.
"""
import os
import re

APPS = ["Redline", "RustDU", "Hangar", "Ignition", "Spare", "Relay", "Scout", "Lookout", "Seatbelt", "Contain",
        "Pitstop", "AI mode"]


def label(body):
    picked = re.search(r"^### Where\?\s*\n+([^\n]+)", body.replace("\r\n", "\n"), re.M)
    picked = picked.group(1).strip() if picked else ""
    if picked.startswith("Patina itself"):
        return "app: Patina"
    return f"app: {picked}" if picked in APPS else ""


if __name__ == "__main__":
    print(label(os.environ.get("BODY", "")))
