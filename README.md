# Khipu

Khipu (`kh`) makes one directed knowledge graph from a directory of Mermaid flowcharts (`.mmd`).
Markdown files (`.md`) give optional details for nodes. Use the `kh` CLI to search the graph, traverse it and validate it.
You do not have to read all the files.

The `.mmd` and `.md` files are the source of truth. Khipu has no database, no index and no configuration file.
Each command reads the files again.

## Install

You must have a Rust toolchain installed.

```bash
make install     # installs kh into ~/.cargo/bin
make uninstall   # removes kh
```

Make sure that `~/.cargo/bin` is on your `PATH`.

## Write a workspace

A workspace is a directory that contains `.mmd` files. The files can be in subdirectories.

`auth.mmd`:

```mermaid
flowchart TD
    %% @doc auth_login docs/login.md
    auth_start[Authentication] --> auth_login[Login]
    auth_login -->|success| app_home
    auth_login -->|failure| auth_error[Invalid credentials]
```

`app.mmd`:

```mermaid
flowchart TD
    app_home[Home] --> app_settings[Settings]
```

The rules:

- Node IDs are global in the workspace. They must match `[A-Za-z_][A-Za-z0-9_]*`.
- A node with a label (`app_home[Home]`) is the definition. Each ID must have exactly one definition.
- A bare ID (`app_home`) is a reference. You can use it in any file.
- `%% @doc NODE_ID PATH` attaches a Markdown file to a node. The path is relative to the `.mmd` file.

Run `kh conventions` for the full list of supported syntax.

## Usage

```bash
kh [--dir PATH] [--format json|text|mermaid] COMMAND
```

- `--dir` sets the workspace root. The default is the current directory.
- JSON is the default output format.
- Use `--format text` to read the output yourself.
- Use `--format mermaid` to export a graph result as a flowchart.

The examples below use the example workspace in `examples/shop`.

### Get a summary of the workspace

```bash
kh --dir examples/shop overview --format text
kh --dir examples/shop list --format text
```

### Find a node and inspect it

```bash
kh --dir examples/shop find pay
kh --dir examples/shop inspect checkout_payment
kh --dir examples/shop inspect checkout_payment --expand   # add the Markdown contents
```

### Traverse the graph

```bash
kh --dir examples/shop children auth_login
kh --dir examples/shop parents cart_view
kh --dir examples/shop descendants checkout_payment --depth 2
kh --dir examples/shop ancestors billing_refund
kh --dir examples/shop neighbors app_home --depth 1
kh --dir examples/shop descendants auth_login --edge-label success
```

- `--depth N` sets the maximum number of edges to traverse. If you do not give it, the traversal has no limit.
- `--edge-label LABEL` follows only the edges with exactly that label.

### Find a path

```bash
kh --dir examples/shop path auth_login cart_view --format text
```

```text
command: path
edges:
  - auth_login -> app_home [success]  (auth/login.mmd:5:16)
  - app_home -> cart_view  (app.mmd:6:14)
found: true
from: auth_login
nodes:
  - auth_login "Login"  (auth/login.mmd:4:36)  docs: docs/auth/login.md
  - app_home "Home"  (app.mmd:5:5)  docs: docs/home.md
  - cart_view "Cart"  (checkout/cart.mmd:3:5)
path: auth_login, app_home, cart_view
to: cart_view
```

```bash
kh --dir examples/shop reachable shipping_delivered app_home   # "reachable": false
```

### Export a subgraph as Mermaid

```bash
kh --dir examples/shop children checkout_payment --format mermaid
```

```text
flowchart TD
    checkout_payment["Payment"]
    checkout_payment_retry["Retry payment"]
    order_confirmed["Order confirmed"]
    checkout_payment -->|"rejected"| checkout_payment_retry
    checkout_payment -->|"approved"| order_confirmed
```

```bash
kh --dir examples/shop subgraph checkout_payment --direction both --depth 1 --format mermaid
```

