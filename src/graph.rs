//! Graph model, cross-file linker, validation and traversal.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::diagnostic::{Diagnostic, Severity, SourceLocation};
use crate::mermaid::parse_diagram;
use crate::workspace::{WorkspaceFileError, discover_mermaid_files, read_workspace_file, resolve_expansion_path};

#[derive(Debug, Clone)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub definition: SourceLocation,
    pub references: Vec<SourceLocation>,
    /// Normalized workspace-relative Markdown paths, sorted.
    pub expansions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub source: SourceLocation,
}

#[derive(Debug, Clone)]
pub struct DiagramSummary {
    pub file: String,
    pub definitions: usize,
    pub references: usize,
    pub edges: usize,
    pub expansions: usize,
}

#[derive(Debug)]
pub struct Workspace {
    pub root: PathBuf,
    pub diagrams: Vec<DiagramSummary>,
    pub nodes: BTreeMap<String, Node>,
    /// Sorted by source ID, target ID, label, file and location. Indexes into this list are snapshot-local.
    pub edges: Vec<Edge>,
    outgoing: BTreeMap<String, Vec<usize>>,
    incoming: BTreeMap<String, Vec<usize>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Out,
    In,
    Both,
}

/// Nodes and edges selected by a query. Edge indexes sort in the documented edge order.
#[derive(Debug, Clone)]
pub struct GraphSelection {
    pub root: String,
    pub nodes: BTreeSet<String>,
    pub edges: BTreeSet<usize>,
}

