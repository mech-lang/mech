//! Path containment shared by source views and runtime capability checks.
#[cfg(feature = "no_std")]
use alloc::string::String;

/// The provider sees the resource name from its base URI, even when
/// a source document accesses the resource through a local alias.
pub fn provider_context_name(base_uri: &str) -> &str {
    base_uri
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(base_uri)
}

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

pub fn resource_send_path_specificity(scope: &str, path: &str) -> Option<u8> {
    path_covers(scope, path).then_some(if scope == path {
        2
    } else if scope == "*" {
        0
    } else {
        1
    })
}

/// Concrete send syntax permits a provider-defined verb. Assignment and
/// input protocols require their own operation even at a wildcard path.
pub fn permits_operation(intent: crate::ResourceIntent, operation: &str) -> bool {
    use crate::ResourceIntent;
    match intent {
        ResourceIntent::Read => operation == "read",
        ResourceIntent::Consume => operation == "consume",
        ResourceIntent::Assign => operation == "write",
        ResourceIntent::Send => !matches!(operation, "" | "read" | "consume"),
    }
}

/// Resolve only within the selected lexical view. Equally specific,
/// different verbs are ambiguous even if they share the same payload.
pub fn select_operation<'a>(
    intent: crate::ResourceIntent,
    path: &str,
    clauses: impl Iterator<Item = (&'a str, &'a str)> + Clone,
) -> Result<Option<&'a str>, (&'a str, &'a str)> {
    for rank in [2, 1, 0] {
        let mut selected = None;
        for (operation, scope) in clauses.clone() {
            if !permits_operation(intent, operation.trim_start_matches(':'))
                || resource_send_path_specificity(scope, path) != Some(rank)
            {
                continue;
            }
            if let Some(first) = selected
                && first != operation
            {
                return Err((first, operation));
            }
            selected = Some(operation);
        }
        if selected.is_some() {
            return Ok(selected);
        }
    }
    Ok(None)
}

fn covers(scope: &str, path: &str) -> bool {
    scope == "*"
        || scope == path
        || scope.strip_suffix("/*").is_some_and(|base| {
            path.strip_prefix(base)
                .is_some_and(|rest| rest.starts_with('/'))
        })
}
