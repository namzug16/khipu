//! Constrained parser for the supported Mermaid flowchart subset.
//!
//! The parser works line by line. A line with an error adds no nodes or edges,
//! so invalid syntax never becomes a partial semantic graph.

use crate::diagnostic::{Diagnostic, SourceLocation};

#[derive(Debug, Clone)]
pub struct NodeOccurrence {
    pub id: String,
    /// `Some` for a labeled (canonical) definition, `None` for a bare reference.
    pub label: Option<String>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone)]
pub struct EdgeOccurrence {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone)]
pub struct DocDirective {
    pub node: String,
    pub path: String,
    pub location: SourceLocation,
}

#[derive(Debug, Default)]
pub struct ParsedDiagram {
    pub nodes: Vec<NodeOccurrence>,
    pub edges: Vec<EdgeOccurrence>,
    pub docs: Vec<DocDirective>,
    pub diagnostics: Vec<Diagnostic>,
}

const ORIENTATIONS: [&str; 5] = ["TB", "TD", "BT", "RL", "LR"];
const STYLING_KEYWORDS: [&str; 4] = ["style", "classDef", "class", "linkStyle"];
const UNSUPPORTED_KEYWORDS: [&str; 4] = ["subgraph", "end", "direction", "click"];
// Longest openers first, so `([` wins over `(`.
const NODE_SHAPES: [(&str, &str); 9] = [
    ("([", "])"),
    ("[[", "]]"),
    ("[(", ")]"),
    ("((", "))"),
    ("{{", "}}"),
    ("[", "]"),
    ("(", ")"),
    ("{", "}"),
    (">", "]"),
];

/// A parse failure at a byte offset of the trimmed line.
struct LineError {
    offset: usize,
    code: &'static str,
    message: String,
}

fn invalid(offset: usize, message: impl Into<String>) -> LineError {
    LineError { offset, code: "INVALID_SYNTAX", message: message.into() }
}

fn unsupported(offset: usize, message: impl Into<String>) -> LineError {
    LineError { offset, code: "UNSUPPORTED_SYNTAX", message: message.into() }
}

