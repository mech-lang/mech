//! Scalarize the checked instruction lists, preserving the order of every
//! reduction. Independent rows may also exchange terms through bounded
//! scratch when the same proof used by CPU tiles permits it.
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
    instructions(code, &f.instructions, args)?;
    for &value in f.finite.as_ref().ok_or("missing finite roots")? {
        writeln!(code, "bad |= invalid64({});", operand(value)).unwrap();
    }
    Ok(())
}

fn instructions(code: &mut String, ops: &[Instruction], args: &[String]) -> Result<(), String> {
    for (i, x) in args.iter().enumerate() {
        writeln!(code, "const ulong r{i} = {x};").unwrap();
    }
    for (i, node) in ops.iter().enumerate() {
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
        pair_block: usize,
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
                    constant uint2& span [[buffer(4)]],
                    uint i [[thread_position_in_grid]]) {{
    if (i >= {n}u) return;
    bool bad = false;
    ulong sums[{width}] = {{0}};
    if (span.x) for (uint c=0; c<{width}; ++c) sums[c] = nextState[i*{width}+c];
    for (uint j=span.x; j<span.y; ++j) {{",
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
        writeln!(
            code,
            "}}
    if (span.y < {n}u) {{
        for (uint c=0; c<{width}; ++c) nextState[i*{width}+c] = sums[c];
        if (bad) atomic_store_explicit(failure,1u,memory_order_relaxed);
        return;
    }}"
        )
        .unwrap();
        let mut update = String::new();
        let mut inputs = row("i");
        inputs.extend((0..width).map(|c| format!("state[{bank}+i*{width}+{c}]")));
        inputs.extend(sums());
        inputs.push(format!("frame[{scale}]"));
        emit(&mut update, &self.step, &inputs)?;
        for (c, &x) in self.step.outputs["result"].values.iter().enumerate() {
            let offset = (c / width) * bank + c % width;
            writeln!(update, "nextState[i*{width}+{offset}] = {};", operand(x)).unwrap();
        }
        update.push_str("if (bad) atomic_fetch_or_explicit(failure,1u,memory_order_relaxed);\n}\n");
        code.push_str(&update);
        if pair_block != 0 {
            let pair = self.pairs.as_ref().ok_or("missing exchange proof")?;
            let mut args = row("j");
            args.extend(row("i"));
            args.push(format!("frame[{column}+j]"));
            let mut terms = String::new();
            instructions(&mut terms, &pair.code, &args)?;
            for (c, &reg) in pair.outputs.iter().enumerate() {
                writeln!(terms, "values[slot(base, {c}, a, b)] = r{reg};").unwrap();
            }
            writeln!(
                code,
                "constant uint N = {n}u, W = {width}u, B = {pair_block}u, COLUMN = {column}u;
constant ulong ROW_MAX = {}ul, WEIGHT_MAX = {}ul;",
                pairs::ROW_LIMIT.to_bits(),
                pairs::WEIGHT_LIMIT.to_bits()
            )
            .unwrap();
            code.push_str(
                &include_str!("pairs.metal")
                    .replace("@TERMS@", &terms)
                    .replace("@UPDATE@", &update),
            );
        }
        Ok(code)
    }
}
