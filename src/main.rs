mod cli;
mod output;
mod server;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use clap::Parser;
use clap::error::ErrorKind;
use cli::{Cli, Command, Format, command_spec};
use khipu::diagnostic::{Diagnostic, Severity};
use khipu::graph::{Direction, GraphSelection, Workspace, build_workspace, has_errors};
use khipu::workspace::{WorkspaceFileError, read_workspace_file};
use serde_json::{Value, json};

enum CliError {
    Usage(String),
    NodeNotFound { node: String, suggestions: Vec<String> },
    InvalidGraph(Vec<Diagnostic>),
    Filesystem(String),
}

impl CliError {
    fn exit_code(&self) -> u8 {
        match self {
            CliError::InvalidGraph(_) => 1,
            CliError::Usage(_) => 2,
            CliError::NodeNotFound { .. } => 3,
            CliError::Filesystem(_) => 4,
        }
    }

    fn to_json(&self) -> Value {
        let error = match self {
            CliError::Usage(message) => json!({
                "code": "USAGE_ERROR",
                "message": message,
                "recovery": "kh --help, or kh schema for machine-readable command definitions",
            }),
            CliError::NodeNotFound { node, suggestions } => json!({
                "code": "NODE_NOT_FOUND",
                "message": format!("Node '{node}' does not exist."),
                "suggestions": suggestions,
                "recovery": format!("kh find {}", search_hint(node, suggestions)),
            }),
            CliError::InvalidGraph(errors) => json!({
                "code": "INVALID_GRAPH",
                "message": format!("The workspace has {} error(s). Graph queries need a valid workspace.", errors.len()),
                "diagnostics": errors.iter().map(output::diagnostic_json).collect::<Vec<_>>(),
                "recovery": "Fix the diagnostics, then run kh validate",
            }),
            CliError::Filesystem(message) => json!({
                "code": "FILESYSTEM_ERROR",
                "message": message,
                "recovery": "Check that --dir points to a readable workspace directory",
            }),
        };
        json!({"schema_version": output::SCHEMA_VERSION, "error": error})
    }
}

/// The shared prefix of a missing ID and its first suggestion: a search likely to find the intended node.
fn search_hint(node: &str, suggestions: &[String]) -> String {
    let Some(first) = suggestions.first() else { return node.to_string() };
    let shared: String = first.chars().zip(node.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a).collect();
    if shared.len() >= 3 { shared } else { node.to_string() }
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) if matches!(error.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            let _ = error.print();
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            let rendered = error.render().to_string();
            let message = rendered.trim().trim_start_matches("error: ").to_string();
            return report_error(CliError::Usage(message), requested_format_from_raw_arguments());
        }
    };
    let spec = command_spec(cli.command.name()).expect("every command has a spec");
    let format = cli.format.unwrap_or(spec.formats[0]);
    let error_format = if format == Format::Json { Format::Json } else { Format::Text };
    if !spec.formats.contains(&format) {
        let supported: Vec<&str> = spec.formats.iter().map(|format| format.as_str()).collect();
        let message =
            format!("`kh {}` does not support --format {}; use {}", spec.name, format.as_str(), supported.join(" or "));
        return report_error(CliError::Usage(message), error_format);
    }
    if format == Format::Mermaid && cli.command.expand() {
        return report_error(CliError::Usage("--expand cannot be combined with --format mermaid".into()), error_format);
    }
    match run(&cli.command, &cli.dir, format) {
        Ok((text, exit_code)) => {
            print!("{text}");
            ExitCode::from(exit_code)
        }
        Err(error) => report_error(error, error_format),
    }
}

/// Used only when clap rejects the arguments, so the parsed `--format` is not available.
fn requested_format_from_raw_arguments() -> Format {
    let arguments: Vec<String> = std::env::args().collect();
    let wants_text = arguments.windows(2).any(|pair| pair[0] == "--format" && pair[1] != "json")
        || arguments.iter().any(|argument| argument.starts_with("--format=") && argument != "--format=json");
    if wants_text { Format::Text } else { Format::Json }
}

