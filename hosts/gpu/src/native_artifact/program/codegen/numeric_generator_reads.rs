//! Current-visit read packs for the admitted enclosing-generator path.
//! Immutable captured banks may be read before independent private work; a
//! bounds refusal still discards the entire private generator and replays the
//! original source. Parent scratch is never marked globally readonly.
use super::*;
use crate::native_artifact::program::prepare::{readonly_numeric::Proof, tail};
use cranelift_frontend::Variable;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeIterationValueScope as Scope,
    NativeMatchTerminator as Branch, NativeMatchValue, NativeProgramArtifactPlan as Plan,
    NativeScalarKind as Kind, NativeTailLoop,
};

#[derive(Clone, Debug)]
struct Read {
    site: usize,
    source: NativeMatchValue,
    indices: Vec<NativeMatchValue>,
}
#[derive(Debug)]
struct Load {
    first: Read,
    uses: Vec<Read>,
}
#[derive(Debug)]
struct Group {
    loads: Vec<Load>,
}
#[derive(Default, Debug)]
pub(in crate::native_artifact) struct Packs {
    groups: BTreeMap<u32, Group>,
}
pub(in crate::native_artifact) struct Emission {
    uses: BTreeMap<usize, Variable>,
    groups: BTreeMap<u32, Vec<(Read, Variable)>>,
}
impl Packs {
    #[cfg(test)]
    pub(in crate::native_artifact) fn descriptions(&self) -> Vec<(u32, Vec<Vec<usize>>)> {
        self.groups
            .iter()
            .map(|(&first, g)| {
                (
                    first,
                    g.loads
                        .iter()
                        .map(|l| l.uses.iter().map(|r| r.site).collect())
                        .collect(),
                )
            })
            .collect()
    }
    pub(super) fn declare(self, b: &mut FunctionBuilder<'_>) -> Emission {
        let mut out = Emission {
            uses: BTreeMap::new(),
            groups: BTreeMap::new(),
        };
        for (first, group) in self.groups {
            let mut loads = Vec::new();
            for load in group.loads {
                let var = b.declare_var(types::I64);
                for read in load.uses {
                    out.uses.insert(read.site, var);
                }
                loads.push((load.first, var));
            }
            out.groups.insert(first, loads);
        }
        out
    }
}
impl Emission {
    pub(super) fn value(&self, b: &mut FunctionBuilder<'_>, site: usize) -> Option<Value> {
        self.uses.get(&site).map(|&var| b.use_var(var))
    }
    pub(super) fn emit_at(
        &self,
        b: &mut FunctionBuilder<'_>,
        site: u32,
        words: &Words,
        layout: &TypedLayout,
        plan: &Plan,
        bad: Block,
    ) -> Result<(), NativeCompileError> {
        if let Some(loads) = self.groups.get(&site) {
            for (read, var) in loads {
                let data = view(b, words, layout, read.source.get());
                let address = match &read.indices[..] {
                    [index] => arrays::linear(
                        b,
                        words,
                        &data,
                        index.get(),
                        plan.values()[read.source.get() as usize]
                            .definition()
                            .body(),
                        bad,
                    )?,
                    [row, column] => arrays::cell(b, words, &data, row.get(), column.get(), bad)?,
                    _ => return Err(backend("captured generator read lost source coordinates")),
                };
                let value = b.ins().load(types::I64, MemFlags::new(), address, 0);
                b.def_var(*var, value);
            }
        }
        Ok(())
    }
}
fn read(
    plan: &Plan,
    proof: &Proof,
    banks: &Banks,
    child: usize,
    site: usize,
    op: &Operation,
) -> Option<Read> {
    let (array, indices, result) = match op {
        Operation::Read {
            array,
            index,
            output,
        } => (*array, vec![*index], *output),
        Operation::CellRead {
            array,
            row,
            column,
            output,
        } => (*array, vec![*row, *column], *output),
        _ => return None,
    };
    let array = proof.arrays.get(array)?;
    let ArrayStorage::Capture { value } = array.storage else {
        return None;
    };
    if !array.immutable_capture() || array.width != 8 {
        return None;
    }
    // Captures refer either to an already-produced parent bank or a genuine
    // pinned input. All writable child roots were cloned to fresh disjoint
    // banks. Unknown/frame/child-result bank provenance grants no permission.
    if let Some(&bank) = banks.values.get(&value) {
        if banks
            .children
            .iter()
            .any(|&(owner, _, write)| owner == child && write == bank)
        {
            return None;
        }
    } else if !banks.inputs.iter().any(|input| input.value == value) {
        return None;
    }
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks().get(site)?.action()
    else {
        return None;
    };
    if operands.len() != indices.len() + 1
        || operands[0].get() != value
        || output.get() != result
        || plan.values()[output.get() as usize].scalar_kind() != Some(Kind::F64)
        || match indices.len() {
            1 => template.primitive() != Primitive::MatrixScalarAccess,
            2 => template.primitive() != Primitive::MatrixCellAccess,
            _ => true,
        }
        || operands[1..].iter().zip(&indices).any(|(v, id)| {
            v.get() != *id || plan.values()[v.get() as usize].scalar_kind() != Some(Kind::U64)
        })
    {
        return None;
    }
    let schema = plan.values()[value as usize].definition().body();
    crate::native_artifact::program::prepare::numeric_generators::matrix(schema)?;
    if template.inputs().first()?.body() != schema {
        return None;
    }
    Some(Read {
        site,
        source: operands[0],
        indices: operands[1..].to_vec(),
    })
}
fn private_write(proof: &Proof, banks: &Banks, child: usize, op: &Operation) -> bool {
    let array = match op {
        Operation::Write { array, .. } | Operation::CellWrite { array, .. } => *array,
        _ => return false,
    };
    proof.arrays.get(array).is_some_and(|a| {
        a.writable
            && !a.appends
            && matches!(
                a.storage,
                ArrayStorage::Carrier { .. } | ArrayStorage::TaggedCarrier { .. }
            )
    }) && banks
        .children
        .iter()
        .any(|&(owner, at, _)| owner == child && at == array)
}
fn available(
    plan: &Plan,
    proof: &Proof,
    tail: &NativeTailLoop,
    value: NativeMatchValue,
    first: usize,
) -> bool {
    if plan.constants().iter().any(|c| c.value() == value)
        || proof
            .scalar_captures
            .iter()
            .any(|s| s.value == value.get() && s.kind == Kind::U64)
    {
        return true;
    }
    let facts = plan.facts();
    let Ok([definition]) = facts.definition_sites(value.get()) else {
        return false;
    };
    let Some(site) = definition.site() else {
        return false;
    };
    let Some(iteration) = plan.blocks()[tail.header() as usize].iteration() else {
        return false;
    };
    if site as usize == first
        || definition.iteration() != Some(iteration)
        || plan.value_scopes()[value.get() as usize]
            != (Scope::Immutable {
                iteration: Some(iteration),
            })
    {
        return false;
    }
    let sites = proof.sites.iter().copied().collect::<BTreeSet<_>>();
    if !sites.contains(&(site as usize)) {
        return false;
    }
    let mut pending = vec![tail.header() as usize];
    let mut seen = BTreeSet::new();
    while let Some(at) = pending.pop() {
        if at == site as usize || !seen.insert(at) {
            continue;
        }
        if at == first {
            return false;
        }
        if at == tail.latch() as usize || at == tail.exit() as usize || !sites.contains(&at) {
            continue;
        }
        if seen.len() > 1024 {
            return false;
        }
        pending.extend(
            mech_engine::native_artifact::NativeProgramFacts::control_successors(
                plan.blocks()[at].terminator(),
            )
            .into_iter()
            .flatten()
            .map(|s| s as usize),
        );
    }
    seen.contains(&(tail.header() as usize))
}

