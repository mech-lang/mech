//! Typed finite-state-machine invocation data.
//!
//! FSM values are retained as structure plus references to the enclosing
//! node's ordinary input bindings. Source text remains diagnostic metadata and
//! is never consulted to reconstruct transition behavior.

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FsmValue {
    Input(u16),
    Tuple(Box<[FsmValue]>),
    Array(Box<[FsmValue]>),
    AtomStruct {
        name: String,
        items: Box<[FsmValue]>,
    },
    TupleStruct {
        name: String,
        items: Box<[FsmValue]>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FsmStageKind {
    State,
    Async,
    Output,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsmStage {
    pub kind: FsmStageKind,
    pub value: FsmValue,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsmArgument {
    pub name: Option<String>,
    pub input: u16,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsmDeclaration {
    pub machine: String,
    pub arguments: Box<[FsmArgument]>,
    pub stages: Box<[FsmStage]>,
}

pub(super) const MAX_FSM_VALUE_DEPTH: usize = 32;
pub(super) const MAX_FSM_STAGES: usize = 4_096;

// Mirrors the canonical syntax identifier's alphabetic, numeric, symbol, and
// forbidden-emoji grapheme classes without depending on the source parser.
fn is_forbidden_identifier_emoji(grapheme: &str) -> bool {
    matches!(
        grapheme,
        "\u{00a0}"
            | "\u{2009}"
            | "\u{27e8}"
            | "\u{27e9}"
            | "\u{2e22}"
            | "\u{2e25}"
            | "╭"
            | "╮"
            | "╰"
            | "╯"
            | "┏"
            | "┓"
            | "┗"
            | "┌"
            | "┐"
            | "└"
            | "┼"
            | "─"
            | "├"
            | "┤"
            | "┬"
            | "┴"
            | "│"
            | "┃"
    )
}

fn is_identifier_emoji(grapheme: &str) -> bool {
    let Some(first) = grapheme.chars().next() else {
        return false;
    };
    !first.is_alphanumeric() && !first.is_ascii() && !is_forbidden_identifier_emoji(grapheme)
}

fn is_canonical_identifier(name: &str) -> bool {
    let mut graphemes = grapheme::Graphemes::from_usvs(name)
        .iter()
        .map(|grapheme| grapheme.as_str());
    let Some(first) = graphemes.next() else {
        return false;
    };
    if !first.chars().next().is_some_and(char::is_alphabetic) && !is_identifier_emoji(first) {
        return false;
    }
    graphemes.all(|grapheme| {
        grapheme.chars().next().is_some_and(char::is_alphanumeric)
            || is_identifier_emoji(grapheme)
            || matches!(
                grapheme,
                "&" | "$" | "%" | "/" | "#" | "\\" | "~" | "+" | "-" | "*" | "^"
            )
    })
}

pub(super) fn value_count(value: &FsmValue) -> Option<usize> {
    let mut pending = vec![(value, 1usize)];
    let mut count = 0usize;
    while let Some((value, depth)) = pending.pop() {
        count = count.checked_add(1)?;
        if depth > MAX_FSM_VALUE_DEPTH || count > super::MAX_CONTROL_OPERANDS {
            return None;
        }
        let children = match value {
            FsmValue::Input(_) => continue,
            FsmValue::Tuple(items) | FsmValue::Array(items) => items,
            FsmValue::AtomStruct { items, .. } | FsmValue::TupleStruct { items, .. } => items,
        };
        if pending.len().checked_add(children.len())? > super::MAX_CONTROL_OPERANDS {
            return None;
        }
        pending.extend(children.iter().map(|item| (item, depth + 1)));
    }
    Some(count)
}

pub(super) fn validate_fsm(
    node: mech_core::NodeId,
    declaration: &FsmDeclaration,
    inputs: &[mech_core::SchemaId],
) -> Result<(), super::ArtifactBuildError> {
    let invalid = |reason| super::ArtifactBuildError::InvalidControl { node, reason };
    if declaration.stages.len() > MAX_FSM_STAGES {
        return Err(invalid("FSM stage admission limit"));
    }
    for stage in &declaration.stages {
        value_count(&stage.value).ok_or_else(|| invalid("FSM value admission limit"))?;
    }
    declaration.validate_operands(inputs.len()).map_err(invalid)
}

impl FsmDeclaration {
    /// Verify the argument and stage references at both checked-source
    /// and artifact boundaries. Wire admission budgets are checked above.
    pub(crate) fn validate_operands(&self, inputs: usize) -> Result<(), &'static str> {
        if !is_canonical_identifier(&self.machine) {
            return Err("FSM machine name is not a canonical identifier");
        }
        let mut used = std::collections::BTreeSet::new();
        for argument in &self.arguments {
            if argument
                .name
                .as_deref()
                .is_some_and(|name| !is_canonical_identifier(name))
            {
                return Err("FSM argument name is not a canonical identifier");
            }
            if argument.input as usize >= inputs || !used.insert(argument.input) {
                return Err("invalid or duplicate FSM argument input");
            }
        }
        for stage in &self.stages {
            let mut pending = vec![&stage.value];
            while let Some(value) = pending.pop() {
                match value {
                    FsmValue::Input(input) => {
                        if *input as usize >= inputs || !used.insert(*input) {
                            return Err("invalid or duplicate FSM value input");
                        }
                    }
                    FsmValue::Tuple(items) | FsmValue::Array(items) => pending.extend(items),
                    FsmValue::AtomStruct { name, items }
                    | FsmValue::TupleStruct { name, items } => {
                        if !is_canonical_identifier(name) {
                            return Err("FSM structured value name is not a canonical identifier");
                        }
                        pending.extend(items);
                    }
                }
            }
        }
        if used.len() != inputs {
            return Err("every FSM input must have one typed role");
        }
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn fsm_arguments_and_nested_stages_require_distinct_complete_roles() {
    let mut machine = FsmDeclaration {
        machine: "count".into(),
        arguments: Box::new([FsmArgument {
            name: None,
            input: 0,
        }]),
        stages: Box::new([FsmStage {
            kind: FsmStageKind::Output,
            value: FsmValue::Tuple(Box::new([FsmValue::Input(1), FsmValue::Input(2)])),
        }]),
    };
    machine.validate_operands(3).unwrap();
    assert!(machine.validate_operands(2).is_err());
    assert!(machine.validate_operands(4).is_err());
    machine.arguments[0].input = 1;
    assert!(machine.validate_operands(3).is_err());
}
