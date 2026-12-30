//! Temporal clauses constrain uses independently of the payload schema.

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
    pub fn parse(source: &'a str) -> Result<Self, &'static str> {
        let invalid = "expected ~ :constant, ~ :fixed, ~ :on(events) or ~ :fresh(event)";
        let suffix = source.trim().strip_prefix('~').ok_or(invalid)?.trim_start();
        match suffix {
            ":constant" => Ok(Self::Constant),
            ":fixed" => Ok(Self::Fixed),
            _ => {
                let (op, list) = suffix.split_once('(').ok_or(invalid)?;
                let list = list.strip_suffix(')').ok_or(invalid)?.trim();
                for event in list.split(',').map(str::trim) {
                    if !event.starts_with(char::is_alphabetic)
                        || !event.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '/'))
                        || event.ends_with('/') || event.contains("//")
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
        events.into_iter().flat_map(|list| list.split(',').map(str::trim))
    }
}
