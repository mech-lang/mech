//! Shape-specialized AOT lowering of pure row comprehensions. The qualification
//! frontend supplies concrete matrix shapes. The graph determines all operator,
//! iteration, storage, and scheduling choices. Unsupported graphs fail closed.
use graph::{Expr, Graph, Id, Pattern};
use mech_core::{FloatWidth, IntegerWidth, Schema, SchemaBody, shape_for_resolved_extents};
use mech_engine::ProgramArtifact;
use serde::Serialize;
use std::collections::BTreeMap;

mod bounds;
mod emit;
pub mod fp32;
pub(crate) mod graph;
mod grid;
pub mod metal;
mod products;
mod rows;
mod stream;

type Result<T> = std::result::Result<T, String>;
fn require(ok: bool, why: &str) -> Result<()> {
    if ok { Ok(()) } else { Err(why.into()) }
}

// Four double vectors or two single vectors per row block.
pub(crate) const TILE: usize = 8;

#[derive(Serialize)]
pub struct Port {
    pub name: String,
    pub offset: usize,
    pub element: &'static str,
    pub shape: Vec<usize>,
}

#[derive(Serialize)]
pub struct Layout {
    pub inputs: Vec<Port>,
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub output_shape: [usize; 2],
    pub element: &'static str,
    pub workers: usize,
    pub scratch_bytes: usize,
    pub schedule: &'static str,
}
pub struct ArrayObjects {
    pub layout: Layout,
    pub objects: BTreeMap<String, Vec<u8>>,
}

impl Layout {
    fn matrix(&self, g: &Graph, id: Id, kind: &str) -> Result<(usize, usize, usize)> {
        let port = &self.inputs[g.input(id)?];
        let &[r, c] = port.shape.as_slice() else {
            return Err("expected matrix".into());
        };
        require(port.element == kind, "wrong matrix precision")?;
        Ok((port.offset, r, c))
    }
    fn scalar(&self, g: &Graph, id: Id, kind: &str) -> Result<usize> {
        let p = &self.inputs[g.input(id)?];
        require(p.shape.is_empty() && p.element == kind, "wrong scalar type")?;
        Ok(p.offset)
    }
}

fn matrix_type(schema: &Schema, shape: &[usize]) -> Result<&'static str> {
    let SchemaBody::Matrix { element, .. } = schema.body() else {
        return Err("expected a matrix schema".into());
    };
    let &[m, n] = shape else {
        return Err("expected two axes".into());
    };
    // A symbolic dimension is a constrained variable, not a wildcard. Use
    // the same witness solver as native product publication. This checks
    // equal parameters, dependent dimensions, constants and declared bounds.
    shape_for_resolved_extents(schema, &[m as u64, n as u64])
        .map_err(|e| format!("invalid axes {m} x {n}: {e:?}"))?;
    match element.as_ref() {
        SchemaBody::FloatingPoint(FloatWidth::W32) => Ok("f32"),
        SchemaBody::FloatingPoint(FloatWidth::W64) => Ok("f64"),
        _ => Err("expected floating point elements".into()),
    }
}

impl crate::ComputeLowerer {
    /// Emit a complete row-major native CPU entry plus the microkernels it
    /// imports. Matrix extents are fixed per object. Scalar inputs stay live.
    /// Host ABI and buffer ownership are documented in array_aot/runner.rs.
    pub fn aot_array(
        &self,
        art: &ProgramArtifact,
        shapes: &BTreeMap<String, [usize; 2]>,
        workers: usize,
    ) -> Result<ArrayObjects> {
        require(
            cfg!(all(target_pointer_width = "64", target_endian = "little"))
                && (1..=64).contains(&workers),
            "expected little-endian 64-bit CPU and 1..64 workers",
        )?;
        let (g, root) = Graph::build(art)?;
        let mut layout = input_layout(art, shapes, workers)?;
        let mut objects = BTreeMap::new();
        let plan = match g.get(root) {
            Expr::Match(..) => Plan::Stream(stream::plan(&g, root, &mut layout, &mut objects)?),
            _ => Plan::Products(products::plan(&g, root, &mut layout, &mut objects)?),
        };
        require(
            matrix_type(g.schema(root), &layout.output_shape)? == layout.element,
            "wrong publication precision",
        )?;
        require(
            layout.scratch_bytes <= 1 << 30 && layout.output_bytes <= 1 << 29,
            "workspace exceeds CPU profile",
        )?;
        objects.insert("array".into(), emit::schedule(&plan, &layout)?);
        Ok(ArrayObjects { layout, objects })
    }
}

enum Plan {
    Stream(stream::Stream),
    Products(products::Products),
}

fn input_layout(
    art: &ProgramArtifact,
    shapes: &BTreeMap<String, [usize; 2]>,
    workers: usize,
) -> Result<Layout> {
    let mut inputs = vec![];
    let mut input_bytes = 0;
    let mut matrices = 0;
    for input in art.inputs() {
        let name = mech_engine::decode_source_input_name(&input.name)
            .unwrap_or_else(|| input.name.clone());
        let schema = art.schemas().get(input.schema).ok_or("missing type")?;
        let (element, shape) = match schema.body() {
            SchemaBody::FloatingPoint(FloatWidth::W64) => ("f64", vec![]),
            SchemaBody::UnsignedInteger(IntegerWidth::W64) => ("u64", vec![]),
            _ => {
                let shape = shapes
                    .get(&name)
                    .ok_or_else(|| format!("missing shape for {name}"))?;
                require(
                    shape.iter().all(|n| (1..=1_048_576).contains(n))
                        && shape[0] * shape[1] <= 16_777_216,
                    "matrix exceeds array profile",
                )?;
                matrices += 1;
                (matrix_type(schema, shape)?, shape.to_vec())
            }
        };
        let bytes = shape.iter().product::<usize>() * if element == "f32" { 4 } else { 8 };
        inputs.push(Port {
            name,
            element,
            offset: input_bytes,
            shape,
        });
        input_bytes += bytes.next_multiple_of(8);
    }
    require(matrices == shapes.len(), "unexpected shape argument")?;
    Ok(Layout {
        inputs,
        input_bytes,
        output_bytes: 0,
        output_shape: [0, 0],
        element: "",
        workers,
        scratch_bytes: 0,
        schedule: "",
    })
}
