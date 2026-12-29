//! Shape-specialized FP32 schedules. Integer ports are specialization
//! arguments. Matrix and scalar FP32 inputs remain live at every invocation.
//! CPU and Metal consume the same operations, buffer lifetimes and loop counts.
use super::*;
use std::fmt::Write;
mod grids;
mod streams;

#[derive(Serialize)]
pub struct Fp32Plan {
    pub inputs: Vec<Port>,
    pub constants: BTreeMap<String, u64>,
    pub output_shape: Vec<usize>,
    pub buffers: Vec<usize>,
    pub kernels: usize,
    pub schedule: &'static str,
    #[serde(skip)]
    pub cpu: String,
    #[serde(skip)]
    pub metal: String,
}

#[derive(Default)]
struct Code {
    buffers: Vec<usize>,
    kernels: Vec<(usize, String, String)>,
    sequence: String,
}

fn literal(x: f32) -> Result<String> {
    require(x.is_finite(), "nonfinite FP32 constant")?;
    Ok(format!("{x:e}f"))
}

impl Code {
    fn kernel(&mut self, ports: usize, cpu: String, gpu: String) -> Result<usize> {
        require((2..=8).contains(&ports), "kernel argument budget")?;
        let k = (ports, cpu, gpu);
        if let Some(id) = self.kernels.iter().position(|prior| prior == &k) {
            return Ok(id);
        }
        require(self.kernels.len() < 256, "kernel budget")?;
        self.kernels.push(k);
        Ok(self.kernels.len() - 1)
    }

    fn emit(&mut self, count: usize, kernel: usize, ports: &[usize]) -> Result<()> {
        require(
            self.kernels[kernel].0 == ports.len() && count > 0 && count <= 1 << 28,
            "invalid dispatch",
        )?;
        require(
            ports.iter().all(|p| *p < self.buffers.len()) && !ports[1..].contains(&ports[0]),
            "unbound buffer or in-place array dependency",
        )?;
        let ids = ports
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(",");
        writeln!(self.sequence, "run({kernel},{count},{{{ids}}});").unwrap();
        Ok(())
    }

    fn finish(
        self,
        inputs: Vec<Port>,
        constants: &BTreeMap<String, u64>,
        shape: Vec<usize>,
        schedule: &'static str,
        result: usize,
        norm: bool,
    ) -> Result<Fp32Plan> {
        require(
            !self.kernels.is_empty() && result < self.buffers.len(),
            "empty FP32 program",
        )?;
        require(
            self.buffers.iter().sum::<usize>() <= 1 << 30,
            "FP32 workspace too large",
        )?;
        let mut metal = String::from(include_str!("arithmetic.metal"));
        let mut cpu = String::from("// Generated from a canonical Mech program.\n");
        let mut dispatch = String::new();
        for (k, (ports, c, g)) in self.kernels.iter().enumerate() {
            let mut params = String::new();
            let mut args = String::new();
            let mut m = String::new();
            for i in 0..*ports {
                let ro = if i == 0 { "" } else { "const " };
                write!(m, "device {ro}float *p{i} [[buffer({i})]],").unwrap();
                write!(params, ", {ro}float *__restrict p{i}").unwrap();
                write!(args, ",p[{i}]").unwrap();
            }
            writeln!(metal,"kernel void k{k}({m} device atomic_uint *fault [[buffer(8)]], uint i [[thread_position_in_grid]]){{\n{g}\n}}").unwrap();
            writeln!(
                cpu,
                "static bool k{k}(unsigned lo, unsigned hi{params}) {{\n{c}\nreturn true;\n}}"
            )
            .unwrap();
            writeln!(dispatch, "case {k}: return k{k}(lo,hi{args});").unwrap();
        }
        let sizes = self
            .buffers
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let kernels = self.kernels.len();
        writeln!(
            cpu,
            "static bool compute(unsigned op,unsigned lo,unsigned hi,float **p) {{
            switch(op){{ {dispatch} default: return false; }}
        }}
        constexpr unsigned kernel_count={kernels}, result_id={result};
        constexpr bool finish_norm={norm};
        constexpr size_t sizes[]={{ {sizes} }};
        template<class F> static void schedule(F run){{ {} }}",
            self.sequence
        )
        .unwrap();
        Ok(Fp32Plan {
            inputs,
            constants: constants.clone(),
            output_shape: shape,
            buffers: self.buffers,
            kernels,
            schedule,
            cpu,
            metal,
        })
    }
}

impl crate::ComputeLowerer {
    /// Lower a pure, finite FP32 recurrence to Clang C++ and Metal. Array
    /// geometry and integer controls are checked at specialization time.
    pub fn array_fp32(
        &self,
        art: &ProgramArtifact,
        shapes: &BTreeMap<String, [usize; 2]>,
        constants: &BTreeMap<String, u64>,
    ) -> Result<Fp32Plan> {
        let (g, root) = Graph::resolve(art, true)?;
        let mut ints = BTreeMap::new();
        let mut ports = Vec::new();
        let mut words = 0;
        let mut matrices = 0;
        for (i, input) in art.inputs().iter().enumerate() {
            let name = mech_engine::decode_source_input_name(&input.name)
                .unwrap_or_else(|| input.name.clone());
            let ty = art
                .schemas()
                .get(input.schema)
                .ok_or("missing input type")?;
            let shape = match ty.body() {
                SchemaBody::UnsignedInteger(IntegerWidth::W64) => {
                    let value = *constants
                        .get(&name)
                        .ok_or_else(|| format!("missing constant {name}"))?;
                    ints.insert(i, value);
                    continue;
                }
                SchemaBody::FloatingPoint(FloatWidth::W32) => vec![],
                SchemaBody::Matrix { .. } => {
                    let size = shapes
                        .get(&name)
                        .ok_or_else(|| format!("missing shape {name}"))?;
                    require(
                        size.iter().all(|x| (1..=1 << 28).contains(x))
                            && size[0] * size[1] <= 1 << 28
                            && matrix_type(ty, size)? == "f32",
                        "expected FP32 matrix",
                    )?;
                    matrices += 1;
                    size.to_vec()
                }
                _ => return Err("unsupported FP32 port type".into()),
            };
            let len = shape.iter().product::<usize>();
            ports.push((
                i,
                Port {
                    name,
                    offset: words * 4,
                    element: "f32",
                    shape,
                },
            ));
            words += len;
        }
        require(
            ints.len() == constants.len()
                && matrices == shapes.len()
                && words > 0
                && words <= 1 << 28,
            "unexpected FP32 input frame",
        )?;
        let mut code = Code::default();
        code.buffers.push(words);
        let (shape, kind, result, norm) = if matches!(g.get(root), Expr::Match(..)) {
            streams::lower(&g, root, &ports, &ints, &mut code)?
        } else {
            grids::lower(&g, root, &ports, &ints, &mut code)?
        };
        code.finish(
            ports.into_iter().map(|(_, p)| p).collect(),
            constants,
            shape,
            kind,
            result,
            norm,
        )
    }
}
type Output = (Vec<usize>, &'static str, usize, bool);