pub(in crate::native_artifact) fn derive(
    plan: &Plan,
    region: &Region,
    banks: &Banks,
    tails: &tail::Layout,
) -> Packs {
    let facts = plan.facts();
    let mut out = Packs::default();
    for child in &region.children {
        let selected = &tails.regions[child.region];
        let Some(proof) = selected.numeric.as_ref() else {
            continue;
        };
        let tail = &selected.tail;
        let reads = proof
            .actions
            .iter()
            .filter_map(|(site, op)| {
                read(plan, proof, banks, child.region, *site, op).map(|r| (*site, r))
            })
            .collect::<BTreeMap<_, _>>();
        let sites = proof.sites.iter().copied().collect::<BTreeSet<_>>();
        let boundaries = super::super::numeric_read_packs::source_boundaries(&facts, proof);
        let mut groups = BTreeMap::<usize, Vec<Read>>::new();
        for (&site, read) in &reads {
            let mut at = site;
            let mut seen = BTreeSet::from([site]);
            let mut bounded = false;
            for _ in 0..128 {
                let Ok([previous]) = facts.predecessors(at as u32) else {
                    bounded = true;
                    break;
                };
                let previous = *previous as usize;
                if !sites.contains(&previous) || boundaries.contains(&previous) {
                    bounded = true;
                    break;
                }
                if !seen.insert(previous) {
                    bounded = false;
                    break;
                }
                let block = &plan.blocks()[previous];
                if block.iteration() != Some(child.trips.iteration)
                    || !matches!(block.terminator(),Term::Scalar(Branch::Jump(next))if next as usize==at)
                {
                    bounded = true;
                    break;
                }
                let op = proof.action(previous);
                let pure = match block.action() {
                    Action::Scalar(Scalar::None) => true,
                    Action::Scalar(
                        Scalar::Copy { output, .. } | Scalar::Primitive { output, .. },
                    ) => !read.indices.contains(output),
                    _ => {
                        reads.contains_key(&previous)
                            || op.is_some_and(|op| private_write(proof, banks, child.region, op))
                    }
                };
                if !pure {
                    bounded = true;
                    break;
                }
                at = previous;
            }
            if bounded
                && read
                    .indices
                    .iter()
                    .all(|&v| available(plan, proof, tail, v, at))
            {
                groups.entry(at).or_default().push(read.clone());
            }
        }
        for (first, rs) in groups {
            let mut loads = Vec::<Load>::new();
            let mut useful = false;
            for read in rs {
                if let Some(load) = loads
                    .iter_mut()
                    .find(|l| l.first.source == read.source && l.first.indices == read.indices)
                {
                    load.uses.push(read);
                    useful = true;
                    continue;
                }
                let mut at = first;
                while at != read.site {
                    let block = &plan.blocks()[at];
                    useful |= matches!(block.action(), Action::Scalar(Scalar::Primitive { .. }))
                        || proof
                            .action(at)
                            .is_some_and(|op| private_write(proof, banks, child.region, op));
                    let Term::Scalar(Branch::Jump(next)) = block.terminator() else {
                        break;
                    };
                    at = next as usize;
                }
                loads.push(Load {
                    first: read.clone(),
                    uses: vec![read],
                });
            }
            if useful && loads.len() <= 8 {
                out.groups.insert(first as u32, Group { loads });
            }
        }
    }
    out
}
