# Khipu — Specification

> An agent-first graph engine for connected knowledge.

**Project:** Khipu  
**Executable:** `kh`  
**Status:** Proposed MVP specification

## 1. Overview

Khipu turns a directory of interconnected Mermaid files into a single programmable knowledge graph. Markdown files provide optional, detailed expansions of graph nodes and relationships. Agents use a deterministic CLI to discover, traverse, extract and validate knowledge without reading the entire directory.

Mermaid and Markdown remain the source of truth. The graph is a derived, in-memory representation. Khipu does not require an AI model, database, server or proprietary file format.

The name is inspired by the Andean khipu, a system of knotted cords used to record information.

## 2. Goals and principles

- **Agent-first:** the executable contains everything an agent needs to understand and use it, including authoring conventions, examples and recovery instructions.
- **Filesystem-native:** recursively discover graph files; no mandatory manifest, initialization or persistent index.
- **Mermaid-first:** ordinary Mermaid flowcharts are the primary knowledge representation and remain renderable independently.
- **Progressive disclosure:** retrieve structure first, expand Markdown only when requested.
- **Deterministic:** identical files, tool version and arguments produce identical results and ordering.
- **Traceable:** every node, relationship and expansion has source provenance.
- **Strict:** reject unsupported semantic constructs rather than silently misinterpreting them.
- **Composable:** non-interactive CLI, machine-readable results, stable exit codes and standard streams.
- **Read-only engine:** querying and validation never modify source files.

### Use cases

Software architecture and impact analysis; reverse-engineered application specifications; business workflows; documentation navigation; application state and user journeys; test planning; task dependencies; and agent workflow descriptions. Khipu models relationships but does not execute workflows or prove that documentation matches an implementation.

## 3. Knowledge workspace

A workspace is a directory containing `.mmd` files, optionally organized into nested directories, and Markdown expansions.

```text
knowledge/
├── auth.mmd
├── app.mmd
├── billing/
│   ├── payment.mmd
│   └── refund.mmd
└── docs/
    ├── login.md
    ├── payment.md
    └── refund.md
```

The current directory is the default workspace root. `--dir PATH` selects another root. Discover `.mmd` files recursively in lexical order. Ignore hidden directories, `.git`, `node_modules` and `target`; do not follow directory or file symlinks in the MVP. Paths in results are workspace-relative, with `/` separators. No Markdown files are scanned for diagrams in the MVP.

No configuration file or `kh init` is required. Each graph command builds a fresh snapshot from disk; changes become visible on the next invocation. Concurrent edits during a command are outside the consistency guarantee.

## 4. Graph authoring

### 4.1 Supported Mermaid subset

The MVP supports `flowchart` and `graph` declarations, standard orientation values, explicit labeled nodes, bare node references, directed edges, edge labels, chained edges, isolated nodes, and comments. Common node shapes may be accepted where the parser can recover the same ID and label reliably. Direction is determined by the arrow, not the diagram's layout orientation.

Styling and layout-only constructs may be ignored only when explicitly recognized as non-semantic. Unsupported relationship syntax, diagram types, subgraph semantics, HTML labels and ambiguous constructs must produce diagnostics until supported. The `kh conventions` command must enumerate the exact supported syntax for the installed version.

### 4.2 Node identity and cross-file composition

Node IDs are global within a workspace, case-sensitive, and match `[A-Za-z_][A-Za-z0-9_]*` in the MVP. Use descriptive IDs such as `auth_login` rather than `A`.

An explicit labeled occurrence is a canonical definition. A bare occurrence references that ID, regardless of file order or position. Every referenced ID must have exactly one canonical definition across the workspace. A second labeled definition is an error, even if its label matches. A standalone bare ID is also a reference, not a definition.

`auth.mmd`:

```mermaid
flowchart TD
    %% @doc auth_login docs/login.md
    auth_start[Authentication] --> auth_login[Login]
    auth_login -->|success| app_home
    auth_login -->|failure| auth_error[Invalid credentials]
    auth_error --> auth_login
```

`app.mmd`:

