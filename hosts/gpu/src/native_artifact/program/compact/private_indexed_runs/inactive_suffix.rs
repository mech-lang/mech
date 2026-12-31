//! Skip a suffix whose only state transition is an increasing cursor.
//! Once (i - 1) % w >= counts[(i - 1) / w + 1], the same checked
//! read and predicate recur until the next group or the loop bound.
use super::*;

pub(super) fn primitive(op: Op, operands: &[Word]) -> Option<Word> {
    use Word::*;
    match (op, operands) {
        (Op::U64Rem, [Ordinal, Bits(w)]) if *w >= 2 => Some(GroupRemainder(*w)),
        (Op::U64Ge | Op::U64Gt, [GroupRemainder(w), GroupCount(d)])
        | (Op::U64Le | Op::U64Lt, [GroupCount(d), GroupRemainder(w)])
            if w == d =>
        {
            Some(Inactive(true))
        }
        (Op::U64Lt | Op::U64Le, [GroupRemainder(w), GroupCount(d)])
        | (Op::U64Gt | Op::U64Ge, [GroupCount(d), GroupRemainder(w)])
            if w == d =>
        {
            Some(Inactive(false))
        }
        _ => grouped_add::primitive(op, operands),
    }
}

#[derive(Clone, Copy)]
pub(super) struct Kernel {
    pub(super) entry: usize,
    pub(super) input: usize,
    pub(super) last: u64,
    pub(super) width: u64,
    next: usize,
    remainder: usize,
}

fn safe_extent(last: u64, width: u64) -> bool {
    width >= 2 && last >= 2 && last.checked_add(width).is_some()
}

pub(super) fn prove(
    a: &Analysis<'_>,
    tail: &Tail,
    state: State,
    trace: &Trace<'_>,
    sites: &[usize],
) -> Option<Kernel> {
    let last = trace.last?;
    let width = trace.group?;
    safe_extent(last, width).then_some(())?;
    let Recipe::Read { source, .. } = a.recipes[trace.read?] else {
        return None;
    };
    let split = sites.iter().position(|&s| Some(s) == trace.split)?;
    // Only the inactive edge may reach the consuming pack. Starting at
    // the guarded cursor projection, require a single incoming path for
    // every value used by the shortcut, including the live remainder.
    let mut start = None;
    let mut ordinal = None;
    let mut remainder = None;
    let mut increment = None;
    let mut defined = BTreeSet::new();
    for (i, &site) in sites.iter().enumerate() {
        for &v in &a.flow.defs[site] {
            defined.insert(v).then_some(())?;
        }
        let block = &a.plan.blocks()[site];
        match (&a.recipes[site], block.action()) {
            (
                Recipe::Aggregate(Aggregate::Project {
                    source,
                    offset,
                    guards,
                    output,
                }),
                _,
            ) if *source == tail.carrier()
                && *offset == state.cursor
                && a.layout.ty(output.get()).kind == INDEX
                && state
                    .tag
                    .is_none_or(|tag| guards.contains(&(0, tag as u32))) =>
            {
                ordinal.is_none().then_some(())?;
                start = Some((i, *output));
            }
            (
                Recipe::None,
                Action::Scalar(Scalar::Primitive {
                    op: Op::U64Sub,
                    operands,
                    output,
                }),
            ) => {
                (operands.first() == Some(&start?.1) && ordinal.replace(*output).is_none())
                    .then_some(())?;
            }
            (
                Recipe::None,
                Action::Scalar(Scalar::Primitive {
                    op: Op::U64Rem,
                    output,
                    operands,
                }),
            ) => {
                (i < split
                    && operands.first() == Some(&ordinal?)
                    && remainder.replace(*output).is_none())
                .then_some(())?;
            }
            (
                Recipe::None,
                Action::Scalar(Scalar::Primitive {
                    op: Op::U64Add,
                    output,
                    ..
                }),
            ) if trace.word(*output)? == Word::Next => {
                (i > split && increment.replace((i, *output)).is_none()).then_some(())?;
            }
            _ => {}
        }
    }
    let (start, cursor) = start?;
    let (inc, next) = increment?;
    let entry = *sites.get(inc + 1)?;
    let rem = remainder?;
    if start >= split
        || !matches!(a.recipes[entry], Recipe::Aggregate(Aggregate::Pack { .. }))
        || a.flow.outputs.contains(&next.get())
        || a.flow
            .uses
            .iter()
            .enumerate()
            .any(|(s, uses)| s != entry && uses.contains(&next.get()))
        || a.flow.successors[sites[split]].len() != 2
        || a.flow.successors[sites[split]][0] == a.flow.successors[sites[split]][1]
    {
        return None;
    }
    // The following iterations re-enter through the header. No other
    // branch may enter this stretch without performing the checked read.
    let predecessors = sites[start..]
        .windows(2)
        .map(|edge| (edge[1], edge[0]))
        .collect::<BTreeMap<_, _>>();
    if predecessors.contains_key(&a.flow.entry)
        || a.flow.successors.iter().enumerate().any(|(from, tos)| {
            tos.iter()
                .any(|to| predecessors.get(to).is_some_and(|&p| p != from))
        })
    {
        return None;
    }
    // Every cursor reference in the local arithmetic must come from this
    // projection, even when the exit test used an earlier one.
    for &site in &sites[start + 1..] {
        if let Action::Scalar(Scalar::Primitive { operands, .. }) = a.plan.blocks()[site].action() {
            for &value in operands.iter() {
                if trace.word(value)? == Word::Cursor && value != cursor {
                    return None;
                }
            }
        }
    }
    for &site in &sites[split + 1..] {
        if !matches!(
            a.plan.blocks()[site].terminator(),
            Term::Scalar(Branch::Jump(_))
        ) {
            return None;
        }
    }
    Some(Kernel {
        entry,
        input: a.layout.slot(source.get()),
        last,
        width,
        next: a.layout.slot(next.get()),
        remainder: a.layout.slot(rem.get()),
    })
}

