//! Consume root text-row extents established by a successful integrity check.
use super::{
    Action, End, Flow, Id, IntCC, MemFlags, P, Plan, Producer, Read, Result, S, Scalar, Scope,
    Term, ValueData, Variable, lines, types,
};
use cranelift_codegen::ir::InstBuilder;
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{NativeProgramFacts, NativeScalarOp};

#[derive(Clone, Copy)]
struct RowView {
    row: Id,
    ends: Variable,
    expected_extent: Option<usize>,
}

#[derive(Clone, Copy)]
struct Access {
    ends: Variable,
    index: usize,
    fallback_ordinal: Option<i64>,
}

pub(super) struct Bounds {
    views: Vec<Vec<RowView>>,
    accesses: Vec<Option<Access>>,
}

impl Bounds {
    pub(super) fn derive(
        facts: &NativeProgramFacts<'_>,
        builder: &mut FunctionBuilder<'_>,
    ) -> Self {
        let plan = facts.plan();
        let mut bounds = Self {
            views: vec![Vec::new(); plan.blocks().len()],
            accesses: vec![None; plan.values().len()],
        };
        for (site, block) in plan.blocks().iter().enumerate() {
            if block.iteration().is_some() {
                continue;
            }
            let conditions = match block.terminator() {
                Term::Scalar(End::Branch { condition, .. }) => [Some(condition), None],
                Term::Scalar(End::LiteralBranch { left, right, .. }) => [Some(left), Some(right)],
                _ => continue,
            };
            for condition in conditions.into_iter().flatten() {
                let Some((invalid, valid)) = facts.boolean_branch_edges(site as u32, condition)
                else { continue };
                if !rejects_integrity(plan, invalid)
                    || facts.predecessors(valid) != Ok(&[site as u32])
                {
                    continue;
                }
                for (row, extent) in asserted_extents(facts, condition) {
                    bounds.add_row(facts, builder, site as u32, valid, row, extent);
                }
            }
        }
        bounds
    }

    fn add_row(
        &mut self, facts: &NativeProgramFacts<'_>, builder: &mut FunctionBuilder<'_>,
        check: u32, valid: u32, row: Id, extent: usize,
    ) {
        let plan = facts.plan();
        let Some((producer, candidates, _)) = immutable_reads(facts, row) else { return };
        let early = match plan.blocks()[producer as usize].terminator() {
            Term::Scalar(End::Jump(next)) if facts.predecessors(next) == Ok(&[producer]) => Some(next),
            _ => None,
        };
        let mut proved = Vec::new();
        let mut guarded = Vec::new();
        for site in candidates {
            let Action::LibraryCall { operands, output, .. } = plan.blocks()[site as usize].action()
            else { continue };
            let Some(ordinal) = constant(plan, operands[1]).and_then(|data| {
                mech_core::selector::signed_positional_ordinal(data).ok()
            }) else { continue };
            let Ok(index) = mech_core::selector::relative_positional_index(ordinal, extent)
            else { continue };
            if !matches!(facts.definition_sites(output.get()), Ok([_]))
                || self.accesses[output.get() as usize].is_some()
            {
                continue;
            }
            if site == valid || facts.strictly_dominates(valid, site) == Ok(true) {
                proved.push((*output, index, None));
            } else if early.is_some_and(|frontier| {
                (site == frontier || facts.strictly_dominates(frontier, site) == Ok(true))
                    && facts.strictly_dominates(site, check) == Ok(true)
            }) {
                guarded.push((*output, index, Some(ordinal)));
            }
        }
        for (site, expected_extent, reads) in [(valid, None, proved),
            (early.unwrap_or(valid), Some(extent), guarded)]
        {
            if reads.is_empty() || (expected_extent.is_some() && reads.len() == 1) {
                continue;
            }
            let ends = builder.declare_var(types::I64);
            self.views[site as usize].push(RowView { row, ends, expected_extent });
            for (output, index, fallback_ordinal) in reads {
                self.accesses[output.get() as usize] = Some(Access { ends, index, fallback_ordinal });
            }
        }
    }
}