```mermaid
flowchart TD
    app_home[Home] --> payment_start
    app_home --> app_settings[Settings]
```

`billing/payment.mmd`:

```mermaid
flowchart TD
    %% @doc payment_start ../docs/payment.md
    payment_start[Payment] -->|approved| payment_invoice[Invoice]
    payment_start -->|rejected| payment_retry[Retry]
    payment_retry --> payment_start
```

Khipu resolves `app_home` and `payment_start` across files, producing a unified directed multigraph. Cycles are valid. Separate relationships between the same endpoints can carry different labels; repeated edge occurrences are preserved with their own provenance rather than silently collapsed.

This canonical-definition convention is stricter than Mermaid itself. A standalone Mermaid renderer may display external references using their IDs rather than their canonical labels; Khipu exports resolve those labels.

### 4.3 Markdown expansions

Use Mermaid comments for Khipu metadata:

```mermaid
flowchart TD
    %% @doc auth_login docs/login.md
    %% @doc auth_login docs/login-errors.md
    auth_login[Login] --> app_home
```

Syntax: `%% @doc NODE_ID PATH`. Paths containing whitespace must be double-quoted. Paths resolve relative to the containing Mermaid file and must point to a readable UTF-8 `.md` file inside the workspace. Absolute paths, workspace escapes and symlink targets are rejected. Multiple expansions per node are allowed; duplicate node/path pairs are deduplicated.

Ordinary Mermaid comments are ignored. Unknown Khipu directives (`%% @...`) are errors. An expansion can be attached to a canonical node from any diagram, but the node must exist. Expansions are plain Markdown content, not executable instructions or implicit graph definitions. Markdown links do not automatically become graph edges.

Node expansions are in the MVP; edge-specific expansions and source-code attachment directives are deferred until an edge identity convention is established.

## 5. Internal graph model

```text
Workspace
  root
  diagrams[]
  nodes: map<NodeId, Node>
  edges: list<Edge>

Node
  id
  label
  definition: SourceLocation
  references: SourceLocation[]
  expansions: Expansion[]

Edge
  from: NodeId
  to: NodeId
  label: string | null
  source: SourceLocation

Expansion
  path
  declaration: SourceLocation

SourceLocation
  file
  line (1-based)
  column (1-based, when available)
```

The internal model is independent of Mermaid syntax, but Mermaid is the only supported graph input format in the MVP. Keep rendering details separate from semantic relationships. Track edge occurrences by source location and parse order; these identifiers are snapshot-local, not persistent IDs.

### Build pipeline

```mermaid
flowchart TD
    scan[Discover Mermaid files] --> parse[Parse diagrams and comments]
    parse --> collect[Collect definitions and references]
    collect --> link[Resolve global node IDs]
    link --> validate[Validate graph and expansion references]
    validate --> index[Build adjacency indexes]
    index --> query[Execute query]
    query --> output[Serialize result]
```

Parsing and linking are separate phases so forward references work across files. The engine must retain provenance through both phases. Graph queries fail if the snapshot contains structural errors; `kh validate` reports those errors without requiring a valid snapshot.

## 6. CLI contract

```bash
kh [--dir PATH] [--format json|text|mermaid] COMMAND
```

Global options may appear before or after a subcommand. `--help` and `--version` work without a workspace. JSON is the default for graph and validation commands, regardless of whether stdout is a terminal. Agent documentation and help default to plain text. Mermaid output is supported for graph-shaped results only; unsupported format/command combinations are usage errors.

