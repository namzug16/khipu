//! JSON, text and Mermaid serializers.

use std::fmt::Write;

use khipu::diagnostic::{Diagnostic, Severity, SourceLocation};
use khipu::graph::{Edge, GraphSelection, Node, Workspace};
use serde_json::{Value, json};

pub const SCHEMA_VERSION: u64 = 1;

pub fn location_json(location: &SourceLocation) -> Value {
    json!({"file": location.file, "line": location.line, "column": location.column})
}

pub fn node_json(node: &Node) -> Value {
    json!({
        "id": node.id,
        "label": node.label,
        "definition": location_json(&node.definition),
        "references": node.references.iter().map(location_json).collect::<Vec<_>>(),
        "expansions": node.expansions,
    })
}

pub fn edge_json(edge: &Edge) -> Value {
    json!({"from": edge.from, "to": edge.to, "label": edge.label, "source": location_json(&edge.source)})
}

pub fn diagnostic_json(diagnostic: &Diagnostic) -> Value {
    json!({
        "severity": diagnostic.severity.as_str(),
        "code": diagnostic.code,
        "message": diagnostic.message,
        "location": diagnostic.location.as_ref().map(location_json),
        "related": diagnostic.related.iter().map(location_json).collect::<Vec<_>>(),
    })
}

pub fn nodes_json<'a>(workspace: &Workspace, ids: impl IntoIterator<Item = &'a String>) -> Vec<Value> {
    ids.into_iter().map(|id| node_json(&workspace.nodes[id])).collect()
}

pub fn edges_json<'a>(workspace: &Workspace, indexes: impl IntoIterator<Item = &'a usize>) -> Vec<Value> {
    indexes.into_iter().map(|&index| edge_json(&workspace.edges[index])).collect()
}

pub fn selection_json(workspace: &Workspace, command: &str, selection: &GraphSelection) -> Value {
    json!({
        "schema_version": SCHEMA_VERSION,
        "command": command,
        "root": selection.root,
        "nodes": nodes_json(workspace, &selection.nodes),
        "edges": edges_json(workspace, &selection.edges),
    })
}

pub fn overview_json(workspace: &Workspace) -> Value {
    let components = workspace.components();
    let mut documents: Vec<&String> = workspace.nodes.values().flat_map(|node| &node.expansions).collect();
    documents.sort();
    documents.dedup();
    json!({
        "schema_version": SCHEMA_VERSION,
        "command": "overview",
        "files": workspace.diagrams.len(),
        "nodes": workspace.nodes.len(),
        "edges": workspace.edges.len(),
        "expansions": workspace.nodes.values().map(|node| node.expansions.len()).sum::<usize>(),
        "documents": documents.len(),
        "component_count": components.len(),
        "components": components.iter().map(|component| json!({
            "first_node": component.first(),
            "size": component.len(),
        })).collect::<Vec<_>>(),
        "has_cycles": workspace.has_cycle(),
        "terminal_nodes": workspace.nodes.keys().filter(|id| workspace.out_degree(id) == 0).count(),
        "nodes_without_expansions": workspace.nodes.values().filter(|node| node.expansions.is_empty()).count(),
    })
}

fn diagrams_json(workspace: &Workspace) -> Vec<Value> {
    workspace
        .diagrams
        .iter()
        .map(|diagram| {
            json!({
                "file": diagram.file,
                "definitions": diagram.definitions,
                "references": diagram.references,
                "edges": diagram.edges,
                "expansions": diagram.expansions,
            })
        })
        .collect()
}

pub fn list_json(workspace: &Workspace) -> Value {
    json!({"schema_version": SCHEMA_VERSION, "command": "list", "diagrams": diagrams_json(workspace)})
}

/// The graph contains only the parts that linked correctly, so an invalid workspace exports a partial graph.
pub fn export_json(workspace: &Workspace, diagnostics: &[Diagnostic], documents: Value) -> Value {
    json!({
        "schema_version": SCHEMA_VERSION,
        "command": "export",
        "valid": !diagnostics.iter().any(|diagnostic| diagnostic.severity == Severity::Error),
        "diagrams": diagrams_json(workspace),
        "nodes": nodes_json(workspace, workspace.nodes.keys()),
        "edges": workspace.edges.iter().map(edge_json).collect::<Vec<_>>(),
        "diagnostics": diagnostics.iter().map(diagnostic_json).collect::<Vec<_>>(),
        "documents": documents,
    })
}

pub fn validation_json(diagnostics: &[Diagnostic]) -> Value {
    let error_count = diagnostics.iter().filter(|diagnostic| diagnostic.severity == Severity::Error).count();
    json!({
        "schema_version": SCHEMA_VERSION,
        "command": "validate",
        "valid": error_count == 0,
        "error_count": error_count,
        "warning_count": diagnostics.len() - error_count,
        "diagnostics": diagnostics.iter().map(diagnostic_json).collect::<Vec<_>>(),
    })
}

pub fn render_json(value: &Value) -> String {
    let mut text = serde_json::to_string_pretty(value).expect("JSON values always serialize");
    text.push('\n');
    text
}

