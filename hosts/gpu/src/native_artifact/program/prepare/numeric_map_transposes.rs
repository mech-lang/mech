//! Exact sole-consumer scalar row comprehension -> transpose publication.
//! The source builder and all original admission boundaries remain authoritative.
use super::*;
pub(in crate::native_artifact) const FINISH_WORK: u64 = 32768;
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::native_artifact) struct Transpose {
    pub finish: u32,
    pub continuation: Vec<u32>,
    pub transpose: u32,
    pub output: u32,
    pub elided_values: Vec<u32>,
}
impl Transpose {
    /// A standalone transpose stops at its raw result. Only a complete phase
    /// can take responsibility for the following fallible source operation.
    pub fn checked_completion(&mut self, facts: &Facts<'_>) -> Option<()> {
        let plan = facts.plan();
        let block = plan.blocks().get(self.transpose as usize)?;
        let Action::LibraryCall { template, output: raw, .. } = block.action() else {
            return None;
        };
        let schema = template.output();
        if kind(schema.body())? != NativeScalarKind::F64
            || raw.get() != self.output
            || plan.values()[raw.get() as usize].definition() != schema
            || facts.definition_sites(raw.get()).ok()?.len() != 1
        {
            return None;
        }
        let mut copies = BTreeSet::new();
        let mut intermediate = BTreeSet::new();
        let check = reductions::sole_user(plan, facts, *raw, &mut copies, &mut intermediate)?;
        let Action::LibraryCall { template, operands, output } = plan.blocks()[check as usize].action()
        else {
            return None;
        };
        if template.primitive() != Primitive::MatrixRequireFinite
            || template.inputs() != std::slice::from_ref(schema)
            || template.output() != schema
            || operands.len() != 1
            || !intermediate.contains(&operands[0].get())
            || plan.values()[output.get() as usize].definition() != schema
            || facts.definition_sites(output.get()).ok()?.len() != 1
        {
            return None;
        }
        let Terminator::Scalar(Term::Jump(next)) = block.terminator() else {
            return None;
        };
        let path = reductions::path(plan, next, check, &copies, block.iteration())?;
        let mut previous = self.transpose;
        for &site in &path {
            if facts.predecessors(site).ok()? != [previous] {
                return None;
            }
            copies.remove(&site);
            previous = site;
        }
        if !copies.is_empty() {
            return None;
        }
        self.continuation.extend(path);
        self.elided_values.extend(intermediate);
        self.output = output.get();
        Some(())
    }

    pub fn finite_site(&self) -> Option<u32> {
        self.continuation.last().copied().filter(|&site| site != self.transpose)
    }

    pub fn result(&self, plan: &Plan) -> Option<Value> {
        let site = *self.continuation.last()?;
        let Action::LibraryCall { output, .. } = plan.blocks().get(site as usize)?.action() else {
            return None;
        };
        (output.get() == self.output).then_some(*output)
    }
}

fn kind(body: &SchemaBody) -> Option<NativeScalarKind> {
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = body
    else {
        return None;
    };
    (dimensions.len() == 2)
        .then(|| NativeScalarKind::from_schema_body(element))
        .flatten()
}
fn candidate(plan: &Plan, facts: &Facts<'_>, region: &Region) -> Option<Transpose> {
    if region.rectangle.is_some() || region.reduction.is_some() {
        return None;
    }
    let collection = plan.collections().get(region.collection as usize)?;
    if collection.kind() != mech_engine::ComprehensionKind::Matrix {
        return None;
    }
    let mut copies = BTreeSet::new();
    let mut elided = BTreeSet::new();
    let transpose =
        reductions::sole_user(plan, facts, collection.output(), &mut copies, &mut elided)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks()[transpose as usize].action()
    else {
        return None;
    };
    let input = template.inputs().first()?;
    if template.primitive() != Primitive::MatrixTranspose
        || operands.len() != 1
        || !elided.contains(&operands[0].get())
        || kind(input.body())? != kind(template.output().body())?
    {
        return None;
    }
    let finish = collection.finish();
    if plan.activation_boundary() == Some(finish) {
        return None;
    }
    if !matches!(plan.blocks()[finish as usize].action(),Action::CollectionFinish{collection:id} if *id==region.collection)
    {
        return None;
    }
    let Terminator::Scalar(Term::Jump(next)) = plan.blocks()[finish as usize].terminator() else {
        return None;
    };
    copies.insert(transpose);
    let continuation = reductions::path(plan, next, transpose, &copies, collection.parent())?;
    if !copies.iter().all(|site| continuation.contains(site)) {
        return None;
    }
    Some(Transpose {
        finish,
        continuation,
        transpose,
        output: output.get(),
        elided_values: elided.into_iter().collect(),
    })
}
pub(super) fn extend(facts: &Facts<'_>, layout: &mut Layout) {
    let plan = facts.plan();
    for region in &mut layout.regions {
        region.transpose = candidate(plan, facts, region);
    }
}
