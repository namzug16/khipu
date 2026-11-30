//! Command definitions. The argument parser and `kh schema` both read from here.

use std::path::PathBuf;

use clap::{Arg, Args, CommandFactory, Parser, Subcommand, ValueEnum};
use khipu::graph::Direction;
use serde_json::{Value, json};

use crate::output::SCHEMA_VERSION;

#[derive(Parser)]
#[command(
    name = "kh",
    version,
    about = "Khipu: an agent-first graph engine for connected knowledge.",
    after_help = "Agents: run `kh agent` before you explore or change a workspace."
)]
pub struct Cli {
    /// Workspace root directory.
    #[arg(long, global = true, value_name = "PATH", default_value = ".")]
    pub dir: PathBuf,

    /// Output format. Default: json for graph and validation commands, text for documentation. html: export only.
    #[arg(long, global = true, value_enum)]
    pub format: Option<Format>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, ValueEnum)]
pub enum Format {
    Json,
    Text,
    Mermaid,
    Html,
}

impl Format {
    pub fn as_str(self) -> &'static str {
        match self {
            Format::Json => "json",
            Format::Text => "text",
            Format::Mermaid => "mermaid",
            Format::Html => "html",
        }
    }
}

#[derive(Subcommand)]
pub enum Command {
    /// Print the embedded agent onboarding guide. Works without a workspace.
    Agent,
    /// Print the exact graph authoring and linking rules. Works without a workspace.
    Conventions,
    /// Print machine-readable command definitions as JSON. Works without a workspace.
    Schema {
        /// Limit the output to one command.
        command: Option<String>,
    },
    /// Summarize the workspace: files, node and edge counts, expansions and components.
    Overview,
    /// List indexed diagrams with summary counts.
    List,
    /// List all nodes and their labels.
    Nodes,
    /// Search node IDs and labels (case-insensitive, literal). Does not search Markdown.
    Find {
        /// Text to search for.
        query: String,
    },
    /// Show a node's definition, incoming and outgoing edges and expansion paths.
    Inspect {
        /// Node ID.
        node: String,
        /// Include the full Markdown contents of the node's expansions.
        #[arg(long)]
        expand: bool,
    },
    /// Immediate outgoing neighbors of a node.
    Children(NeighborArgs),
    /// Immediate incoming neighbors of a node.
    Parents(NeighborArgs),
    /// All nodes reachable downstream, and the edges examined.
    Descendants(TraversalArgs),
    /// All nodes reachable upstream, and the edges examined.
    Ancestors(TraversalArgs),
    /// All nodes reachable through incoming and outgoing edges.
    Neighbors(TraversalArgs),
    /// One deterministic shortest directed path.
    Path(PathArgs),
    /// Whether TO is reachable from FROM through directed edges.
    Reachable(ReachableArgs),
    /// Induced subgraph around a node: selected nodes and all edges between them.
    Subgraph(SubgraphArgs),
    /// Check syntax, linking and expansions. Reports every error and warning.
    Validate,
    /// The whole workspace in one result: diagrams, nodes, edges, diagnostics and Markdown. Works with errors.
    /// --format html writes a self-contained interactive viewer.
    Export,
    /// Serve the interactive viewer on 127.0.0.1. The page follows edits to the files. Works with errors.
    Ui {
        /// Port to listen on. 0 picks a free port.
        #[arg(long, value_name = "N", default_value_t = 4747)]
        port: u16,
        /// Do not open a browser.
        #[arg(long)]
        no_open: bool,
    },
}

#[derive(Args)]
pub struct NeighborArgs {
    /// Node ID.
    pub node: String,
    /// Follow only edges with exactly this label (case-sensitive).
    #[arg(long, value_name = "LABEL")]
    pub edge_label: Option<String>,
    /// Include the full Markdown contents of returned nodes.
    #[arg(long)]
    pub expand: bool,
}

#[derive(Args)]
pub struct TraversalArgs {
    /// Node ID.
    pub node: String,
    /// Maximum number of edges to traverse. 0 returns only the root. Default: unlimited.
    #[arg(long, value_name = "N")]
    pub depth: Option<usize>,
    /// Follow only edges with exactly this label (case-sensitive).
    #[arg(long, value_name = "LABEL")]
    pub edge_label: Option<String>,
    /// Include the full Markdown contents of returned nodes.
    #[arg(long)]
    pub expand: bool,
}

#[derive(Args)]
pub struct SubgraphArgs {
    /// Node ID.
    pub node: String,
    /// Maximum number of edges to traverse when selecting nodes.
    #[arg(long, value_name = "N", default_value_t = 2)]
    pub depth: usize,
    /// Direction to traverse when selecting nodes.
    #[arg(long, value_enum, default_value_t = DirectionArg::Out)]
    pub direction: DirectionArg,
    /// Follow and return only edges with exactly this label (case-sensitive).
    #[arg(long, value_name = "LABEL")]
    pub edge_label: Option<String>,
    /// Include the full Markdown contents of returned nodes.
    #[arg(long)]
    pub expand: bool,
}

