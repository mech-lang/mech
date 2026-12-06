//! Borrow word spans when an immediate split only sees a literal delimiter
//! replaced by whitespace and the source text survives the generator.
use super::{Action, Id, Loop, P, Plan, Read, Scalar, Scope, Source, ValueData};
use crate::native_artifact::program::prepare::collection_reductions::after;
use mech_engine::native_artifact::NativeProgramFacts;

#[derive(Clone, Copy)]
pub(super) struct Split {
    pub(super) input: Id,
    pub(super) separator: u8,
}

pub(super) struct Splits {
    generators: Vec<Option<Split>>,
    skipped: Vec<bool>,
}

impl Splits {
    pub(super) fn derive(plan: &Plan) -> Self {
        let facts = plan.facts();
        let mut generators = vec![None; plan.iterations().len()];
        let mut skipped = vec![false; plan.values().len()];
        let literal = |id| {
            plan.constants()
                .iter()
                .find(|constant| constant.value() == id)
        };
        for (site, block) in plan.blocks().iter().enumerate() {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            let &[normalized] = operands.as_ref() else {
                continue;
            };
            if template.primitive() != P::TextSplit {
                continue;
            }
            let Ok([Read::CollectionSource(iteration)]) = facts.read_roles(*output) else {
                continue;
            };
            let Loop::Collection(generator) = &plan.iterations()[*iteration as usize] else {
                continue;
            };
            let Ok([replace_at]) = facts.definition_sites(normalized.get()) else {
                continue;
            };
            let Some(replace_at) = replace_at.site() else {
                continue;
            };
            let Action::LibraryCall {
                template, operands, ..
            } = plan.blocks()[replace_at as usize].action()
            else {
                continue;
            };
            let &[input, from, to] = operands.as_ref() else {
                continue;
            };
            if template.primitive() != P::TextReplace
                || !matches!(facts.read_roles(normalized), Ok([Read::Action(consumer)]) if *consumer as usize == site)
                || after(plan, replace_at) != Some(site as u32)
                || after(plan, site as u32) != Some(generator.initialize())
                || !stable_owner(&facts, input, 0)
            {
                continue;
            }
            let (Some(from), Some(to)) = (literal(from), literal(to)) else {
                continue;
            };
            let (ValueData::String(from), ValueData::String(to)) =
                (from.constant().data(), to.constant().data())
            else {
                continue;
            };
            let &[separator] = from.as_bytes() else {
                continue;
            };
            if !separator.is_ascii() || to.as_ref() != " " {
                continue;
            }
            generators[*iteration as usize] = Some(Split { input, separator });
            skipped[normalized.get() as usize] = true;
            skipped[output.get() as usize] = true;
        }
        Self {
            generators,
            skipped,
        }
    }

    pub(super) fn generator(&self, iteration: u32) -> Option<Split> {
        self.generators[iteration as usize]
    }

    pub(super) fn elides(&self, output: Id) -> bool {
        self.skipped[output.get() as usize]
    }
}

fn stable_owner(facts: &NativeProgramFacts<'_>, value: Id, depth: u8) -> bool {
    if depth >= 16 {
        return false;
    }
    let plan = facts.plan();
    if matches!(
        plan.value_scopes()[value.get() as usize],
        Scope::Immutable { iteration: None }
    ) {
        return true;
    }
    let Ok([definition]) = facts.definition_sites(value.get()) else {
        return false;
    };
    let Some(site) = definition.site() else {
        return false;
    };
    let source = match plan.blocks()[site as usize].action() {
        Action::Structural { source, .. } | Action::Scalar(Scalar::Copy { source, .. }) => *source,
        Action::CollectionElement { iteration } => {
            let Loop::Collection(generator) = &plan.iterations()[*iteration as usize] else {
                return false;
            };
            let Source::Value(source) = generator.source() else {
                return false;
            };
            *source
        }
        _ => return false,
    };
    stable_owner(facts, source, depth + 1)
}
