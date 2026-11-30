//! Workspace discovery and path safety.

use std::fs;
use std::io;
use std::path::Path;

/// Returns the workspace-relative paths (with `/` separators) of all `.mmd` files, in lexical order.
/// Hidden directories, `node_modules`, `target` and all symlinks are skipped.
pub fn discover_mermaid_files(root: &Path) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    walk(root, "", &mut found)?;
    found.sort();
    Ok(found)
}

fn walk(directory: &Path, relative_prefix: &str, found: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        // shortcut: non-UTF-8 file names are skipped, support them if a user needs it
        let Ok(name) = entry.file_name().into_string() else { continue };
        // file_type() does not follow symlinks, so a symlink is neither a dir nor a file here
        let file_type = entry.file_type()?;
        let relative_path = format!("{relative_prefix}{name}");
        if file_type.is_dir() {
            if !name.starts_with('.') && name != "node_modules" && name != "target" {
                walk(&entry.path(), &format!("{relative_path}/"), found)?;
            }
        } else if file_type.is_file() && name.ends_with(".mmd") {
            found.push(relative_path);
        }
    }
    Ok(())
}

/// Resolves an `@doc` path relative to the directory of the declaring diagram.
/// Returns the normalized workspace-relative path, or the reason the path is not allowed.
pub fn resolve_expansion_path(declaring_file: &str, declared_path: &str) -> Result<String, String> {
    let path = Path::new(declared_path);
    if path.has_root() || path.is_absolute() || declared_path.contains(':') {
        return Err(format!("absolute path '{declared_path}' is not allowed; use a path relative to the diagram"));
    }
    if !declared_path.ends_with(".md") {
        return Err(format!("'{declared_path}' is not a .md file"));
    }
    let mut segments: Vec<&str> = declaring_file.split('/').collect();
    segments.pop();
    for segment in declared_path.split(['/', '\\']) {
        match segment {
            "" | "." => {}
            ".." => {
                if segments.pop().is_none() {
                    return Err(format!("'{declared_path}' points outside the workspace"));
                }
            }
            other => segments.push(other),
        }
    }
    Ok(segments.join("/"))
}

#[derive(Debug)]
pub enum WorkspaceFileError {
    Symlink,
    Unreadable(String),
}

/// Reads a UTF-8 workspace file. Refuses to go through a symlink at any level of the path.
pub fn read_workspace_file(root: &Path, relative_path: &str) -> Result<String, WorkspaceFileError> {
    let mut current = root.to_path_buf();
    for segment in relative_path.split('/') {
        current.push(segment);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => return Err(WorkspaceFileError::Symlink),
            Ok(_) => {}
            Err(error) => return Err(WorkspaceFileError::Unreadable(error.to_string())),
        }
    }
    let bytes = fs::read(&current).map_err(|error| WorkspaceFileError::Unreadable(error.to_string()))?;
    String::from_utf8(bytes).map_err(|_| WorkspaceFileError::Unreadable("file is not valid UTF-8".to_string()))
}