#[derive(Args)]
pub struct PathArgs {
    /// Start node ID.
    pub from: String,
    /// End node ID.
    pub to: String,
    /// Follow only edges with exactly this label (case-sensitive).
    #[arg(long, value_name = "LABEL")]
    pub edge_label: Option<String>,
    /// Include the full Markdown contents of returned nodes.
    #[arg(long)]
    pub expand: bool,
}

#[derive(Args)]
pub struct ReachableArgs {
    /// Start node ID.
    pub from: String,
    /// End node ID.
    pub to: String,
    /// Follow only edges with exactly this label (case-sensitive).
    #[arg(long, value_name = "LABEL")]
    pub edge_label: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, ValueEnum)]
pub enum DirectionArg {
    Out,
    In,
    Both,
}

impl From<DirectionArg> for Direction {
    fn from(direction: DirectionArg) -> Self {
        match direction {
            DirectionArg::Out => Direction::Out,
            DirectionArg::In => Direction::In,
            DirectionArg::Both => Direction::Both,
        }
    }
}

impl Command {
    pub fn name(&self) -> &'static str {
        match self {
            Command::Agent => "agent",
            Command::Conventions => "conventions",
            Command::Schema { .. } => "schema",
            Command::Overview => "overview",
            Command::List => "list",
            Command::Nodes => "nodes",
            Command::Find { .. } => "find",
            Command::Inspect { .. } => "inspect",
            Command::Children(_) => "children",
            Command::Parents(_) => "parents",
            Command::Descendants(_) => "descendants",
            Command::Ancestors(_) => "ancestors",
            Command::Neighbors(_) => "neighbors",
            Command::Path(_) => "path",
            Command::Reachable(_) => "reachable",
            Command::Subgraph(_) => "subgraph",
            Command::Validate => "validate",
            Command::Export => "export",
            Command::Ui { .. } => "ui",
        }
    }

    pub fn expand(&self) -> bool {
        match self {
            Command::Inspect { expand, .. } => *expand,
            Command::Children(args) | Command::Parents(args) => args.expand,
            Command::Descendants(args) | Command::Ancestors(args) | Command::Neighbors(args) => args.expand,
            Command::Subgraph(args) => args.expand,
            Command::Path(args) => args.expand,
            _ => false,
        }
    }
}

/// Per-command facts the parser does not know. The first format is the default.
pub struct CommandSpec {
    pub name: &'static str,
    pub formats: &'static [Format],
    pub output: &'static str,
    pub example: &'static str,
}

const DOCUMENTATION: &[Format] = &[Format::Text];
const DATA: &[Format] = &[Format::Json, Format::Text];
const GRAPH: &[Format] = &[Format::Json, Format::Text, Format::Mermaid];
const GRAPH_OUTPUT: &str = "{schema_version, command, root, nodes: [Node], edges: [Edge], documents?: {path: markdown}}";

pub const COMMAND_SPECS: &[CommandSpec] = &[
    CommandSpec { name: "agent", formats: DOCUMENTATION, output: "plain text guide", example: "kh agent" },
    CommandSpec { name: "conventions", formats: DOCUMENTATION, output: "plain text rules", example: "kh conventions" },
    CommandSpec {
        name: "schema",
        formats: &[Format::Json],
        output: "{schema_version, tool, version, global_options: [Option], commands: [{name, about, arguments, options, formats, default_format, output, example}], types, exit_codes}",
        example: "kh schema descendants",
    },
    CommandSpec {
        name: "overview",
        formats: DATA,
        output: "{schema_version, command, files, nodes, edges, expansions, documents, component_count, components: [{first_node, size}], has_cycles, terminal_nodes, nodes_without_expansions}",
        example: "kh overview",
    },
    CommandSpec {
        name: "list",
        formats: DATA,
        output: "{schema_version, command, diagrams: [{file, definitions, references, edges, expansions}]}",
        example: "kh list",
    },
    CommandSpec { name: "nodes", formats: DATA, output: "{schema_version, command, nodes: [Node]}", example: "kh nodes" },
    CommandSpec {
        name: "find",
        formats: DATA,
        output: "{schema_version, command, query, nodes: [Node]}",
        example: "kh find payment",
    },
    CommandSpec {
        name: "inspect",
        formats: DATA,
        output: "{schema_version, command, node: Node, incoming: [Edge], outgoing: [Edge], documents?: {path: markdown}}",
        example: "kh inspect payment_start --expand",
    },
    CommandSpec { name: "children", formats: GRAPH, output: GRAPH_OUTPUT, example: "kh children auth_login --edge-label success" },
    CommandSpec { name: "parents", formats: GRAPH, output: GRAPH_OUTPUT, example: "kh parents payment_start" },
    CommandSpec { name: "descendants", formats: GRAPH, output: GRAPH_OUTPUT, example: "kh descendants payment_start --depth 2" },
    CommandSpec { name: "ancestors", formats: GRAPH, output: GRAPH_OUTPUT, example: "kh ancestors payment_invoice" },
    CommandSpec { name: "neighbors", formats: GRAPH, output: GRAPH_OUTPUT, example: "kh neighbors app_home --depth 1" },
    CommandSpec {
        name: "path",
        formats: GRAPH,
        output: "{schema_version, command, from, to, found, path: [NodeId], nodes: [Node] (path order), edges: [Edge] (path order), documents?: {path: markdown}}",
        example: "kh path auth_login payment_invoice",
    },
    CommandSpec {
        name: "reachable",
        formats: DATA,
        output: "{schema_version, command, from, to, reachable}",
        example: "kh reachable auth_login payment_invoice",
    },
    CommandSpec {
        name: "subgraph",
        formats: GRAPH,
        output: GRAPH_OUTPUT,
        example: "kh subgraph app_home --direction both --depth 1 --format mermaid",
    },
    CommandSpec {
        name: "validate",
        formats: DATA,
        output: "{schema_version, command, valid, error_count, warning_count, diagnostics: [Diagnostic]}",
        example: "kh validate",
    },
    CommandSpec {
        name: "export",
        formats: &[Format::Json, Format::Html],
        output: "{schema_version, command, valid, diagrams: [{file, definitions, references, edges, expansions}], nodes: [Node], edges: [Edge], diagnostics: [Diagnostic], documents: {path: markdown}}",
        example: "kh export --format html > workspace.html",
    },
    CommandSpec {
        name: "ui",
        formats: DOCUMENTATION,
        output: "serves the viewer until stopped; prints the URL on stderr",
        example: "kh ui --port 4747",
    },
];

