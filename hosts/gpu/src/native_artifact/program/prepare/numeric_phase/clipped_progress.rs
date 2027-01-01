use super::{
    atoms::{Atom, Resolver},
    flow::Flow,
    *,
};
use NativeScalarOp as Op;
use mech_engine::native_artifact::NativeCollectionPrimitive as Library;

#[derive(Debug)]
pub(in crate::native_artifact) struct ClippedProgress {
    pub iteration: u32,
    pub header: usize,
    pub latch: usize,
    pub exit: usize,
    pub cursor_field: usize,
    pub guard: usize,
    pub chunk: u64,
    pub input_port: usize,
    pub spans: BTreeSet<u32>,
}
type Refusal = (usize, &'static str);

struct Traversal<'a, 'p> {
    words: Resolver<'a, 'p>,
    flow: Flow<'a, 'p>,
}
impl Traversal<'_, '_> {
    fn def(&self, a: Atom) -> Option<(usize, &Action)> {
        let Atom::Scalar(v) = a else { return None };
        let [d] = self.words.facts.definition_sites(v).ok()? else {
            return None;
        };
        let s = d.site()? as usize;
        Some((s, self.words.plan.blocks()[s].action()))
    }
    // Keep phi coordinates intact unless all currently feasible definitions agree.
    fn word(&self, a: Atom, predicate: Option<(u32, bool)>) -> Option<Atom> {
        self.resolve(a, predicate, &mut BTreeSet::new())
    }
    fn resolve(
        &self,
        a: Atom,
        predicate: Option<(u32, bool)>,
        active: &mut BTreeSet<Atom>,
    ) -> Option<Atom> {
        if !active.insert(a) {
            return None;
        }
        let result = (|| {
            let (v, field) = match a {
                Atom::Constant(_) => return Some(a),
                Atom::Scalar(v) => (v, None),
                Atom::Field(v, f) => (v, Some(f)),
            };
            if v == self.flow.tail().carrier().get() && field.is_some() {
                return Some(a);
            }
            if let Some(Atom::Constant(n)) = self.words.atom(a) {
                return Some(Atom::Constant(n));
            }
            let defs = self.words.facts.definition_sites(v).ok()?;
            let mut answer = None;
            for d in defs {
                let Some(site) = d.site().map(|i| i as usize) else {
                    return Some(a);
                };
                let b = &self.words.plan.blocks()[site];
                if predicate.is_some()
                    && b.iteration() == Some(self.flow.loop_.iteration)
                    && !self.flow.reaches_with(site, None, None, predicate)
                {
                    continue;
                }
                let next = if let Some(next) = self.words.at(site, v, field) {
                    self.resolve(next, predicate, active)?
                } else if field.is_none()
                    && let Action::Scalar(Scalar::Primitive {
                        op: op @ (Op::U64Add | Op::U64Sub),
                        operands,
                        ..
                    }) = b.action()
                {
                    let [left, right] = operands.as_ref() else {
                        return None;
                    };
                    let left = self.resolve(Atom::Scalar(left.get()), predicate, active)?;
                    let right = self.resolve(Atom::Scalar(right.get()), predicate, active)?;
                    if right == Atom::Constant(0) {
                        left
                    } else if *op == Op::U64Add && left == Atom::Constant(0) {
                        right
                    } else {
                        a
                    }
                } else {
                    a
                };
                if answer.is_some_and(|old| old != next) {
                    return Some(a);
                }
                answer = Some(next);
            }
            answer.or(Some(a))
        })();
        active.remove(&a);
        result
    }
    fn operands(&self, a: Atom, op: Op) -> Option<(Atom, Atom)> {
        let (
            _,
            Action::Scalar(Scalar::Primitive {
                op: found,
                operands,
                ..
            }),
        ) = self.def(a)?
        else {
            return None;
        };
        if *found != op {
            return None;
        }
        let [l, r] = operands.as_ref() else {
            return None;
        };
        Some((
            self.word(Atom::Scalar(l.get()), None)?,
            self.word(Atom::Scalar(r.get()), None)?,
        ))
    }
    fn field(&self, a: Atom) -> Option<usize> {
        match a {
            Atom::Field(v, f) if v == self.flow.tail().carrier().get() => Some(f),
            _ => None,
        }
    }
    fn seed(&self, f: usize) -> Option<Atom> {
        self.word(Atom::Field(self.flow.tail().seed().get(), f), None)
    }
    fn next(&self, f: usize) -> Option<Atom> {
        self.word(Atom::Field(self.flow.tail().next().get(), f), None)
    }
    fn invariant(&self, a: Atom) -> Option<Atom> {
        if let Some(f) = self.field(a) {
            let seed = self.seed(f)?;
            let next = self.next(f)?;
            (next == a || next == seed).then_some(seed)
        } else {
            Some(a)
        }
    }
    fn public_end(&self, a: Atom, input: Atom) -> bool {
        let Some(seed) = self.invariant(a) else {
            return false;
        };
        let Some((
            _,
            Action::LibraryCall {
                template, operands, ..
            },
        )) = self.def(seed)
        else {
            return false;
        };
        template.primitive() == Library::SequenceLength
            && operands.len() == 1
            && self.word(Atom::Scalar(operands[0].get()), None) == Some(input)
    }
    fn minimum(&self, length: Atom, cursor: Atom, input: Atom) -> Option<(Atom, u64)> {
        for &site in &self.flow.loop_.sites {
            let Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) = self.words.plan.blocks()[site].action()
            else {
                continue;
            };
            let [a, b] = operands.as_ref() else { continue };
            if !matches!(op, Op::U64Lt | Op::U64Le | Op::U64Gt | Op::U64Ge) {
                continue;
            }
            let (Some(a), Some(b)) = (
                self.word(Atom::Scalar(a.get()), None),
                self.word(Atom::Scalar(b.get()), None),
            ) else {
                continue;
            };
            let (rem, k, t) = match (op, a, b) {
                (Op::U64Lt | Op::U64Le, rem, Atom::Constant(k))
                | (Op::U64Gt | Op::U64Ge, Atom::Constant(k), rem) => (rem, k, true),
                (Op::U64Gt | Op::U64Ge, rem, Atom::Constant(k))
                | (Op::U64Lt | Op::U64Le, Atom::Constant(k), rem) => (rem, k, false),
                _ => continue,
            };
            let Some((end, at)) = self.operands(rem, Op::U64Sub) else {
                continue;
            };
            if at != cursor || !self.public_end(end, input) {
                continue;
            }
            if self.word(length, Some((output.get(), t))) == Some(rem)
                && self.word(length, Some((output.get(), !t))) == Some(Atom::Constant(k))
            {
                return Some((end, k));
            }
        }
        None
    }
    fn guard(&self, next: Atom, end: Atom) -> Option<usize> {
        let l = self.flow.loop_;
        for &s in &l.sites {
            let Action::Scalar(Scalar::Primitive {
                op: Op::U64Eq,
                output,
                ..
            }) = self.words.plan.blocks()[s].action()
            else {
                continue;
            };
            let Some((a, b)) = self.operands(Atom::Scalar(output.get()), Op::U64Eq) else {
                continue;
            };
            if (a, b) != (next, end) && (b, a) != (next, end) {
                continue;
            }
            let reaches = |dst, truth| {
                self.flow
                    .reaches_with(dst, None, None, Some((output.get(), truth)))
            };
            if !self.flow.reaches(l.latch, Some((s, usize::MAX)), None)
                && !self.flow.reaches(l.finish, Some((s, usize::MAX)), None)
                && reaches(l.finish, true)
                && !reaches(l.latch, true)
                && reaches(l.latch, false)
                && !reaches(l.finish, false)
            {
                return Some(s);
            }
        }
        None
    }
}

