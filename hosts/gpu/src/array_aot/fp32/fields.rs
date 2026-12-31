//! Fuse field arithmetic between recurrence boundaries. Reuse whole
//! buffers only after their last read in the specialized schedule.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Field {
    Buffer(usize),
    Constant(f32),
    Binary(char, usize, usize),
    Pair(usize, usize),
    Select(usize),
    Expand(usize),
}
use Field::*;

struct Node {
    field: Field,
    len: usize,
    axes: u8,
}

struct Job {
    count: usize,
    kernel: usize,
    reads: Vec<usize>,
}

#[derive(Default)]
pub(super) struct Arena {
    nodes: Vec<Node>,
    jobs: Vec<Job>,
    pending: BTreeSet<usize>,
}

impl Arena {
    pub(super) fn len(&self, x: usize) -> usize {
        self.nodes[x].len
    }

    pub(super) fn require_finite(&mut self, id: usize) -> Result<()> {
        match self.nodes[id].field {
            // Host input validation and earlier checked stores cover buffers.
            Buffer(_) => (),
            Constant(value) => require(value.is_finite(), "nonfinite grid constant")?,
            _ => {
                self.pending.insert(id);
            }
        }
        Ok(())
    }

    pub(super) fn value(&mut self, field: Field, len: usize, axes: u8) -> Result<usize> {
        require(self.nodes.len() < 200_000, "field expression budget")?;
        let id = self.nodes.len();
        self.nodes.push(Node { field, len, axes });
        Ok(id)
    }
    pub(super) fn binary(&mut self, op: &str, a: usize, b: usize) -> Result<usize> {
        let op = match op {
            "math/add" => '+',
            "math/sub" => '-',
            "math/mul" => '*',
            _ => return Err(format!("unsupported field operation {op}")),
        };
        let (x, y) = (self.len(a), self.len(b));
        require(x == 0 || y == 0 || x == y, "mismatched field sizes")?;
        self.value(
            Binary(op, a, b),
            x.max(y),
            self.nodes[a].axes | self.nodes[b].axes,
        )
    }
    pub(super) fn pair(&mut self, a: usize, axis: usize) -> Result<usize> {
        let bit = 1 << axis;
        let axes = self.nodes[a].axes;
        let mask = if axes & bit == 0 { axes | bit } else { bit };
        self.value(Pair(a, axis), self.len(a), mask)
    }

    pub(super) fn freeze(&mut self, v: &Val, code: &mut Code) -> Result<()> {
        match v {
            Val::Array(id) => {
                self.materialize(*id, code)?;
            }
            Val::Stack(xs) => {
                for &x in xs {
                    if !matches!(self.nodes[x].field, Constant(_)) {
                        self.materialize(x, code)?;
                    }
                }
            }
            Val::Tuple(xs) | Val::Variant(_, xs) => {
                for x in xs {
                    self.freeze(x, code)?;
                }
            }
            _ => (),
        }
        Ok(())
    }

