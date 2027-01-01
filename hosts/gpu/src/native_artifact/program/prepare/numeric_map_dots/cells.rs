//! Closed, piecewise typed cell expressions. These source facts carry no
//! current owner, pointer, admission, scratch or publication authority.
//! The final F64 cell is the only externally visible FP observation. One
//! F64 comparison may select already evaluated expressions. Other source
//! control uses U64 predicates and every admitted arithmetic operation is total. This
//! permits result-boundary validation while retaining every source operation.
use super::*;

#[path = "domains.rs"]
mod domains;
pub(in crate::native_artifact) use domains::uniform_comparison;
use domains::{Rank, Span};

#[path = "row_prefix.rs"]
mod row_prefix;
pub(in crate::native_artifact) use row_prefix::RowPrefix;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct CellPredicate {
    pub axis: u8,
    pub op: NativeScalarOp,
    pub bound: u32,
}
impl CellPredicate {
    pub fn inverted(self) -> Self {
        use NativeScalarOp::*;
        Self {
            op: match self.op {
                U64Eq => U64Ne,
                U64Ne => U64Eq,
                U64Lt => U64Ge,
                U64Le => U64Gt,
                U64Gt => U64Le,
                U64Ge => U64Lt,
                _ => unreachable!("proved unsigned axis comparison"),
            },
            ..self
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum CellValue {
    Constant(u64),
    Capture(u32),
    Read(usize),
    Unary(NativeScalarOp, usize),
    Binary(NativeScalarOp, [usize; 2]),
    CompareSelect {
        op: NativeScalarOp,
        compared: [usize; 2],
        arms: [usize; 2],
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct CellPath {
    pub predicates: Vec<CellPredicate>,
    pub edges: Vec<(u32, u32)>,
    pub reads: Vec<Operand>,
    /// Source-ordered operations, including unused FP operations and reads.
    pub values: Vec<CellValue>,
    pub result: usize,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct CellProgram {
    pub paths: Vec<CellPath>,
}
#[derive(Clone, Copy)]
enum Tag {
    Axis(u8),
    Bound(u32),
    Known(u64),
    Span(Span),
    Bool(bool),
    Predicate(CellPredicate),
    Chain(PredicateChain),
    Float(FloatComparison),
}
// Up to four comparisons in one conjunction or disjunction. A succession
// of conditions can still express mixed Boolean expressions through the CFG.
#[derive(Clone, Copy)]
struct PredicateChain {
    tests: [Option<CellPredicate>; 4],
    conjunction: bool,
}
impl PredicateChain {
    fn derive(left: Tag, right: Tag, conjunction: bool) -> Option<Tag> {
        let terms = |tag| match tag {
            Tag::Predicate(test) => Some([Some(test), None, None, None]),
            Tag::Chain(chain) if chain.conjunction == conjunction => Some(chain.tests),
            _ => None,
        };
        if let (Tag::Bool(value), other) | (other, Tag::Bool(value)) = (left, right)
            && matches!(other, Tag::Bool(_) | Tag::Predicate(_) | Tag::Chain(_))
        {
            return Some(if value == conjunction {
                other
            } else {
                Tag::Bool(value)
            });
        }
        let mut tests = [None; 4];
        for (index, term) in terms(left)?
            .into_iter()
            .chain(terms(right)?)
            .flatten()
            .enumerate()
        {
            *tests.get_mut(index)? = Some(term);
        }
        Some(Tag::Chain(Self { tests, conjunction }))
    }

    fn inverted(self) -> Self {
        Self {
            tests: self.tests.map(|test| test.map(CellPredicate::inverted)),
            conjunction: !self.conjunction,
        }
    }

    fn paths(self) -> Vec<(bool, Vec<CellPredicate>)> {
        let mut paths = Vec::new();
        let mut prefix = Vec::new();
        // On disagreement, select the first failing conjunction term or
        // the first successful disjunction term. The windows are disjoint.
        for test in self.tests.into_iter().flatten() {
            let agree = if self.conjunction {
                test
            } else {
                test.inverted()
            };
            let mut disagreement = prefix.clone();
            disagreement.push(agree.inverted());
            paths.push((!self.conjunction, disagreement));
            prefix.push(agree);
        }
        paths.push((self.conjunction, prefix));
        paths
    }
}
#[derive(Clone, Copy, Eq, PartialEq)]
struct FloatComparison {
    op: NativeScalarOp,
    operands: [u32; 2],
    inverted: bool,
}
impl FloatComparison {
    fn inverted(self) -> Self {
        Self {
            inverted: !self.inverted,
            ..self
        }
    }
}
#[derive(Clone, Copy)]
struct FloatChoice {
    test: FloatComparison,
    truth: bool,
    prefix_sites: usize,
}
#[derive(Clone, Copy)]
struct SelectedPrefix {
    choice: FloatChoice,
    values: usize,
    reads: usize,
    compared: [usize; 2],
}
struct ClosedPath {
    cell: CellPath,
    choice: Option<SelectedPrefix>,
}
#[derive(Clone)]
struct Path {
    at: u32,
    sites: Vec<u32>,
    tags: BTreeMap<u32, Tag>,
    predicates: Vec<CellPredicate>,
    edges: Vec<(u32, u32)>,
    total: BTreeSet<u32>,
    choice: Option<FloatChoice>,
}
fn comparison(op: NativeScalarOp, reverse: bool) -> Option<NativeScalarOp> {
    use NativeScalarOp::*;
    Some(match (op, reverse) {
        (U64Eq, _) => U64Eq,
        (U64Ne, _) => U64Ne,
        (U64Lt, false) | (U64Gt, true) => U64Lt,
        (U64Le, false) | (U64Ge, true) => U64Le,
        (U64Gt, false) | (U64Lt, true) => U64Gt,
        (U64Ge, false) | (U64Le, true) => U64Ge,
        _ => return None,
    })
}
/// Evaluate only total integer operations in a specialized cell inventory.
fn known_binary(op: NativeScalarOp, a: u64, b: u64) -> Option<Tag> {
    use NativeScalarOp::*;
    Some(match op {
        U64Add => Tag::Known(a.checked_add(b)?),
        U64Sub => Tag::Known(a.checked_sub(b)?),
        U64Mul => Tag::Known(a.checked_mul(b)?),
        U64Div => Tag::Known(a.checked_div(b)?),
        U64Rem => Tag::Known(a.checked_rem(b)?),
        U64Eq => Tag::Bool(a == b),
        U64Ne => Tag::Bool(a != b),
        U64Lt => Tag::Bool(a < b),
        U64Le => Tag::Bool(a <= b),
        U64Gt => Tag::Bool(a > b),
        U64Ge => Tag::Bool(a >= b),
        _ => return None,
    })
}

impl Path {
    fn normalize(&self, tag: Tag) -> Tag {
        if let Tag::Predicate(p) = tag {
            if self.predicates.contains(&p) {
                return Tag::Bool(true);
            }
            if self.predicates.contains(&p.inverted()) {
                return Tag::Bool(false);
            }
        }
        if let Tag::Float(test) = tag
            && let Some(choice) = self
                .choice
                .filter(|choice| choice.test.op == test.op && choice.test.operands == test.operands)
        {
            return Tag::Bool(choice.truth != test.inverted);
        }
        tag
    }
    fn tag(&self, id: u32) -> Option<Tag> {
        self.tags.get(&id).copied().map(|t| self.normalize(t))
    }
    fn scalar(&mut self, site: u32, action: &Action) {
        use NativeScalarOp::*;
        match action {
            Action::Scalar(Scalar::Copy { source, output }) => {
                let tag = self.tag(source.get());
                self.tags.remove(&output.get());
                if let Some(tag) = tag {
                    self.tags.insert(output.get(), tag);
                }
                self.total.insert(site);
            }
            Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) => {
                let tags = operands
                    .iter()
                    .map(|v| self.tag(v.get()))
                    .collect::<Option<Vec<_>>>();
                let float = match (*op, operands.as_ref()) {
                    (F64Eq | F64Ne | F64Lt | F64Le | F64Gt | F64Ge, [a, b]) => {
                        Some(Tag::Float(FloatComparison {
                            op: *op,
                            operands: [a.get(), b.get()],
                            inverted: false,
                        }))
                    }
                    _ => None,
                };
                let tag = float.or_else(|| {
                    tags.as_deref().and_then(|tags| {
                        Some(match (*op, tags) {
                            (BoolNot, [Tag::Bool(v)]) => Tag::Bool(!v),
                            (BoolNot, [Tag::Predicate(p)]) => Tag::Predicate(p.inverted()),
                            (BoolNot, [Tag::Chain(chain)]) => Tag::Chain(chain.inverted()),
                            (BoolAnd | BoolOr, [left, right]) => {
                                PredicateChain::derive(*left, *right, *op == BoolAnd)?
                            }
                            (BoolNot, [Tag::Float(p)]) => Tag::Float(p.inverted()),
                            (BoolEq | BoolNe, [Tag::Bool(a), Tag::Bool(b)]) => {
                                Tag::Bool((a == b) == (*op == BoolEq))
                            }
                            (
                                BoolEq | BoolNe,
                                [Tag::Predicate(p), Tag::Bool(v)]
                                | [Tag::Bool(v), Tag::Predicate(p)],
                            ) => Tag::Predicate(if *v == (*op == BoolEq) {
                                *p
                            } else {
                                p.inverted()
                            }),
                            (
                                BoolEq | BoolNe,
                                [Tag::Chain(chain), Tag::Bool(v)]
                                | [Tag::Bool(v), Tag::Chain(chain)],
                            ) => Tag::Chain(if *v == (*op == BoolEq) {
                                *chain
                            } else {
                                chain.inverted()
                            }),
                            (
                                BoolEq | BoolNe,
                                [Tag::Float(p), Tag::Bool(v)] | [Tag::Bool(v), Tag::Float(p)],
                            ) => Tag::Float(if *v == (*op == BoolEq) {
                                *p
                            } else {
                                p.inverted()
                            }),
                            (op, [a @ Tag::Span(_), b] | [a, b @ Tag::Span(_)]) => {
                                Span::binary(op, *a, *b)?
                            }
                            (op, [Tag::Known(a), Tag::Known(b)]) => known_binary(op, *a, *b)?,
                            (op, [Tag::Axis(axis), Tag::Bound(bound)]) => {
                                Tag::Predicate(CellPredicate {
                                    axis: *axis,
                                    bound: *bound,
                                    op: comparison(op, false)?,
                                })
                            }
                            (op, [Tag::Bound(bound), Tag::Axis(axis)]) => {
                                Tag::Predicate(CellPredicate {
                                    axis: *axis,
                                    bound: *bound,
                                    op: comparison(op, true)?,
                                })
                            }
                            _ => return None,
                        })
                    })
                });
                self.tags.remove(&output.get());
                if let Some(tag) = tag {
                    self.tags.insert(output.get(), self.normalize(tag));
                    self.total.insert(site);
                }
            }
            Action::LibraryCall { output, .. } => {
                self.tags.remove(&output.get());
            }
            _ => {}
        }
    }
    fn condition(&self, term: Term) -> Option<(Tag, u32, u32)> {
        match term {
            Term::Branch { condition, yes, no } => Some((self.tag(condition.get())?, yes, no)),
            Term::LiteralBranch {
                left,
                right,
                yes,
                no,
            } => {
                let tag = match (self.tag(left.get())?, self.tag(right.get())?) {
                    (Tag::Bool(a), Tag::Bool(b)) => Tag::Bool(a == b),
                    (Tag::Known(a), Tag::Known(b)) => Tag::Bool(a == b),
                    (a @ Tag::Span(_), b) | (a, b @ Tag::Span(_)) => {
                        Span::binary(NativeScalarOp::U64Eq, a, b)?
                    }
                    (Tag::Predicate(p), Tag::Bool(v)) | (Tag::Bool(v), Tag::Predicate(p)) => {
                        Tag::Predicate(if v { p } else { p.inverted() })
                    }
                    (Tag::Chain(chain), Tag::Bool(v)) | (Tag::Bool(v), Tag::Chain(chain)) => {
                        Tag::Chain(if v { chain } else { chain.inverted() })
                    }
                    (Tag::Float(p), Tag::Bool(v)) | (Tag::Bool(v), Tag::Float(p)) => {
                        Tag::Float(if v { p } else { p.inverted() })
                    }
                    _ => return None,
                };
                Some((self.normalize(tag), yes, no))
            }
            _ => None,
        }
    }
}
struct Expression<'a> {
    source: affine::Builder<'a>,
    nodes: BTreeMap<u32, usize>,
    values: Vec<CellValue>,
    reads: Vec<Operand>,
}
impl Expression<'_> {
    fn value(&mut self, value: u32, depth: usize) -> Option<usize> {
        if depth > 32
            || self.source.plan.values().get(value as usize)?.scalar_kind()
                != Some(NativeScalarKind::F64)
        {
            return None;
        }
        if let Some(&at) = self.nodes.get(&value) {
            return Some(at);
        }
        let node = if let Some(entry) = self
            .source
            .plan
            .constants()
            .iter()
            .find(|v| v.value().get() == value)
        {
            let mech_core::ValueData::F64(bits) = entry.constant().data() else {
                return None;
            };
            CellValue::Constant(bits.bits())
        } else if self.source.region.captures.contains(&value) {
            CellValue::Capture(value)
        } else {
            let &(site, action) = self.source.definitions.get(&value)?;
            self.source.used.insert(site);
            match action {
                Action::Scalar(Scalar::Copy { source, .. }) => {
                    let at = self.value(source.get(), depth + 1)?;
                    self.nodes.insert(value, at);
                    return Some(at);
                }
                Action::LibraryCall { .. } => {
                    let operand = self.source.read(value, depth + 1)?;
                    let at = self.reads.len();
                    self.reads.push(operand);
                    CellValue::Read(at)
                }
                Action::Scalar(Scalar::Primitive { op, operands, .. }) => {
                    use NativeScalarOp::*;
                    match (*op, &operands[..]) {
                        (F64Neg | F64Sqrt, [a]) => {
                            CellValue::Unary(*op, self.value(a.get(), depth + 1)?)
                        }
                        (F64Add | F64Sub | F64Mul | F64Div, [a, b]) => CellValue::Binary(
                            *op,
                            [
                                self.value(a.get(), depth + 1)?,
                                self.value(b.get(), depth + 1)?,
                            ],
                        ),
                        _ => return None,
                    }
                }
                _ => return None,
            }
        };
        let at = self.values.len();
        self.values.push(node);
        self.nodes.insert(value, at);
        Some(at)
    }
}
fn expression(plan: &Plan, region: &Region, path: &Path) -> Option<ClosedPath> {
    let mut selected = region.clone();
    selected.body = path.sites.clone();
    let mut e = Expression {
        source: affine::Builder::new(
            plan,
            &selected,
            region.rectangle.as_ref().map(|r| r.inner_element),
        )?,
        nodes: BTreeMap::new(),
        values: Vec::new(),
        reads: Vec::new(),
    };
    let owner_collection = region
        .rectangle
        .as_ref()
        .map_or(region.collection, |r| r.inner_collection);
    let mut pushed = false;
    let mut prefix = None;
    for (ordinal, &site) in path.sites.iter().enumerate() {
        if let Some(choice) = path.choice.filter(|choice| choice.prefix_sites == ordinal) {
            let [a, b] = choice.test.operands;
            let compared = [e.value(a, 0)?, e.value(b, 0)?];
            if e.source
                .used
                .iter()
                .any(|used| !path.sites[..ordinal].contains(used))
            {
                return None;
            }
            prefix = Some(SelectedPrefix {
                choice,
                compared,
                values: e.values.len(),
                reads: e.reads.len(),
            });
        }
        match plan.blocks().get(site as usize)?.action() {
            Action::LibraryCall { output, .. }
            | Action::Scalar(Scalar::Primitive { output, .. })
                if plan.values().get(output.get() as usize)?.scalar_kind()
                    == Some(NativeScalarKind::F64) =>
            {
                e.value(output.get(), 0)?;
            }
            Action::CollectionPush { collection, value } => {
                if pushed || *collection != owner_collection || value.get() != region.result {
                    return None;
                }
                e.value(value.get(), 0)?;
                pushed = true;
            }
            _ => {}
        }
    }
    let result = e.value(region.result, 0)?;
    // A complete source closure is mandatory: unused checked integer work,
    // hidden library calls, allocations and effects cannot disappear.
    for &site in &path.sites {
        match plan.blocks().get(site as usize)?.action() {
            Action::Scalar(Scalar::None)
            | Action::CollectionElement { .. }
            | Action::CollectionPush { .. } => {}
            Action::Scalar(Scalar::Copy { .. } | Scalar::Primitive { .. })
            | Action::LibraryCall { .. }
                if path.total.contains(&site) || e.source.used.contains(&site) => {}
            _ => return None,
        }
    }
    (pushed && prefix.is_some() == path.choice.is_some()).then_some(ClosedPath {
        cell: CellPath {
            predicates: path.predicates.clone(),
            edges: path.edges.clone(),
            reads: e.reads,
            values: e.values,
            result,
        },
        choice: prefix,
    })
}
/// A branch may reuse a different already evaluated value. The only reads
/// omitted in its suffix repeat the same checked load and expression.
fn use_prefix_value(cell: &CellPath, choice: SelectedPrefix) -> Option<usize> {
    let prefix = cell.values.get(..choice.values)?;
    let reads = cell.reads.get(..choice.reads)?;
    let mut equivalents: Vec<_> = (0..prefix.len()).collect();
    for value in cell.values.get(prefix.len()..)? {
        let normalized = match *value {
            CellValue::Read(index) => CellValue::Read(
                reads
                    .iter()
                    .position(|read| Some(read) == cell.reads.get(index))?,
            ),
            CellValue::Unary(op, a) => CellValue::Unary(op, *equivalents.get(a)?),
            CellValue::Binary(op, [a, b]) => {
                CellValue::Binary(op, [*equivalents.get(a)?, *equivalents.get(b)?])
            }
            CellValue::Constant(_) | CellValue::Capture(_) => value.clone(),
            CellValue::CompareSelect { .. } => return None,
        };
        equivalents.push(prefix.iter().position(|v| *v == normalized)?);
    }
    equivalents.get(cell.result).copied()
}

fn combine_float_choice(paths: Vec<ClosedPath>) -> Option<CellPath> {
    let [first, second] = <[ClosedPath; 2]>::try_from(paths).ok()?;
    let a = first.choice?;
    let b = second.choice?;
    if a.choice.truth == b.choice.truth
        || a.choice.test != b.choice.test
        || a.compared != b.compared
        || a.values != b.values
        || a.reads != b.reads
        || first.cell.values.get(..a.values)? != second.cell.values.get(..b.values)?
        || first.cell.reads.get(..a.reads)? != second.cell.reads.get(..b.reads)?
    {
        return None;
    }
    let mut arms = [
        use_prefix_value(&first.cell, a)?,
        use_prefix_value(&second.cell, b)?,
    ];
    if !a.choice.truth {
        arms.swap(0, 1);
    }
    let mut cell = first.cell;
    cell.values.truncate(a.values);
    cell.reads.truncate(a.reads);
    cell.edges.truncate(
        cell.edges
            .iter()
            .zip(second.cell.edges)
            .take_while(|(first, second)| **first == *second)
            .count(),
    );
    cell.result = cell.values.len();
    cell.values.push(CellValue::CompareSelect {
        op: a.choice.test.op,
        compared: a.compared,
        arms,
    });
    Some(cell)
}

/// Two complementary row spans copy current cells from distinct map arms.
#[derive(Clone, Copy)]
pub(in crate::native_artifact) struct RowSelection {
    pub prefix: usize,
    pub suffix: usize,
    pub includes_diagonal: bool,
}

impl RowSelection {
    pub fn derive(plan: &Plan, region: &Region) -> Option<Self> {
        if region.reads.len() != 2 {
            return None;
        }
        let row = region.rectangle.as_ref()?.inner_element;
        let [a, b] = <[CellPath; 2]>::try_from(
            CellProgram::derive_with_row_bound(plan, region, true)?.paths,
        )
        .ok()?;
        let arm = |path: &CellPath| {
            let ([predicate], [read], [CellValue::Read(0)]) = (
                path.predicates.as_slice(),
                path.reads.as_slice(),
                path.values.as_slice(),
            ) else {
                return None;
            };
            let [r, c] = read.indices.as_slice() else {
                return None;
            };
            (path.result == 0
                && predicate.axis == 0
                && predicate.bound == row
                && r.expr == Expr::Coordinate(1)
                && c.expr == Expr::Coordinate(0)
                && region.matrices.get(read.matrix)?.width == 8)
                .then_some((predicate.op, read.matrix))
        };
        let (a_op, a_matrix) = arm(&a)?;
        let (b_op, b_matrix) = arm(&b)?;
        use NativeScalarOp::*;
        let (prefix, suffix, includes_diagonal) = match (a_op, b_op) {
            (U64Le, U64Gt) => (a_matrix, b_matrix, true),
            (U64Lt, U64Ge) => (a_matrix, b_matrix, false),
            (U64Gt, U64Le) => (b_matrix, a_matrix, true),
            (U64Ge, U64Lt) => (b_matrix, a_matrix, false),
            _ => return None,
        };
        Some(Self {
            prefix,
            suffix,
            includes_diagonal,
        })
    }
}

/// Layout of a one-based square map derived entirely from its source arms.
#[cfg(feature = "canonical-native-program")]
#[derive(Clone, Copy)]
pub(in crate::native_artifact) enum TriangleStorage {
    UnitUpper { transposed: bool },
    Reflected { lower: bool },
}

#[cfg(feature = "canonical-native-program")]
#[derive(Clone, Copy)]
pub(in crate::native_artifact) struct TriangleMap {
    pub matrix: usize,
    pub storage: TriangleStorage,
}

#[cfg(feature = "canonical-native-program")]
impl TriangleMap {
    pub fn derive(plan: &Plan, region: &Region) -> Option<Self> {
        use NativeScalarOp::*;
        use std::cmp::Ordering::{Equal, Greater, Less};

        let row = region.rectangle.as_ref()?.inner_element;
        let program = CellProgram::derive_with_row_bound(plan, region, true)?;
        if program.paths.iter().any(|path| {
            path.predicates
                .iter()
                .any(|test| test.axis != 0 || test.bound != row)
        }) {
            return None;
        }
        let arm = |relation| {
            let mut paths = program.paths.iter().filter(|path| {
                path.predicates.iter().all(|test| match test.op {
                    U64Lt => relation == Less,
                    U64Le => relation != Greater,
                    U64Eq => relation == Equal,
                    U64Ne => relation != Equal,
                    U64Ge => relation != Less,
                    U64Gt => relation == Greater,
                    _ => false,
                })
            });
            let path = paths.next()?;
            (path.result == 0 && paths.next().is_none()).then_some(path)
        };
        let read = |path: &CellPath| {
            let [read] = path.reads.as_slice() else {
                return None;
            };
            let [r, c] = read.indices.as_slice() else {
                return None;
            };
            if path.values != [CellValue::Read(0)] || region.matrices.get(read.matrix)?.width != 8 {
                return None;
            }
            let transposed = match (&r.expr, &c.expr) {
                (Expr::Coordinate(0), Expr::Coordinate(1)) => true,
                (Expr::Coordinate(1), Expr::Coordinate(0)) => false,
                _ => return None,
            };
            Some((read.matrix, transposed))
        };
        let below = arm(Less)?;
        let diagonal = arm(Equal)?;
        let above = arm(Greater)?;
        let (matrix, transposed) = read(above)?;
        if below.values == [CellValue::Constant(0)]
            && diagonal.values == [CellValue::Constant(1.0f64.to_bits())]
            && below.reads.is_empty()
            && diagonal.reads.is_empty()
        {
            return Some(Self {
                matrix,
                storage: TriangleStorage::UnitUpper { transposed },
            });
        }
        let (prefix, prefix_transposed) = read(below)?;
        let (diagonal, _) = read(diagonal)?;
        let root = region.matrices.get(matrix)?.value;
        if prefix_transposed == transposed
            || region.matrices.get(prefix)?.value != root
            || region.matrices.get(diagonal)?.value != root
        {
            return None;
        }
        Some(Self {
            matrix,
            storage: TriangleStorage::Reflected { lower: transposed },
        })
    }
}

#[path = "partition.rs"]
mod partition;

/// Disjoint rectangles at a constant row pitch with one numerical recipe.
pub(in crate::native_artifact) struct FixedCellWindow {
    pub start: [u64; 2],
    pub count: [u64; 2],
    pub pitch: u64,
    pub repetitions: u64,
    pub path: CellPath,
}

/// Fixed cells whose selectors are determined by their coordinates and
/// literals and independently checked runtime extents.
pub(in crate::native_artifact) struct FixedCellWindows {
    pub bindings: Vec<(u32, u64)>,
    pub columns: u64,
    pub windows: Vec<FixedCellWindow>,
}

impl FixedCellWindows {
    pub fn derive(plan: &Plan, region: &Region, extents: [u64; 2], target: usize) -> Option<Self> {
        // The proof budget applies to selector regions, independent of volume.
        if !region.range
            || region.reduction.is_some()
            || !region.nested.is_empty()
            || region.output_width != 8
            || region.matrices.get(target)?.width != 8
            || extents.contains(&0)
            || extents[0].checked_mul(extents[1])?.checked_mul(8)? > isize::MAX as u64
        {
            return None;
        }
        let (rows, columns, bindings, iteration) = if let Some(rectangle) = &region.rectangle {
            let [1, _, inner_rows] = rectangle.fixed()? else {
                return None;
            };
            let [rows, columns] = extents;
            if region.transpose.is_some() || inner_rows != rows {
                return None;
            }
            let mut bindings = BTreeMap::new();
            for (axis, extent) in [(rectangle.inner_element, rows), (region.element, columns)] {
                if let Some(id) = boundary_binding(plan, region, axis) {
                    if bindings.insert(id, extent).is_some_and(|old| old != extent) {
                        return None;
                    }
                }
            }
            periodic_extents(plan, region, rectangle.inner_element, rows, &mut bindings)?;
            (
                rows,
                columns,
                bindings.into_iter().collect::<Vec<_>>(),
                rectangle.inner_iteration,
            )
        } else {
            // A vector transpose keeps its complete physical element order.
            let columns = match (extents, region.transpose.is_some()) {
                ([1, count], false) | ([count, 1], true) => count,
                _ => return None,
            };
            (
                1,
                columns,
                vec![(boundary_binding(plan, region, region.element)?, columns)],
                region.iteration,
            )
        };
        if bindings.is_empty()
            && !region.body.iter().any(|&site| {
                matches!(
                    plan.blocks()[site as usize].terminator(),
                    Terminator::Scalar(Term::Branch { .. } | Term::LiteralBranch { .. })
                )
            })
        {
            return None;
        }
        let latch = plan.iterations().get(iteration as usize)?.as_ref().latch();
        let mut tags = bindings
            .iter()
            .map(|&(value, extent)| (value, Tag::Known(extent)))
            .collect::<BTreeMap<_, _>>();
        for c in plan.constants() {
            let tag = match c.constant().data() {
                mech_core::ValueData::Bool(v) => Tag::Bool(*v),
                mech_core::ValueData::U64(v) => Tag::Known(*v),
                _ => continue,
            };
            tags.insert(c.value().get(), tag);
        }
        let target_cell = |read: &Operand| {
            if read.matrix != target {
                return false;
            }
            match (region.rectangle.is_some(), read.indices.as_slice()) {
                (true, [row, col]) => {
                    row.expr == Expr::Coordinate(1) && col.expr == Expr::Coordinate(0)
                }
                (false, [linear]) => linear.expr == Expr::Coordinate(0),
                _ => false,
            }
        };
        let merged = partition::partition(
            plan,
            region,
            latch,
            &tags,
            [rows, columns],
            target,
            target_cell,
        )?;
        if bindings.is_empty()
            && matches!(merged.as_slice(), [window] if window.count == [columns, rows])
        {
            return None;
        }
        (merged.len() <= 16).then_some(Self {
            bindings,
            columns,
            windows: merged,
        })
    }
}

/// A flattened axis has whole periods. The period can be a literal,
/// an independently guarded axis extent or a captured stride in the
/// last-plane offset (planes - 1) * stride. Never assume a square grid.
/// The multiplication only suggests a candidate. Its value must divide
/// the physical span and the actual capture is guarded before any store.
/// Every reached index is subsequently checked against its own view.
fn periodic_extents(
    plan: &Plan,
    region: &Region,
    coordinate: u32,
    rows: u64,
    bindings: &mut BTreeMap<u32, u64>,
) -> Option<()> {
    for &site in &region.body {
        let Action::Scalar(Scalar::Primitive {
            op: NativeScalarOp::U64Rem,
            operands,
            ..
        }) = plan.blocks().get(site as usize)?.action()
        else {
            continue;
        };
        let [axis, modulus] = operands.as_ref() else {
            return None;
        };
        if axis.get() != coordinate {
            continue;
        }
        let id = modulus.get();
        let extent = if let Some(n) = constant(plan, id).or_else(|| bindings.get(&id).copied()) {
            n
        } else {
            if !region.captures.contains(&id) {
                return None;
            }
            let mut pitches = BTreeSet::new();
            for &at in &region.body {
                let Action::Scalar(Scalar::Primitive {
                    op: NativeScalarOp::U64Mul,
                    operands,
                    ..
                }) = plan.blocks().get(at as usize)?.action()
                else {
                    continue;
                };
                let [left, right] = operands.as_ref() else {
                    return None;
                };
                let other = if left.get() == id {
                    right
                } else if right.get() == id {
                    left
                } else {
                    continue;
                };
                let Some(last) = constant(plan, other.get()) else {
                    continue;
                };
                let planes = last.checked_add(1)?;
                if planes > 1 && rows % planes == 0 {
                    pitches.insert(rows / planes);
                }
            }
            if pitches.len() != 1 {
                return None;
            }
            let pitch = pitches.pop_first()?;
            bindings.insert(id, pitch);
            pitch
        };
        if extent == 0 || rows % extent != 0 {
            return None;
        }
    }
    Some(())
}

/// Compare one coordinate against its first cell and one captured end.
fn boundary_binding(plan: &Plan, region: &Region, coordinate: u32) -> Option<u32> {
    let bounds = region.body.iter().filter_map(|&site| {
        let Action::Scalar(Scalar::Primitive {
            op: NativeScalarOp::U64Eq,
            operands,
            ..
        }) = plan.blocks().get(site as usize)?.action()
        else {
            return None;
        };
        let [left, right] = operands.as_ref() else {
            return None;
        };
        if left.get() == coordinate {
            Some(right.get())
        } else if right.get() == coordinate {
            Some(left.get())
        } else {
            None
        }
    });
    if !bounds.clone().any(|bound| constant(plan, bound) == Some(1)) {
        return None;
    }
    let mut captures =
        bounds.filter(|&bound| region.captures.contains(&bound) && constant(plan, bound).is_none());
    let binding = captures.next()?;
    captures.all(|other| other == binding).then_some(binding)
}

/// Every reached operation must close over the same rules as an ordinary
/// cell path. Every decision must be uniform throughout the guarded box.
fn fixed_path(
    plan: &Plan,
    region: &Region,
    latch: u32,
    tags: BTreeMap<u32, Tag>,
) -> Option<CellPath> {
    let (path, _) = trace_fixed(plan, region, latch, tags, None)?;
    Some(expression(plan, region, &path)?.cell)
}

fn trace_fixed(
    plan: &Plan,
    region: &Region,
    latch: u32,
    tags: BTreeMap<u32, Tag>,
    fold: Option<&crate::native_artifact::program::prepare::numeric_maps::nested::Reduction>,
) -> Option<(Path, bool)> {
    let mut summarized = false;
    let mut path = Path {
        at: *region.body.first()?,
        sites: Vec::new(),
        tags,
        predicates: Vec::new(),
        edges: Vec::new(),
        total: BTreeSet::new(),
        choice: None,
    };
    while path.at != latch {
        let site = path.at;
        if !region.body.contains(&site) || path.sites.contains(&site) {
            return None;
        }
        if let Some(fold) = fold.filter(|fold| fold.source.entry == site) {
            if summarized {
                return None;
            }
            summarized = true;
            path.at = fold.source.after;
            continue;
        }
        path.sites.push(site);
        let block = plan.blocks().get(site as usize)?;
        path.scalar(site, block.action());
        path.at = match block.terminator() {
            Terminator::Scalar(Term::Jump(to)) => to,
            Terminator::Scalar(term) => {
                let (Tag::Bool(value), yes, no) = path.condition(term)? else {
                    return None;
                };
                if value { yes } else { no }
            }
            _ => return None,
        };
    }
    Some((path, summarized))
}

impl CellProgram {
    pub fn derive(plan: &Plan, region: &Region) -> Option<Self> {
        Self::derive_with_row_bound(plan, region, false)
    }

    fn derive_with_row_bound(plan: &Plan, region: &Region, row_bound: bool) -> Option<Self> {
        if !region.range
            || region.reduction.is_some()
            || !region.nested.is_empty()
            || region.output_width != 8
            || region.body.is_empty()
            || region.body.len() > 256
            || plan.values().get(region.result as usize)?.scalar_kind()
                != Some(NativeScalarKind::F64)
        {
            return None;
        }
        let latch = plan
            .iterations()
            .get(
                region
                    .rectangle
                    .as_ref()
                    .map_or(region.iteration, |r| r.inner_iteration) as usize,
            )?
            .as_ref()
            .latch();
        let mut tags = BTreeMap::from([(region.element, Tag::Axis(0))]);
        if let Some(r) = &region.rectangle {
            let tag = if row_bound {
                Tag::Bound(r.inner_element)
            } else {
                Tag::Axis(1)
            };
            tags.insert(r.inner_element, tag);
        }
        for &id in &region.captures {
            if plan.values().get(id as usize)?.scalar_kind() == Some(NativeScalarKind::U64) {
                tags.insert(id, Tag::Bound(id));
            }
        }
        for c in plan.constants() {
            match c.constant().data() {
                mech_core::ValueData::Bool(v) => {
                    tags.insert(c.value().get(), Tag::Bool(*v));
                }
                mech_core::ValueData::U64(_) => {
                    tags.insert(c.value().get(), Tag::Bound(c.value().get()));
                }
                _ => {}
            }
        }
        let mut pending = vec![Path {
            at: region.body[0],
            sites: Vec::new(),
            tags,
            predicates: Vec::new(),
            edges: Vec::new(),
            total: BTreeSet::new(),
            choice: None,
        }];
        let mut paths = Vec::new();
        let mut covered = BTreeSet::new();
        while let Some(mut path) = pending.pop() {
            loop {
                if path.at == latch {
                    let closed = expression(plan, region, &path)?;
                    covered.extend(path.sites);
                    paths.push(closed);
                    break;
                }
                if !region.body.contains(&path.at) || path.sites.contains(&path.at) {
                    return None;
                }
                let site = path.at;
                path.sites.push(site);
                let block = plan.blocks().get(site as usize)?;
                path.scalar(site, block.action());
                match block.terminator() {
                    Terminator::Scalar(Term::Jump(to)) => path.at = to,
                    Terminator::Scalar(term) => {
                        let (condition, yes, no) = path.condition(term)?;
                        match condition {
                            Tag::Bool(v) => {
                                path.at = if v { yes } else { no };
                                path.edges.push((site, path.at));
                            }
                            Tag::Float(test) => {
                                if path.choice.is_some()
                                    || !path.predicates.is_empty()
                                    || !pending.is_empty()
                                    || !paths.is_empty()
                                {
                                    return None;
                                }
                                let mut other = path.clone();
                                let yes_truth = !test.inverted;
                                let test = FloatComparison {
                                    inverted: false,
                                    ..test
                                };
                                path.choice = Some(FloatChoice {
                                    test,
                                    truth: yes_truth,
                                    prefix_sites: path.sites.len(),
                                });
                                other.choice = Some(FloatChoice {
                                    truth: !yes_truth,
                                    ..path.choice.unwrap()
                                });
                                other.at = no;
                                other.edges.push((site, no));
                                pending.push(other);
                                path.at = yes;
                                path.edges.push((site, yes));
                            }
                            Tag::Chain(chain) => {
                                if path.choice.is_some() {
                                    return None;
                                }
                                for (truth, predicates) in chain.paths() {
                                    let mut branch = path.clone();
                                    let mut reachable = true;
                                    for predicate in predicates {
                                        match branch.normalize(Tag::Predicate(predicate)) {
                                            Tag::Bool(false) => {
                                                reachable = false;
                                                break;
                                            }
                                            Tag::Bool(true) => {}
                                            _ => branch.predicates.push(predicate),
                                        }
                                    }
                                    if reachable {
                                        if branch.predicates.len() > 4
                                            || pending.len() + paths.len() >= 8
                                        {
                                            return None;
                                        }
                                        branch.at = if truth { yes } else { no };
                                        branch.edges.push((site, branch.at));
                                        pending.push(branch);
                                    }
                                }
                                break;
                            }
                            Tag::Predicate(p) => {
                                if path.choice.is_some()
                                    || path.predicates.len() >= 4
                                    || pending.len() + paths.len() >= 7
                                {
                                    return None;
                                }
                                let mut other = path.clone();
                                other.predicates.push(p.inverted());
                                other.at = no;
                                other.edges.push((site, no));
                                pending.push(other);
                                path.predicates.push(p);
                                path.at = yes;
                                path.edges.push((site, yes));
                            }
                            _ => return None,
                        }
                    }
                    _ => return None,
                }
            }
        }
        for &site in &region.body {
            if !covered.contains(&site) {
                let b = plan.blocks().get(site as usize)?;
                if !matches!(b.action(), Action::Scalar(Scalar::None))
                    || b.terminator() != Terminator::Scalar(Term::Reject)
                {
                    return None;
                }
            }
        }
        let paths = if paths.iter().any(|path| path.choice.is_some()) {
            vec![combine_float_choice(paths)?]
        } else {
            paths.into_iter().map(|path| path.cell).collect()
        };
        (!paths.is_empty()).then_some(Self { paths })
    }
}
#[cfg(test)]
#[path = "cell_tests.rs"]
mod tests;