impl ClippedProgress {
    pub(in crate::native_artifact) fn derive(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::super::numeric_maps::Layout,
        frames: &NativeBufferFrames,
        aggregates: &NativeScalarAggregates,
        iteration: u32,
    ) -> Result<Self, Refusal> {
        let proof = Self::derive_roles(facts, numeric_maps, frames, aggregates, iteration)?;
        if facts.plan().inputs().len() != 1 || proof.input_port != 0 {
            return Err((
                proof.header,
                "bounded iteration requires a single public input",
            ));
        }
        Ok(proof)
    }

    pub(in crate::native_artifact) fn derive_roles(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::super::numeric_maps::Layout,
        frames: &NativeBufferFrames,
        aggregates: &NativeScalarAggregates,
        iteration: u32,
    ) -> Result<Self, Refusal> {
        let plan = facts.plan();
        let NativeControlLoop::Tail(tail) = &plan.iterations()[iteration as usize] else {
            return Err((
                plan.entry() as usize,
                "bounded iteration requires canonical Tail",
            ));
        };
        let header = tail.header() as usize;
        let forest = Forest::derive(facts, numeric_maps, tail).map_err(|why| (header, why))?;
        let [l] = forest.loops.as_slice() else {
            return Err((header, "bounded iteration excludes nested Tail loops"));
        };
        for &site in &forest.sites {
            for &from in facts.predecessors(site as u32).map_err(|e| (site, e))? {
                let from = from as usize;
                if !forest.sites.contains(&from)
                    && facts.is_reachable(from as u32).map_err(|e| (site, e))?
                    && (from, site) != (l.initialize, l.header)
                {
                    return Err((site, "unexpected entry into the bounded traversal"));
                }
            }
            if site != l.finish
                && NativeProgramFacts::control_successors(plan.blocks()[site].terminator())
                    .into_iter()
                    .flatten()
                    .any(|to| to as usize == l.exit)
            {
                return Err((site, "normal traversal bypasses the certified finish"));
            }
        }
        let t = Traversal {
            words: Resolver {
                plan,
                facts,
                frames,
                aggregates,
                forest: &forest,
            },
            flow: Flow {
                plan,
                facts,
                frames,
                aggregates,
                forest: &forest,
                loop_: l,
            },
        };
        let mut witness = None;
        let mut spans = BTreeSet::new();
        for &site in &l.sites {
            let Action::LibraryCall {
                template, operands, ..
            } = plan.blocks()[site].action()
            else {
                continue;
            };
            if template.primitive() != Library::SequenceAppendSublist {
                continue;
            }
            let [_, source, at, length] = operands.as_ref() else {
                return Err((site, "invalid bounded payload operands"));
            };
            let word = |v: &mech_engine::native_artifact::NativeMatchValue| {
                t.word(Atom::Scalar(v.get()), None)
            };
            let input = word(source)
                .and_then(|a| t.invariant(a))
                .ok_or((site, "payload source must be the invariant public input"))?;
            let input_port = plan.inputs().iter().position(|p| {
                input == Atom::Scalar(p.value().get())
                    && matches!(p.ty().definition().body(), mech_core::SchemaBody::Matrix { element, dimensions }
                        if **element == mech_core::SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W8) && dimensions.len() == 2)
            }).ok_or((site, "payload source must be the invariant public input"))?;
            let cursor = word(at).ok_or((site, "missing bounded cursor"))?;
            let f = t
                .field(cursor)
                .ok_or((site, "bounded cursor must be a carrier field"))?;
            if t.seed(f) != Some(Atom::Constant(0)) {
                return Err((site, "bounded cursor must start at zero"));
            }
            let len = word(length).ok_or((site, "missing bounded payload length"))?;
            let (end, k) = t.minimum(len, cursor, input).ok_or((
                site,
                "bounded chunk requires invariant public end and clipped minimum",
            ))?;
            if k == 0 {
                return Err((site, "bounded chunk constant must be positive"));
            }
            let next = t
                .next(f)
                .ok_or((l.latch, "bounded latch lacks a unique cursor update"))?;
            if !t
                .operands(next, Op::U64Add)
                .is_some_and(|p| p == (cursor, len) || p == (len, cursor))
            {
                return Err((
                    l.latch,
                    "bounded latch must carry cursor plus certified chunk",
                ));
            }
            let update = t
                .def(next)
                .ok_or((l.latch, "missing checked cursor update"))?
                .0;
            if t.flow.reaches(l.latch, Some((update, usize::MAX)), None)
                || t.flow.reaches(l.finish, Some((update, usize::MAX)), None)
            {
                return Err((
                    update,
                    "bounded update does not dominate traversal completion",
                ));
            }
            let guard = t.guard(next, end).ok_or((
                l.latch,
                "bounded equality must separate normal exit from backedge",
            ))?;
            if witness
                .replace((f, k, guard, input_port))
                .is_some_and(|prev| prev != (f, k, guard, input_port))
            {
                return Err((site, "inconsistent clipped traversal certificates"));
            }
            spans.insert(site as u32);
        }
        let (cursor_field, chunk, guard, input_port) = witness.ok_or((
            header,
            "bounded iteration requires a certified payload span",
        ))?;
        Ok(Self {
            iteration,
            header,
            latch: l.latch,
            exit: l.exit,
            cursor_field,
            guard,
            chunk,
            input_port,
            spans,
        })
    }
}
