//! Print the same ordered scalar DAG for a Metal thread or a CPU vector of
//! independent destinations. No FP64 range proof is imported into this path.
use super::*;

fn operand(x: Operand) -> Result<String, String> {
    match x {
        Operand::Register(r) => Ok(format!("r{r}")),
        Operand::Constant(x) if (x as f32) as f64 == x => Ok(format!("{:e}f", x as f32)),
        _ => Err("constant outside the FP32 domain".into()),
    }
}

fn instructions(program: &FusedProgram, args: &[String], vector: bool) -> Result<String, String> {
    if args.len() != program.initial.len() {
        return Err("wrong FP32 instruction inputs".into());
    }
    let ty = if vector { "Four" } else { "float" };
    let mut body = String::new();
    for (i, arg) in args.iter().enumerate() {
        writeln!(body, "const {ty} r{i}={arg};").unwrap();
    }
    for (k, op) in program.instructions.iter().enumerate() {
        let operands = op
            .inputs
            .iter()
            .copied()
            .map(operand)
            .collect::<Result<Vec<_>, _>>()?;
        let expr = match (op.op, operands.as_slice()) {
            (Op::Sqrt, [x]) => format!("root32({x})"),
            (Op::Neg, [x]) => format!("-{x}"),
            (Op::Add, [x, y]) => format!("{x}+{y}"),
            (Op::Mul, [x, y]) => format!("{x}*{y}"),
            (Op::Sub, [x, y]) => format!("{x}-{y}"),
            (Op::Div, [x, y]) => format!("quotient({x},{y})"),
            _ => return Err("unsupported FP32 stream arithmetic".into()),
        };
        let r = args.len() + k;
        writeln!(body, "const {ty} r{r}={expr};").unwrap();
    }
    // A nonfinite operand of +, -, *, sqrt, negation, or a dividend
    // cannot produce a finite result under strict FP32. A denominator
    // can (1/inf), so its check must survive even if the quotient is
    // checked. Work backwards only through operations emitted above.
    let checks = program.finite.as_ref().ok_or("missing FP32 checks")?;
    let mut needed = vec![false; args.len() + program.instructions.len()];
    for &v in checks {
        if let Operand::Register(r) = v {
            needed[r] = true;
        }
    }
    let mut covered = vec![false; needed.len()];
    for (i, op) in program.instructions.iter().enumerate().rev() {
        let r = i + args.len();
        if needed[r] || covered[r] {
            for (j, &v) in op.inputs.iter().enumerate() {
                if let Operand::Register(r) = v
                    && !(op.op == Op::Div && j == 1)
                {
                    covered[r] = true;
                }
            }
        }
    }
    for &v in checks {
        if let Operand::Register(r) = v
            && covered[r]
        {
            continue;
        }
        writeln!(body, "bad |= !sane({});", operand(v)?).unwrap();
    }
    Ok(body)
}

impl InitialScale {
    pub(crate) fn single(&self) -> Result<String, String> {
        let mut out = instructions(&self.program, &["x".into()], false)?;
        writeln!(out, "const float velocity={};", operand(self.result)?).unwrap();
        Ok(out)
    }
}

impl Expressions {
    pub(crate) fn single_stream(
        &self,
        n: usize,
        width: usize,
        column: usize,
        scale: usize,
        vector: bool,
    ) -> Result<String, String> {
        let ty = if vector { "Four" } else { "float" };
        let mut code = format!("bool bad=false;\n{ty} sums[{width}]={{}};\n");
        let row = |c| {
            if vector {
                format!("read4(p1+{}+i)", c * n)
            } else {
                format!("p1[{}+i]", c * n)
            }
        };
        let mut args = (0..width).map(|c| format!("sums[{c}]")).collect::<Vec<_>>();
        args.extend((0..width).map(|c| format!("p1[{}+j]", c * n)));
        args.push(format!("p2[{column}+j]"));
        args.extend((0..width).map(row));
        writeln!(code, "for(unsigned j=0;j<{n};++j){{").unwrap();
        code.push_str(&instructions(&self.fold, &args, vector)?);
        for (c, &v) in self.fold.updates.iter().enumerate() {
            writeln!(code, "sums[{c}]={};", operand(v)?).unwrap();
        }
        code.push_str("}\n");
        let mut args = (0..2 * width).map(row).collect::<Vec<_>>();
        args.extend((0..width).map(|c| format!("sums[{c}]")));
        args.push(format!("p2[{scale}]"));
        code.push_str(&instructions(&self.step, &args, vector)?);
        for (c, &v) in self.step.outputs["result"].values.iter().enumerate() {
            let value = operand(v)?;
            if vector {
                writeln!(code, "write4(p0+{}+i,{value});", c * n).unwrap();
            } else {
                writeln!(code, "p0[{}+i]={value};", c * n).unwrap();
            }
        }
        Ok(code)
    }
}
