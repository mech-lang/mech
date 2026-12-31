//! Temporal clauses constrain uses independently of the payload schema.

#[cfg(all(feature = "no_std", not(feature = "std")))]
use alloc::{string::String, vec::Vec};

/// Provider contract for one observation on an activation. Both identities
/// are qualified by the declaring module. A binding does not grant a read.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ObservationBinding {
    pub base_uri: String,
    pub path: String,
    pub activation: (String, String),
    pub producer: (String, String),
}

/// Source order is significant for diagnostics and formatting. Binding the
/// event names in the declaring scope normalizes them to producer identities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clause<'a> {
    Constant,
    Fixed,
    On(&'a str),
    Fresh(&'a str),
}

impl<'a> Clause<'a> {
    /// A single qualifier and a braced conjunction share the same grammar.
    /// The retained syntax owns the full suffix range. Resolve aliases and
    /// duplicate producer identities only after the scope has been collected.
    pub fn parse(source: &'a str) -> Result<Vec<Self>, &'static str> {
        let invalid = "expected a temporal clause or a nonempty clause set";
        let suffix = source.trim().strip_prefix('~').ok_or(invalid)?.trim_start();
        let Some(set) = suffix.strip_prefix('{') else {
            return Ok(vec![Self::one(suffix)?]);
        };
        let set = set.strip_suffix('}').ok_or(invalid)?;
        let mut clauses = Vec::new();
        let mut start = 0;
        let mut list = false;
        for (i, byte) in set.bytes().enumerate() {
            match byte {
                b'(' if !list => list = true,
                b')' if list => list = false,
                b'(' | b')' | b'{' | b'}' => return Err(invalid),
                b',' if !list => {
                    clauses.push(Self::one(set[start..i].trim())?);
                    start = i + 1;
                }
                _ => {}
            }
        }
        if list {
            return Err(invalid);
        }
        clauses.push(Self::one(set[start..].trim())?);
        Ok(clauses)
    }

    fn one(suffix: &'a str) -> Result<Self, &'static str> {
        let invalid = "expected :constant, :fixed, :on(events) or :fresh(event)";
        match suffix {
            ":constant" => Ok(Self::Constant),
            ":fixed" => Ok(Self::Fixed),
            _ => {
                let (op, list) = suffix.split_once('(').ok_or(invalid)?;
                let list = list.strip_suffix(')').ok_or(invalid)?.trim();
                for event in list.split(',').map(str::trim) {
                    if !event.starts_with(char::is_alphabetic)
                        || !event
                            .chars()
                            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '/'))
                        || event.ends_with('/')
                        || event.contains("//")
                    {
                        return Err("expected an activation name in the temporal clause");
                    }
                }
                match op.trim_end() {
                    ":on" => Ok(Self::On(list)),
                    ":fresh" if !list.contains(',') => Ok(Self::Fresh(list)),
                    ":fresh" => Err(":fresh requires exactly one producer"),
                    _ => Err(invalid),
                }
            }
        }
    }

    pub fn events(self) -> impl Iterator<Item = &'a str> {
        let events = match self {
            Self::On(list) | Self::Fresh(list) => Some(list),
            _ => None,
        };
        events
            .into_iter()
            .flat_map(|list| list.split(',').map(str::trim))
    }
}
