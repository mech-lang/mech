//! Share an ordered subtree across planes. For example, f(z - 1), f(z)
//! and f(z + 1) can use one evaluation per position after two seed planes.
//! Each key includes the input array, signed in-plane offsets, operation
//! and ordered child keys. No commutation or reassociation is permitted.
use super::*;
use std::collections::BTreeSet;

#[derive(PartialEq)]
enum Term {
    Read(usize, i32, i32),
    Binary(Op, usize, usize),
}

#[derive(Default, PartialEq)]
struct Group {
    // IDs of equivalent occurrences at each of the three plane offsets.
    values: [Vec<u32>; 3],
}

pub(super) struct Reuse {
    pub save: BTreeMap<u32, usize>,
    pub fetch: BTreeMap<u32, (usize, usize)>,
    pub steady: Vec<u32>,
    pub saved_ops: usize,
}

struct Step {
    output: u32,
    inputs: Vec<u32>,
}

impl Periodic {
    pub(super) fn reuse(&self, runs: &RangeRuns<'_>) -> Option<Reuse> {
        if self.shape.dimensions != 3 {
            return None;
        }
        let mut terms = Vec::new();
        let mut groups = Vec::<Group>::new();
        let mut labels = BTreeMap::new();
        let mut definitions = BTreeSet::new();
        let mut steps = BTreeMap::new();
        let mut ops = 0;
        for &site in &self.floats {
            let (step, term) = match runs.plan.blocks()[site as usize].action() {
                Action::LibraryCall { output, .. } => {
                    let term = match self.taps[&site] {
                        Tap::Offset([x, y, z]) => {
                            let matrix = runs.region.reads.iter().find(|r| r.site == site)?.matrix;
                            Some((Term::Read(matrix, x, y), z))
                        }
                        Tap::Fixed(_) => None,
                    };
                    (
                        Step {
                            output: output.get(),
                            inputs: vec![],
                        },
                        term,
                    )
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let [x, y] = [operands[0].get(), operands[1].get()];
                    ops += 1;
                    let term = match (labels.get(&x), labels.get(&y)) {
                        (Some(&(a, z)), Some(&(b, w))) if z == w => {
                            Some((Term::Binary(*op, a, b), z))
                        }
                        _ => None,
                    };
                    (
                        Step {
                            output: output.get(),
                            inputs: vec![x, y],
                        },
                        term,
                    )
                }
                Action::Scalar(Scalar::Copy { source, output }) => {
                    if let Some(&tag) = labels.get(&source.get()) {
                        labels.insert(output.get(), tag);
                    }
                    (
                        Step {
                            output: output.get(),
                            inputs: vec![source.get()],
                        },
                        None,
                    )
                }
                _ => return None,
            };
            if !definitions.insert(step.output) {
                return None;
            }
            if let Some((key, z)) = term {
                let index = terms.iter().position(|v| *v == key).unwrap_or_else(|| {
                    terms.push(key);
                    groups.push(Group::default());
                    terms.len() - 1
                });
                groups[index].values[(z + 1) as usize].push(step.output);
                labels.insert(step.output, (index, z));
            }
            steps.insert(site, step);
        }

        // Work back from the output, cutting the graph at available values.
        // Count eliminated instructions in the actual DAG, so nested or
        // shared operands are not credited twice. Limit workspace traffic
        // to two independent sets of saved values.
        let select = |groups: &[&Group]| {
            let mut save = BTreeMap::new();
            let mut fetch = BTreeMap::new();
            for (slot, g) in groups.iter().enumerate() {
                save.insert(g.values[2][0], slot);
                for plane in 0..2 {
                    for &id in &g.values[plane] {
                        fetch.insert(id, (slot, plane));
                    }
                }
            }
            let mut live = BTreeSet::from([runs.region.result]);
            live.extend(save.keys().copied());
            let mut steady = Vec::new();
            let mut saved_ops = ops;
            for &site in self.floats.iter().rev() {
                let step = &steps[&site];
                if live.contains(&step.output) && !fetch.contains_key(&step.output) {
                    live.extend(step.inputs.iter().copied());
                    saved_ops -= usize::from(step.inputs.len() == 2);
                    steady.push(site);
                }
            }
            fetch.retain(|id, _| live.contains(id));
            steady.reverse();
            Reuse {
                save,
                fetch,
                steady,
                saved_ops,
            }
        };
        let candidates = terms
            .iter()
            .zip(&groups)
            .filter_map(|(term, g)| {
                (matches!(term, Term::Binary(..))
                    && !g.values[2].is_empty()
                    && !g.values[0].is_empty())
                .then_some(g)
            })
            .collect::<Vec<_>>();
        let mut chosen: Vec<&Group> = Vec::new();
        let mut result = None;
        let mut saved = 0;
        for _ in 0..2 {
            let best = candidates
                .iter()
                .copied()
                .filter(|g| !chosen.contains(g))
                .filter_map(|g| {
                    let mut trial = chosen.clone();
                    trial.push(g);
                    let plan = select(&trial);
                    // A new stream costs a store and one or two loads per pair.
                    (plan.saved_ops >= saved + 3).then_some((g, plan))
                })
                .max_by_key(|(_, plan)| plan.saved_ops);
            let Some((group, plan)) = best else { break };
            chosen.push(group);
            saved = plan.saved_ops;
            result = Some(plan);
        }
        result
    }
}