pub(super) fn derive(
    a: &Analysis<'_>,
    tail: &Tail,
    tag: Option<u64>,
    offset: usize,
    ty: &Type,
) -> Option<Run> {
    ty.fields()
        .ok()?
        .iter()
        .filter(|f| f.ty.kind == INDEX)
        .find_map(|field| {
            let state = State {
                tag,
                payload: offset,
                payload_words: ty.words,
                buffers: None,
                cursor: offset + field.offset,
                pattern: Pattern::InactiveSuffix,
            };
            let path = a.trace(tail, state, true, None)?;
            let kernel = path.suffix?;
            let mut run = a.finish(tail, state, ty, &[&path], Work::InactiveSuffix(kernel))?;
            run.entry = kernel.entry;
            Some(run)
        })
}

impl Kernel {
    pub(super) fn emit(&self, b: &mut FunctionBuilder<'_>, words: &Words) {
        // The original checked increment has already run. Only its private
        // pack operand changes. A partial last group stops at last + 1.
        let next = words.read(b, self.next);
        let rem = words.read(b, self.remainder);
        let advanced = advance(b, next, rem, self.last, self.width);
        words.write(b, self.next, advanced);
    }
}

fn advance(b: &mut FunctionBuilder<'_>, next: Value, rem: Value, last: u64, width: u64) -> Value {
    let extra = b.ins().irsub_imm(rem, (width - 1) as i64);
    let end = b.ins().iadd(next, extra);
    let bounded = if last.is_multiple_of(width) {
        end
    } else {
        let limit = b.ins().iconst(types::I64, (last + 1) as i64);
        b.ins().umin(end, limit)
    };
    let in_range = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThanOrEqual, next, last as i64);
    b.ins().select(in_range, bounded, next)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn require_same_divisor_and_increasing_inactive_region() {
        use Word::*;
        let args = [GroupRemainder(9), GroupCount(9)];
        assert_eq!(primitive(Op::U64Rem, &[Ordinal, Bits(9)]), Some(args[0]));
        assert_eq!(primitive(Op::U64Ge, &[PrefixRemainder(9), args[1]]), None);
        assert_eq!(primitive(Op::U64Ge, &args), Some(Inactive(true)));
        assert_eq!(primitive(Op::U64Lt, &args), Some(Inactive(false)));
        assert_eq!(
            primitive(Op::U64Gt, &[args[1], args[0]]),
            Some(Inactive(false))
        );
        assert_eq!(
            primitive(Op::U64Le, &[args[1], args[0]]),
            Some(Inactive(true))
        );
        assert_eq!(primitive(Op::U64Eq, &args), None);
        assert_eq!(primitive(Op::U64Ge, &[args[0], GroupCount(8)]), None);
        assert_eq!(primitive(Op::U64Rem, &[Ordinal, Bits(0)]), None);
        assert!(!safe_extent(u64::MAX - 3, 4));
        assert!(safe_extent(u64::MAX - 4, 4));
    }

    #[test]
    fn emitted_advance_matches_individual_steps_through_partial_groups() {
        use cranelift_codegen::ir::AbiParam;
        use cranelift_frontend::FunctionBuilderContext;
        use cranelift_jit::{JITBuilder, JITModule};
        use cranelift_module::{Module, default_libcall_names};
        let mut m = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
        for (last, width) in [(17u64, 5u64), (18, 6), (3, 5), (75, 16), (u64::MAX - 5, 5)] {
            let mut ctx = m.make_context();
            ctx.func
                .signature
                .params
                .extend([AbiParam::new(types::I64); 2]);
            ctx.func.signature.returns.push(AbiParam::new(types::I64));
            let id = m.declare_anonymous_function(&ctx.func.signature).unwrap();
            let mut fbc = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
            let block = b.create_block();
            b.append_block_params_for_function_params(block);
            b.switch_to_block(block);
            b.seal_block(block);
            let n = b.block_params(block)[0];
            let r = b.block_params(block)[1];
            let out = advance(&mut b, n, r, last, width);
            b.ins().return_(&[out]);
            b.finalize();
            m.define_function(id, &mut ctx).unwrap();
            m.finalize_definitions().unwrap();
            // SAFETY: the generated function has two i64 arguments and one i64 result.
            let call = unsafe {
                std::mem::transmute::<*const u8, extern "C" fn(u64, u64) -> u64>(
                    m.get_finalized_function(id),
                )
            };
            for i in (1..=last.min(96)).chain(last.saturating_sub(5).max(1)..=last + 1) {
                let rem = (i - 1) % width;
                let mut expected = i + 1;
                while expected <= last && (expected - 1) / width == (i - 1) / width {
                    expected += 1;
                }
                assert_eq!(call(i + 1, rem), expected);
            }
        }
    }
}