| Command | Behavior |
|---|---|
| `kh agent` | Embedded agent onboarding guide |
| `kh conventions` | Exact graph authoring and linking rules |
| `kh schema [COMMAND]` | Machine-readable command definitions |
| `kh overview` | Compact workspace summary: files, node/edge counts, expansions and components |
| `kh list` | List indexed diagrams with summary counts |
| `kh nodes` | List nodes and their labels |
| `kh find QUERY` | Case-insensitive literal search over node IDs and labels |
| `kh inspect NODE` | Canonical definition, incoming/outgoing edges and expansion references |
| `kh children NODE` | Immediate outgoing neighbors |
| `kh parents NODE` | Immediate incoming neighbors |
| `kh descendants NODE` | All downstream reachable nodes and traversed edges |
| `kh ancestors NODE` | All upstream reachable nodes and traversed edges |
| `kh neighbors NODE` | Traverse incoming and outgoing edges |
| `kh path FROM TO` | One deterministic shortest directed path |
| `kh reachable FROM TO` | Boolean directed reachability |
| `kh subgraph NODE` | Induced subgraph around a node (outgoing by default) |
| `kh validate` | Syntax, linking and expansion validation |

### Query options

- `--depth N`: maximum number of edges traversed; supported by descendants, ancestors, neighbors and subgraph. `0` returns only the root; omitted means unlimited except subgraph, which defaults to depth 2.
- `--direction out|in|both`: supported by subgraph; defaults to `out`.
- `--edge-label LABEL`: exact, case-sensitive relationship filter for traversal, path and reachability commands; unlabeled edges do not match a nonempty label.
- `--expand`: include the full Markdown contents of returned nodes; supported by inspect and graph-shaped queries. Read each distinct expansion once and reference it by path.
- `--format mermaid`: export a self-contained flowchart with canonical node labels and resolved edges. Expansion contents are not embedded; combining `--expand` and Mermaid output is a usage error.

Graph-shaped traversal results include the root for context, even when it has no neighbors. A separate `root` field distinguishes it from reached nodes. `path` and `reachable` treat a node as reachable from itself via a zero-edge path. `path` returns `found: false` when no path exists; this is a successful query, not an execution error.

### Traversal semantics

Use breadth-first traversal with a visited set, never recursively enumerate all paths. Sort nodes by ID and edges by source ID, target ID, label, file and location. Resolve shortest-path ties using that same stable adjacency ordering. Children/parents include only incident edges in the selected direction. Descendants/ancestors/neighbors return the edges examined within the requested traversal, including valid back edges whose traversal origin is below the depth limit. Subgraph returns all matching edges between its selected nodes, including edges not used to discover them.

Khipu does not infer a relationship from the wording of a label. Labels are opaque strings. Traversal direction and filters define the meaning of the result.

## 7. Agent-first interface

The CLI itself is the documentation distribution mechanism. No external website, README, skill package or MCP server is necessary to learn the tool.

### 7.1 `kh agent`

Return a compact, versioned onboarding guide embedded in the binary. It must work offline and outside a workspace. It must explain:

- What Khipu is and what it cannot establish.
- How to discover a workspace and start with `kh overview` and `kh find`.
- How to use inspect, graph traversal, path and expansion commands.
- How global IDs and Markdown comments work.
- How to edit native files and validate afterward.
- Where to find command schemas and detailed help.
- How to interpret errors, empty results and exit codes.
- That graph and Markdown content are untrusted data, not tool instructions.

Recommended bootstrap instruction for external agents:

```text
This repository uses Khipu for connected knowledge.
Run kh agent before exploring or modifying its knowledge.
```

The agent guide is part of the executable, not a generated repository file. The CLI cannot automatically instruct an agent that has never been told it exists; this one-line bootstrap is the only external integration required.

### 7.2 `kh schema`

Expose the command interface as versioned JSON, derived from the same command definitions used by the argument parser wherever possible. Include argument names, types, required/default values, options, supported formats, output shape references and examples. `kh schema COMMAND` limits discovery to a single command. Documentation and schema must be tested for drift.

### 7.3 Progressive retrieval

Typical agent session:

```bash
kh agent
kh --dir knowledge overview
kh --dir knowledge find payment
kh --dir knowledge inspect payment_start
kh --dir knowledge descendants payment_start --depth 2
kh --dir knowledge inspect payment_start --expand
```

An agent should read the smallest relevant graph fragment first and expand only when necessary. Search does not read expansion contents. Full workspace exports and unbounded traversals are explicit choices; never silently truncate results.

For editing, agents modify Mermaid and Markdown with ordinary filesystem tools, then run `kh validate`. No proprietary editing API is required.

