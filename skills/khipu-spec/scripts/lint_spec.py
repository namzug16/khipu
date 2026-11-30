#!/usr/bin/env python3
"""Check a Khipu spec workspace against the khipu-spec conventions (assets/AGENTS.md).

Usage: lint_spec.py SPEC_DIR
Exit code 0 when the workspace obeys the conventions, 1 when it does not.
Needs `kh` on PATH. Run `kh validate` first: graph errors stop this check.
"""

import json
import subprocess
import sys

NODE_PREFIXES = (
    "feature_", "action_", "state_", "error_", "screen_", "entity_",
    "rule_", "interface_", "integration_", "system_", "unknown_",
)
PREFIXES_THAT_NEED_MARKDOWN = (
    "feature_", "screen_", "entity_", "rule_", "interface_",
    "integration_", "system_", "unknown_",
)
EDGE_LABELS = {
    "contains", "provides", "requires", "triggers", "transitions_to",
    "navigates_to", "reads", "writes", "enforces", "integrates_with",
    "on_success", "on_failure", "has_one", "has_many",
}


def run_kh(spec_dir, *arguments):
    result = subprocess.run(
        ["kh", "--dir", spec_dir, *arguments], capture_output=True, text=True
    )
    if result.returncode != 0:
        sys.exit(f"kh {' '.join(arguments)} failed:\n{result.stderr}")
    return json.loads(result.stdout)


def find_convention_problems(spec_dir):
    nodes = run_kh(spec_dir, "nodes")["nodes"]
    node_ids = {node["id"] for node in nodes}
    if "app" not in node_ids:
        return ["the root node 'app' does not exist"]

    # Edges of nodes that are not reachable are not checked; those nodes are reported anyway.
    reachable_from_app = run_kh(
        spec_dir, "subgraph", "app", "--direction", "out", "--depth", str(len(node_ids))
    )
    reachable_node_ids = {node["id"] for node in reachable_from_app["nodes"]}

    problems = []
    for node in nodes:
        node_id = node["id"]
        where = f"{node['definition']['file']}:{node['definition']['line']}"
        if node_id != "app" and not node_id.startswith(NODE_PREFIXES):
            problems.append(f"{where} node '{node_id}' has no known prefix")
        if node_id not in reachable_node_ids:
            problems.append(f"{where} node '{node_id}' is not reachable from 'app'")
        if (node_id == "app" or node_id.startswith(PREFIXES_THAT_NEED_MARKDOWN)) and not node["expansions"]:
            problems.append(f"{where} node '{node_id}' has no Markdown (%% @doc)")
    for edge in reachable_from_app["edges"]:
        if edge["label"] not in EDGE_LABELS:
            where = f"{edge['source']['file']}:{edge['source']['line']}"
            problems.append(
                f"{where} edge {edge['from']} -> {edge['to']} has label {edge['label']!r}, not one from the vocabulary"
            )
    return problems


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    spec_dir = sys.argv[1]
    problems = find_convention_problems(spec_dir)
    for problem in problems:
        print(problem)
    open_questions = [node["id"] for node in run_kh(spec_dir, "find", "unknown_")["nodes"]]
    print(f"{len(problems)} problem(s), {len(open_questions)} open question(s) (unknown_ nodes)")
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
