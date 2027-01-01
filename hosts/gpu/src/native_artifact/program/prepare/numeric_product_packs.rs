//! Source-closed numeric aggregate outputs. These are descriptive source facts,
//! never current owners, geometry, buffers, admission or execution authority.
use super::numeric_binary::{Kind, Layout};
use super::numeric_product_shape::OutputShape;
use super::numeric_product_epilogues::{
    Candidate as Field, InputValidation, MAX_INPUTS, Node, Source, Step,
};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeIterationAction as Action,
    NativeIterationTerminator as Terminator, NativeMatchAction as Scalar,
    NativeMatchTerminator as Term, NativeMatchValue as Value, NativeProgramArtifactPlan as Plan,
    NativeProgramFacts as Facts, NativeProgramReadRole as Read, NativeScalarKind,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact) const MAX_OUTPUTS: usize =
    mech_core::snapshot::MAX_F64_MATRIX_PACK_FIELDS;
const MAX_STEPS: usize = 256;
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Alias {
    pub site: u32,
    pub source: Value,
    pub output: Value,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Candidate {
    pub entry: u32,
    pub end: u32,
    pub resume: u32,
    pub parent: Option<u32>,
    /// Original computation order, independent of constructor field order.
    pub fields: Vec<Field>,
    pub field_inputs: Vec<Vec<usize>>,
    pub field_order: Vec<usize>,
    pub external: Vec<Value>,
    pub scalars: Vec<(usize, Value)>,
    pub sites: Vec<u32>,
    pub aliases: Vec<Alias>,
    pub output: Value,
    pub elided_values: Vec<u32>,
}
/// Store no runtime owner, managed account or pointer. Current retained bytes
/// are part of the key because source aliases retain their original work fees.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program) struct GeometryInputs {
    pub dimensions: [[usize; 2]; MAX_INPUTS],
    pub retained_bytes: [u64; MAX_INPUTS],
}

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::native_artifact::program) struct FieldGeometry {
    pub axes: [u64; 3],
    pub count: u64,
    pub modes: [u64; MAX_INPUTS],
    pub retained_bound: u64,
}

#[derive(Clone, Debug)]
pub(in crate::native_artifact::program) struct Geometry {
    pub fields: [FieldGeometry; MAX_OUTPUTS],
    pub compute: u64,
    pub comparison: u64,
    pub temporary: u64,
    pub nodes: u64,
    pub native_nodes: u64,
    pub cloned: u64,
    pub max_output: u64,
    pub max_elements: u64,
    pub credit: u64,
    pub guarded: bool,
}

/// One shape-and-size observation attached to the exact prepared pack site.
/// Independent image loading starts with an empty observation.
pub(in crate::native_artifact::program) type ObservedGeometry =
    std::sync::OnceLock<(GeometryInputs, Geometry)>;

#[cfg(feature = "canonical-native-program")]
impl Candidate {
    /// Indices in source computation order. An alias may identify the same
    /// immutable left operand in both fields; its name or dimensions alone cannot.
    pub fn shared_product_pair(&self) -> Option<[usize; 2]> {
        let [a, b] = self.fields.as_slice() else {
            return None;
        };
        let (forward, transposed) = match (a.product_index()?, b.product_index()?) {
            (0, 1) => (0, 1),
            (1, 0) => (1, 0),
            _ => return None,
        };
        let root = |field: usize| {
            let [left, _] = self.fields[field].physical_roots()?;
            self.field_inputs.get(field)?.get(left).copied()
        };
        (root(forward)? == root(transposed)?).then_some([forward, transposed])
    }
}

