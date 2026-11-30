/// A position in a workspace file. Columns count bytes from 1.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceLocation {
    pub file: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diagnostic {
    pub location: Option<SourceLocation>,
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
    pub related: Vec<SourceLocation>,
}

impl Diagnostic {
    pub fn error(code: &'static str, message: impl Into<String>, location: Option<SourceLocation>) -> Self {
        Diagnostic { location, severity: Severity::Error, code, message: message.into(), related: Vec::new() }
    }

    pub fn warning(code: &'static str, message: impl Into<String>, location: Option<SourceLocation>) -> Self {
        Diagnostic { location, severity: Severity::Warning, code, message: message.into(), related: Vec::new() }
    }

    pub fn with_related(mut self, location: SourceLocation) -> Self {
        self.related.push(location);
        self
    }
}
