---
name: khipu-spec
description: Make, update or use a technology-independent specification of an application as a Khipu knowledge graph (Mermaid .mmd plus Markdown, queried with the `kh` CLI). Use when the user wants to reverse engineer an app into a spec, document what an app does, do specification-driven development, keep a spec in sync after code changes, or rebuild/port/migrate/rewrite an app in a different language or framework from its spec. Also use when a repository has a spec/ directory with an `app` node and an AGENTS.md that mentions Khipu.
---

# Khipu spec

This skill makes a specification of an application that does not depend on a technology. The specification is a Khipu workspace: Mermaid files give the nodes and relations, Markdown files give the details.
With the specification, an agent can make the same application again with a different technology.

There are three workflows:

| The user wants to | Workflow |
|---|---|
| Make a specification from an existing repository | A. Generate |
| Make the specification agree with changed code | B. Update |
| Make the application from the specification | C. Implement |

## Before you start

1. Make sure that `kh` is installed: `kh --version`. If it is not installed, stop and tell the user to install Khipu.
2. Run `kh agent` and `kh conventions`. Read both.
3. Read `assets/AGENTS.md` in this skill. It contains all of the conventions: node prefixes, edge vocabulary, layout and Markdown templates. Obey it exactly.
4. Look at `assets/example/`. It is a small valid workspace.

The default specification directory is `spec/` at the repository root. Use a different directory only if the user gives one. In this file, `SPEC` means that directory and `SKILL` means the directory of this skill.

## A. Generate

Do the phases in sequence. Do not start a phase before the previous phase is complete.

### A1. Discovery

Read the repository. Do not write the specification yet. Find:

- The features, from the point of view of a user.
- The screens, the routes, the commands or the endpoints.
- The domain entities and where the application stores them.
- The external systems: APIs, services, devices, other applications.
- The public interfaces that other programs use: HTTP APIs, CLI commands, file formats, events.
- The business rules that more than one feature uses.
- System behavior: startup, persistence, configuration, licensing, updates, background jobs.
- The tests. Tests show the expected behavior. Record them as source evidence.

Show the user the list of features, screens, entities and integrations, with the proposed node IDs. Ask the user to correct it before you continue. The user knows the product better than the code shows it.

### A2. Skeleton

You alone do this phase. It makes all of the shared IDs, so that later phases cannot make duplicates.

1. Make `SPEC`. Copy `SKILL/assets/AGENTS.md` and `SKILL/assets/CLAUDE.md` into it.
2. Write `app.mmd` with the `app` node, one `feature_` node for each feature and a `contains` edge to each feature, screen and system node.
3. Write `app.md`: the purpose of the application, the users, the source repository and the current commit (`git rev-parse HEAD`).
4. Write each kind file (`screens/screens.mmd`, `domain/entities.mmd`, `rules/rules.mmd`, `interfaces/interfaces.mmd`, `integrations/integrations.mmd`, `system/system.mmd`) with all of the shared nodes. Add the relations between them, for example `has_many` between entities and `navigates_to` between screens.
5. For each feature, make `features/<feature>/<feature>.mmd` with one line: `flowchart TD`.
6. Run `kh --dir SPEC validate`. Fix all errors.

### A3. Expansion

Do one feature at a time. If you can start subagents and the application has more than three features, give one feature to each subagent. Give each subagent:

- The feature node ID and the source files of the feature.
- The path of `SPEC/AGENTS.md`. Tell it to read the file and obey it.
- These limits: it writes only in `SPEC/features/<feature>/`. It does not define shared nodes. It uses the bare IDs of shared nodes. If it needs a shared node that does not exist, it does not make it. It reports the node in its final message.

For each feature:

1. Define its `action_`, `state_` and `error_` nodes in the feature file. Connect them with the edge vocabulary.
2. Connect the feature to the shared nodes: screens with `provides`, entities with `reads` and `writes`, rules with `enforces`, integrations with `integrates_with`.
3. Write the Markdown of the feature and of each action that has rules or edge cases. Use the templates in `AGENTS.md`. Write acceptance criteria. They are the most important part for a new implementation.
4. Make an `unknown_` node for each behavior that the code does not show clearly.

### A4. Connection

1. Add the shared nodes that the expansion reported. Define them in their kind file.
2. Write the Markdown of all shared nodes. For each `entity_`, write all fields. For each `interface_`, write the exact contract.
3. Run `kh --dir SPEC validate`. Fix all errors.
4. Run `python3 SKILL/scripts/lint_spec.py SPEC`. Fix all problems.

### A5. Verification

Examine each feature again against the source. Use a different subagent than the author, if you can.

1. Run `kh --dir SPEC inspect <feature> --expand` and `kh --dir SPEC descendants <feature> --depth 2`.
2. For each acceptance criterion, find the code or the test that shows it. Correct the criterion if it is wrong. Set "Confidence" to the correct value.
3. Look for behavior in the source that the specification does not have: error messages, limits, default values, sort orders, empty states, permissions. Add it.

### A6. Report

Tell the user:

- The number of features, screens, entities, rules, interfaces and integrations.
- The output of `kh --dir SPEC overview --format text` (components and nodes without Markdown).
- All `unknown_` nodes, as questions. Ask the user to answer them. Write each answer into the Markdown of the node that it is about. Then delete the `unknown_` node and its edges.

## B. Update

Use this workflow when the code changed after the specification was made.

1. Read the commit in `SPEC/app.md`. Run `git diff --stat <commit>..HEAD` to find the changed files.
2. Find the nodes that have those files in their "Source evidence". Use `grep -rl <path> SPEC`.
3. Run `kh --dir SPEC ancestors <node>` to find the other nodes that the change can have an effect on.
4. Change the nodes. For new features, do phases A2 to A5 for the new feature only.
5. Run `kh validate` and `lint_spec.py`. Write the new commit into `SPEC/app.md`.

## C. Implement

Use this workflow in the new repository. The specification must be in it, for example as a copy, a git submodule or a git subtree at `spec/`.

1. Read `SPEC/AGENTS.md` and `SPEC/app.md`. Run `kh --dir SPEC descendants app --edge-label contains --format text`.
2. Ask the user for the target technology, if they did not give it. Write the technology decisions in `IMPLEMENTATION.md` at the root of the new repository, not in the specification.
3. In `IMPLEMENTATION.md`, make a checklist of all `feature_`, `screen_` and `interface_` nodes.
4. If the specification has `unknown_` nodes, ask the user to answer them before you implement the nodes that require them.
5. Implement in this sequence. Before each node, run `kh --dir SPEC inspect <node> --expand` and `kh --dir SPEC descendants <node> --edge-label requires`.
   1. Entities and their persistence (`kh find entity_`).
   2. Rules (`kh find rule_`).
   3. Integrations, with a fake for each external system so that tests can run.
   4. Features. Do a feature only after the nodes that it `requires`.
   5. Interfaces. Keep each contract exactly as the specification gives it.
   6. Screens.
6. For each acceptance criterion, write a test first. Then write the code.
7. Mark the node complete in the checklist when all of its acceptance criteria pass.
8. If the specification is wrong or incomplete, stop. Tell the user. Change the specification first, then the code.

## Rules

- The specification tells what the application does. Do not write how the original code does it.
- Run `kh validate` after each change to the specification. Graph queries fail while errors exist.
- Do not mark inferred behavior as verified.
- Use targeted `kh` queries. Do not read all of the files of a large specification.
