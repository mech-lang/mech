//! Scalarize the checked instruction lists, preserving the order of every
//! reduction. One thread owns an entire destination row. Separate command
//! encoders provide the snapshot barrier between consecutive iterations.
use super::*;

fn operand(x: Operand) -> String {
    match x {
        Operand::Register(i) => format!("r{i}"),
        Operand::Constant(x) => format!("{}ul", x.to_bits()),
    }
}

fn emit(code: &mut String, f: &FusedProgram, args: &[String]) -> Result<(), String> {
    if args.len() != f.initial.len() {
        return Err("incompatible stream frame".into());
    }
    for (i, x) in args.iter().enumerate() {
        writeln!(code, "const ulong r{i} = {x};").unwrap();
    }
    for (i, node) in f.instructions.iter().enumerate() {
        let register = args.len() + i;
        let args = node
            .inputs
            .iter()
            .copied()
            .map(operand)
            .collect::<Vec<_>>()
            .join(",");
        let op = match node.op {
            Op::Add => "add64",
            Op::Sub => "sub64",
            Op::Mul => "mul64",
            Op::Div => "div64",
            Op::Sqrt => "sqrt64",
            Op::Neg => "neg64",
            _ => return Err("unsupported binary64 stream operation".into()),
        };
        writeln!(code, "const ulong r{register} = {op}({args});").unwrap();
    }
    for &value in f.finite.as_ref().ok_or("missing finite roots")? {
        writeln!(code, "bad |= invalid64({});", operand(value)).unwrap();
    }
    Ok(())
}

impl Expressions {
    pub(crate) fn metal(
        &self,
        n: usize,
        width: usize,
        source: usize,
        column: usize,
        scale: usize,
        factor: f64,
    ) -> Result<String, String> {
        let mut code = include_str!("../../array_aot/metal/binary64.metal").to_owned();
        writeln!(
            code,
            "
inline ulong neg64(ulong x) {{ return x ^ SIGN64; }}
kernel void initialize(const device ulong* frame [[buffer(0)]],
                       device ulong* state [[buffer(1)]],
                       device atomic_uint* failure [[buffer(2)]],
                       uint i [[thread_position_in_grid]]) {{
    if (i >= {n}u*{width}u) return;
    ulong a = frame[{source}+i];
    ulong v = mul64({}ul, a);
    if (invalid64(v)) atomic_store_explicit(failure,1u,memory_order_relaxed);
    state[i]=a;
    state[{n}u*{width}u+i]=v;
}}
kernel void advance(const device ulong* frame [[buffer(0)]],
                    const device ulong* state [[buffer(1)]],
                    device ulong* nextState [[buffer(2)]],
                    device atomic_uint* failure [[buffer(3)]],
                    uint i [[thread_position_in_grid]]) {{
    if (i >= {n}u) return;
    bool bad = false;
    ulong sums[{width}] = {{0}};
    for (uint j=0; j<{n}u; ++j) {{",
            factor.to_bits()
        )
        .unwrap();
        let bank = width * n;
        let row = |name: &str| {
            (0..width)
                .map(move |c| format!("state[{name}*{width}+{c}]"))
                .collect::<Vec<_>>()
        };
        let sums = || (0..width).map(|c| format!("sums[{c}]")).collect::<Vec<_>>();
        let mut inputs = sums();
        inputs.extend(row("j"));
        inputs.push(format!("frame[{column}+j]"));
        inputs.extend(row("i"));
        emit(&mut code, &self.fold, &inputs)?;
        for (c, &x) in self.fold.updates.iter().enumerate() {
            writeln!(code, "sums[{c}] = {};", operand(x)).unwrap();
        }
        writeln!(code, "}}").unwrap();
        let mut inputs = row("i");
        inputs.extend((0..width).map(|c| format!("state[{bank}+i*{width}+{c}]")));
        inputs.extend(sums());
        inputs.push(format!("frame[{scale}]"));
        emit(&mut code, &self.step, &inputs)?;
        for (c, &x) in self.step.outputs["result"].values.iter().enumerate() {
            let offset = (c / width) * bank + c % width;
            writeln!(code, "nextState[i*{width}+{offset}] = {};", operand(x)).unwrap();
        }
        code.push_str("if (bad) atomic_store_explicit(failure,1u,memory_order_relaxed);\n}\n");
        Ok(code)
    }
}
