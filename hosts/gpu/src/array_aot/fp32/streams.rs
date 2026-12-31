use super::*;

// Reuse the recurrence proof. Integer input ordinals stand for specialized
// control ports here. All remaining offsets refer to an actual FP32 frame.
pub(super) fn lower(
    g: &Graph,
    root: Id,
    ports: &[(usize, Port)],
    ints: &BTreeMap<usize, u64>,
    code: &mut Code,
) -> Result<Output> {
    let mut inputs = Vec::new();
    for i in 0..ints.len() + ports.len() {
        let p = if ints.contains_key(&i) {
            Port {
                name: String::new(),
                offset: i,
                element: "u64",
                shape: vec![],
            }
        } else {
            let (_, p) = ports
                .iter()
                .find(|(j, _)| *j == i)
                .ok_or("missing stream input")?;
            Port {
                name: p.name.clone(),
                offset: p.offset,
                element: p.element,
                shape: p.shape.clone(),
            }
        };
        inputs.push(p);
    }
    let layout = Layout {
        inputs,
        input_bytes: code.buffers[0] * 4,
        output_bytes: 0,
        output_shape: [0; 2],
        element: "f32",
        workers: 1,
        scratch_bytes: 0,
        schedule: "ordered-stream",
    };
    let (p, expr) = stream::resolve_typed(g, root, &layout, 1, "f32")?;
    let (n, w) = (p.n, p.width);
    let turns = ints[&p.turns];
    require(
        n <= 1 << 20
            && ints[&p.count] == n as u64
            && turns <= 1_000_000
            && n * n * w <= 1_000_000_000_000_000usize / (turns.max(1) as usize)
            && matrix_type(g.schema(root), &[n, w])? == "f32",
        "invalid stream dimensions or count",
    )?;
    code.buffers.extend([2 * n * w, 2 * n * w, n * w]);
    let start = format!(
        "unsigned k=i%{w}*{n}+i/{w}; float x=p1[{}+i]; float velocity={}*x; p0[k]=x; p0[{}+k]=velocity;",
        p.source / 4,
        literal(p.initial as f32)?,
        n * w,
    );
    let stop = format!("p0[i]=p1[i%{w}*{n}+i/{w}];");
    let simple = |s: &str| format!("for(unsigned i=lo;i<hi;++i){{{s}}}");
    // The initial multiply is checked even when no step consumes velocity.
    // Finish writing each shard before reporting its fault to the host.
    let init_loop = simple(&format!("{start} bad |= !sane(velocity);"));
    let init = code.kernel(
        2,
        format!("bool bad=false; {init_loop} if(bad) return false;"),
        format!(
            "{start} if(!sane(velocity))atomic_fetch_or_explicit(fault,1u,memory_order_relaxed);"
        ),
    )?;
    let scalar = expr.single_stream(n, w, p.column / 4, p.scale / 4, false)?;
    let vector = expr.single_stream(n, w, p.column / 4, p.scale / 4, true)?;
    let cpu = format!(
        "unsigned i=lo; for(;i+4<=hi;i+=4){{{vector}
        if(bad) return false; }} for(;i<hi;++i){{{scalar}
        if(bad) return false; }}"
    );
    let gpu = format!("{scalar}\nif(bad)atomic_fetch_or_explicit(fault,1u,memory_order_relaxed);");
    let step = code.kernel(3, cpu, gpu)?;
    let publish = code.kernel(2, simple(&stop), stop)?;
    code.emit(n * w, init, &[1, 0])?;
    // Keep the time dimension rolled. Every destination sees the complete
    // prior snapshot, with the same ordered source fold on the two devices.
    writeln!(
        code.sequence,
        "for(unsigned t=0;t<{turns};++t)run({step},{n},{{2u-(t&1),1u+(t&1),0u}});"
    )
    .unwrap();
    code.emit(n * w, publish, &[3, 1 + turns as usize % 2])?;
    Ok((vec![n, w], "ordered-stream", 3, false))
}