    // Cut a composition before a second pass over the same axis. A single
    // stencil then needs at most the 3 x 3 x 3 neighborhood of each input.
    fn cut(&mut self, x: usize, code: &mut Code, seen: &mut BTreeSet<usize>) -> Result<()> {
        if !seen.insert(x) {
            return Ok(());
        }
        match self.nodes[x].field {
            Pair(a, axis) if self.nodes[a].axes & (1 << axis) != 0 => {
                self.materialize(a, code)?;
            }
            Binary(_, a, b) => {
                self.cut(a, code, seen)?;
                self.cut(b, code, seen)?;
            }
            Pair(a, _) => self.cut(a, code, seen)?,
            // A selection can hide a failing unselected cell. Check all
            // lanes of the producer before narrowing its iteration space.
            Select(a) | Expand(a) => {
                self.materialize(a, code)?;
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn materialize(&mut self, x: usize, code: &mut Code) -> Result<usize> {
        if let Buffer(id) = self.nodes[x].field {
            return Ok(id);
        }
        self.cut(x, code, &mut BTreeSet::new())?;
        let count = self.len(x);
        require(
            count.is_power_of_two() && count.trailing_zeros() % 3 == 0,
            "invalid cube",
        )?;
        let n = 1usize << (count.trailing_zeros() / 3);
        let mut src = format!(
            "unsigned x=i&{},y=(i/{n})&{},z=i/{};\n",
            n - 1,
            n - 1,
            n * n
        );
        let (a, side) = if let Select(a) = self.nodes[x].field {
            src.push_str("x=x*2+1;y=y*2+1;z=z*2+1;\n");
            (a, 2 * n)
        } else {
            (x, n)
        };
        let mut e = Emitter {
            arena: self,
            side,
            src,
            reads: Vec::new(),
            memo: BTreeMap::new(),
        };
        let v = e.emit(a, [0; 3])?;
        let Emitter {
            src, reads, memo, ..
        } = e;
        // Strict +, - and * propagate every nonfinite operand. A periodic
        // shift permutes all cells. Only those operations can fuse here.
        // Select and expand already materialized their complete inputs.
        for (id, _) in memo.keys() {
            self.pending.remove(id);
        }
        self.pending.remove(&x);
        let cpu = format!(
            "for(unsigned i=lo;i<hi;++i){{\n{src}if(!sane({v}))return false; p0[i]={v};\n}}"
        );
        let gpu = format!(
            "{src}if(!sane({v}))atomic_fetch_or_explicit(fault,1u,memory_order_relaxed); p0[i]={v};"
        );
        let kernel = code.kernel(reads.len() + 1, cpu, gpu)?;
        let id = self.jobs.len() + 1;
        self.jobs.push(Job {
            count,
            kernel,
            reads,
        });
        self.nodes[x] = Node {
            field: Buffer(id),
            len: count,
            axes: 0,
        };
        Ok(id)
    }

    pub(super) fn finish(&self, result: usize, code: &mut Code) -> Result<usize> {
        require(self.pending.is_empty(), "uncovered grid finite check")?;
        let mut last = vec![0; self.jobs.len() + 1];
        for (t, job) in self.jobs.iter().enumerate() {
            for &a in &job.reads {
                last[a] = t;
            }
        }
        last[result] = self.jobs.len();
        // Slot zero holds the caller's immutable frame.
        let mut available = vec![self.jobs.len()];
        let mut slots = vec![0];
        for (t, job) in self.jobs.iter().enumerate() {
            let dst = (1..available.len())
                .find(|&i| available[i] < t && code.buffers[i] == job.count)
                .unwrap_or_else(|| {
                    code.buffers.push(job.count);
                    available.push(0);
                    available.len() - 1
                });
            slots.push(dst);
            available[dst] = last[t + 1];
            let mut ports = vec![dst];
            ports.extend(job.reads.iter().map(|&id| slots[id]));
            code.emit(job.count, job.kernel, &ports)?;
        }
        Ok(slots[result])
    }
}

struct Emitter<'a> {
    arena: &'a Arena,
    side: usize,
    src: String,
    reads: Vec<usize>,
    memo: BTreeMap<(usize, [i8; 3]), String>,
}

impl Emitter<'_> {
    fn port(&mut self, id: usize) -> usize {
        if let Some(p) = self.reads.iter().position(|&x| x == id) {
            return p + 1;
        }
        self.reads.push(id);
        self.reads.len()
    }

    fn emit(&mut self, id: usize, d: [i8; 3]) -> Result<String> {
        if let Some(v) = self.memo.get(&(id, d)) {
            return Ok(v.clone());
        }
        require(self.memo.len() < 4096, "stencil too large")?;
        let n = self.side;
        let coords = || {
            std::array::from_fn::<_, 3, _>(|axis| {
                let v = ["x", "y", "z"][axis];
                if d[axis] == 0 {
                    v.to_owned()
                } else {
                    format!("(({v}{:+})&{})", d[axis], n - 1)
                }
            })
        };
        let node = &self.arena.nodes[id];
        require(
            node.len == n * n * n || node.len == 0,
            "invalid field geometry",
        )?;
        let rhs = match node.field {
            Buffer(a) => {
                let [x, y, z] = coords();
                format!("p{}[{x}+{n}*({y}+{n}*{z})]", self.port(a))
            }
            Constant(v) => return literal(v),
            Binary(op, a, b) => format!("{} {op} {}", self.emit(a, d)?, self.emit(b, d)?),
            Pair(a, axis) => {
                let mut l = d;
                let mut r = d;
                l[axis] -= 1;
                r[axis] += 1;
                format!("{} + {}", self.emit(a, l)?, self.emit(a, r)?)
            }
            Expand(a) => {
                let Buffer(b) = self.arena.nodes[a].field else {
                    return Err("missing coarse field".into());
                };
                let [x, y, z] = coords();
                let h = n / 2;
                format!(
                    "(({x}&{y}&{z}&1)!=0 ? p{}[{x}/2+{h}*({y}/2+{h}*({z}/2))] : 0.0f)",
                    self.port(b)
                )
            }
            Select(_) => return Err("selection must end a map".into()),
        };
        let v = format!("r{}", self.memo.len());
        writeln!(self.src, "float {v}={rhs};").unwrap();
        self.memo.insert((id, d), v.clone());
        Ok(v)
    }
}