/// The viewer app from `ui/`, built by `make ui` into one file with a placeholder for the data.
pub const VIEWER: &str = include_str!("../ui/dist/index.html");
const VIEWER_DATA_PLACEHOLDER: &str = "\"__KHIPU_DATA__\"";

/// Puts the export into the viewer's JSON data tag.
pub fn render_viewer(export: &Value) -> String {
    // `<` as \u003c stays valid JSON, and `</script>` in a label or document cannot close the data tag.
    let data = serde_json::to_string(export).expect("JSON values always serialize").replace('<', "\\u003c");
    VIEWER.replacen(VIEWER_DATA_PLACEHOLDER, &data, 1)
}

/// Exports a self-contained flowchart: every node defined once with its canonical label.
pub fn render_mermaid(workspace: &Workspace, selection: &GraphSelection) -> String {
    // shortcut: `"` and `|` become Mermaid entity codes, which Khipu reads back literally; fine until labels need them
    let escape = |label: &str| label.replace('"', "#quot;").replace('|', "#124;");
    let mut text = String::from("flowchart TD\n");
    for id in &selection.nodes {
        let _ = writeln!(text, "    {id}[\"{}\"]", escape(&workspace.nodes[id].label));
    }
    for &index in &selection.edges {
        let edge = &workspace.edges[index];
        let _ = match &edge.label {
            Some(label) => writeln!(text, "    {} -->|\"{}\"| {}", edge.from, escape(label), edge.to),
            None => writeln!(text, "    {} --> {}", edge.from, edge.to),
        };
    }
    text
}

/// Renders any result value as indented, human-readable text.
pub fn render_text(value: &Value) -> String {
    let mut text = String::new();
    write_entries(&mut text, value, 0);
    text
}

fn write_entries(text: &mut String, value: &Value, indent: usize) {
    let Value::Object(map) = value else { return };
    for (key, field) in map {
        if key != "schema_version" {
            write_field(text, key, field, indent);
        }
    }
}

fn write_field(text: &mut String, key: &str, value: &Value, indent: usize) {
    let pad = " ".repeat(indent);
    if let Value::String(content) = value
        && content.contains('\n')
    {
        let _ = writeln!(text, "{pad}{key}:");
        for line in content.lines() {
            let _ = writeln!(text, "{pad}  | {line}");
        }
    } else if value.as_array().is_some_and(Vec::is_empty) {
        let _ = writeln!(text, "{pad}{key}: (none)");
    } else if let Some(line) = inline(value) {
        let _ = writeln!(text, "{pad}{key}: {line}");
    } else if let Value::Array(items) = value {
        let _ = writeln!(text, "{pad}{key}:");
        for item in items {
            match inline(item) {
                Some(line) => {
                    let _ = writeln!(text, "{pad}  - {line}");
                }
                None => {
                    let _ = writeln!(text, "{pad}  -");
                    write_entries(text, item, indent + 4);
                }
            }
        }
    } else {
        let _ = writeln!(text, "{pad}{key}:");
        write_entries(text, value, indent + 2);
    }
}

/// One-line form for scalars and the well-known result objects.
fn inline(value: &Value) -> Option<String> {
    let field = |name: &str| value.get(name).and_then(inline).unwrap_or_default();
    match value {
        Value::Null => Some("-".to_string()),
        Value::String(text) => Some(text.clone()),
        Value::Bool(_) | Value::Number(_) => Some(value.to_string()),
        Value::Object(map) if map.contains_key("file") && map.contains_key("line") => {
            Some(format!("{}:{}:{}", field("file"), field("line"), field("column")))
        }
        Value::Object(map) if map.contains_key("from") && map.contains_key("source") => {
            let label = map.get("label").and_then(Value::as_str).map(|label| format!(" [{label}]")).unwrap_or_default();
            Some(format!("{} -> {}{label}  ({})", field("from"), field("to"), field("source")))
        }
        Value::Object(map) if map.contains_key("id") && map.contains_key("definition") => {
            let docs = field("expansions");
            let docs = if docs.is_empty() { String::new() } else { format!("  docs: {docs}") };
            Some(format!("{} \"{}\"  ({}){docs}", field("id"), field("label"), field("definition")))
        }
        Value::Object(map) if map.contains_key("severity") && map.contains_key("code") => {
            Some(format!("{}: {} {}: {}", field("location"), field("severity"), field("code"), field("message")))
        }
        Value::Array(items) if items.iter().all(|item| !item.is_object() && !item.is_array()) => {
            Some(items.iter().map(|item| inline(item).unwrap_or_default()).collect::<Vec<_>>().join(", "))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_has_exactly_one_data_placeholder() {
        assert_eq!(VIEWER.matches(VIEWER_DATA_PLACEHOLDER).count(), 1, "run make ui");
    }

    #[test]
    fn viewer_data_cannot_close_its_script_tag() {
        let html = render_viewer(&json!({"label": "</script><script>alert(1)</script>"}));
        assert!(!html.contains("</script><script>alert"));
        assert!(html.contains(r#"{"label":"\u003c/script>\u003cscript>alert(1)\u003c/script>"}"#));
    }
}
