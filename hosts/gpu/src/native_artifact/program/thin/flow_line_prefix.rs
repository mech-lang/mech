//! A loop can reuse an index for a dynamic line-prefix search over stable text.
//! The original split still constructs the same optional pair of spans.
use super::{Action, Flow, Helper, Id, P, Plan, Read, Result, Scope, Value, ValueData, backend};
use cranelift_codegen::ir::InstBuilder;
use mech_engine::native_artifact::NativeProgramFacts;

#[derive(Clone, Copy)]
pub(super) struct Query {
    key: Id,
    suffix: Id,
    storage: Option<Value>,
}

pub(super) struct Searches {
    queries: Vec<Option<Query>>,
    elided: Vec<bool>,
}

impl Searches {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>) -> Self {
        let plan = facts.plan();
        let mut queries = vec![None; plan.values().len()];
        let mut elided = vec![false; plan.values().len()];
        for (site, block) in plan.blocks().iter().enumerate() {
            let Some(_) = block.iteration() else { continue };
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            let &[text, delimiter] = operands.as_ref() else {
                continue;
            };
            if template.primitive() != P::TextSplitOnce
                || plan.value_scopes()[text.get() as usize]
                    != (Scope::Immutable { iteration: None })
            {
                continue;
            }
            let Some((outer, head, suffix)) = concat(facts, delimiter, site as u32) else {
                continue;
            };
            let Some((_, prefix, key)) = concat(facts, head, outer) else {
                continue;
            };
            let Some("\n") = literal(plan, prefix) else {
                continue;
            };
            let Some(suffix_text) = literal(plan, suffix) else {
                continue;
            };
            if suffix_text.is_empty() || suffix_text.contains('\n') {
                continue;
            }
            queries[output.get() as usize] = Some(Query {
                key,
                suffix,
                storage: None,
            });
            elided[delimiter.get() as usize] = true;
            elided[head.get() as usize] = true;
        }
        Self { queries, elided }
    }

    pub(super) fn is_used(&self) -> bool {
        self.queries.iter().any(Option::is_some)
    }

    pub(super) fn elides(&self, output: Id) -> bool {
        self.elided[output.get() as usize]
    }
}

fn concat(facts: &NativeProgramFacts<'_>, value: Id, reader: u32) -> Option<(u32, Id, Id)> {
    if facts.read_roles(value).ok()? != [Read::Action(reader)] {
        return None;
    }
    let [definition] = facts.definition_sites(value.get()).ok()? else {
        return None;
    };
    let site = definition.site()?;
    let Action::LibraryCall {
        template, operands, ..
    } = facts.plan().blocks()[site as usize].action()
    else {
        return None;
    };
    let &[left, right] = operands.as_ref() else {
        return None;
    };
    (template.primitive() == P::StringConcat).then_some((site, left, right))
}

fn literal(plan: &Plan, value: Id) -> Option<&str> {
    let entry = plan
        .constants()
        .iter()
        .find(|entry| entry.value() == value)?;
    let ValueData::String(text) = entry.constant().data() else {
        return None;
    };
    Some(text)
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_line_prefix_indexes(&mut self) -> Result<()> {
        let zero = self.iconst(0);
        for query in self.line_prefix.queries.iter_mut().flatten() {
            query.storage = Some(self.body.handle(Helper::Zeroed, &[zero])?);
        }
        Ok(())
    }

    pub(super) fn lookup_line_prefix(
        &mut self,
        output: Id,
        text: &[Value; 3],
    ) -> Result<Option<(Value, Value, Value)>> {
        let Some(query) = self.line_prefix.queries[output.get() as usize] else {
            return Ok(None);
        };
        let storage = query
            .storage
            .ok_or_else(|| backend("missing thin text prefix index"))?;
        let key = self.get(query.key);
        let suffix = self.get(query.suffix);
        let size = self.body.b.ins().iadd(key[2], suffix[2]);
        let size = self.body.b.ins().iadd_imm(size, 1);
        let arguments = [vec![storage], text.to_vec(), key, suffix, vec![self.scratch]].concat();
        let offset = self.call("mech_thin_find_line_prefix", &arguments)?;
        let pointer = self.body.b.ins().load(
            super::types::I64, super::MemFlags::trusted(), self.scratch, 0,
        );
        Ok(Some((offset, size, pointer)))
    }
}
