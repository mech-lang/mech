//! Exact current-state cycles for an admitted private numeric generator.
//! A maximum trip envelope is not permission to replace source control. This
//! optional proof additionally walks one interval-valued recurring cycle and
//! its complete terminal path, retaining the original ordered scalar actions.
use super::fixed_state::Source;
use super::*;
use mech_engine::native_artifact::{
    NativeBufferFrameOperation as Frame, NativeCollectionPrimitive as Primitive,
    NativeMatchValue as Value, NativeStructuralObservation as Observation,
    NativeStructuralStep as Step,
};

#[derive(Clone, Debug, serde::Serialize)]
pub(in crate::native_artifact) struct CountedState {
    pub iteration: u32,
    pub header: u32,
    pub exit: u32,
    pub body: Vec<u32>,
    pub finish: Vec<u32>,
    pub count: u64,
    pub guard_prefix: usize,
    pub predicate: u32,
    pub traversals: u64,
    pub bounds: BTreeSet<usize>,
    pub total_words: BTreeSet<usize>,
}

#[derive(Clone, Debug, PartialEq)]
enum Word {
    Unknown,
    U64(u64, u64),
    Bool(bool),
    Tuple(Vec<Word>),
    Enum(u32, Box<Word>),
}
impl Word {
    fn range(&self) -> Option<(u64, u64)> {
        match self {
            Self::U64(lo, hi) => Some((*lo, *hi)),
            _ => None,
        }
    }
    fn payload(&self, tag: Option<u32>) -> Option<&Word> {
        match (self, tag) {
            (Self::Enum(actual, payload), Some(expected)) if *actual == expected => Some(payload),
            (Self::Tuple(_), None) => Some(self),
            _ => None,
        }
    }
    fn field(&self, tag: Option<u32>, field: usize) -> Option<&Word> {
        let Self::Tuple(xs) = self.payload(tag)? else {
            return None;
        };
        xs.get(field)
    }
}

struct Walk<'a, 'p> {
    source: &'a Source<'a, 'p>,
    words: BTreeMap<u32, Word>,
    sites: Vec<u32>,
    headers: u64,
    bounds: BTreeSet<usize>,
    total: BTreeSet<usize>,
    unproved: BTreeSet<usize>,
}
impl Walk<'_, '_> {
    fn get(&self, value: Value) -> Word {
        self.words
            .get(&value.get())
            .cloned()
            .unwrap_or(Word::Unknown)
    }
    fn action(&mut self, site: usize) -> Option<()> {
        let plan = self.source.plan();
        let action = plan.blocks()[site].action();
        if let Some(frame) = self.source.frames.action(site) {
            let (output, value) = match frame.operation() {
                Frame::Copy { source, output } => (*output, self.get(*source)),
                Frame::Pack { output } => {
                    let Action::LibraryCall {
                        operands,
                        output: actual,
                        ..
                    } = action
                    else {
                        return None;
                    };
                    if actual != output {
                        return None;
                    }
                    (
                        *output,
                        Word::Tuple(operands.iter().map(|v| self.get(*v)).collect()),
                    )
                }
                Frame::EnumPack {
                    output,
                    payload,
                    ordinal,
                } => (*output, Word::Enum(*ordinal, Box::new(self.get(*payload)))),
                Frame::Project {
                    source,
                    ordinal,
                    output,
                } => {
                    let Word::Tuple(fields) = self.get(*source) else {
                        return None;
                    };
                    (*output, fields.get(*ordinal)?.clone())
                }
                Frame::Observe {
                    source,
                    path,
                    observation,
                    output,
                } => {
                    let mut value = self.get(*source);
                    for step in path.iter() {
                        value = match (value, step) {
                            (Word::Enum(tag, payload), Step::EnumPayload { ordinal })
                                if tag == *ordinal =>
                            {
                                *payload
                            }
                            (Word::Tuple(fields), Step::TupleItem { ordinal }) => {
                                fields.get(*ordinal as usize)?.clone()
                            }
                            _ => return None,
                        };
                    }
                    let value = match observation {
                        Observation::EnumOrdinal { ordinal } => {
                            let Word::Enum(tag, _) = value else {
                                return None;
                            };
                            Word::Bool(tag == *ordinal)
                        }
                        Observation::U64 | Observation::CanonicalValue => value,
                        _ => return None,
                    };
                    (*output, value)
                }
            };
            self.words.insert(output.get(), value);
            return Some(());
        }
        match action {
            Action::Scalar(Scalar::None) => {}
            Action::Scalar(Scalar::Copy { source, output }) => {
                self.words.insert(output.get(), self.get(*source));
            }
            Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) => {
                let args = operands.iter().map(|v| self.get(*v)).collect::<Vec<_>>();
                let value = match (&args[..], op) {
                    (
                        [a, b],
                        NativeScalarOp::U64Add
                        | NativeScalarOp::U64WrappingAdd
                        | NativeScalarOp::U64Sub
                        | NativeScalarOp::U64WrappingSub,
                    ) => {
                        if let (Some((lo, hi)), Some((low, high))) = (a.range(), b.range()) {
                            let (lo, hi) = if matches!(
                                op,
                                NativeScalarOp::U64Add | NativeScalarOp::U64WrappingAdd
                            ) {
                                (lo.checked_add(low)?, hi.checked_add(high)?)
                            } else {
                                (lo.checked_sub(high)?, hi.checked_sub(low)?)
                            };
                            self.total.insert(site);
                            Word::U64(lo, hi)
                        } else {
                            self.unproved.insert(site);
                            Word::Unknown
                        }
                    }
                    (
                        [a, b],
                        NativeScalarOp::U64Lt
                        | NativeScalarOp::U64Le
                        | NativeScalarOp::U64Gt
                        | NativeScalarOp::U64Ge,
                    ) => {
                        let (alo, ahi) = a.range()?;
                        let (blo, bhi) = b.range()?;
                        let (yes, no) = match op {
                            NativeScalarOp::U64Lt => (ahi < blo, alo >= bhi),
                            NativeScalarOp::U64Le => (ahi <= blo, alo > bhi),
                            NativeScalarOp::U64Gt => (alo > bhi, ahi <= blo),
                            NativeScalarOp::U64Ge => (alo >= bhi, ahi < blo),
                            _ => unreachable!(),
                        };
                        if yes {
                            Word::Bool(true)
                        } else if no {
                            Word::Bool(false)
                        } else {
                            return None;
                        }
                    }
                    // Other scalar operations retain their original shared
                    // checked emission. An unknown result cannot steer a path
                    // or justify a memory address in this proof.
                    _ => Word::Unknown,
                };
                self.words.insert(output.get(), value);
            }
            Action::Latch { iteration } if *iteration == self.source.iteration => {
                self.words.insert(
                    self.source.tail.carrier().get(),
                    self.get(self.source.tail.next()),
                );
            }
            Action::LibraryCall {
                template,
                operands,
                output,
            } => {
                let (source, index, replacement) = match (template.primitive(), &operands[..]) {
                    (Primitive::MatrixScalarAccess, [source, index]) => (*source, *index, false),
                    (Primitive::MatrixIndexedReplace, [source, _, index]) => {
                        (*source, *index, true)
                    }
                    _ => return None,
                };
                let schema = plan.values()[source.get() as usize].definition().body();
                let extents = super::super::numeric_generators::matrix(schema)?;
                if template.inputs().first()?.body() != schema {
                    return None;
                }
                let count = extents[0].checked_mul(extents[1])?;
                let (lo, hi) = self.get(index).range()?;
                if lo == 0 || hi > count {
                    return None;
                }
                self.bounds.insert(site);
                self.words.insert(
                    output.get(),
                    if replacement {
                        self.get(source)
                    } else {
                        Word::Unknown
                    },
                );
            }
            _ => return None,
        }
        Some(())
    }
}

