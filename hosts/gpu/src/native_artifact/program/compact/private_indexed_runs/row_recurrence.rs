//! Close a row of a checked three-neighbor score recurrence and its direction writes.
use super::{
    ARRAY_WORDS, Analysis, Buffers, INDEX, LayoutKind, Op, Path, Pattern, Run, State, Tail, Type,
    Word, Words, Work, ascending, carrier_array, guard_sole_owner, span, upper_bound,
};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

#[path = "packed_score_row.rs"]
mod packed_score_row;

pub(super) const BYTE: LayoutKind = LayoutKind::Scalar {
    bytes: 1,
    signed: false,
    float: false,
};
const SCORE: LayoutKind = LayoutKind::Scalar {
    bytes: 8,
    signed: true,
    float: false,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Axis {
    Column,
    Row,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Neighbor {
    Diagonal,
    Up,
    Left,
}

const NEIGHBORS: [Neighbor; 3] = [Neighbor::Diagonal, Neighbor::Up, Neighbor::Left];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct RowBase {
    stride: u64,
    previous: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Address {
    base: RowBase,
    left: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Case {
    matched: bool,
    ranks: [u8; 3],
}

impl Case {
    fn rank(self, neighbor: Neighbor) -> u8 {
        self.ranks[neighbor as usize]
    }

    fn maximum(self) -> u8 {
        self.ranks.into_iter().max().expect("three score ranks")
    }
}

#[derive(Clone, Copy)]
pub(super) struct Facts {
    last_row: u64,
    last_column: u64,
    stride: u64,
    inputs: [u32; 2],
    deltas: [i64; 3],
    direction: u8,
    direction_write: usize,
}

impl Facts {
    fn same_addresses(self, other: Self) -> bool {
        (
            self.last_row,
            self.last_column,
            self.stride,
            self.inputs,
            self.direction_write,
        ) == (
            other.last_row,
            other.last_column,
            other.stride,
            other.inputs,
            other.direction_write,
        )
    }
}

pub(super) struct Visit {
    case: Case,
    directions: usize,
    last_row: Option<u64>,
    stride: Option<u64>,
    inputs: [Option<u32>; 2],
    deltas: [Option<i64>; 3],
    direction: Option<(usize, u8)>,
}

impl Visit {
    pub(super) fn new(case: Case, directions: usize) -> Self {
        Self {
            case,
            directions,
            last_row: None,
            stride: None,
            inputs: [None; 2],
            deltas: [None; 3],
            direction: None,
        }
    }

    pub(super) fn set_row_bound(&mut self, last: u64) -> Option<()> {
        self.last_row.replace(last).is_none().then_some(())
    }

    pub(super) fn primitive(&mut self, op: Op, args: &[Word]) -> Option<Word> {
        use Word::*;
        if let Some((last, active_when_true)) = upper_bound(op, args, Row) {
            return Some(RowThrough {
                last,
                active_when_true,
            });
        }
        Some(match (op, args) {
            (Op::U64Sub, [Row, Bits(1)]) => RowMinusOne,
            (Op::U64Sub, [RowMinusOne, Bits(1)]) | (Op::U64Sub, [Row, Bits(2)]) => RowMinusTwo,
            (
                Op::U64Mul,
                [row @ (RowMinusOne | RowMinusTwo), Bits(stride)]
                | [Bits(stride), row @ (RowMinusOne | RowMinusTwo)],
            ) if *stride != 0 => {
                if self.stride.is_some_and(|before| before != *stride) {
                    return None;
                }
                self.stride = Some(*stride);
                RowBase(self::RowBase {
                    stride: *stride,
                    previous: *row == RowMinusTwo,
                })
            }
            (
                Op::U64Add,
                [RowBase(base), col @ (Cursor | Ordinal)]
                | [col @ (Cursor | Ordinal), RowBase(base)],
            ) => RowCell(Address {
                base: *base,
                left: *col == Ordinal,
            }),
            (
                Op::U8Eq | Op::U8Ne,
                [Byte(Axis::Column), Byte(Axis::Row)] | [Byte(Axis::Row), Byte(Axis::Column)],
            ) => Bits(u64::from(self.case.matched == (op == Op::U8Eq))),
            (Op::I64Add, [Bits(x), Bits(y)]) => Bits((*x as i64).checked_add(*y as i64)? as u64),
            (Op::I64Sub, [Bits(x), Bits(y)]) => Bits((*x as i64).checked_sub(*y as i64)? as u64),
            (Op::I64Add, [Score(neighbor), Bits(delta)] | [Bits(delta), Score(neighbor)]) => {
                self.adjust(*neighbor, *delta as i64)?
            }
            (Op::I64Sub, [Score(neighbor), Bits(delta)]) => {
                self.adjust(*neighbor, (*delta as i64).checked_neg()?)?
            }
            (op, [AdjustedScore(x), AdjustedScore(y)]) => {
                let x = self.case.rank(*x);
                let y = self.case.rank(*y);
                let result = match op {
                    Op::I64Lt => x < y,
                    Op::I64Le => x <= y,
                    Op::I64Gt => x > y,
                    Op::I64Ge => x >= y,
                    Op::I64Eq => x == y,
                    Op::I64Ne => x != y,
                    _ => return None,
                };
                Bits(u64::from(result))
            }
            _ => return ascending(op, args),
        })
    }

    fn adjust(&mut self, neighbor: Neighbor, delta: i64) -> Option<Word> {
        let slot = &mut self.deltas[neighbor as usize];
        if slot.is_some_and(|before| before != delta) {
            return None;
        }
        *slot = Some(delta);
        Some(Word::AdjustedScore(neighbor))
    }

    pub(super) fn read(&mut self, view: &[Word], index: Word, source: usize) -> Option<Word> {
        use Word::*;
        self.last_row?;
        if let RowCell(address) = index {
            if view != carrier_array(source) {
                return None;
            }
            let neighbor = match (address.base.previous, address.left) {
                (true, true) => Neighbor::Diagonal,
                (true, false) => Neighbor::Up,
                (false, true) => Neighbor::Left,
                (false, false) => return None,
            };
            return Some(Score(neighbor));
        }
        let Input(input, 0) = *view.first()? else {
            return None;
        };
        if view != std::array::from_fn::<_, ARRAY_WORDS, _>(|lane| Input(input, lane)) {
            return None;
        }
        let axis = match index {
            Ordinal => Axis::Column,
            RowMinusOne => Axis::Row,
            _ => return None,
        };
        let port = &mut self.inputs[axis as usize];
        if port.is_some_and(|before| before != input) {
            return None;
        }
        *port = Some(input);
        Some(Byte(axis))
    }

    pub(super) fn replace(
        &mut self,
        site: usize,
        view: &[Word],
        index: Word,
        value: Word,
        destination: usize,
        wrote_score: bool,
    ) -> Option<bool> {
        let Word::RowCell(Address {
            base: RowBase {
                previous: false, ..
            },
            left: false,
        }) = index
        else {
            return None;
        };
        if !wrote_score
            && view == carrier_array(destination)
            && let Word::AdjustedScore(chosen) = value
            && self.case.rank(chosen) == self.case.maximum()
        {
            return Some(true);
        }
        if wrote_score
            && view == carrier_array(self.directions)
            && let Word::Bits(code) = value
            && self
                .direction
                .replace((site, code.try_into().ok()?))
                .is_none()
        {
            return Some(false);
        }
        None
    }

    pub(super) fn finish(&self, last_column: u64) -> Option<Facts> {
        let last_row = self.last_row?;
        let stride = self.stride?;
        let end = last_row
            .checked_sub(1)?
            .checked_mul(stride)?
            .checked_add(last_column)?;
        if last_row < 2 || last_column < 2 || last_column > stride || end > (isize::MAX / 8) as u64
        {
            return None;
        }
        let [Some(a), Some(b)] = self.inputs else {
            return None;
        };
        let [Some(diagonal), Some(up), Some(left)] = self.deltas else {
            return None;
        };
        let (direction_write, direction) = self.direction?;
        Some(Facts {
            last_row,
            last_column,
            stride,
            inputs: [a, b],
            deltas: [diagonal, up, left],
            direction,
            direction_write,
        })
    }
}

fn cases() -> impl Iterator<Item = Case> {
    [false, true]
        .into_iter()
        .flat_map(|matched| {
            (0..3).flat_map(move |d| {
                (0..3).flat_map(move |u| {
                    (0..3).map(move |l| Case {
                        matched,
                        ranks: [d, u, l],
                    })
                })
            })
        })
        .filter(|case| {
            // All weak orders of three scores, with ties represented by equal ranks.
            case.ranks.contains(&0) && (!case.ranks.contains(&2) || case.ranks.contains(&1))
        })
}

fn direction_policy(cases: &[(Case, Facts)]) -> Option<([Neighbor; 3], [u8; 3])> {
    let mut codes = [None; 3];
    for &(case, facts) in cases {
        let mut winners = NEIGHBORS
            .into_iter()
            .filter(|&n| case.rank(n) == case.maximum());
        let winner = winners.next()?;
        if winners.next().is_none() {
            let code = &mut codes[winner as usize];
            if code.is_some_and(|before| before != facts.direction) {
                return None;
            }
            *code = Some(facts.direction);
        }
    }
    let [Some(diagonal), Some(up), Some(left)] = codes else {
        return None;
    };
    let codes = [diagonal, up, left];
    for first in NEIGHBORS {
        for second in NEIGHBORS.into_iter().filter(|&n| n != first) {
            let third = NEIGHBORS.into_iter().find(|&n| n != first && n != second)?;
            let priority = [first, second, third];
            if cases.iter().all(|(case, facts)| {
                let index = priority.iter().find(|&&n| case.rank(n) == case.maximum());
                index.is_some_and(|&n| codes[n as usize] == facts.direction)
            }) {
                return Some((priority, codes));
            }
        }
    }
    None
}

fn prove(analysis: &Analysis<'_>, tail: &Tail, state: State, ty: &Type) -> Option<Run> {
    let mut paths = Vec::<Path>::new();
    let mut observed = Vec::new();
    for case in cases() {
        let path = analysis.trace(tail, state, true, Some(case))?;
        observed.push((case, path.row?));
        paths.push(path);
    }
    let geometry = observed.first()?.1;
    let mut deltas = [None; 2];
    for &(case, facts) in &observed {
        let slot = &mut deltas[usize::from(case.matched)];
        if !geometry.same_addresses(facts) || slot.is_some_and(|before| before != facts.deltas) {
            return None;
        }
        *slot = Some(facts.deltas);
    }
    let [Some([unequal, up_a, left_a]), Some([equal, up, left])] = deltas else {
        return None;
    };
    if (up_a, left_a) != (up, left) {
        return None;
    }
    let (priority, codes) = direction_policy(&observed)?;
    let Pattern::Row { row, directions } = state.pattern else {
        return None;
    };
    let base = analysis.layout.slot(tail.carrier().get());
    let kernel = Kernel {
        row: base + row,
        direction_slot: base + directions,
        direction_write: geometry.direction_write,
        last_row: geometry.last_row,
        last_column: geometry.last_column,
        stride: geometry.stride,
        input_slots: geometry.inputs.map(|value| analysis.layout.slot(value)),
        equal,
        unequal,
        up,
        left,
        priority,
        codes,
    };
    let paths = paths.iter().collect::<Vec<_>>();
    analysis.finish(tail, state, ty, &paths, Work::Row(kernel))
}

pub(super) fn derive(
    analysis: &Analysis<'_>,
    tail: &Tail,
    tag: Option<u64>,
    offset: usize,
    ty: &Type,
) -> Option<Run> {
    let fields = ty.fields().ok()?;
    let [scores, directions] = [SCORE, BYTE].map(|kind| {
        fields
            .iter()
            .filter_map(|field| match &field.ty.kind {
                LayoutKind::Array { element } if element.kind == kind => {
                    Some(offset + field.offset)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    });
    let [score] = scores[..] else { return None };
    let [directions] = directions[..] else {
        return None;
    };
    let scalars = fields
        .iter()
        .filter(|field| field.ty.kind == INDEX)
        .map(|field| offset + field.offset)
        .collect::<Vec<_>>();
    let &[a, b] = scalars.as_slice() else {
        return None;
    };
    for (row, cursor) in [(a, b), (b, a)] {
        let state = State {
            tag,
            payload: offset,
            payload_words: ty.words,
            buffers: Some(Buffers {
                source: score,
                destination: score,
            }),
            cursor,
            pattern: Pattern::Row { row, directions },
        };
        if let Some(run) = prove(analysis, tail, state, ty) {
            return Some(run);
        }
    }
    None
}

pub(super) struct Kernel {
    row: usize,
    pub(super) direction_slot: usize,
    pub(super) direction_write: usize,
    pub(super) last_row: u64,
    pub(super) last_column: u64,
    pub(super) stride: u64,
    pub(super) input_slots: [usize; 2],
    equal: i64,
    unequal: i64,
    up: i64,
    left: i64,
    priority: [Neighbor; 3],
    codes: [u8; 3],
}

// Check a seed x with the sign bit of wrapping(x + HEADROOM). This
// admits exactly [-2^62, 2^62 - 1], leaving 2^62 in either direction.
const HEADROOM: i64 = 1 << 62;

fn row_adjustments_fit(steps: u64, deltas: [i64; 4]) -> bool {
    let largest = deltas.into_iter().map(i64::unsigned_abs).max().unwrap();
    u128::from(largest) * u128::from(steps) <= HEADROOM as u128
}

impl Kernel {
    pub(super) fn emit(&self, run: &Run, b: &mut FunctionBuilder<'_>, words: &Words) {
        let row = words.read(b, self.row);
        let column = words.read(b, run.cursor);
        let mut valid = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, row, 2);
        let bounds = [
            b.ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, row, self.last_row as i64),
            b.ins()
                .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, column, 2),
            b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                column,
                self.last_column as i64,
            ),
        ];
        for check in bounds {
            valid = b.ins().band(valid, check);
        }
        if let Some((slot, tag)) = run.tag {
            let actual = words.read(b, slot);
            let matches = b.ins().icmp_imm(IntCC::Equal, actual, tag as i64);
            valid = b.ins().band(valid, matches);
        }
        let zero = b.ins().iconst(types::I64, 0);
        let end = (self.last_row - 1) * self.stride + self.last_column;
        let cells = b.ins().iconst(types::I64, end as i64);
        let score_bytes = b.ins().iconst(types::I64, (end * 8) as i64);
        let destination = run.buffers.expect("proved score buffer").destination;
        let scores = span(b, words, destination, zero, score_bytes, cells);
        let directions = span(b, words, self.direction_slot, zero, cells, cells);
        let column_count = b.ins().iconst(types::I64, (self.last_column - 1) as i64);
        let row_count = b.ins().iconst(types::I64, (self.last_row - 1) as i64);
        let columns = span(
            b,
            words,
            self.input_slots[0],
            zero,
            column_count,
            column_count,
        );
        let rows = span(b, words, self.input_slots[1], zero, row_count, row_count);
        for check in [scores.valid, directions.valid, columns.valid, rows.valid] {
            valid = b.ins().band(valid, check);
        }
        for (left, right) in [
            (&scores, &directions),
            (&scores, &columns),
            (&scores, &rows),
            (&directions, &columns),
            (&directions, &rows),
        ] {
            let different = b.ins().icmp(IntCC::NotEqual, left.owner, right.owner);
            let before = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, left.limit, right.lower);
            let after = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, right.limit, left.lower);
            let disjoint = b.ins().bor(before, after);
            let separate = b.ins().band(disjoint, different);
            valid = b.ins().band(valid, separate);
        }
        let inspect = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(valid, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        b.seal_block(inspect);
        guard_sole_owner(b, scores.owner, ordinary);
        guard_sole_owner(b, directions.owner, ordinary);

        let row_ordinal = b.ins().iadd_imm(row, -1);
        let direction_base = offset_pointer(b, directions.data, row_ordinal, self.stride);
        let current_scores = offset_pointer(b, scores.data, row_ordinal, self.stride * 8);
        let previous_scores = b
            .ins()
            .iadd_imm(current_scores, -((self.stride * 8) as i64));
        let row_byte_offset = b.ins().iadd_imm(row, -2);
        let a_row = b.ins().iadd(rows.data, row_byte_offset);
        let flags = MemFlags::new();
        let row_byte = b.ins().load(types::I8, flags, a_row, 0);
        let ordinal = b.ins().iadd_imm(column, -1);
        let preceding = b.ins().iadd_imm(ordinal, -1);
        let diagonal_address = offset_pointer(b, previous_scores, preceding, 8);
        let left_address = offset_pointer(b, current_scores, preceding, 8);
        let diagonal = b.ins().load(types::I64, flags, diagonal_address, 0);
        let left = b.ins().load(types::I64, flags, left_address, 0);

        // Each selected score descends from a seed plus at most one
        // adjustment per visited column. Bound a full row even on re-entry.
        // Check the two initial seeds here. After that only `up` is new.
        let bounded = row_adjustments_fit(
            self.last_column - 1,
            [self.equal, self.unequal, self.up, self.left],
        );
        if bounded {
            let a = b.ins().iadd_imm(diagonal, HEADROOM);
            let c = b.ins().iadd_imm(left, HEADROOM);
            let seeds = b.ins().bor(a, c);
            let safe = b.ins().icmp_imm(IntCC::SignedGreaterThanOrEqual, seeds, 0);
            let ready = b.create_block();
            b.ins().brif(safe, ready, &[], ordinary, &[]);
            b.switch_to_block(ready);
            b.seal_block(ready);
        }

        let equal = b.ins().iconst(types::I64, self.equal);
        let unequal = b.ins().iconst(types::I64, self.unequal);
        let up_delta = b.ins().iconst(types::I64, self.up);
        let left_delta = b.ins().iconst(types::I64, self.left);
        let body = b.create_block();
        let resume = b.create_block();
        for _ in 0..3 {
            b.append_block_param(body, types::I64);
        }
        b.append_block_param(resume, types::I64);
        if self.uses_packed_scores() {
            self.emit_packed_scores(
                b,
                [ordinal, diagonal, left],
                previous_scores,
                current_scores,
                direction_base,
                columns.data,
                row_byte,
                body,
                resume,
            );
        } else {
            b.ins()
                .jump(body, &[ordinal.into(), diagonal.into(), left.into()]);
        }

        b.switch_to_block(body);
        let [ordinal, diagonal, left] = b.block_params(body).try_into().expect("row state");
        let previous_address = offset_pointer(b, previous_scores, ordinal, 8);
        let up = b.ins().load(types::I64, flags, previous_address, 0);
        let column_offset = b.ins().iadd_imm(ordinal, -1);
        let column_address = b.ins().iadd(columns.data, column_offset);
        let column_byte = b.ins().load(types::I8, flags, column_address, 0);
        let matched = b.ins().icmp(IntCC::Equal, column_byte, row_byte);
        let delta = b.ins().select(matched, equal, unequal);
        let (diagonal, above, left, failed) = if bounded {
            // A rejected seed resumes at this column, before either store.
            // On success it also becomes the next column's diagonal.
            let biased = b.ins().iadd_imm(up, HEADROOM);
            let failed = b.ins().icmp_imm(IntCC::SignedLessThan, biased, 0);
            (
                b.ins().iadd(diagonal, delta),
                b.ins().iadd(up, up_delta),
                b.ins().iadd(left, left_delta),
                failed,
            )
        } else {
            let (diagonal, failed_diagonal) = b.ins().sadd_overflow(diagonal, delta);
            let (above, failed_up) = b.ins().sadd_overflow(up, up_delta);
            let (left, failed_left) = b.ins().sadd_overflow(left, left_delta);
            let failed = b.ins().bor(failed_diagonal, failed_up);
            (diagonal, above, left, b.ins().bor(failed, failed_left))
        };
        let put = b.create_block();
        b.ins().brif(failed, resume, &[ordinal.into()], put, &[]);
        b.switch_to_block(put);
        b.seal_block(put);
        // Compare the two lower-priority candidates first. The same
        // inclusive comparison selects both the score and its direction.
        // If the carried left score wins ties it feeds only the last
        // comparison, leaving the other pair independent of the prior cell.
        let candidates = [diagonal, above, left];
        let [first, second, third] = self.priority.map(|neighbor| {
            let i = neighbor as usize;
            (
                candidates[i],
                b.ins().iconst(types::I8, i64::from(self.codes[i])),
            )
        });
        let mut prefer = |a: (Value, Value), other: (Value, Value)| {
            let wins = b.ins().icmp(IntCC::SignedGreaterThanOrEqual, a.0, other.0);
            (
                b.ins().select(wins, a.0, other.0),
                b.ins().select(wins, a.1, other.1),
            )
        };
        let runner_up = prefer(second, third);
        let (score, direction) = prefer(first, runner_up);
        let output = offset_pointer(b, current_scores, ordinal, 8);
        let direction_address = b.ins().iadd(direction_base, ordinal);
        b.ins().store(flags, score, output, 0);
        b.ins().store(flags, direction, direction_address, 0);
        // This row's up score is the next column's diagonal.
        let next = b.ins().iadd_imm(ordinal, 1);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, self.last_column as i64);
        b.ins().brif(
            more,
            body,
            &[next.into(), up.into(), score.into()],
            resume,
            &[next.into()],
        );
        b.seal_block(body);

        b.switch_to_block(resume);
        b.seal_block(resume);
        let ordinal = b.block_params(resume)[0];
        let column = b.ins().iadd_imm(ordinal, 1);
        words.write(b, run.cursor, column);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }
}

fn offset_pointer(b: &mut FunctionBuilder<'_>, data: Value, index: Value, stride: u64) -> Value {
    let bytes = b.ins().imul_imm(index, stride as i64);
    b.ins().iadd(data, bytes)
}

#[test]
fn score_row_margin_covers_all_deltas_and_rejects_wide_steps() {
    let step = HEADROOM / 4;
    assert!(row_adjustments_fit(4, [-step, 1, 0, step]));
    assert!(row_adjustments_fit(1, [0, HEADROOM, 0, 0]));
    assert!(row_adjustments_fit(u64::MAX, [0; 4]));
    assert!(!row_adjustments_fit(u64::MAX, [i64::MAX; 4]));
    for i in 0..4 {
        let mut deltas = [0; 4];
        for delta in [-step - 1, step + 1, i64::MIN] {
            deltas[i] = delta;
            assert!(!row_adjustments_fit(4, deltas));
        }
    }
}
