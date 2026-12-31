//! Resolve bindings and lexical captures before selecting a physical schedule.
//! Values are shared by identity. No inlining of expression trees, inspection
//! of source spelling, or guessing operand order from input names.
use super::*;
use mech_core::{ConstantId, ExternalInteraction, ResolvedOperationContract, SchemaId, ValueData};
use mech_engine::{
    ArtifactSource, BindingDeclaration, CollectionPattern, ComprehensionDeclaration,
    ComprehensionKind, ComprehensionStep, ComprehensionValue, ControlBlock, ControlOperationBody,
    ControlParameterSource, ControlValue, ExecutableNodeBody, MatchDeclaration, MatchPattern,
    MatrixBlockRows, OperationReference, ProducerReference, SlotRole,
};

pub type Id = usize;
#[derive(Debug)]
pub enum Expr {
    Input(usize),
    Integer(u64),
    Field(u64),
    Logical(bool),
    Float(f64),
    Tag(usize),
    Parameter,
    Call(String, Vec<Id>),
    // The node's ID is the checked occurrence. Keep the exact producer
    // through graph projection, including in branch and generator scopes.
    RequireFinite(Id),
    Recur(Id),
    Match(Id, Vec<Arm>),
    Generate {
        range: Id,
        index: Id,
        filter: Option<Id>,
        value: Id,
    },
    Map {
        range: Id,
        index: Id,
        value: Id,
        rows: MatrixBlockRows,
    },
}
#[derive(Debug, PartialEq)]
pub enum Pattern {
    Tag(u32),
    Tuple,
    Bool(bool),
}
#[derive(Debug)]
pub struct Arm {
    pub pattern: Pattern,
    pub vars: Vec<Id>,
    pub guard: Option<Id>,
    pub result: Id,
}

pub struct Graph<'a> {
    art: &'a ProgramArtifact,
    nodes: Vec<Expr>,
    types: Vec<SchemaId>,
    live: Vec<bool>,
    scalar_maps: bool,
    #[cfg(test)]
    forbid_finite_lookup: Option<Id>,
}