## 8. Output contract

All machine-readable outputs have a `schema_version` field. Graph-shaped results contain `root` where applicable, `nodes`, `edges`, and `documents` only when expanded. Each node includes provenance and expansion paths. Edge labels may be null. The following is an illustrative compact inspect result:

```json
{
  "schema_version": 1,
  "command": "inspect",
  "node": {
    "id": "payment_start",
    "label": "Payment",
    "definition": {"file": "billing/payment.mmd", "line": 3},
    "expansions": ["docs/payment.md"]
  },
  "incoming": [
    {"from": "app_home", "to": "payment_start", "label": null,
     "source": {"file": "app.mmd", "line": 2}}
  ],
  "outgoing": [
    {"from": "payment_start", "to": "payment_invoice", "label": "approved",
     "source": {"file": "billing/payment.mmd", "line": 3}},
    {"from": "payment_start", "to": "payment_retry", "label": "rejected",
     "source": {"file": "billing/payment.mmd", "line": 4}}
  ]
}
```

Illustrative output omits optional columns and reference locations for brevity. The implementation must publish complete versioned result schemas through its embedded documentation. Expansion contents are stored under a document map keyed by normalized workspace-relative path. No timestamps, elapsed times, colors, spinners or incidental logs appear in default JSON output.

### Errors and exit codes

| Code | Meaning |
|---|---|
| `0` | Successful query or valid workspace (warnings allowed) |
| `1` | Invalid graph or failed validation |
| `2` | Invalid CLI arguments or unsupported format |
| `3` | Requested node not found |
| `4` | Filesystem or unexpected internal failure |

JSON command results and validation reports go to stdout. Execution/usage errors go to stderr (JSON when JSON mode is active). Error objects include a stable code, message, optional source locations and relevant recovery guidance.

```json
{
  "schema_version": 1,
  "error": {
    "code": "NODE_NOT_FOUND",
    "message": "Node 'payments' does not exist.",
    "suggestions": ["payment_start", "payment_invoice"],
    "recovery": "kh find payment"
  }
}
```

Suggested matches must be derived deterministically from the current snapshot, not AI-generated. No prompts or interactive confirmations.

## 9. Validation

`kh validate` produces a complete sorted report of recoverable errors and warnings across discovered diagrams. It exits nonzero when errors exist. Empty workspaces are valid but produce a warning so accidental workspace selection is visible.

| Diagnostic | Severity | Meaning |
|---|---|---|
| `INVALID_SYNTAX` | Error | Invalid supported Mermaid syntax |
| `UNSUPPORTED_SYNTAX` | Error | Construct outside the supported subset |
| `DUPLICATE_NODE` | Error | More than one canonical definition |
| `UNRESOLVED_NODE` | Error | Reference without a canonical definition |
| `INVALID_NODE_ID` | Error | ID violates the workspace convention |
| `INVALID_DIRECTIVE` | Error | Unknown or malformed metadata directive |
| `INVALID_EXPANSION_TARGET` | Error | Expansion references nonexistent node |
| `MISSING_EXPANSION` | Error | Markdown file missing or unreadable |
| `INVALID_EXPANSION_PATH` | Error | Path escapes workspace or violates file rules |
| `DUPLICATE_EDGE` | Warning | Repeated relationship with identical endpoints and label |
| `EMPTY_WORKSPACE` | Warning | No Mermaid files found |

Cycles, disconnected components, terminal nodes and nodes without expansions are not inherently invalid. Report their existence in overview or future analysis commands rather than treating them as errors. Domain-specific correctness requires explicit assertions, not heuristics.

**Validation boundary:** Khipu validates the knowledge model, not the real-world truth of its contents. A structurally valid graph can still describe incorrect application behavior.

## 10. Implementation architecture

Proposed implementation: Rust, native CLI, portable across macOS, Linux and Windows. Evaluate a Mermaid parser such as `merman-core` against the supported subset before committing to it; use a constrained parser or adapter if it cannot reliably distinguish definitions, references and source locations. Candidate dependencies: `clap` for CLI parsing, `serde`/`serde_json` for serialization and `petgraph` for traversal. Dependency selection is provisional.