/// Builds a fresh snapshot from disk. Returns the graph and a sorted list of all diagnostics.
/// The graph contains only the parts that linked correctly; check the diagnostics before a query.
pub fn build_workspace(root: &Path) -> io::Result<(Workspace, Vec<Diagnostic>)> {
    let files = discover_mermaid_files(root)?;
    let mut diagnostics = Vec::new();
    if files.is_empty() {
        diagnostics.push(Diagnostic::warning(
            "EMPTY_WORKSPACE",
            format!("no .mmd files found under '{}'; check --dir", root.display()),
            None,
        ));
    }

    let mut parsed = Vec::new();
    for file in &files {
        let bytes = fs::read(root.join(file))?;
        let diagram = match String::from_utf8(bytes) {
            Ok(source) => parse_diagram(file, &source),
            Err(_) => {
                let location = SourceLocation { file: file.clone(), line: 1, column: 1 };
                let mut diagram = crate::mermaid::ParsedDiagram::default();
                diagram.diagnostics.push(Diagnostic::error("INVALID_SYNTAX", "file is not valid UTF-8", Some(location)));
                diagram
            }
        };
        diagnostics.extend(diagram.diagnostics.iter().cloned());
        parsed.push((file, diagram));
    }

    // Phase 1: canonical definitions, from every file, before any reference is resolved.
    let mut nodes: BTreeMap<String, Node> = BTreeMap::new();
    for (_, diagram) in &parsed {
        for occurrence in &diagram.nodes {
            let Some(label) = &occurrence.label else { continue };
            match nodes.entry(occurrence.id.clone()) {
                Entry::Vacant(entry) => {
                    entry.insert(Node {
                        id: occurrence.id.clone(),
                        label: label.clone(),
                        definition: occurrence.location.clone(),
                        references: Vec::new(),
                        expansions: Vec::new(),
                    });
                }
                Entry::Occupied(entry) => {
                    let first = &entry.get().definition;
                    let message = format!(
                        "node '{}' is already defined at {}:{}; keep one labeled definition and use the bare ID elsewhere",
                        occurrence.id, first.file, first.line
                    );
                    diagnostics.push(
                        Diagnostic::error("DUPLICATE_NODE", message, Some(occurrence.location.clone()))
                            .with_related(first.clone()),
                    );
                }
            }
        }
    }

    // Phase 2: references, edges and expansions.
    let mut edges = Vec::new();
    for (_, diagram) in &parsed {
        for occurrence in diagram.nodes.iter().filter(|occurrence| occurrence.label.is_none()) {
            match nodes.get_mut(&occurrence.id) {
                Some(node) => node.references.push(occurrence.location.clone()),
                None => diagnostics.push(Diagnostic::error(
                    "UNRESOLVED_NODE",
                    format!(
                        "node '{0}' has no labeled definition; add `{0}[Label]` to exactly one diagram",
                        occurrence.id
                    ),
                    Some(occurrence.location.clone()),
                )),
            }
        }
        for edge in &diagram.edges {
            if nodes.contains_key(&edge.from) && nodes.contains_key(&edge.to) {
                edges.push(Edge {
                    from: edge.from.clone(),
                    to: edge.to.clone(),
                    label: edge.label.clone(),
                    source: edge.location.clone(),
                });
            }
        }
        for doc in &diagram.docs {
            let Some(node) = nodes.get_mut(&doc.node) else {
                diagnostics.push(Diagnostic::error(
                    "INVALID_EXPANSION_TARGET",
                    format!("@doc refers to node '{}', which does not exist", doc.node),
                    Some(doc.location.clone()),
                ));
                continue;
            };
            let path = match resolve_expansion_path(&doc.location.file, &doc.path) {
                Ok(path) => path,
                Err(reason) => {
                    diagnostics.push(Diagnostic::error("INVALID_EXPANSION_PATH", reason, Some(doc.location.clone())));
                    continue;
                }
            };
            match read_workspace_file(root, &path) {
                Ok(_) => {
                    if !node.expansions.contains(&path) {
                        node.expansions.push(path);
                    }
                }
                Err(WorkspaceFileError::Symlink) => diagnostics.push(Diagnostic::error(
                    "INVALID_EXPANSION_PATH",
                    format!("'{path}' goes through a symlink, which is not allowed"),
                    Some(doc.location.clone()),
                )),
                Err(WorkspaceFileError::Unreadable(reason)) => diagnostics.push(Diagnostic::error(
                    "MISSING_EXPANSION",
                    format!("cannot read '{path}': {reason}"),
                    Some(doc.location.clone()),
                )),
            }
        }
    }
    for node in nodes.values_mut() {
        node.expansions.sort();
    }

    edges.sort_by(|a, b| (&a.from, &a.to, &a.label, &a.source).cmp(&(&b.from, &b.to, &b.label, &b.source)));
    for pair in edges.windows(2) {
        let (first, second) = (&pair[0], &pair[1]);
        if (&first.from, &first.to, &first.label) == (&second.from, &second.to, &second.label) {
            diagnostics.push(
                Diagnostic::warning(
                    "DUPLICATE_EDGE",
                    format!("edge {} -> {} with the same label is repeated", second.from, second.to),
                    Some(second.source.clone()),
                )
                .with_related(first.source.clone()),
            );
        }
    }

    let mut outgoing: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut incoming: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, edge) in edges.iter().enumerate() {
        outgoing.entry(edge.from.clone()).or_default().push(index);
        incoming.entry(edge.to.clone()).or_default().push(index);
    }

    let diagrams = parsed
        .iter()
        .map(|(file, diagram)| DiagramSummary {
            file: file.to_string(),
            definitions: diagram.nodes.iter().filter(|occurrence| occurrence.label.is_some()).count(),
            references: diagram.nodes.iter().filter(|occurrence| occurrence.label.is_none()).count(),
            edges: diagram.edges.len(),
            expansions: diagram.docs.len(),
        })
        .collect();

    diagnostics.sort();
    let workspace = Workspace { root: root.to_path_buf(), diagrams, nodes, edges, outgoing, incoming };
    Ok((workspace, diagnostics))
}

pub fn has_errors(diagnostics: &[Diagnostic]) -> bool {
    diagnostics.iter().any(|diagnostic| diagnostic.severity == Severity::Error)
}

impl Workspace {
    /// Edges incident to `id` in `direction` that match the label filter, as (edge index, neighbor ID).
    fn incident(&self, id: &str, direction: Direction, edge_label: Option<&str>) -> Vec<(usize, &str)> {
        let mut result = Vec::new();
        if direction != Direction::In {
            for &index in self.outgoing.get(id).into_iter().flatten() {
                result.push((index, self.edges[index].to.as_str()));
            }
        }
        if direction != Direction::Out {
            for &index in self.incoming.get(id).into_iter().flatten() {
                result.push((index, self.edges[index].from.as_str()));
            }
        }
        result.retain(|(index, _)| edge_label.is_none_or(|label| self.edges[*index].label.as_deref() == Some(label)));
        result
    }

    /// Breadth-first traversal from `root`. Returns every reached node and every edge examined
    /// from a node whose depth is below `max_depth` (unlimited when `None`).
    pub fn traverse(
        &self,
        root: &str,
        direction: Direction,
        max_depth: Option<usize>,
        edge_label: Option<&str>,
    ) -> GraphSelection {
        let mut selection =
            GraphSelection { root: root.to_string(), nodes: BTreeSet::from([root.to_string()]), edges: BTreeSet::new() };
        let mut queue = VecDeque::from([(root.to_string(), 0)]);
        while let Some((id, depth)) = queue.pop_front() {
            if max_depth.is_some_and(|max_depth| depth >= max_depth) {
                continue;
            }
            for (edge_index, neighbor) in self.incident(&id, direction, edge_label) {
                selection.edges.insert(edge_index);
                if selection.nodes.insert(neighbor.to_string()) {
                    queue.push_back((neighbor.to_string(), depth + 1));
                }
            }
        }
        selection
    }