impl<'a> Graph<'a> {
    pub fn get(&self, id: Id) -> &Expr {
        &self.nodes[id]
    }
    pub fn ty(&self, id: Id) -> &SchemaBody {
        self.schema(id).body()
    }
    pub fn schema(&self, id: Id) -> &Schema {
        self.art
            .schemas()
            .get(self.types[id])
            .expect("validated schema")
    }
    pub fn finite_input(&self, id: Id) -> Result<Id> {
        match self.get(id) {
            Expr::RequireFinite(producer) => Ok(*producer),
            _ => Err(format!("missing finite obligation at array node {id}")),
        }
    }
    pub fn args<const N: usize>(&self, id: Id, name: &str) -> Result<[Id; N]> {
        #[cfg(test)]
        if name == "core/require-finite" {
            assert_ne!(
                self.forbid_finite_lookup,
                Some(id),
                "late finite lookup at {id}"
            );
        }
        if let Expr::Call(op, values) = self.get(id)
            && op == name
            && let Ok(args) = values.as_slice().try_into()
        {
            return Ok(args);
        }
        Err(format!("expected {name} with {N} inputs"))
    }
    pub fn input(&self, id: Id) -> Result<usize> {
        match self.get(id) {
            Expr::Input(i) => Ok(*i),
            _ => Err("expected an array program input".into()),
        }
    }
    pub fn integer(&self, id: Id, value: u64) -> Result<()> {
        require(
            matches!(self.get(id),Expr::Integer(n) if *n==value),
            "unexpected loop bound",
        )
    }
    pub fn recur(&self, id: Id) -> Result<Id> {
        match self.get(id) {
            Expr::Recur(v) => Ok(*v),
            _ => Err("expected a tail call".into()),
        }
    }
    pub fn cases(&self, id: Id) -> Result<(Id, &[Arm])> {
        match self.get(id) {
            Expr::Match(x, arms) => Ok((*x, arms)),
            _ => Err("expected a match".into()),
        }
    }
    // Transposing horizontally assembled column blocks makes a map of rows.
    pub fn row_map(&self, id: Id, width: usize) -> Result<(Id, Id, Id)> {
        let (count, index, row, rows) = self.row_generator(id)?;
        require(
            rows == MatrixBlockRows::InferOrZero || rows == MatrixBlockRows::Fixed(width as u64),
            "wrong yielded block width",
        )?;
        Ok((count, index, row))
    }
    pub fn row_generator(&self, id: Id) -> Result<(Id, Id, Id, MatrixBlockRows)> {
        let [map] = self.args(id, "matrix/transpose")?;
        let Expr::Map {
            range,
            index,
            value,
            rows,
        } = *self.get(map)
        else {
            return Err("expected a single generator".into());
        };
        let [start, count] = self.args(range, "range/inclusive")?;
        self.integer(start, 1)?;
        let [row] = self.args(value, "matrix/transpose")?;
        Ok((count, index, row, rows))
    }
    fn push(&mut self, e: Expr, ty: SchemaId) -> Result<Id> {
        let budget = if self.scalar_maps { 8192 } else { 512 };
        require(
            self.nodes.len() < budget,
            "array expression budget exceeded",
        )?;
        let id = self.nodes.len();
        self.nodes.push(e);
        self.types.push(ty);
        self.live.push(false);
        Ok(id)
    }
    fn used(&mut self, id: Id) -> Id {
        self.live[id] = true;
        id
    }
    fn constant(&mut self, c: ConstantId) -> Result<Id> {
        let v = self.art.constants().get(c).ok_or("missing constant")?;
        let e = match v.data() {
            ValueData::U64(n) => Expr::Integer(*n),
            ValueData::F64(x) if !self.scalar_maps => Expr::Float(x.to_f64()),
            ValueData::F32(x) if self.scalar_maps => Expr::Float(x.to_f32().into()),
            ValueData::Id(x) if self.scalar_maps => Expr::Field(*x),
            ValueData::Bool(x) if self.scalar_maps => Expr::Logical(*x),
            ValueData::Index(i) => Expr::Tag(*i as usize),
            _ => return Err("unsupported constant in array graph".into()),
        };
        self.push(e, v.schema())
    }
    fn source(
        &mut self,
        source: ArtifactSource,
        slots: &BTreeMap<mech_core::CellSlotId, Id>,
    ) -> Result<Id> {
        match source {
            ArtifactSource::Slot(slot) => slots
                .get(&slot)
                .copied()
                .ok_or_else(|| "unresolved slot".into()),
            ArtifactSource::Constant(c) => self.constant(c),
        }
    }
    pub fn build(art: &'a ProgramArtifact) -> Result<(Self, Id)> {
        Self::resolve(art, false)
    }
    pub(super) fn resolve(art: &'a ProgramArtifact, scalar_maps: bool) -> Result<(Self, Id)> {
        require(
            art.contracts().iter().all(|c| matches!(c,
                ResolvedOperationContract::Declared(op) if op.interaction == ExternalInteraction::Pure))
                && art.requirements().is_empty()
                && art.constraints().is_empty()
                && art.compute_regions().is_empty()
                && art.slots().iter().all(|s| s.role != SlotRole::State),
            "expected pure array computation without effects or constraints",
        )?;
        let [out] = art.outputs() else {
            return Err("expected one array result".into());
        };
        let mut g = Self {
            art,
            nodes: vec![],
            types: vec![],
            live: vec![],
            scalar_maps,
            #[cfg(test)]
            forbid_finite_lookup: None,
        };
        let mut slots = BTreeMap::new();
        for (i, x) in art.inputs().iter().enumerate() {
            slots.insert(x.slot, g.push(Expr::Input(i), x.schema)?);
        }
        for node in art.nodes() {
            let mut args = vec![];
            for j in node.input_bindings.clone() {
                let BindingDeclaration::Input { source, .. } = art.bindings()[j as usize] else {
                    return Err("expected an input binding".into());
                };
                args.push(g.source(source, &slots)?);
            }
            let [BindingDeclaration::Output { target, .. }] = &art.bindings()
                [node.output_bindings.start as usize..node.output_bindings.end as usize]
            else {
                return Err("expected one node result".into());
            };
            let ty = art.slots()[target.get() as usize].schema;
            let value = match &node.body {
                ExecutableNodeBody::Operation(op) if op.requirement.is_none() => {
                    g.call(&op.operation, args, ty)?
                }
                ExecutableNodeBody::Match(m) => g.branch(m, &args, ty)?,
                ExecutableNodeBody::Comprehension(c) => g.map(c, &args, ty)?,
                _ => return Err("unsupported array control or external operation".into()),
            };
            slots.insert(*target, value);
        }
        let ProducerReference::Output { source, .. } =
            art.slots()[out.source.get() as usize].producer
        else {
            return Err("expected publication".into());
        };
        let root = g.source(source, &slots)?;
        g.used(root);
        require(
            g.nodes
                .iter()
                .enumerate()
                .all(|(i, e)| g.live[i] || matches!(e, Expr::Parameter)),
            "unused operation or input in array region",
        )?;
        Ok((g, root))
    }

