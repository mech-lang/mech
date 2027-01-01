//! Resolve mutable callback declarations and lexical writes before creating
//! any graph nodes. Static checked choices keep their own specialization leases.
use super::*;
use mech_syntax::document::TextSize;
use sha2::{Digest, Sha256};

pub(super) type Table<'a> = BTreeMap<(usize, &'a str), Plan<'a>>;
pub(super) type Replacements = BTreeMap<TextSize, u64>;

pub(super) struct Plan<'a> {
    pub targets: Arc<[Target<'a>]>,
    pub selector: CallbackSelector,
    pub replacements: Replacements,
}

struct Candidate<'a> {
    callable: &'a crate::draft16::Callable,
    target: Target<'a>,
    export: Option<(&'a str, &'a str)>,
}

struct Declaration<'a> {
    first: &'a str,
    signature: &'a Signature,
    assigned: BTreeMap<&'a str, Vec<TextSize>>,
}

pub(super) fn prepare<'a, 'd>(
    verified: &crate::draft16::Verified<'_>,
    entries: impl Iterator<Item = (usize, &'a Module, &'d SyntaxNode)>,
    hosts: impl Iterator<Item = &'a HostCallback>,
) -> Result<Table<'a>, SourceSemanticError> {
    let mut catalog = BTreeMap::<_, Vec<_>>::new();
    for host in hosts {
        catalog.entry(host.slot.as_str()).or_default().push(host);
    }
    let mut table = Table::new();
    for (root, module, syntax) in entries {
        let invalid = |cause: &str| SourceSemanticError {
            code: "source-semantics/unsupported-checked-call",
            message: format!("cannot specialize checked calls with {cause}"),
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        let mut declarations = Vec::new();
        let mut by_name = BTreeMap::new();
        for statement in &module.globals {
            let Form::Define {
                name,
                mutable: true,
                value,
                ..
            } = &statement.form
            else {
                continue;
            };
            let Kind::Function(signature) = module
                .storage_kind(name)
                .ok_or_else(|| invalid("an unresolved binding"))?
            else {
                continue;
            };
            let Expr::Name(initial) = value else {
                return Err(invalid("an anonymous callback initializer"));
            };
            let first = module
                .callable_origin(initial)
                .ok_or_else(|| invalid("unknown initial callback"))?;
            if by_name.insert(name.as_str(), declarations.len()).is_some() {
                return Err(invalid("a duplicate callback slot"));
            }
            declarations.push((
                name.as_str(),
                Declaration {
                    first,
                    signature,
                    assigned: BTreeMap::new(),
                },
            ));
        }
        if declarations.is_empty() {
            continue;
        }

        // A syntax offset identifies an occurrence only within this defining
        // root and this slot. Include assignments in checked activation arms.
        for statement in module
            .globals
            .iter()
            .chain(module.handlers.iter().flat_map(|h| &h.body))
        {
            let nested = statement
                .activation_arms()
                .into_iter()
                .flatten()
                .flat_map(|a| &a.block);
            for update in std::iter::once(statement).chain(nested) {
                let Form::Update {
                    target: Expr::Name(name),
                    value: Expr::Name(key),
                    checked,
                    ..
                } = &update.form
                else {
                    continue;
                };
                if let Some(&index) = by_name.get(name.as_str()) {
                    let slot = &mut declarations[index].1;
                    let origin = module
                        .callable_origin(key)
                        .ok_or_else(|| invalid("unknown callback replacement"))?;
                    let site = checked
                        .source
                        .as_ref()
                        .ok_or_else(|| invalid("missing callback assignment site"))?;
                    slot.assigned
                        .entry(origin)
                        .or_default()
                        .push(site.range().start);
                }
            }
        }

        let mut seen = BTreeSet::new();
        let mut linked = Vec::new();
        for callable in module.linked_callables() {
            let origin = callable.origin.as_str();
            if !seen.insert(origin) {
                continue;
            }
            let (home, key) = origin
                .rsplit_once('/')
                .ok_or_else(|| invalid("missing callback origin"))?;
            let public = verified.module(home).is_some_and(|m| {
                m.implementation_name(key).is_some_and(|name| {
                    m.interface()
                        .function(name)
                        .is_ok_and(|d| d.origin == origin)
                })
            });
            linked.push(Candidate {
                callable,
                target: Target::Source(origin, None),
                export: public.then_some((home, key)),
            });
        }

        for (name, mut slot) in declarations {
            // Check every collision before filtering by compatibility. Even
            // an incompatible host cannot hide behind a linked namesake.
            let mut registered = Vec::new();
            let mut origins = BTreeSet::new();
            for &host in catalog.get(name).into_iter().flatten() {
                let origin = host.callable.origin.as_str();
                let (home, key) = origin
                    .rsplit_once('/')
                    .ok_or_else(|| invalid("missing callback origin"))?;
                if verified.module(home).is_some()
                    || seen.contains(origin)
                    || !origins.insert(origin)
                {
                    return Err(invalid("ambiguous host callback origin"));
                }
                registered.push(Candidate {
                    callable: &host.callable,
                    target: Target::Host(host),
                    export: Some((home, key)),
                });
            }
            let mut rows = Vec::new();
            let mut start = None;
            for candidate in linked.iter().chain(&registered) {
                let origin = candidate.callable.origin.as_str();
                if (origin == slot.first
                    || candidate.export.is_some()
                    || slot.assigned.contains_key(origin))
                    && candidate.callable.fits_slot(slot.signature)
                {
                    if origin == slot.first {
                        start = Some(rows.len());
                    }
                    rows.push(candidate);
                }
            }
            rows.swap(
                0,
                start.ok_or_else(|| invalid("a callback without a compatible contract"))?,
            );
            let mut replacements = BTreeMap::new();
            for (i, row) in rows.iter().enumerate() {
                if let Some(sites) = slot.assigned.remove(row.callable.origin.as_str()) {
                    for site in sites {
                        if replacements.insert(site, i as u64 + 1).is_some() {
                            return Err(invalid("ambiguous callback assignment site"));
                        }
                    }
                }
            }
            if !slot.assigned.is_empty() {
                return Err(invalid("invalid callback replacement"));
            }
            let (targets, exports): (Vec<_>, Vec<_>) = rows
                .into_iter()
                .map(|row| {
                    (
                        row.target,
                        row.export
                            .map(|(home, key)| (home.to_owned(), key.to_owned())),
                    )
                })
                .unzip();
            let contract = Sha256::digest(
                serde_json::to_vec(&(slot.signature, &targets))
                    .map_err(|e| invalid(&e.to_string()))?,
            )
            .into();
            table.insert(
                (root, name),
                Plan {
                    targets: targets.into(),
                    selector: CallbackSelector {
                        name: name.to_owned(),
                        contract,
                        targets: exports.into_boxed_slice(),
                    },
                    replacements,
                },
            );
        }
    }
    Ok(table)
}