    /// Nodes selected by `traverse`, plus every matching edge between any two selected nodes.
    pub fn subgraph(&self, root: &str, direction: Direction, depth: usize, edge_label: Option<&str>) -> GraphSelection {
        let mut selection = self.traverse(root, direction, Some(depth), edge_label);
        selection.edges = (0..self.edges.len())
            .filter(|&index| {
                let edge = &self.edges[index];
                selection.nodes.contains(&edge.from)
                    && selection.nodes.contains(&edge.to)
                    && edge_label.is_none_or(|label| edge.label.as_deref() == Some(label))
            })
            .collect();
        selection
    }

    /// One deterministic shortest directed path, as edge indexes in path order.
    /// `Some(vec![])` when `from == to`; `None` when `to` is unreachable.
    pub fn shortest_path(&self, from: &str, to: &str, edge_label: Option<&str>) -> Option<Vec<usize>> {
        if from == to {
            return Some(Vec::new());
        }
        let mut reached_by: BTreeMap<&str, usize> = BTreeMap::new();
        let mut visited = BTreeSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(id) = queue.pop_front() {
            for (edge_index, neighbor) in self.incident(id, Direction::Out, edge_label) {
                if !visited.insert(neighbor) {
                    continue;
                }
                reached_by.insert(neighbor, edge_index);
                if neighbor == to {
                    let mut path = Vec::new();
                    let mut current = to;
                    while current != from {
                        let edge_index = reached_by[current];
                        path.push(edge_index);
                        current = &self.edges[edge_index].from;
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(neighbor);
            }
        }
        None
    }

    /// Weakly connected components, each sorted, ordered by their smallest node ID.
    pub fn components(&self) -> Vec<BTreeSet<String>> {
        let mut seen = BTreeSet::new();
        let mut components = Vec::new();
        for id in self.nodes.keys() {
            if seen.contains(id) {
                continue;
            }
            let component = self.traverse(id, Direction::Both, None, None).nodes;
            seen.extend(component.iter().cloned());
            components.push(component);
        }
        components
    }

    /// True when the directed graph has at least one cycle (Kahn's algorithm).
    pub fn has_cycle(&self) -> bool {
        let mut in_degree: BTreeMap<&str, usize> = self.nodes.keys().map(|id| (id.as_str(), 0)).collect();
        for edge in &self.edges {
            *in_degree.entry(&edge.to).or_default() += 1;
        }
        let mut queue: VecDeque<&str> = in_degree.iter().filter(|(_, degree)| **degree == 0).map(|(id, _)| *id).collect();
        let mut removed = 0;
        while let Some(id) = queue.pop_front() {
            removed += 1;
            for &index in self.outgoing.get(id).into_iter().flatten() {
                let degree = in_degree.get_mut(self.edges[index].to.as_str()).expect("edge target is a node");
                *degree -= 1;
                if *degree == 0 {
                    queue.push_back(&self.edges[index].to);
                }
            }
        }
        removed < self.nodes.len()
    }

    pub fn out_degree(&self, id: &str) -> usize {
        self.outgoing.get(id).map_or(0, Vec::len)
    }

    /// Case-insensitive literal search over node IDs and labels.
    pub fn find_nodes(&self, query: &str) -> Vec<&Node> {
        let query = query.to_lowercase();
        self.nodes
            .values()
            .filter(|node| node.id.to_lowercase().contains(&query) || node.label.to_lowercase().contains(&query))
            .collect()
    }

    /// Up to five node IDs similar to a missing `query`, in ID order.
    pub fn suggest_nodes(&self, query: &str) -> Vec<String> {
        let query = query.to_lowercase();
        let shared_prefix = |id: &str| id.chars().zip(query.chars()).take_while(|(a, b)| a == b).count();
        self.nodes
            .values()
            .filter(|node| {
                let id = node.id.to_lowercase();
                id.contains(&query)
                    || query.contains(&id)
                    || node.label.to_lowercase().contains(&query)
                    || shared_prefix(&id) >= 4.min(query.len())
            })
            .map(|node| node.id.clone())
            .take(5)
            .collect()
    }
}