/// Truth of a conjunction establishes each conjunct. Disjunctions do not
/// establish either operand, even when the program must publish successfully.
fn asserted_extents(facts: &NativeProgramFacts<'_>, condition: Id) -> Vec<(Id, usize)> {
    let plan = facts.plan();
    let mut pending = vec![condition];
    let mut seen = std::collections::BTreeSet::new();
    let mut extents = Vec::new();
    while let Some(condition) = pending.pop() {
        if !seen.insert(condition.get()) {
            continue;
        }
        let Some(site) = producer(facts, condition) else { continue };
        if let Action::Scalar(Scalar::Primitive { op: NativeScalarOp::BoolAnd, operands, .. }) =
            plan.blocks()[site as usize].action()
        {
            pending.extend(operands.iter().copied());
        } else if let Some(extent) = row_extent(facts, condition) {
            extents.push(extent);
        }
    }
    extents
}

fn constant(plan: &Plan, id: Id) -> Option<&ValueData> {
    plan.constants()
        .iter()
        .find(|literal| literal.value() == id)
        .map(|literal| literal.constant().data())
}

fn producer(facts: &NativeProgramFacts<'_>, value: Id) -> Option<u32> {
    let value = super::carriers::uncopy(facts, value)?;
    let [definition] = facts.definition_sites(value.get()).ok()? else {
        return None;
    };
    definition.site()
}

pub(super) fn row_extent(facts: &NativeProgramFacts<'_>, condition: Id) -> Option<(Id, usize)> {
    let plan = facts.plan();
    let site = producer(facts, condition)?;
    let Action::Scalar(Scalar::Primitive {
        op: NativeScalarOp::U64Eq,
        operands,
        ..
    }) = plan.blocks()[site as usize].action()
    else {
        return None;
    };
    let &[left, right] = operands.as_ref() else {
        return None;
    };
    let (length, extent) = match (constant(plan, left), constant(plan, right)) {
        (Some(ValueData::U64(extent)), _) => (right, *extent),
        (_, Some(ValueData::U64(extent))) => (left, *extent),
        _ => return None,
    };
    let site = producer(facts, length)?;
    let Action::LibraryCall {
        template, operands, ..
    } = plan.blocks()[site as usize].action()
    else {
        return None;
    };
    let &[row] = operands.as_ref() else {
        return None;
    };
    if template.primitive() != P::SequenceLength {
        return None;
    }
    let extent = usize::try_from(extent).ok()?;
    // A materialized collection has both a builder and a final definition.
    // Stop following identities at the published row, which is checked below.
    let mut row = row;
    for _ in 0..plan.values().len() {
        let Some(source) = facts.unique_identity_copy(row) else {
            return (extent != 0).then_some((row, extent));
        };
        row = source;
    }
    None
}

pub(super) fn rejects_integrity(plan: &Plan, mut site: u32) -> bool {
    for _ in 0..plan.blocks().len() {
        let block = &plan.blocks()[site as usize];
        if !matches!(block.action(), Action::Scalar(Scalar::None)) {
            return false;
        }
        match block.terminator() {
            Term::Scalar(End::IntegrityFailure) => return true,
            Term::Scalar(End::Jump(next)) => site = next,
            _ => return false,
        }
    }
    false
}