pub fn is_valid_node_id(text: &str) -> bool {
    let mut characters = text.chars();
    characters.next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

pub fn parse_diagram(file: &str, source: &str) -> ParsedDiagram {
    let mut diagram = ParsedDiagram::default();
    let mut header_seen = false;
    for (line_index, raw_line) in source.lines().enumerate() {
        let indent = raw_line.len() - raw_line.trim_start().len();
        let line = raw_line.trim();
        let location_at = |offset: usize| SourceLocation {
            file: file.to_string(),
            line: line_index + 1,
            column: indent + offset + 1,
        };
        if line.is_empty() {
            continue;
        }
        let result = if let Some(comment) = line.strip_prefix("%%") {
            match comment.trim_start().strip_prefix('@') {
                Some(directive) => parse_directive(directive, &location_at, &mut diagram),
                None => Ok(()),
            }
        } else if !header_seen {
            header_seen = true;
            let header_result = parse_header(line);
            if let Err(error) = header_result {
                // The rest of the file is not a supported flowchart, so stop here to avoid noise.
                diagram.diagnostics.push(Diagnostic::error(error.code, error.message, Some(location_at(error.offset))));
                return diagram;
            }
            Ok(())
        } else {
            parse_statement_line(line, &location_at, &mut diagram)
        };
        if let Err(error) = result {
            diagram.diagnostics.push(Diagnostic::error(error.code, error.message, Some(location_at(error.offset))));
        }
    }
    if !header_seen {
        let location = SourceLocation { file: file.to_string(), line: 1, column: 1 };
        diagram.diagnostics.push(Diagnostic::error(
            "INVALID_SYNTAX",
            "missing `flowchart` or `graph` declaration",
            Some(location),
        ));
    }
    diagram
}

fn parse_header(line: &str) -> Result<(), LineError> {
    let mut words = line.trim_end_matches(';').split_whitespace();
    let diagram_type = words.next().unwrap_or_default();
    if diagram_type != "flowchart" && diagram_type != "graph" {
        return Err(unsupported(0, format!("diagram type '{diagram_type}' is not supported; use `flowchart` or `graph`")));
    }
    if let Some(orientation) = words.next()
        && !ORIENTATIONS.contains(&orientation)
    {
        return Err(invalid(0, format!("unknown orientation '{orientation}'; use one of TB, TD, BT, RL, LR")));
    }
    if words.next().is_some() {
        return Err(invalid(0, "unexpected text after the diagram declaration; put statements on new lines"));
    }
    Ok(())
}

fn parse_directive(
    directive: &str,
    location_at: &impl Fn(usize) -> SourceLocation,
    diagram: &mut ParsedDiagram,
) -> Result<(), LineError> {
    let malformed = |message: String| LineError { offset: 0, code: "INVALID_DIRECTIVE", message };
    let (name, arguments) = directive.split_once(char::is_whitespace).unwrap_or((directive, ""));
    if name != "doc" {
        return Err(malformed(format!("unknown directive '@{name}'; the only directive is `%% @doc NODE_ID PATH`")));
    }
    let arguments = arguments.trim();
    let (node, path) = arguments.split_once(char::is_whitespace).unwrap_or((arguments, ""));
    if !is_valid_node_id(node) {
        return Err(malformed(format!("'{node}' is not a valid node ID; expected `%% @doc NODE_ID PATH`")));
    }
    let path = path.trim();
    let path = if let Some(quoted) = path.strip_prefix('"') {
        match quoted.strip_suffix('"') {
            Some(inner) if !inner.contains('"') => inner,
            _ => return Err(malformed(format!("malformed quoted path {path}"))),
        }
    } else if path.contains(char::is_whitespace) {
        return Err(malformed(format!("path '{path}' contains whitespace; wrap it in double quotes")));
    } else {
        path
    };
    if path.is_empty() {
        return Err(malformed("missing path; expected `%% @doc NODE_ID PATH`".to_string()));
    }
    diagram.docs.push(DocDirective { node: node.to_string(), path: path.to_string(), location: location_at(0) });
    Ok(())
}

fn parse_statement_line(
    line: &str,
    location_at: &impl Fn(usize) -> SourceLocation,
    diagram: &mut ParsedDiagram,
) -> Result<(), LineError> {
    let first_word = line.split(|character: char| character.is_whitespace() || character == ';').next().unwrap_or_default();
    if STYLING_KEYWORDS.contains(&first_word) {
        return Ok(());
    }
    if UNSUPPORTED_KEYWORDS.contains(&first_word) {
        return Err(unsupported(0, format!("`{first_word}` is not supported in this version")));
    }

    // Collect into locals first, so a failing line adds nothing to the diagram.
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut parser = LineParser { line, position: 0 };
    loop {
        let mut previous_node: Option<String> = None;
        let mut pending_edge: Option<(Option<String>, usize)> = None;
        loop {
            parser.skip_spaces();
            let node_offset = parser.position;
            let id = parser.node_id()?;
            let label = parser.node_shape()?;
            parser.class_suffix();
            if let Some((edge_label, arrow_offset)) = pending_edge.take() {
                edges.push(EdgeOccurrence {
                    from: previous_node.take().unwrap_or_default(),
                    to: id.clone(),
                    label: edge_label,
                    location: location_at(arrow_offset),
                });
            }
            nodes.push(NodeOccurrence { id: id.clone(), label, location: location_at(node_offset) });
            previous_node = Some(id);
            parser.skip_spaces();
            if parser.at_end() || parser.rest().starts_with(';') {
                break;
            }
            let arrow_offset = parser.position;
            pending_edge = Some((parser.arrow()?, arrow_offset));
        }
        parser.position += 1; // skip `;` (or step past the end)
        parser.skip_spaces();
        if parser.at_end() {
            break;
        }
    }
    diagram.nodes.extend(nodes);
    diagram.edges.extend(edges);
    Ok(())
}

struct LineParser<'a> {
    line: &'a str,
    position: usize,
}