fn matrix(plan: &Plan, value: Value) -> bool {
    matches!(plan.values()[value.get() as usize].definition().body(),
        mech_core::SchemaBody::Matrix { element, dimensions }
            if dimensions.len() == 2 && element.as_ref() == &mech_core::SchemaBody::FloatingPoint(mech_core::FloatWidth::W64))
}
fn singleton(plan: &Plan, operators: &Layout, at: u32) -> Option<Field> {
    if operators.at(at as usize)?.kind != Kind::Product {
        return None;
    }
    let block = plan.blocks().get(at as usize)?;
    let Action::LibraryCall {
        operands, output, ..
    } = block.action()
    else {
        return None;
    };
    let Terminator::Scalar(Term::Jump(resume)) = block.terminator() else {
        return None;
    };
    if operands.len() != 2 || !matrix(plan, *output) || operands.iter().any(|&v| !matrix(plan, v)) {
        return None;
    }
    let mut external = vec![operands[0]];
    let right = if operands[1] == operands[0] {
        0
    } else {
        external.push(operands[1]);
        1
    };
    let output_shape = OutputShape::derive(plan.values()[output.get() as usize].definition());
    Some(Field {
        entry: at,
        end: at,
        resume,
        parent: block.iteration(),
        external,
        scalars: Vec::new(),
        nodes: vec![Node {
            site: at,
            inputs: [Source::External(0), Source::External(right)],
            output: *output,
            kind: Kind::Product,
            output_shape,
        }],
        steps: vec![Step::Operator { site: at, node: 0 }],
        output: *output,
        output_shape,
        elided_values: Vec::new(),
        input_validation: InputValidation::Consumed,
    })
}
fn origin(mut value: Value, aliases: &BTreeMap<u32, Value>) -> Option<Value> {
    // Never assume ordinal data alone establishes an acyclic alias proof.
    // A cycle/self-copy simply makes this bounded strategy unavailable.
    for _ in 0..=aliases.len() {
        let Some(&source) = aliases.get(&value.get()) else {
            return Some(value);
        };
        value = source;
    }
    None
}