fn walk<'a, 'p>(source: &'a Source<'a, 'p>, state: Word, recurring: bool) -> Option<Walk<'a, 'p>> {
    let mut walk = Walk {
        source,
        words: BTreeMap::new(),
        sites: Vec::new(),
        headers: 0,
        bounds: BTreeSet::new(),
        total: BTreeSet::new(),
        unproved: BTreeSet::new(),
    };
    for constant in source.plan().constants() {
        let value = match constant.constant().data() {
            mech_core::ValueData::U64(n) => Word::U64(*n, *n),
            _ => Word::Unknown,
        };
        walk.words.insert(constant.value().get(), value);
    }
    walk.words.insert(source.tail.carrier().get(), state);
    let mut at = source.tail.header();
    // Bounded analysis of source paths, independent of matrix dimensions/trips.
    for _ in 0..768 {
        if at == source.tail.exit() {
            return (!recurring).then_some(walk);
        }
        if at == source.tail.header() {
            if recurring && !walk.sites.is_empty() {
                return Some(walk);
            }
            walk.headers += 1;
            if walk.headers > 3 {
                return None;
            }
        }
        let block = source.plan().blocks().get(at as usize)?;
        if block.iteration() != Some(source.iteration) {
            return None;
        }
        walk.sites.push(at);
        walk.action(at as usize)?;
        at = match block.terminator() {
            Term::TailHeader { iteration, body } if iteration == source.iteration => body,
            Term::Scalar(Branch::Jump(next)) => next,
            Term::Scalar(Branch::Branch { condition, yes, no }) => {
                let Word::Bool(choose) = walk.get(condition) else {
                    return None;
                };
                if choose { yes } else { no }
            }
            _ => return None,
        };
    }
    None
}

