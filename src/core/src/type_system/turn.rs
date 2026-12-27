//! Static context scopes, versioned evidence and history bounds.
mod evidence;
pub mod history;
pub use evidence::Evidence;

pub fn validate_path(path: &str, pattern: bool) -> Result<(), String> {
    let mut segments = path.split('/').peekable();
    while let Some(segment) = segments.next() {
        if segment == "*" && pattern && segments.peek().is_none() {
            continue;
        }
        if matches!(segment, "" | "." | "..")
            || segment.contains(['*', '\\'])
            || segment.chars().any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(format!("invalid context path `{path}`"));
        }
    }
    Ok(())
}

pub fn is_valid_scope(scope: &str) -> bool {
    validate_path(scope, true).is_ok()
}

/// Containment for context scopes in the checker. Invalid
/// patterns never confer access, even when the parent scope is a wildcard.
pub fn path_covers(scope: &str, path: &str) -> bool {
    is_valid_scope(scope) && is_valid_scope(path) && covers(scope, path)
}

fn covers(scope: &str, path: &str) -> bool {
    scope == "*"
        || scope == path
        || scope.strip_suffix("/*").is_some_and(|base| {
            path.strip_prefix(base)
                .is_some_and(|rest| rest.starts_with('/'))
        })
}

#[cfg(test)]
mod tests;