#[cfg(test)]
#[test]
fn mutable_slots_keep_each_root_private_and_check_host_collisions_before_types() {
    let mut program = Program::default();
    for (root, initial, replacement) in [("east", "twice", "inc"), ("west", "inc", "twice")] {
        let source = format!(
            r#"inc(x<f64>) => <f64> := x + 1.0.
twice(x<f64>) => <f64> := x * 2.0.
other(x<bool>) => <bool> := x.
<+ other
<+ twice
~slot<f64 => f64> := {initial}
~value := 2.0
~> tick {{
  value = slot(value)
  slot = {replacement}
}}
value"#
        );
        program
            .link(Module::compile(root, &source, &[]).unwrap())
            .unwrap();
    }
    let verified = program.verify_checked(|_, why| why).unwrap();
    let roots = ["east", "west"].map(|name| program.module(name).unwrap());
    let entries = || roots.iter().enumerate().map(|(id, &m)| (id, m, &m.source));
    let table = prepare(&verified, entries(), std::iter::empty()).unwrap();
    for (id, first, public) in [(0, "east/twice", 0), (1, "west/inc", 1)] {
        let plan = &table[&(id, "slot")];
        assert_eq!(plan.targets.len(), 2);
        assert!(matches!(plan.targets[0], Target::Source(name, None) if name == first));
        assert!(plan.selector.targets[1 - public].is_none());
        assert_eq!(plan.selector.targets[public].as_ref().unwrap().1, "twice");
        assert!(plan.replacements.values().copied().eq([2]));
    }
    let host = HostCallback {
        slot: "slot".into(),
        callable: roots[0].interface().function("other").unwrap().clone(),
        sends: Box::new([]),
        operation: "other".into(),
    };
    let error = prepare(&verified, entries(), std::iter::once(&host))
        .err()
        .unwrap();
    assert!(error.message.contains("ambiguous host callback origin"));
}
