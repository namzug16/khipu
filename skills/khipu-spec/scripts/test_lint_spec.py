#!/usr/bin/env python3
"""Self-check for lint_spec.py. Run: python3 scripts/test_lint_spec.py"""

import pathlib
import shutil
import tempfile

from lint_spec import find_convention_problems

EXAMPLE_DIR = pathlib.Path(__file__).resolve().parent.parent / "assets" / "example"

assert find_convention_problems(str(EXAMPLE_DIR)) == [], "the example must obey the conventions"

with tempfile.TemporaryDirectory() as temporary_dir:
    broken_dir = pathlib.Path(temporary_dir) / "spec"
    shutil.copytree(EXAMPLE_DIR, broken_dir)
    with open(broken_dir / "features/notes/notes.mmd", "a") as notes_diagram:
        notes_diagram.write("    feature_notes --> stray_node[Stray]\n")
    with open(broken_dir / "domain/entities.mmd", "a") as entities_diagram:
        entities_diagram.write("    entity_orphan[Orphan]\n")

    problems = "\n".join(find_convention_problems(str(broken_dir)))
    assert "'stray_node' has no known prefix" in problems, problems
    assert "feature_notes -> stray_node has label None" in problems, problems
    assert "'entity_orphan' is not reachable from 'app'" in problems, problems
    assert "'entity_orphan' has no Markdown" in problems, problems

print("ok")
