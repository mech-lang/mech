//! Choose between a proved streaming schedule and separate Metal operations.
use super::*;
use rows::{Node, Rows};
mod elementary;
mod stream;

#[derive(Serialize)]
pub struct MetalPlan {
    profile: &'static str,
    layout: TensorLayout,
    count: usize,
    nodes: Vec<Node>,
    result: usize,
    schedule: Schedule,
}

#[derive(Serialize)]
struct Schedule {
    kind: &'static str,
    kernels: Vec<Kernel>,
    source: String,
}

#[derive(Serialize)]
struct Kernel {
    name: String,
    inputs: Vec<usize>,
    output: usize,
    groups: usize,
    threads: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    bounds_groups: Option<usize>,
}

#[derive(Serialize)]
struct TensorLayout {
    inputs: Vec<Port>,
    element: &'static str,
    output_shape: [usize; 2],
    output_bytes: usize,
}

impl crate::ComputeLowerer {
    /// Opt-in numerical profile for finite FP32 data. Permits reassociation,
    /// contracted arithmetic, and differences in signed zero and transcendentals.
    /// Scalar row count must match the specialization at execution time.
    pub fn metal_array_f32(
        &self,
        art: &ProgramArtifact,
        shapes: &BTreeMap<String, [usize; 2]>,
    ) -> Result<MetalPlan> {
        let (g, root) = Graph::build(art)?;
        let inputs = input_layout(art, shapes, 1)?.inputs;
        let Rows {
            count,
            nodes,
            result,
        } = rows::lift(&g, root, &inputs)?;
        let shape = nodes[result].shape;
        let [m, n] = shape;
        let schedule = match stream::lower(&nodes, result) {
            Some(plan) => plan,
            None => elementary::lower(&nodes, result)?,
        };
        Ok(MetalPlan {
            schedule,
            profile: "metal",
            count,
            nodes,
            result,
            layout: TensorLayout {
                inputs,
                element: "f32",
                output_shape: shape,
                output_bytes: 4 * m * n,
            },
        })
    }
}

#[derive(Serialize)]
pub struct Binary64Plan {
    layout: Layout,
    source: String,
    count_offset: usize,
    turns_offset: usize,
    pair_block: usize,
}

impl crate::ComputeLowerer {
    /// Ordered FP64 stream, with integer implementations of binary64 on Metal.
    pub fn metal_array_f64(
        &self,
        art: &ProgramArtifact,
        shapes: &BTreeMap<String, [usize; 2]>,
    ) -> Result<Binary64Plan> {
        let (g, root) = Graph::build(art)?;
        let mut layout = input_layout(art, shapes, 1)?;
        let (plan, expressions) = super::stream::resolve(&g, root, &layout, 1)?;
        layout.output_shape = [plan.n, plan.width];
        require(
            matrix_type(g.schema(root), &layout.output_shape)? == "f64",
            "wrong publication precision",
        )?;
        layout.output_bytes = 8 * plan.n * plan.width;
        layout.scratch_bytes = 4 * layout.output_bytes + 4;
        layout.element = "f64";
        layout.schedule = "metal-ordered-stream";
        // Up to one block per two block rows on an anti-diagonal.
        // Cap the temporary term buffer at 128 MiB, even for wide streams.
        let mut pair_block = 0;
        if expressions.pairs.is_some() && plan.n >= 64 {
            for size in [256usize, 128, 64, 32, 16] {
                let bytes = plan.n.div_ceil(2 * size) * size * size * plan.width * 8;
                if bytes <= 128 << 20 {
                    pair_block = size;
                    layout.scratch_bytes += bytes;
                    break;
                }
            }
        }
        let source = expressions.metal(
            plan.n,
            plan.width,
            plan.source / 8,
            plan.column / 8,
            plan.scale / 8,
            plan.initial.factor(),
            pair_block,
        )?;
        Ok(Binary64Plan {
            layout,
            source,
            count_offset: plan.count,
            turns_offset: plan.turns,
            pair_block,
        })
    }
}