fn report_error(error: CliError, format: Format) -> ExitCode {
    if format == Format::Json {
        eprint!("{}", output::render_json(&error.to_json()));
    } else {
        let value = error.to_json();
        eprint!("{}", output::render_text(&value["error"]));
    }
    ExitCode::from(error.exit_code())
}

fn run(command: &Command, root: &Path, format: Format) -> Result<(String, u8), CliError> {
    let render = |value: &Value| match format {
        Format::Text => output::render_text(value),
        _ => output::render_json(value),
    };
    let with_version = |text: &str| text.replace("{version}", env!("CARGO_PKG_VERSION"));
    match command {
        Command::Agent => return Ok((with_version(include_str!("guide/agent.txt")), 0)),
        Command::Conventions => return Ok((with_version(include_str!("guide/conventions.txt")), 0)),
        Command::Schema { command } => {
            let schema = cli::schema_json(command.as_deref()).map_err(CliError::Usage)?;
            return Ok((output::render_json(&schema), 0));
        }
        _ => {}
    }
    if let Command::Validate = command {
        let (_, diagnostics) = load(root)?;
        let exit_code = if has_errors(&diagnostics) { 1 } else { 0 };
        return Ok((render(&output::validation_json(&diagnostics)), exit_code));
    }
    if let Command::Export = command {
        let value = export(root)?;
        let text = if format == Format::Html { output::render_viewer(&value) } else { render(&value) };
        return Ok((text, 0));
    }
    if let Command::Ui { port, no_open } = command {
        let export_text = || export(root).map(|value| output::render_json(&value)).map_err(|error| output::render_json(&error.to_json()));
        server::serve(*port, !*no_open, export_text)
            .map_err(|error| CliError::Filesystem(format!("cannot serve on 127.0.0.1:{port}: {error}")))?;
        return Ok((String::new(), 0));
    }

    let (workspace, diagnostics) = load(root)?;
    if has_errors(&diagnostics) {
        let errors = diagnostics.into_iter().filter(|diagnostic| diagnostic.severity == Severity::Error).collect();
        return Err(CliError::InvalidGraph(errors));
    }
    let (mut value, selection) = query(&workspace, command)?;
    if command.expand() {
        let ids: Vec<&String> = match (command, &selection) {
            (Command::Inspect { node, .. }, _) => vec![node],
            (_, Some(selection)) => selection.nodes.iter().collect(),
            _ => Vec::new(),
        };
        value["documents"] = documents_json(&workspace, ids)?;
    }
    let text = match (format, selection) {
        (Format::Mermaid, Some(selection)) => output::render_mermaid(&workspace, &selection),
        _ => render(&value),
    };
    Ok((text, 0))
}

fn export(root: &Path) -> Result<Value, CliError> {
    let (workspace, diagnostics) = load(root)?;
    let documents = documents_json(&workspace, workspace.nodes.keys())?;
    Ok(output::export_json(&workspace, &diagnostics, documents))
}

fn load(root: &Path) -> Result<(Workspace, Vec<Diagnostic>), CliError> {
    build_workspace(root).map_err(|error| CliError::Filesystem(format!("cannot read workspace '{}': {error}", root.display())))
}

/// Reads each distinct expansion of the given nodes once, keyed by workspace-relative path.
fn documents_json<'a>(workspace: &Workspace, ids: impl IntoIterator<Item = &'a String>) -> Result<Value, CliError> {
    let mut documents = BTreeMap::new();
    for id in ids {
        for path in &workspace.nodes[id].expansions {
            if documents.contains_key(path) {
                continue;
            }
            let content = read_workspace_file(&workspace.root, path).map_err(|error| {
                let reason = match error {
                    WorkspaceFileError::Symlink => "path goes through a symlink".to_string(),
                    WorkspaceFileError::Unreadable(reason) => reason,
                };
                CliError::Filesystem(format!("cannot read expansion '{path}': {reason}"))
            })?;
            documents.insert(path.clone(), Value::String(content));
        }
    }
    Ok(Value::Object(documents.into_iter().collect()))
}

