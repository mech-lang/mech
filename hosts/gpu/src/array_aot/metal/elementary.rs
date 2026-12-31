//! Direct lowering for row graphs without a tiled schedule. Each operation
//! owns one output buffer and each thread computes one output element.
use super::*;

const THREADS: usize = 128;
const SCRATCH_BYTES: usize = 512 << 20;

pub(super) fn lower(nodes: &[Node], result: usize) -> Result<Schedule> {
    require(
        result < nodes.len() && nodes[result].op != "input",
        "expected a computed Metal result",
    )?;
    let mut source = String::from("#include <metal_stdlib>\nusing namespace metal;\n");
    let mut kernels = Vec::new();
    let mut remaining = SCRATCH_BYTES;
    for (output, node) in nodes.iter().enumerate() {
        let [rows, columns] = node.shape;
        let cells = rows.checked_mul(columns).ok_or("Metal matrix overflow")?;
        // These bounds also prove that every emitted flat index fits in uint,
        // including the rounded-up dispatch and the contraction offsets.
        require(
            cells > 0 && cells <= SCRATCH_BYTES / 4,
            "invalid Metal matrix size",
        )?;
        if node.op == "input" {
            require(node.args.len() == 1, "expected a Metal input port")?;
            continue;
        }
        if output != result {
            remaining = remaining
                .checked_sub(cells * 4)
                .ok_or("Metal graph exceeds 512 MiB of scratch")?;
        }
        require(
            node.args.iter().all(|&r| r < output),
            "invalid Metal register reference",
        )?;
        let body = match (node.op, node.args.as_slice()) {
            ("transpose", &[a]) => {
                require(nodes[a].shape == [columns, rows], "invalid transpose")?;
                format!("dst[i] = a[(i % {columns}u) * {rows}u + i / {columns}u];")
            }
            ("matmul", &[a, b]) => {
                let [m, k] = nodes[a].shape;
                require(
                    m == rows && nodes[b].shape == [k, columns],
                    "invalid product",
                )?;
                format!(
                    "uint row = i / {columns}u, col = i % {columns}u;
    float acc = 0.0f;
    for (uint j = 0; j < {k}u; ++j)
        acc = fma(a[row * {k}u + j], b[j * {columns}u + col], acc);
    dst[i] = acc;"
                )
            }
            (op @ ("exp" | "sqrt" | "sin" | "cos"), &[a]) => {
                require(nodes[a].shape == node.shape, "invalid unary operation")?;
                format!("dst[i] = {op}(a[i]);")
            }
            (op @ ("add" | "sub" | "mul" | "div"), &[a, b]) => {
                let [m, x] = nodes[a].shape;
                let [n, y] = nodes[b].shape;
                require(
                    m == rows && n == rows && x.max(y) == columns && (x == y || x == 1 || y == 1),
                    "invalid Metal row broadcast",
                )?;
                let sign = match op {
                    "add" => "+",
                    "sub" => "-",
                    "mul" => "*",
                    _ => "/",
                };
                let index = |width| {
                    if width == columns {
                        "i".to_owned()
                    } else {
                        format!("i / {columns}u")
                    }
                };
                format!("dst[i] = a[{}] {sign} b[{}];", index(x), index(y))
            }
            (op @ ("sum" | "min" | "max"), &[a]) => {
                let [m, width] = nodes[a].shape;
                require(m == rows && columns == 1, "invalid row reduction")?;
                let update = match op {
                    "sum" => "acc + v",
                    "min" => "min(acc, v)",
                    _ => "max(acc, v)",
                };
                format!(
                    "uint start = i * {width}u;
    float acc = a[start];
    for (uint j = 1; j < {width}u; ++j) {{
        float v = a[start + j];
        acc = {update};
    }}
    dst[i] = acc;"
                )
            }
            _ => return Err(format!("unsupported Metal operation or arity: {}", node.op)),
        };
        let name = format!("mech_array_{output}");
        let count = node.args.len();
        let flag = count + 1;
        let second = if count == 2 {
            "device const float* b [[buffer(1)]], "
        } else {
            ""
        };
        source.push_str(&format!(
            "\nkernel void {name}(device const float* a [[buffer(0)]], {second}
    device float* dst [[buffer({count})]], device atomic_uint* fault [[buffer({flag})]],
    uint i [[thread_position_in_grid]]) {{
    if (i >= {cells}u) return;
    {body}
    if ((as_type<uint>(dst[i]) & 0x7f800000u) == 0x7f800000u)
        atomic_store_explicit(fault, 1u, memory_order_relaxed);
}}\n"
        ));
        kernels.push(Kernel {
            name,
            inputs: node.args.clone(),
            output,
            groups: cells.div_ceil(THREADS),
            threads: THREADS,
            bounds_groups: None,
        });
    }
    Ok(Schedule {
        kind: "elementary",
        kernels,
        source,
    })
}
