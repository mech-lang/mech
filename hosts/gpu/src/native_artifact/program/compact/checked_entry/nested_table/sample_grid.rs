//! A sample on a regular grid is safe when its index is strictly below
//! 1 + floor((length - begin - width) / stride). Check the same row,
//! origin, stride and width at each use, including the narrowing search.
use super::super::super::{
    Loop, latest_write::Place, match_blocks,
    scanned_cursor::induction::resources::scan_values::Transport,
};
use super::{Guards, Minimum, Op, Shape, Site, Tail, Value, binary, minimum};

fn upper(
    shape: &Shape<'_, '_>,
    count: Value,
    at: Site,
    loan: &Minimum,
    begin: Value,
    step: u64,
    width: u64,
) -> Option<Site> {
    let [quotient, one] = binary(shape, count, Op::U64Add, at)?;
    let [remaining, divisor] = binary(shape, quotient, Op::U64Div, at)?;
    let [span, sample] = binary(shape, remaining, Op::U64Sub, at)?;
    let [limit, origin] = binary(shape, span, Op::U64Sub, at)?;
    (shape.u64(one) == Some(1)
        && step > 0
        && shape.u64(divisor) == Some(step)
        && width > 0
        && shape.u64(sample) == Some(width)
        && loan.length == limit
        && begin == origin
        && loan.guard.reaches(shape, shape.site(span)?))
    .then_some(shape.site(span)?)
}

fn remaining(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    loan: &Minimum,
    begin: Value,
    width: u64,
    at: Site,
) -> Option<()> {
    let shape = rows.shape;
    if shape.u64(begin) == Some(0) {
        return (width <= loan.minimum).then_some(());
    }
    // Prove begin <= length before using the subtraction guard. Every
    // returned alternative is the end of the row or an in-range grid cut.
    for place in rows.sources(Place::value(begin, at))? {
        if !place.fields.is_empty() {
            return None;
        }
        if place.value == loan.length {
            continue;
        }
        let [zero, delta] = binary(shape, place.value, Op::U64Add, place.at)?;
        let [index, step] = binary(shape, delta, Op::U64Mul, place.at)?;
        if shape.u64(zero) != Some(0) {
            return None;
        }
        let step = shape.u64(step)?;
        let product = shape.site(delta)?;
        guards.within(shape.scope(product)).find(|guard| {
            guard.lower == index
                && guard.strict
                && guard.reaches(shape, product)
                && upper(
                    shape,
                    guard.upper,
                    guard.comparison,
                    loan,
                    zero,
                    step,
                    width,
                )
                .is_some()
        })?;
    }
    guards.within(shape.scope(at)).find(|guard| {
        guard
            .minimum(shape, guard.upper)
            .is_some_and(|n| n >= width)
            && binary(shape, guard.upper, Op::U64Sub, guard.comparison)
                == Some([loan.length, begin])
            && guard.reaches(shape, at)
    })?;
    Some(())
}

fn half(shape: &Shape<'_, '_>, index: Value, at: Site) -> Option<Value> {
    let [count, two] = binary(shape, index, Op::U64Div, at)?;
    (shape.u64(two) == Some(2)).then_some(count)
}

pub(super) fn prove(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    public: Value,
    scan: &Tail,
    start: Value,
    width: u64,
) -> Option<Minimum> {
    let shape = rows.shape;
    let init = scan.initialize();
    let loan = minimum(shape, guards, public, init, width)?;
    let Some([base, delta]) = binary(shape, start, Op::U64Add, init) else {
        remaining(rows, guards, &loan, start, width, init)?;
        return Some(loan);
    };
    let [index, stride] = binary(shape, delta, Op::U64Mul, init)?;
    let step = shape.u64(stride)?;
    let (begin, count, at) = if let Some(parent) = scan.parent() {
        let Loop::Tail(search) = &shape.plan().iterations()[parent as usize] else {
            return None;
        };
        if shape.lane(search.carrier(), base) != Some(1)
            || !shape.invariant_lane(search, 1)
            || match_blocks::bisect(shape, parent, search)? != index
        {
            return None;
        }
        let at = search.initialize();
        let &[_, origin, _, high, _] = shape.pack(search.seed(), at)? else {
            return None;
        };
        // The initial high endpoint is either the exclusive grid limit
        // or its lower half. A midpoint of an empty half is still zero,
        // and the full grid has at least one point.
        (origin, half(shape, high, at).unwrap_or(high), at)
    } else {
        (base, half(shape, index, init)?, init)
    };
    let span = upper(shape, count, at, &loan, begin, step, width)?;
    remaining(rows, guards, &loan, begin, width, span)?;
    Some(loan)
}

/// A second search starts at the first search's returned endpoint. All
/// alternatives must be checked, including the two bypass values. The
/// returned guard establishes enough bytes for the new scan, independently
/// of the width used to find its endpoint.
impl Guards {
    pub(in super::super::super) fn interior(
        &self,
        shape: &Shape<'_, '_>,
        public: Value,
        begin: Value,
        end: Value,
        needed: u64,
        at: Site,
    ) -> Option<(Value, Site, Site)> {
        if shape.scope(at).is_some() || needed == 0 {
            return None;
        }
        let guard = self.within(None).find(|test| {
            test.taken
                && test.minimum(shape, test.upper).is_some_and(|n| n >= needed)
                && binary(shape, test.upper, Op::U64Sub, test.comparison) == Some([end, begin])
                && test.reaches(shape, at)
        })?;
        let loan = minimum(shape, self, public, at, needed)?;
        let rows = Transport::new(shape);
        let sources = rows.sources_until(
            Place::value(end, guard.comparison),
            |p| p.fields.is_empty() && p.value == begin,
            |_| Some(()),
        )?;
        let mut checked_origin = false;
        for source in sources {
            if !source.fields.is_empty() {
                return None;
            }
            if source.value == begin || source.value == loan.length {
                continue;
            }
            let [origin, delta] = binary(shape, source.value, Op::U64Add, source.at)?;
            let [index, multiplier] = binary(shape, delta, Op::U64Mul, source.at)?;
            if origin != begin {
                return None;
            }
            let step = shape.u64(multiplier)?;
            let product = shape.site(delta)?;
            let (span, width) = self.within(None).find_map(|test| {
                if !test.strict || test.lower != index || !test.reaches(shape, product) {
                    return None;
                }
                let [quotient, _] = binary(shape, test.upper, Op::U64Add, test.comparison)?;
                let [available, _] = binary(shape, quotient, Op::U64Div, test.comparison)?;
                let [_, width] = binary(shape, available, Op::U64Sub, test.comparison)?;
                let width = shape.u64(width)?;
                let span = upper(
                    shape,
                    test.upper,
                    test.comparison,
                    &loan,
                    begin,
                    step,
                    width,
                )?;
                Some((span, width))
            })?;
            remaining(&rows, self, &loan, begin, width, span)?;
            checked_origin = true;
        }
        checked_origin.then_some((loan.length, loan.measure, guard.branch))
    }
}