fn require_node(workspace: &Workspace, id: &str) -> Result<(), CliError> {
    if workspace.nodes.contains_key(id) {
        Ok(())
    } else {
        Err(CliError::NodeNotFound { node: id.to_string(), suggestions: workspace.suggest_nodes(id) })
    }
}

fn query(workspace: &Workspace, command: &Command) -> Result<(Value, Option<GraphSelection>), CliError> {
    let graph = |selection: GraphSelection| {
        let value = output::selection_json(workspace, command.name(), &selection);
        Ok((value, Some(selection)))
    };
    let version = output::SCHEMA_VERSION;
    match command {
        Command::Overview => Ok((output::overview_json(workspace), None)),
        Command::List => Ok((output::list_json(workspace), None)),
        Command::Nodes => {
            let value = json!({"schema_version": version, "command": "nodes", "nodes": output::nodes_json(workspace, workspace.nodes.keys())});
            Ok((value, None))
        }
        Command::Find { query } => {
            let nodes: Vec<Value> = workspace.find_nodes(query).into_iter().map(output::node_json).collect();
            Ok((json!({"schema_version": version, "command": "find", "query": query, "nodes": nodes}), None))
        }
        Command::Inspect { node, .. } => {
            require_node(workspace, node)?;
            let incoming = workspace.traverse(node, Direction::In, Some(1), None).edges;
            let outgoing = workspace.traverse(node, Direction::Out, Some(1), None).edges;
            let value = json!({
                "schema_version": version,
                "command": "inspect",
                "node": output::node_json(&workspace.nodes[node]),
                "incoming": output::edges_json(workspace, &incoming),
                "outgoing": output::edges_json(workspace, &outgoing),
            });
            Ok((value, None))
        }
        Command::Children(args) | Command::Parents(args) => {
            require_node(workspace, &args.node)?;
            let direction = if matches!(command, Command::Children(_)) { Direction::Out } else { Direction::In };
            graph(workspace.traverse(&args.node, direction, Some(1), args.edge_label.as_deref()))
        }
        Command::Descendants(args) | Command::Ancestors(args) | Command::Neighbors(args) => {
            require_node(workspace, &args.node)?;
            let direction = match command {
                Command::Descendants(_) => Direction::Out,
                Command::Ancestors(_) => Direction::In,
                _ => Direction::Both,
            };
            graph(workspace.traverse(&args.node, direction, args.depth, args.edge_label.as_deref()))
        }
        Command::Subgraph(args) => {
            require_node(workspace, &args.node)?;
            graph(workspace.subgraph(&args.node, args.direction.into(), args.depth, args.edge_label.as_deref()))
        }
        Command::Path(args) => {
            require_node(workspace, &args.from)?;
            require_node(workspace, &args.to)?;
            let path_edges = workspace.shortest_path(&args.from, &args.to, args.edge_label.as_deref());
            let mut path = Vec::new();
            if let Some(edges) = &path_edges {
                path.push(args.from.clone());
                path.extend(edges.iter().map(|&index| workspace.edges[index].to.clone()));
            }
            let selection = GraphSelection {
                root: args.from.clone(),
                nodes: if path.is_empty() { [args.from.clone(), args.to.clone()].into() } else { path.iter().cloned().collect() },
                edges: path_edges.iter().flatten().copied().collect(),
            };
            let value = json!({
                "schema_version": version,
                "command": "path",
                "from": args.from,
                "to": args.to,
                "found": path_edges.is_some(),
                "path": path,
                "nodes": output::nodes_json(workspace, &path),
                "edges": output::edges_json(workspace, path_edges.iter().flatten()),
            });
            Ok((value, Some(selection)))
        }
        Command::Reachable(args) => {
            require_node(workspace, &args.from)?;
            require_node(workspace, &args.to)?;
            let reachable = workspace.shortest_path(&args.from, &args.to, args.edge_label.as_deref()).is_some();
            let value = json!({"schema_version": version, "command": "reachable", "from": args.from, "to": args.to, "reachable": reachable});
            Ok((value, None))
        }
        Command::Agent | Command::Conventions | Command::Schema { .. } | Command::Validate | Command::Export | Command::Ui { .. } => {
            unreachable!("commands without a valid graph are handled in run")
        }
    }
}