    fn call(&mut self, op: &OperationReference, inputs: Vec<Id>, ty: SchemaId) -> Result<Id> {
        for &v in &inputs {
            self.used(v);
        }
        let name = op.canonical_name();
        let node = if name == "core/require-finite" {
            let [producer] = inputs[..] else {
                return Err("expected one producer for core/require-finite".into());
            };
            Expr::RequireFinite(producer)
        } else {
            Expr::Call(name, inputs)
        };
        self.push(node, ty)
    }
    fn control(&mut self, b: &ControlOperationBody, args: Vec<Id>, ty: SchemaId) -> Result<Id> {
        match b {
            ControlOperationBody::Operation { operation, .. } => self.call(operation, args, ty),
            ControlOperationBody::Comprehension(c) => self.map(c, &args, ty),
            ControlOperationBody::Match(m) => self.branch(m, &args, ty),
            ControlOperationBody::Recur(0) if args.len() == 1 => {
                let v = self.used(args[0]);
                self.push(Expr::Recur(v), ty)
            }
            _ => Err("cannot schedule this lexical control".into()),
        }
    }
    fn map(&mut self, c: &ComprehensionDeclaration, inputs: &[Id], ty: SchemaId) -> Result<Id> {
        let rows = match c.kind {
            ComprehensionKind::MatrixHorizontalBlocks { rows } => Some(rows),
            ComprehensionKind::Matrix if self.scalar_maps => None,
            _ => return Err("expected a matrix comprehension".into()),
        };
        let mut locals = Vec::new();
        let mut generator = None;
        let mut filter = None;
        let resolve = |g: &mut Self, v, locals: &[Id]| match v {
            ComprehensionValue::Constant(x) => g.constant(x),
            ComprehensionValue::Input(i) => Ok(inputs[i as usize]),
            ComprehensionValue::Local(i) => Ok(locals[i as usize]),
        };
        for step in &c.steps {
            match step {
                ComprehensionStep::Operation(o) if o.local as usize == locals.len() => {
                    let args = o
                        .inputs
                        .iter()
                        .map(|&v| resolve(self, v, &locals))
                        .collect::<Result<_>>()?;
                    locals.push(self.control(&o.body, args, o.schema)?);
                }
                ComprehensionStep::Generator {
                    source,
                    pattern: CollectionPattern::Bind { local, schema },
                } if generator.is_none() && *local as usize == locals.len() => {
                    let range = resolve(self, *source, &locals)?;
                    let index = self.push(Expr::Parameter, *schema)?;
                    generator = Some((self.used(range), index));
                    locals.push(index);
                }
                ComprehensionStep::Filter(v)
                    if rows.is_none() && generator.is_some() && filter.is_none() =>
                {
                    let condition = resolve(self, *v, &locals)?;
                    filter = Some(self.used(condition));
                }
                _ => return Err("expected a single matrix generator".into()),
            }
        }
        let (range, index) = generator.ok_or("no generator")?;
        let value = resolve(self, c.yield_value, &locals)?;
        self.used(value);
        let Some(rows) = rows else {
            return self.push(
                Expr::Generate {
                    range,
                    index,
                    filter,
                    value,
                },
                ty,
            );
        };
        self.push(
            Expr::Map {
                range,
                index,
                value,
                rows,
            },
            ty,
        )
    }