/// Complete deterministic cycles only. The existing maximum proof remains an
/// independent envelope; no serialized or caller-provided statement is trusted.
pub(in crate::native_artifact) fn exact_state_cycle(
    facts: &NativeProgramFacts<'_>,
    frames: &NativeBufferFrames,
    aggregates: &NativeScalarAggregates,
    tail: &NativeTailLoop,
    trips: &StateTrips,
) -> Option<CountedState> {
    let source = Source {
        facts,
        frames,
        tail,
        iteration: trips.iteration,
    };
    let seeds = source.constructors(tail.seed())?;
    let [seed] = &seeds[..] else { return None };
    if seed.tag != trips.tag {
        return None;
    }
    let start = source.constant(source.field(seed.payload, trips.field)?)?;
    let Action::Scalar(Scalar::Primitive { op, operands, .. }) =
        facts.plan().blocks()[trips.guard].action()
    else {
        return None;
    };
    let [_, bound] = &operands[..] else {
        return None;
    };
    let bound = source.constant(*bound)?;
    let forward = matches!(op, NativeScalarOp::U64Lt | NativeScalarOp::U64Le);
    let words = words::Words {
        plan: facts.plan(),
        facts,
        frames,
        aggregates,
        tail,
        iteration: trips.iteration,
    };
    let next = source.constructors(tail.next())?;
    let mut strides = BTreeSet::new();
    for state in next.iter().filter(|s| s.tag == trips.tag) {
        let (update, args) = source.primitive(source.field(state.payload, trips.field)?)?;
        let [current, stride] = &args[..] else {
            return None;
        };
        if words.framed_carrier(current.get(), trips.tag) != Some(trips.field)
            || if forward {
                !matches!(
                    update,
                    NativeScalarOp::U64Add | NativeScalarOp::U64WrappingAdd
                )
            } else {
                !matches!(
                    update,
                    NativeScalarOp::U64Sub | NativeScalarOp::U64WrappingSub
                )
            }
        {
            return None;
        }
        strides.insert(source.constant(*stride)?);
    }
    let [stride] = strides.into_iter().collect::<Vec<_>>()[..] else {
        return None;
    };
    if stride == 0 {
        return None;
    }
    let distance = match op {
        NativeScalarOp::U64Lt => bound.checked_sub(start)?,
        NativeScalarOp::U64Le => bound.checked_sub(start)?.checked_add(1)?,
        NativeScalarOp::U64Gt => start.checked_sub(bound)?,
        NativeScalarOp::U64Ge => start.checked_sub(bound)?.checked_add(1)?,
        _ => return None,
    };
    let count = (distance / stride).checked_add(u64::from(distance % stride != 0))?;
    if count == 0 {
        return None;
    }
    let advance = (count - 1).checked_mul(stride)?;
    let last = if forward {
        start.checked_add(advance)?
    } else {
        start.checked_sub(advance)?
    };
    let final_counter = if forward {
        last.checked_add(stride)?
    } else {
        last.checked_sub(stride)?
    };
    let fields = match facts.plan().values()[seed.payload.get() as usize]
        .definition()
        .body()
    {
        mech_core::SchemaBody::Tuple(fields) => fields.len(),
        _ => return None,
    };
    let state = |lo, hi| -> Option<Word> {
        let mut fields = vec![Word::Unknown; fields];
        *fields.get_mut(trips.field)? = Word::U64(lo, hi);
        let payload = Word::Tuple(fields);
        Some(match trips.tag {
            Some(tag) => Word::Enum(tag, Box::new(payload)),
            None => payload,
        })
    };
    let (low, high) = (start.min(last), start.max(last));
    let body = walk(&source, state(low, high)?, true)?;
    let (next_low, next_high) = if forward {
        (low.checked_add(stride)?, high.checked_add(stride)?)
    } else {
        (low.checked_sub(stride)?, high.checked_sub(stride)?)
    };
    if body
        .get(tail.carrier())
        .field(trips.tag, trips.field)?
        .range()?
        != (next_low, next_high)
        || !body.sites.contains(&tail.latch())
    {
        return None;
    }
    let finish = walk(&source, state(final_counter, final_counter)?, false)?;
    // Branch on the source induction predicate itself. Both traces must have
    // the identical current-state prefix through that exact guard; replacing
    // this prefix with a second synthetic counter would add physical work.
    let guard_prefix = body.sites.iter().position(|&s| s as usize == trips.guard)? + 1;
    if finish.sites.get(..guard_prefix)? != &body.sites[..guard_prefix] {
        return None;
    }
    let Term::Scalar(Branch::Branch { condition, .. }) =
        facts.plan().blocks()[trips.guard].terminator()
    else {
        return None;
    };

    let traversals = count.checked_add(finish.headers)?;
    if body.headers != 1 || traversals > trips.maximum {
        return None;
    }
    let mut bounds = body.bounds;
    bounds.extend(finish.bounds);
    let mut total_words = body.total;
    total_words.extend(finish.total);
    for site in body.unproved.iter().chain(&finish.unproved) {
        total_words.remove(site);
    }
    Some(CountedState {
        iteration: trips.iteration,
        header: tail.header(),
        exit: tail.exit(),
        body: body.sites,
        finish: finish.sites,
        count,
        guard_prefix,
        predicate: condition.get(),
        traversals,
        bounds,
        total_words,
    })
}
