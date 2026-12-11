//! A literal gap has three exclusive continuations: no bytes, one byte
//! combined with the next symbol, or a run followed by that symbol.
//! Check their accumulator frames before accepting the common result.
use super::{
    Accumulation, Op, Primitive, Serialize, Shape, Site, Tail, Value, accumulation, binary,
    header_runs::{self, precode::writer::state_frame},
    operation, operation_value, scalar,
};

#[derive(Serialize)]
pub(in super::super) struct Split {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in super::super) pair: Option<super::pair::Pair>,
    pub(in super::super) input_read: Site,
    pub(in super::super) code_read: Site,
    pub(in super::super) single_append: Site,
    pub(in super::super) empty_append: Site,
    pub(in super::super) run_append: Site,
    pub(in super::super) run_frame: Value,
    pub(in super::super) run_use: Site,
    pub(in super::super) result: Value,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    token: &Tail,
    child: &Tail,
    entered: Value,
) -> Option<Split> {
    let init = child.initialize();
    let &[prefix, bits, count, input, position, end, words] = shape.pack(child.seed(), init)?
    else {
        return None;
    };
    let [next, next_bits, next_count, ..] = *shape.pack(token.next(), token.latch())? else {
        return None;
    };
    let result = state_frame(shape, [next, next_bits, next_count])?;
    let use_site = shape.site(next)?;
    let (entry, [(nonempty, at), (empty, empty_at)]) =
        shape.values_selected_by(result, entered, use_site)?;
    if binary(shape, entered, Op::U64Lt, entry)? != [position, end]
        || !shape.true_edge_precedes(entry, init)
    {
        return None;
    }
    let (one, [(single, single_at), (run_frame, run_use)]) = header_runs::branches(shape, id)
        .find_map(|(site, test)| {
            let [difference, one] = binary(shape, test, Op::U64Eq, site)?;
            if shape.u64(one) != Some(1)
                || binary(shape, difference, Op::U64WrappingSub, site)? != [end, position]
                || !shape.true_edge_precedes(entry, shape.site(difference)?)
            {
                return None;
            }
            let (actual, arms) = shape.values_selected_by(nonempty, test, at)?;
            (site == actual && shape.branch_edge_precedes(site, false, init))
                .then_some((site, arms))
        })?;
    let branch = |frame, use_site, guard, taken| {
        shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .find_map(|(site, block)| {
                let site = site as Site;
                if block.iteration() != Some(id) {
                    return None;
                }
                operation::<3>(shape, site, Primitive::SequenceAppendLeBytes)?;
                if !shape.branch_edge_precedes(guard, taken, site) {
                    return None;
                }
                Some((site, accumulation(shape, id, site, frame, use_site)?))
            })
    };
    let (empty_append, idle) = branch(empty, empty_at, entry, false)?;
    let (single_append, combined) = branch(single, single_at, one, true)?;
    let (run_append, run) = branch(run_frame, run_use, one, false)?;
    let prior = |a: &Accumulation| [a.prefix, a.bits, a.count];
    if prior(&idle) != [prefix, bits, count]
        || prior(&combined) != prior(&idle)
        || state_frame(shape, prior(&run))? != child.result()
        || !shape.definition_precedes(child.exit(), run_append)
        || [idle.code, idle.width] != [run.code, run.width]
    {
        return None;
    }
    let [literal, shifted] = binary(shape, combined.code, Op::U64BitOr, single_append)?;
    let [code, used] = binary(shape, shifted, Op::U64ShlWrap, single_append)?;
    if code != run.code
        || binary(shape, combined.width, Op::U64WrappingAdd, single_append)? != [used, run.width]
    {
        return None;
    }
    let (pair, 0, at) = header_runs::tuple_projection(shape, literal)? else {
        return None;
    };
    let (other, 1, _) = header_runs::tuple_projection(shape, used)? else {
        return None;
    };
    if pair != other {
        return None;
    }
    let &[code, width] = shape.pack(pair, at)? else {
        return None;
    };
    let [wide, mask] = binary(shape, code, Op::U64BitAnd, at)?;
    let [same, shift] = binary(shape, width, Op::U64ShrWrap, at)?;
    if same != wide || shape.u64(mask) != Some(65535) || shape.u64(shift) != Some(16) {
        return None;
    }
    let &[word] = scalar(shape, wide, Op::U32ToU64, at)? else {
        return None;
    };
    let (code_read, [book, slot]) =
        operation_value(shape, word, Primitive::MatrixScalarAccess, at)?;
    let [symbol, unit] = binary(shape, slot, Op::U64WrappingAdd, code_read)?;
    let &[byte] = scalar(shape, symbol, Op::U8ToU64, code_read)? else {
        return None;
    };
    let (input_read, [loan, selector]) =
        operation_value(shape, byte, Primitive::MatrixScalarAccess, code_read)?;
    let [from, one_based] = binary(shape, selector, Op::U64Add, input_read)?;
    if [loan, from, book] != [input, position, words]
        || [unit, one_based].map(|v| shape.u64(v)) != [Some(1); 2]
        || ![input_read, code_read, single_append]
            .into_iter()
            .all(|site| {
                shape.true_edge_precedes(entry, site) && shape.true_edge_precedes(one, site)
            })
    {
        return None;
    }
    Some(Split {
        pair: None,
        input_read,
        code_read,
        single_append,
        empty_append,
        run_append,
        run_frame,
        run_use,
        result,
    })
}