    fn branch(&mut self, m: &MatchDeclaration, args: &[Id], ty: SchemaId) -> Result<Id> {
        let subject = self.used(args[m.scrutinee as usize]);
        let captures = m
            .captures
            .iter()
            .map(|c| args[c.input as usize])
            .collect::<Vec<_>>();
        let mut arms = vec![];
        for arm in &m.arms {
            let mut vars = vec![];
            let mut bind =
                |pat: &CollectionPattern<SchemaId, mech_engine::MatchPatternValue>| -> Result<()> {
                    let CollectionPattern::Bind { local, schema } = pat else {
                        return Err("unsupported pattern".into());
                    };
                    require(*local as usize == vars.len(), "expected ordered bindings")?;
                    vars.push(self.push(Expr::Parameter, *schema)?);
                    Ok(())
                };
            let pattern = match &arm.pattern {
                MatchPattern::Literal(c) => match self.art.constants().get(*c).map(|v| v.data()) {
                    Some(ValueData::Bool(b)) => Pattern::Bool(*b),
                    _ => return Err("expected boolean pattern".into()),
                },
                MatchPattern::Structural(CollectionPattern::Tuple(fields)) => {
                    for f in fields {
                        bind(f)?;
                    }
                    Pattern::Tuple
                }
                MatchPattern::Structural(CollectionPattern::Enum {
                    ordinal,
                    payload: Some(fields),
                }) => {
                    match fields.as_ref() {
                        CollectionPattern::Tuple(items) => {
                            for f in items {
                                bind(f)?;
                            }
                        }
                        other => bind(other)?,
                    }
                    Pattern::Tag(*ordinal)
                }
                _ => return Err("unsupported array pattern".into()),
            };
            let guard = arm
                .guard
                .as_ref()
                .map(|b| self.block(b, &vars, &captures))
                .transpose()?;
            let result = self.block(&arm.body, &vars, &captures)?;
            arms.push(Arm {
                pattern,
                vars,
                guard,
                result,
            });
        }
        self.push(Expr::Match(subject, arms), ty)
    }
    fn block(&mut self, b: &ControlBlock, vars: &[Id], captures: &[Id]) -> Result<Id> {
        let params = b
            .parameters
            .iter()
            .map(|p| match p.source {
                ControlParameterSource::PatternBinding(i) => Ok(vars[i as usize]),
                ControlParameterSource::Capture(i) => Ok(captures[i as usize]),
                _ => Err("unsupported block parameter".into()),
            })
            .collect::<Result<Vec<_>>>()?;
        let mut locals = vec![];
        let resolve = |g: &mut Self, v, locals: &[Id]| match v {
            ControlValue::Constant(c) => g.constant(c),
            ControlValue::Parameter { block, ordinal } if block == b.id => {
                Ok(params[ordinal as usize])
            }
            ControlValue::Local { block, node } if block == b.id => Ok(locals[node as usize]),
            _ => Err("nonlocal reference".into()),
        };
        for op in &b.operations {
            require(
                op.node as usize == locals.len(),
                "non-dense local operation",
            )?;
            let args = op
                .inputs
                .iter()
                .map(|&v| resolve(self, v, &locals))
                .collect::<Result<_>>()?;
            locals.push(self.control(&op.body, args, op.schema)?);
        }
        let result = resolve(self, b.yield_value, &locals)?;
        Ok(self.used(result))
    }
}

#[cfg(test)]
#[path = "finite_tests.rs"]
mod finite_tests;
