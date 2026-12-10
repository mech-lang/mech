//! Select tag tests on an incoming tail transition before SSA joins carriers.
//! The emitter performs the original latch and every reached owner retirement.
use super::{
    flow::Flow,
    layout::{Layout, LayoutKind},
    recipes::Recipe,
};
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeControlLoop as Loop, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue as Value, NativeProgramArtifactPlan as Plan,
    NativeScalarAggregateAction as Aggregate,
};

const MAX_LATCH_EDGES: usize = 16;
const MAX_PREFIX_SITES: usize = 48;

pub(super) struct Resume {
    pub latch: usize,
    pub steps: Vec<Step>,
    pub target: usize,
}

pub(super) struct Step {
    pub site: usize,
    pub next: usize,
    pub answer: Option<(Value, bool)>,
}

fn incoming_tag(
    flow: &Flow,
    recipes: &[Recipe],
    parents: &[Vec<usize>],
    site: usize,
    next: Value,
) -> Option<u64> {
    let (pack, destination) = match &recipes[site] {
        Recipe::Aggregate(Aggregate::Copy { source, output }) if *output == next => {
            let &[pack] = parents[site].as_slice() else {
                return None;
            };
            (pack, *source)
        }
        _ => (site, next),
    };
    if flow.skip_action[site] || flow.skip_action[pack] {
        return None;
    }
    let Recipe::Aggregate(Aggregate::Pack { output, words }) = &recipes[pack] else {
        return None;
    };
    let Some(Word::Constant(tag)) = words.first() else {
        return None;
    };
    (*output == destination).then_some(*tag)
}

fn route(
    plan: &Plan,
    flow: &Flow,
    recipes: &[Recipe],
    latch: usize,
    header: usize,
    carrier: Value,
    tag: u64,
) -> Option<Resume> {
    let blocks = plan.blocks();
    let mut steps = vec![Step {
        site: latch,
        next: header,
        answer: None,
    }];
    let mut current = header;
    let mut decisions = 0;
    while steps.len() < MAX_PREFIX_SITES {
        if flow.complete[current]
            || flow.skip_action[current]
            || steps.iter().any(|step| step.site == current)
        {
            return None;
        }
        let action = blocks[current].action();
        let terminator = blocks[current].terminator();
        let (next, answer) = match (&recipes[current], action, terminator) {
            (
                Recipe::None,
                Action::Scalar(Scalar::None),
                Term::TailHeader { body, .. } | Term::Scalar(Branch::Jump(body)),
            ) => (body, None),
            (
                Recipe::Aggregate(Aggregate::Observe {
                    source,
                    offset: 0,
                    ordinal: Some(ordinal),
                    guards,
                    output,
                }),
                _,
                Term::Scalar(Branch::Branch { condition, yes, no }),
            ) if *source == carrier && *output == condition && guards.is_empty() => {
                let answer = tag == u64::from(*ordinal);
                decisions += 1;
                (if answer { yes } else { no }, Some((*output, answer)))
            }
            _ => break,
        };
        let next = next as usize;
        steps.push(Step {
            site: current,
            next,
            answer,
        });
        current = next;
    }
    // Duplicating a latch for one cheap branch rarely shortens the hot loop.
    (decisions >= 2 && !steps.iter().any(|step| step.site == current)).then_some(Resume {
        latch,
        steps,
        target: current,
    })
}

pub(super) fn derive(
    plan: &Plan,
    flow: &Flow,
    layout: &Layout,
    recipes: &[Recipe],
) -> Vec<Option<Resume>> {
    let mut resumes = (0..recipes.len()).map(|_| None).collect::<Vec<_>>();
    if !plan
        .iterations()
        .iter()
        .any(|iteration| matches!(iteration, Loop::Tail(_)))
    {
        return resumes;
    }
    let mut parents = vec![Vec::new(); recipes.len()];
    for (site, next) in flow.successors.iter().enumerate() {
        if flow.reachable[site] {
            for &successor in next {
                parents[successor].push(site);
            }
        }
    }
    for iteration in plan.iterations() {
        let Loop::Tail(tail) = iteration else {
            continue;
        };
        let carrier = layout.ty(tail.carrier().get());
        let LayoutKind::Tagged(variants) = &carrier.kind else {
            continue;
        };
        // The sealed SSA pass can thread scalar carriers without duplicating a
        // source latch. Route early when owner settlements can split dispatch.
        if carrier.owners.is_empty() {
            continue;
        }
        let latch = tail.latch() as usize;
        if parents[latch].len() > MAX_LATCH_EDGES || flow.skip_action[latch] {
            continue;
        }
        let header = tail.header() as usize;
        for &site in &parents[latch] {
            if plan.blocks()[site].terminator() != Term::Scalar(Branch::Jump(tail.latch())) {
                continue;
            }
            let Some(tag) = incoming_tag(flow, recipes, &parents, site, tail.next()) else {
                continue;
            };
            if tag < variants.len() as u64 {
                resumes[site] = route(plan, flow, recipes, latch, header, tail.carrier(), tag);
            }
        }
    }
    resumes
}