fn advance(
    plan: &Plan,
    facts: &Facts<'_>,
    at: u32,
    entry: u32,
    parent: Option<u32>,
    previous: Option<u32>,
) -> Option<u32> {
    let block = plan.blocks().get(at as usize)?;
    if block.iteration() != parent
        || plan.activation_boundary() == Some(at)
        || (at != entry && facts.predecessors(at).ok()? != [previous?].as_slice())
    {
        return None;
    }
    let Terminator::Scalar(Term::Jump(next)) = block.terminator() else {
        return None;
    };
    Some(next)
}
fn discover(facts: &Facts<'_>, operators: &Layout, entry: u32, replay: bool) -> Option<Candidate> {
    let plan = facts.plan();
    let parent = plan.blocks().get(entry as usize)?.iteration();
    let mut fields: Vec<Field> = Vec::new();
    let mut aliases = BTreeMap::new();
    let mut extra_aliases = Vec::new();
    let mut external = Vec::new();
    let mut sites = Vec::new();
    let mut produced = BTreeMap::new();
    let mut previous = None;
    let mut at = entry;
    loop {
        if sites.len() >= MAX_STEPS || sites.contains(&at) {
            return None;
        }
        let next = advance(plan, facts, at, entry, parent, previous)?;
        let field = operators
            .epilogue(at as usize)
            .filter(|r| r.product_index().is_some_and(|at| at <= 1))
            .cloned()
            .or_else(|| singleton(plan, operators, at));
        if let Some(mut field) = field {
            if fields.len() == MAX_OUTPUTS || field.parent != parent || !matrix(plan, field.output)
            {
                return None;
            }
            // A single product has no standalone epilogue. Its guard is
            // still an ordered operation before the field can feed the pack.
            if replay && field.nodes.len() == 1
                && let Some(output) = Step::finite_output(facts, &field.nodes[0], field.resume)
            {
                let site = field.resume;
                field.resume = advance(plan, facts, site, entry, parent, Some(field.end))?;
                field.end = site;
                field.steps.push(Step::Finite {
                    site, input: field.output, output, producer: 0,
                });
                field.elided_values.push(field.output.get());
                field.output = output;
            }
            for input in &mut field.external {
                *input = origin(*input, &aliases)?;
                if produced.contains_key(&input.get())
                    || !super::numeric_maps::immutable_before(facts, *input, entry, parent).ok()?
                {
                    return None;
                }
                if !external.contains(input) {
                    if external.len() == MAX_INPUTS {
                        return None;
                    }
                    external.push(*input);
                }
            }
            field.scalars = field
                .external
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, v)| {
                    plan.values()[v.get() as usize].scalar_kind() == Some(NativeScalarKind::F64)
                })
                .collect();
            let mut current = at;
            for step in &field.steps {
                if step.site() != current || sites.len() == MAX_STEPS || sites.contains(&current) {
                    return None;
                }
                let next = advance(plan, facts, current, entry, parent, previous)?;
                sites.push(current);
                previous = Some(current);
                current = next;
            }
            if current != field.resume {
                return None;
            }
            produced.extend(field.nodes.iter().map(|n| (n.output.get(), n.output)));
            produced.extend(field.steps.iter().filter_map(|s| match *s {
                Step::Alias { output, .. } | Step::Finite { output, .. } => Some((output.get(), output)),
                _ => None,
            }));
            fields.push(field);
            at = current;
            continue;
        }
        let block = &plan.blocks()[at as usize];
        match block.action() {
            Action::Scalar(Scalar::Copy { source, output }) => {
                let a = &plan.values()[source.get() as usize];
                let b = &plan.values()[output.get() as usize];
                if a.schema() != b.schema() || a.definition() != b.definition() {
                    return None;
                }
                let source = origin(*source, &aliases)?;
                if !produced.contains_key(&source.get())
                    && !super::numeric_maps::immutable_before(facts, source, entry, parent).ok()?
                {
                    return None;
                }
                aliases.insert(output.get(), source);
                produced.insert(output.get(), *output);
                extra_aliases.push(Alias {
                    site: at,
                    source,
                    output: *output,
                });
            }
            Action::Scalar(Scalar::None) => {}
            Action::LibraryCall {
                operands, output, ..
            } => {
                let template = plan.prepared_library_template(at as usize).ok()??;
                let Primitive::CompositePack(count) = template.primitive() else {
                    return None;
                };
                if fields.len() < 2
                    || count != fields.len()
                    || operands.len() != count
                    || template.inputs().len() != count
                    || plan.values()[output.get() as usize].definition() != template.output()
                    || !matches!(
                        template.output().body(),
                        mech_core::SchemaBody::Tuple(_) | mech_core::SchemaBody::Record(_)
                    )
                {
                    return None;
                }
                let mut order = Vec::with_capacity(count);
                for (&operand, expected) in operands.iter().zip(template.inputs()) {
                    if plan.values()[operand.get() as usize].definition() != expected
                        || !matrix(plan, operand)
                    {
                        return None;
                    }
                    let value = origin(operand, &aliases)?;
                    let index = fields.iter().position(|field| field.output == value)?;
                    if order.contains(&index) {
                        return None;
                    }
                    order.push(index);
                }
                sites.push(at);
                let selected: BTreeSet<_> = sites.iter().copied().collect();
                if produced.values().any(|&value| {
                    facts.read_roles(value).ok().is_none_or(|reads| {
                        reads
                            .iter()
                            .any(|r| !matches!(r, Read::Action(site) if selected.contains(site)))
                    })
                }) {
                    return None;
                }
                let scalars = external
                    .iter()
                    .copied()
                    .enumerate()
                    .filter(|(_, v)| {
                        plan.values()[v.get() as usize].scalar_kind() == Some(NativeScalarKind::F64)
                    })
                    .collect();
                let field_inputs = fields
                    .iter()
                    .map(|field| {
                        field
                            .external
                            .iter()
                            .map(|value| external.iter().position(|candidate| candidate == value))
                            .collect::<Option<Vec<_>>>()
                    })
                    .collect::<Option<Vec<_>>>()?;
                return Some(Candidate {
                    entry,
                    end: at,
                    resume: next,
                    parent,
                    fields,
                    field_inputs,
                    field_order: order,
                    external,
                    scalars,
                    sites,
                    aliases: extra_aliases,
                    output: *output,
                    elided_values: produced.into_keys().collect(),
                });
            }
            _ => return None,
        }
        sites.push(at);
        previous = Some(at);
        at = next;
    }
}
pub(in crate::native_artifact) fn derive(
    facts: &Facts<'_>, operators: &Layout, replay: bool,
) -> Vec<Candidate> {
    let plan = facts.plan();
    let mut covered = BTreeSet::new();
    (0..plan.blocks().len())
        .filter_map(|at| discover(facts, operators, u32::try_from(at).ok()?, replay))
        .filter(|candidate| {
            if candidate.sites.iter().any(|site| covered.contains(site)) {
                return false;
            }
            covered.extend(candidate.sites.iter().copied());
            true
        })
        .collect()
}