### Validate after you edit

```bash
kh --dir examples/shop validate --format text     # valid, exit code 0
kh --dir examples/broken validate --format text   # all diagnostic types, exit code 1
```

Graph queries fail while the workspace has errors. Run `kh validate` to see all of the errors.

### Browse the workspace in a browser

```bash
kh --dir examples/shop ui
```

`kh ui` serves an interactive viewer at `http://127.0.0.1:4747` and opens your browser. Press Ctrl+C to stop it.
The page follows your edits: it reads the files again every 2 seconds and draws the changes. The camera does not move.

- `--port N` sets the port. `--port 0` picks a free port.
- `--no-open` does not open a browser. Use it on a remote machine.

In the viewer you can:

- Zoom and pan the graph, and use the minimap.
- Click a node to see its parents, children and Markdown docs.
- Click a diagram in the sidebar to see only that diagram.
- Press ⌘K to search nodes.
- Double-click a node to focus on its neighbors. In focus mode, double-click a node to show or hide its children.
- Click the status badge to see the diagnostics. An invalid workspace shows the parts of the graph that linked correctly.

The server listens only on `127.0.0.1` and answers only `GET` requests for `127.0.0.1` or `localhost`.

To share a snapshot, write one self-contained HTML file. It needs no server and no network, but it does not follow edits:

```bash
kh --dir examples/shop export --format html > shop.html
```

`kh export` without `--format html` gives the same data as JSON.

### Errors

Errors go to stderr. They include a recovery hint.

```bash
kh --dir examples/shop inspect payment
```

```json
{
  "error": {
    "code": "NODE_NOT_FOUND",
    "message": "Node 'payment' does not exist.",
    "recovery": "kh find payment",
    "suggestions": [
      "checkout_payment",
      "checkout_payment_retry"
    ]
  },
  "schema_version": 1
}
```

| Exit code | Meaning |
|---|---|
| `0` | Success (warnings are allowed) |
| `1` | Invalid graph or failed validation |
| `2` | Invalid arguments or unsupported format |
| `3` | Node not found |
| `4` | Filesystem or internal failure |

## Use with agents

The binary contains all of its documentation. Add this line to the instructions for your agent:

```text
This repository uses Khipu for connected knowledge.
Run kh agent before exploring or modifying its knowledge.
```

| Command | Content |
|---|---|
| `kh agent` | Onboarding guide for agents |
| `kh conventions` | Exact authoring rules |
| `kh schema [COMMAND]` | Command definitions and output shapes as JSON |

## Application specifications (khipu-spec skill)

The `khipu-spec` skill in `skills/khipu-spec` uses Khipu to keep a specification of an application that does not depend on a technology.
With it, an agent can:

- Make a `spec/` workspace from the repository of an existing application.
- Make the specification agree with changed code.
- Make the application again with a different technology from the specification.

```bash
make install-skill     # links the skill into ~/.claude/skills and ~/.agents/skills
make uninstall-skill
make test-skill        # tests the convention check
```

Then, in the repository of your application, ask your agent: "Make a khipu spec of this app."

The conventions (node prefixes, edge vocabulary, Markdown templates) are in `skills/khipu-spec/assets/AGENTS.md`.
The skill copies that file into each specification. Thus an agent can use the specification without the skill.

## Development

```bash
cargo build
cargo test
```

The viewer is a React app in `ui/`. You must have [Bun](https://bun.sh) installed to change it.

```bash
cd ui && bun install
bun run dev                                  # shows examples/shop and follows edits, like kh ui
KHIPU_DIR=../examples/broken bun run dev     # shows another workspace
make test-ui                                 # tests the graph logic
make ui                                      # builds ui/dist/index.html
make check-ui                                # fails if ui/dist/index.html is older than ui/
```

`kh` embeds `ui/dist/index.html` when you compile it. Commit that file after `make ui`, so `make install` does not need Bun.