/// Only completed root collections with immutable, nonescaping row handles
/// can lend their end offsets across later host calls.
pub(super) fn immutable_reads(
    facts: &NativeProgramFacts<'_>, origin: Id,
) -> Option<(u32, Vec<u32>, Vec<Id>)> {
    let plan = facts.plan();
    let index = origin.get() as usize;
    if !lines(plan.values()[index].definition().body())
        || plan.value_scopes()[index] != (Scope::Immutable { iteration: None })
    {
        return None;
    }
    let definitions = facts.definition_sites(origin.get()).ok()?;
    let mut published = definitions
        .iter()
        .filter(|site| site.role() != Producer::CollectionBuilder);
    let definition = published.next()?;
    if definition.role() != Producer::MaterializedCollection || published.next().is_some() {
        return None;
    }
    let mut pending = vec![origin];
    let mut aliases = Vec::new();
    let mut visited = vec![false; plan.values().len()];
    let mut reads = Vec::new();
    while let Some(row) = pending.pop() {
        if std::mem::replace(&mut visited[row.get() as usize], true) {
            continue;
        }
        aliases.push(row);
        for &read in facts.read_roles(row).ok()? {
            let Read::Action(site) = read else {
                return None;
            };
            match plan.blocks()[site as usize].action() {
                Action::Scalar(Scalar::Copy { source, output }) if *source == row => {
                    let [_] = facts.definition_sites(output.get()).ok()? else {
                        return None;
                    };
                    pending.push(*output);
                }
                Action::LibraryCall {
                    template, operands, ..
                } => match (template.primitive(), operands.as_ref()) {
                    (P::SequenceLength, &[source]) if source == row => {}
                    (P::MatrixScalarAccess, &[source, _])
                        if source == row && template.output().body() == &S::String =>
                    {
                        reads.push(site);
                    }
                    _ => return None,
                },
                _ => return None,
            }
        }
    }
    Some((definition.site()?, reads, aliases))
}

impl Flow<'_, '_, '_> {
    pub(super) fn borrow_asserted_rows(&mut self, site: usize) -> Result<()> {
        for view in self.assertion_bounds.views[site].clone() {
            if self.word_views.borrows_tails(view.row) { continue; }
            let row = self.get(view.row);
            let ends = self.call("mech_thin_text_row_ends", &[row[0]])?;
            let ends = if let Some(extent) = view.expected_extent {
                // Before publication, use the asserted layout only if the
                // actual row has that extent. Other inputs keep ordinary checks.
                let exact = self.body.b.ins().icmp_imm(IntCC::Equal, row[2], extent as i64);
                let zero = self.iconst(0);
                self.body.b.ins().select(exact, ends, zero)
            } else {
                let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, ends, 0);
                self.body.reject(invalid, self.body.failure);
                ends
            };
            self.body.b.def_var(view.ends, ends);
        }
        Ok(())
    }

    pub(super) fn asserted_row_access(&mut self, row: Id, output: Id) -> Result<bool> {
        if self.word_views.borrows_tails(row) { return Ok(false); }
        let Some(read) = self.assertion_bounds.accesses[output.get() as usize] else {
            return Ok(false);
        };
        let ends = self.body.b.use_var(read.ends);
        let merge = if let Some(ordinal) = read.fallback_ordinal {
            let admitted = self.body.b.ins().icmp_imm(IntCC::NotEqual, ends, 0);
            let direct = self.body.b.create_block();
            let fallthrough = self.body.b.create_block();
            let merge = self.body.b.create_block();
            self.body.b.ins().brif(admitted, direct, &[], fallthrough, &[]);
            self.body.b.switch_to_block(fallthrough);
            let mut args = self.get(row);
            args.extend([self.iconst(ordinal as u64), self.scratch]);
            let status = self.call("mech_thin_flow_line_at", &args)?;
            self.check_status(status);
            let lanes = [0, 8, 16].map(|offset| {
                self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, offset)
            });
            self.write(output, &lanes)?;
            self.body.b.ins().jump(merge, &[]);
            self.body.b.switch_to_block(direct);
            Some(merge)
        } else {
            None
        };
        let offset = self.iconst(read.index as u64 * size_of::<u64>() as u64);
        let address = self.body.b.ins().iadd(ends, offset);
        let end = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), address, 0);
        let start = if read.index == 0 {
            self.iconst(0)
        } else {
            self.body.b.ins().load(
                types::I64,
                MemFlags::trusted(),
                address,
                -(size_of::<u64>() as i32),
            )
        };
        let length = self.body.b.ins().isub(end, start);
        let owner = self.get(row)[0];
        self.write(output, &[owner, start, length])?;
        if let Some(merge) = merge {
            self.body.b.ins().jump(merge, &[]);
            self.body.b.switch_to_block(merge);
        }
        Ok(true)
    }
}