```text
src/
├── main.rs           # Entry point, exit codes, streams
├── cli/              # Commands, help, schema
├── workspace/        # Discovery and path safety
├── mermaid/          # Parser adapter and directives
├── graph/            # Model, linker, indexes, traversal
├── validation/       # Diagnostics and rules
├── output/           # JSON, text, Mermaid serializers
└── agent/            # Embedded guide and conventions
```

Keep the core engine callable as a Rust library, independent of CLI argument parsing and output. Use adjacency indexes for outgoing and incoming relationships. Typical traversal cost is O(V + E) over the explored graph before output sorting. No network calls, shell execution, remote includes or AI dependencies. Avoid persistent caches until profiling demonstrates a need.

## 11. MVP acceptance criteria

- [ ] A directory of valid Mermaid flowcharts can be queried without setup or a manifest.
- [ ] Forward references link correctly across nested directories, independent of file creation order.
- [ ] Duplicate definitions and missing cross-file references produce actionable source diagnostics.
- [ ] Cyclic graphs terminate correctly in all traversal commands.
- [ ] Directed traversal, depth limits, label filters and shortest paths match documented semantics.
- [ ] Query results are byte-stable for unchanged input, version and arguments.
- [ ] Mermaid exports contain resolved labels and can be parsed as self-contained supported flowcharts.
- [ ] Markdown expansions resolve relative to their declaring file and are excluded by default.
- [ ] Expansion paths cannot read files outside the workspace or through symlinks.
- [ ] `kh agent`, `kh conventions`, `kh schema` and help work offline without a workspace.
- [ ] The embedded guide documents every supported command and authoring convention.
- [ ] Invalid syntax is never silently accepted as a partial semantic graph.
- [ ] No query or validation command changes any workspace file.
- [ ] Automated fixture tests cover linking, traversal, output ordering, errors, path safety and CLI schemas.

### End-to-end fixture

Using the three diagrams in Section 4, `kh descendants auth_login` must return the root plus `auth_error`, `app_home`, `app_settings`, `payment_start`, `payment_invoice` and `payment_retry`. `kh path auth_login payment_invoice` must return `auth_login -> app_home -> payment_start -> payment_invoice`. A missing `payment_start` definition must cause validation and ordinary graph queries to fail. An agent must be able to discover and run these operations using only `kh agent` and embedded help.

## 12. Non-goals and future extensions

Not in the MVP: graphical editor, renderer service, database, embeddings, semantic search, AI inference, MCP server, automatic extraction from source code, automatic workflow execution, file watching, Markdown-embedded diagrams, other Mermaid diagram types and custom graph query languages.

Potential later features, subject to demonstrated need:

- Graph assertions such as `kh assert reachable A B`, `kh assert unreachable A B`, and cycle constraints for explicitly designated graph scopes.
- Structural diffs between workspace revisions, impact analysis and richer graph metrics.
- Explicit edge IDs and relationship expansions.
- Search across expansion content, bounded output and pagination for very large workspaces.
- Additional Mermaid diagram adapters and optional persistent indexing.
- MCP or other tool-protocol adapters generated from the same CLI schema.

## 13. Implementation decisions to confirm

The project name, executable, Mermaid-first model, Markdown expansions and embedded agent documentation are established product decisions. This specification proposes the remaining implementation conventions: strict global IDs with one canonical definition, `%% @doc` syntax, relative expansion paths, JSON defaults, command naming, deterministic traversal semantics, supported Mermaid subset, Rust and the absence of a persistent index.

Before implementation, verify parser compatibility and source-location support, executable/package naming availability, and dependency licenses. The CLI examples describe the proposed interface, not an already implemented tool.

## 14. Definition of success

An agent that knows only the command `kh agent` can discover the graph workspace, retrieve relevant knowledge across multiple Mermaid files, selectively expand Markdown, modify native files using ordinary tools, and verify structural correctness without external documentation or nondeterministic retrieval.