impl LineParser<'_> {
    fn rest(&self) -> &str {
        self.line.get(self.position..).unwrap_or_default()
    }

    fn at_end(&self) -> bool {
        self.position >= self.line.len()
    }

    fn skip_spaces(&mut self) {
        let rest = self.rest();
        self.position += rest.len() - rest.trim_start().len();
    }

    fn take_while(&mut self, accept: impl Fn(char) -> bool) -> &str {
        let start = self.position;
        let length = self.rest().find(|character| !accept(character)).unwrap_or(self.rest().len());
        self.position += length;
        &self.line[start..self.position]
    }

    fn node_id(&mut self) -> Result<String, LineError> {
        let start = self.position;
        match self.rest().chars().next() {
            Some(character) if character.is_ascii_alphabetic() || character == '_' => {}
            Some(character) if character.is_ascii_digit() => {
                let id = self.take_while(|c| c.is_ascii_alphanumeric() || c == '_');
                return Err(LineError {
                    offset: start,
                    code: "INVALID_NODE_ID",
                    message: format!("node ID '{id}' must match [A-Za-z_][A-Za-z0-9_]*"),
                });
            }
            Some('&') => return Err(unsupported(start, "the `&` operator is not supported; write one edge per line")),
            _ => return Err(invalid(start, "expected a node ID")),
        }
        Ok(self.take_while(|c| c.is_ascii_alphanumeric() || c == '_').to_string())
    }

    fn node_shape(&mut self) -> Result<Option<String>, LineError> {
        let start = self.position;
        let Some((open, close)) = NODE_SHAPES.iter().find(|(open, _)| self.rest().starts_with(open)) else {
            return Ok(None);
        };
        self.position += open.len();
        let label = if self.rest().starts_with('"') {
            let Some(length) = self.rest()[1..].find('"') else {
                return Err(invalid(start, "unclosed quoted label"));
            };
            let label = self.rest()[1..=length].to_string();
            self.position += length + 2;
            if !self.rest().starts_with(close) {
                return Err(invalid(self.position, format!("expected `{close}` after the quoted label")));
            }
            label
        } else {
            let Some(length) = self.rest().find(close) else {
                return Err(invalid(start, format!("unclosed node label; expected `{close}`")));
            };
            let label = self.rest()[..length].trim().to_string();
            self.position += length;
            label
        };
        self.position += close.len();
        check_label(&label, start)?;
        Ok(Some(label))
    }

    fn class_suffix(&mut self) {
        if self.rest().starts_with(":::") {
            self.position += 3;
            self.take_while(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        }
    }

    /// Parses a directed arrow with an optional label. Returns the edge label.
    fn arrow(&mut self) -> Result<Option<String>, LineError> {
        let start = self.position;
        let rest = self.rest();
        if let Some(length) = directed_arrow_length(rest) {
            self.position += length;
            self.skip_spaces();
            if !self.rest().starts_with('|') {
                return Ok(None);
            }
            let Some(length) = self.rest()[1..].find('|') else {
                return Err(invalid(self.position, "unclosed edge label; expected `|`"));
            };
            let label = edge_label(&self.rest()[1..=length], self.position)?;
            self.position += length + 2;
            return Ok(Some(label));
        }
        if let Some(text) = rest.strip_prefix("-- ")
            && let Some(length) = text.find("-->")
        {
            let label = edge_label(&text[..length], start)?;
            self.position += 3 + length + 3;
            return Ok(Some(label));
        }
        let unsupported_links = ["---", "===", "-.-", "~~~", "--o", "--x", "<", "&"];
        if unsupported_links.iter().any(|link| rest.starts_with(link)) {
            return Err(unsupported(start, "only directed arrows (`-->`, `==>`, `-.->`) are supported"));
        }
        Err(invalid(start, "expected an arrow such as `-->` or the end of the statement"))
    }
}

/// Length of a directed arrow at the start of `text`: `-->`, `--->`, `==>`, `-.->`, ...
fn directed_arrow_length(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let run_length = |byte: u8, from: usize| bytes[from..].iter().take_while(|&&b| b == byte).count();
    let dashes = run_length(b'-', 0);
    if dashes >= 2 && bytes.get(dashes) == Some(&b'>') {
        return Some(dashes + 1);
    }
    let equals = run_length(b'=', 0);
    if equals >= 2 && bytes.get(equals) == Some(&b'>') {
        return Some(equals + 1);
    }
    if dashes == 1 {
        let dots = run_length(b'.', 1);
        if dots >= 1 && bytes.get(1 + dots) == Some(&b'-') && bytes.get(2 + dots) == Some(&b'>') {
            return Some(3 + dots);
        }
    }
    None
}

fn edge_label(raw: &str, offset: usize) -> Result<String, LineError> {
    let trimmed = raw.trim();
    let label = trimmed.strip_prefix('"').and_then(|inner| inner.strip_suffix('"')).unwrap_or(trimmed);
    check_label(label, offset)?;
    Ok(label.to_string())
}

fn check_label(label: &str, offset: usize) -> Result<(), LineError> {
    if label.is_empty() {
        return Err(invalid(offset, "empty label"));
    }
    if label.contains('<') {
        return Err(unsupported(offset, "HTML labels are not supported"));
    }
    Ok(())
}
