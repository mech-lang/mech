//! Provider declarations, view restriction and live authorization are separate
//! decisions. Neither a type nor possession of a context installs a grant.

use mech_core::type_system::turn::{path_covers as covers, validate_path};
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock, RwLockReadGuard};

/// Each operation admits exactly one recovery protocol. A destructive read
/// must be declared as Consume and have an isolated participant.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Operation {
    Read,
    Write,
    Consume,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Capability {
    pub operation: Operation,
    pub path: String,
    pub schema: String,
}

impl Capability {
    pub fn new(operation: Operation, path: &str, schema: &str) -> Self {
        Self {
            operation,
            path: path.into(),
            schema: schema.into(),
        }
    }
    pub fn write(path: &str, schema: &str) -> Self {
        Self::new(Operation::Write, path, schema)
    }
    pub fn read(path: &str, schema: &str) -> Self {
        Self::new(Operation::Read, path, schema)
    }
    pub fn consume(path: &str, schema: &str) -> Self {
        Self::new(Operation::Consume, path, schema)
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        validate_path(&self.path, true)?;
        if matches!(self.schema.trim(), "" | "*") {
            return Err(format!("missing provider schema at {}", self.path));
        }
        Ok(())
    }

    pub(super) fn conflicts(&self, other: &Self) -> bool {
        self.operation == other.operation
            && overlaps(&self.path, &other.path)
            && self.schema != other.schema
    }
}

pub(super) struct View {
    pub resource: String,
    pub capabilities: Vec<Capability>,
}

impl View {
    pub fn check(&self, op: Operation, path: &str, schema: &str) -> Result<(), String> {
        if self
            .capabilities
            .iter()
            .any(|cap| cap.operation == op && covers(&cap.path, path) && cap.schema == schema)
        {
            Ok(())
        } else {
            Err(format!(
                "view of {} does not provide {op:?}({path}<{schema}>)",
                self.resource
            ))
        }
    }
}

fn overlaps(left: &str, right: &str) -> bool {
    covers(left, right) || covers(right, left)
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Access {
    pub resource: String,
    pub op: Operation,
    pub path: String,
}

impl Access {
    pub fn new(resource: &str, op: Operation, path: &str) -> Self {
        Self {
            resource: resource.into(),
            op,
            path: path.into(),
        }
    }
}

#[derive(Default)]
pub(super) struct Policy(BTreeMap<Access, Option<u64>>);

impl Policy {
    pub fn authorize(&self, access: &Access) -> Result<(), String> {
        let mut admitted = false;
        for (grant, limit) in &self.0 {
            if grant.resource != access.resource || grant.op != access.op {
                continue;
            }
            if limit.is_some() && overlaps(&grant.path, &access.path) {
                return Err(format!(
                    "unsupported max_uses for {} at {}",
                    access.resource, grant.path
                ));
            }
            admitted |= covers(&grant.path, &access.path);
        }
        if admitted {
            Ok(())
        } else {
            Err(format!(
                "missing live grant for {:?} on {} at {}",
                access.op, access.resource, access.path
            ))
        }
    }
}

/// Cloneable host authority, shared across activation, evaluation, commit and
/// dispatch. Holding the read lock for publication serializes grant changes
/// with acceptance. Provider code never runs under this lock.
#[derive(Clone, Default)]
pub struct Grants(Arc<RwLock<Policy>>);

impl Grants {
    pub fn grant(
        &self,
        resource: &str,
        op: Operation,
        path: &str,
        max_uses: Option<u64>,
    ) -> Result<(), String> {
        validate_path(path, true)?;
        if resource.is_empty() {
            return Err("missing canonical resource".into());
        }
        // Replace even an existing unlimited grant on rejection. Leaving the
        // old one in force would permit dispatch after a restrictive change.
        let key = Access::new(resource, op, path);
        self.0
            .write()
            .map_err(|_| "grant table unavailable")?
            .0
            .insert(key, max_uses);
        if max_uses.is_some() {
            return Err("compiled access cannot enforce shared max_uses".into());
        }
        Ok(())
    }

    pub fn revoke(&self, resource: &str, op: Operation, path: &str) -> Result<(), String> {
        self.0
            .write()
            .map_err(|_| "grant table unavailable")?
            .0
            .remove(&Access::new(resource, op, path));
        Ok(())
    }

    pub(super) fn policy(&self) -> Result<RwLockReadGuard<'_, Policy>, String> {
        self.0.read().map_err(|_| "grant table unavailable".into())
    }
}