pub fn command_spec(name: &str) -> Option<&'static CommandSpec> {
    COMMAND_SPECS.iter().find(|spec| spec.name == name)
}

/// Command definitions for `kh schema`, read from the same clap definitions that parse the arguments.
pub fn schema_json(only_command: Option<&str>) -> Result<Value, String> {
    let root = Cli::command();
    let global_options: Vec<Value> = root.get_arguments().filter(|argument| argument.is_global_set()).map(argument_json).collect();
    let commands: Vec<Value> = root
        .get_subcommands()
        .filter(|command| only_command.is_none_or(|name| command.get_name() == name))
        .filter_map(|command| {
            let spec = command_spec(command.get_name())?;
            let (arguments, options): (Vec<&Arg>, Vec<&Arg>) =
                command.get_arguments().partition(|argument| argument.is_positional());
            Some(json!({
                "name": spec.name,
                "about": command.get_about().map(|about| about.to_string()),
                "arguments": arguments.into_iter().map(argument_json).collect::<Vec<_>>(),
                "options": options.into_iter().map(argument_json).collect::<Vec<_>>(),
                "formats": spec.formats.iter().map(|format| format.as_str()).collect::<Vec<_>>(),
                "default_format": spec.formats[0].as_str(),
                "output": spec.output,
                "example": spec.example,
            }))
        })
        .collect();
    if commands.is_empty() {
        let names: Vec<&str> = COMMAND_SPECS.iter().map(|spec| spec.name).collect();
        return Err(format!("unknown command '{}'; known commands: {}", only_command.unwrap_or_default(), names.join(", ")));
    }
    Ok(json!({
        "schema_version": SCHEMA_VERSION,
        "tool": "kh",
        "version": env!("CARGO_PKG_VERSION"),
        "global_options": global_options,
        "commands": commands,
        "types": {
            "Node": "{id, label, definition: SourceLocation, references: [SourceLocation], expansions: [path]}",
            "Edge": "{from, to, label: string|null, source: SourceLocation}",
            "SourceLocation": "{file (workspace-relative, / separators), line (1-based), column (1-based, bytes)}",
            "Diagnostic": "{severity: error|warning, code, message, location: SourceLocation|null, related: [SourceLocation]}",
            "Error": "{schema_version, error: {code, message, recovery, suggestions?, diagnostics?}} on stderr",
        },
        "exit_codes": {
            "0": "success or valid workspace (warnings allowed)",
            "1": "invalid graph or failed validation",
            "2": "invalid arguments or unsupported format",
            "3": "requested node not found",
            "4": "filesystem or internal failure",
        },
    }))
}

fn argument_json(argument: &Arg) -> Value {
    let takes_value = argument.get_action().takes_values();
    let possible_values: Vec<String> =
        argument.get_possible_values().iter().map(|value| value.get_name().to_string()).collect();
    let value_type = if !takes_value {
        "boolean"
    } else if !possible_values.is_empty() {
        "enum"
    } else if argument.get_value_names().is_some_and(|names| names.iter().any(|name| name == "N")) {
        "integer"
    } else {
        "string"
    };
    let name = match argument.get_long() {
        Some(long) => format!("--{long}"),
        None => argument.get_id().to_string().to_uppercase(),
    };
    let default = argument.get_default_values().first().filter(|_| takes_value).map(|value| value.to_string_lossy().to_string());
    json!({
        "name": name,
        "type": value_type,
        "required": argument.is_required_set(),
        "default": default,
        "possible_values": if takes_value { possible_values } else { Vec::new() },
        "help": argument.get_help().map(|help| help.to_string()),
    })
}
