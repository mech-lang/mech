//! Compiler terms for checking and specialization. Only the resident graph
//! crosses the bytecode boundary.
use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Statement {
    pub line: usize,
    pub form: Form,
    /// The receiving boundary for a binding or expression statement.
    /// Owned by the checked body, so two specializations never share a kind.
    pub checked: Site<CheckedValue>,
}

impl Statement {
    pub(super) fn passthrough(&self) -> Option<&Expr> {
        match &self.form {
            Form::Evaluate(expr)
            | Form::Define {
                value: expr,
                annotation: None,
                ..
            } => Some(expr),
            _ => None,
        }
    }

    /// Authored activation alternatives own their trigger and captures
    /// directly. A block of ordinary statements shares one event region.
    pub(crate) fn dispatches_event(&self) -> bool {
        self.activation_arms().is_some()
    }

    pub(crate) fn activation_arms(&self) -> Option<&[Arm]> {
        match &self.form {
            Form::Evaluate(Expr::Match(_, arms, site)) if site.is_activation() => Some(arms),
            _ => None,
        }
    }

    /// A document statement may borrow the preceding result for one
    /// expression. Never introduce a second owner, callable or authority.
    pub(crate) fn accepts_answer(&self, kind: &Kind) -> bool {
        !kind.affine()
            && !kind.has_nominal_payload()
            && !stores_context(kind)
            && !matches!(kind, Kind::Function(_))
            && !self.definitions().any(|(name, ..)| name == "ans")
    }

    /// Names introduced by this statement, in source order. The producer
    /// of a destructuring statement is never itself a declaration.
    pub(crate) fn definitions(&self) -> impl Iterator<Item = (&String, bool, &Site<CheckedValue>)> {
        let single = match &self.form {
            Form::Define { name, mutable, .. } => Some((name, *mutable, &self.checked)),
            _ => None,
        };
        let members = match &self.form {
            Form::Destructure { names, .. } => names.as_slice(),
            _ => &[],
        };
        single
            .into_iter()
            .chain(members.iter().map(|(name, site)| (name, false, site)))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedRead {
    pub action: ProviderAction,
    pub kind: Kind,
    // An external reply carries its representation and shape, but the
    // provider cannot establish Mech integer refinements by declaration.
    pub validate_from: Option<Kind>,
}

impl CheckedRead {
    pub fn new(action: ProviderAction, kind: &Kind) -> Self {
        fn storage(kind: &Kind) -> Option<Kind> {
            match kind {
                Kind::Numeric(number) if number.interval.is_some() => {
                    let mut raw = number.clone();
                    raw.interval = None;
                    Some(Kind::Numeric(raw))
                }
                Kind::Option(cell) => Some(Kind::Option(Box::new(storage(cell)?))),
                Kind::Set(cell) => Some(Kind::Set(Box::new(storage(cell)?))),
                Kind::ExactSet(cell, n) => Some(Kind::ExactSet(Box::new(storage(cell)?), *n)),
                Kind::Matrix(cell, axes) => {
                    Some(Kind::Matrix(Box::new(storage(cell)?), axes.clone()))
                }
                _ => None,
            }
        }
        Self {
            action,
            kind: kind.clone(),
            validate_from: storage(kind),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedWrite {
    // The formal is resolved against the caller's view during inlining.
    // The path and protocol are already fixed at this occurrence.
    pub context: String,
    pub path: String,
    pub operation: String,
    pub intent: mech_core::ResourceIntent,
}

/// A selector names one retained declaration. It never identifies the
/// callable selected at a future invocation.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) struct SelectorId {
    pub module: String,
    pub name: String,
    pub declaration: mech_syntax::document::NodeId,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedSelector {
    pub slot: Arc<SelectorId>,
    pub occurrence: mech_syntax::document::NodeId,
    pub signature: Signature,
    pub target: Arc<SelectedFunction>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedValue {
    pub selector: Option<Box<CheckedSelector>>,
    pub(super) temporal: Option<Box<temporal::Decision>>,
    pub write: Option<Box<CheckedWrite>>,
    pub conversion: Option<Box<CheckedCast>>,
    pub kind: Kind,
    pub site: Destination,
    pub witnesses: ReceiverSizes,
    pub function: Option<Arc<SelectedFunction>>,
    // An immutable, closed initializer may discharge later conversions.
    // An observed value or the initial contents of a state slot may not.
    pub constant: Option<Box<Number>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ReceiverSizes {
    pub sources: Vec<(String, Kind)>,
    pub checks: SizeChecks,
}

impl ReceiverSizes {
    pub(crate) fn depends_on(&self, name: &str) -> bool {
        self.sources.iter().any(|(source, _)| source == name)
    }

    pub fn is_empty(&self) -> bool {
        self.checks.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Form {
    Define {
        name: String,
        annotation: Option<Box<Kind>>,
        timing: mech_core::type_system::turn::temporal::Contract,
        mutable: bool,
        value: Expr,
    },
    // One producer, with a separate receiving site for each written name.
    Destructure {
        names: Vec<(String, Site<CheckedValue>)>,
        value: Expr,
    },
    Update {
        target: Expr,
        operator: String,
        value: Expr,
        checked: Site<CheckedBinary>,
    },
    Function(Function, Site<CheckedLambda>),
    Assert(String, Expr),
    Evaluate(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Function {
    pub name: String,
    pub signature: Signature,
    pub outputs: Vec<String>,
    pub body: Body,
    /// Checked lexical producers, in dependency order.
    pub module_inputs: BTreeSet<ConstantSource>,
}

/// A literal has no exported name. Its body and captured constants belong
/// to this occurrence of the surrounding specialization.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedLambda {
    pub body: Function,
    pub summary: Summary,
    /// Only free names proven to be immutable, closed and copyable. The
    /// enclosing specialization supplies their already checked data edges.
    pub constants: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Body {
    Block(Vec<Statement>),
    Match(Vec<Arm>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ArmPattern {
    Fields(Vec<Option<Expr>>),
    Structural(Site<crate::source_semantics::CheckedPattern>),
}

#[derive(Clone, Debug)]
pub(crate) struct Arm {
    pub bare_integer: bool,
    pub pattern: ArmPattern,
    /// Bindings in subject order. Only a separately packed argument
    /// frame can supply a parameter absent from the arm's pattern.
    pub parameters: Site<Vec<(usize, String)>>,
    pub capture: Option<String>,
    pub block: Vec<Statement>,
    pub guard: Option<Expr>,
    pub guard_source: Option<mech_syntax::document::SyntaxNode>,
    pub value: Expr,
}

impl PartialEq for Arm {
    fn eq(&self, other: &Self) -> bool {
        // The guard's source anchor, like Site::source, is per occurrence.
        self.bare_integer == other.bare_integer
            && self.pattern == other.pattern
            && self.parameters == other.parameters
            && self.capture == other.capture
            && self.block == other.block
            && self.guard == other.guard
            && self.value == other.value
    }
}

impl Arm {
    /// All alternatives return the same ordered publication. A state
    /// untouched in this arm keeps its incoming edge.
    pub(crate) fn destinations(arms: &[Self]) -> BTreeSet<&str> {
        arms.iter()
            .flat_map(|arm| &arm.block)
            .filter_map(|stmt| {
                if let Form::Update { target, .. } = &stmt.form {
                    target.place_root().filter(|name| !name.starts_with('@'))
                } else {
                    None
                }
            })
            .collect()
    }

    pub(crate) fn fields(&self) -> &[Option<Expr>] {
        match &self.pattern {
            ArmPattern::Fields(fields) => fields,
            ArmPattern::Structural(_) => &[],
        }
    }

    pub(crate) fn structural(&self) -> Option<&crate::source_semantics::CheckedPattern> {
        match &self.pattern {
            ArmPattern::Structural(site) => site.get().map(Box::as_ref),
            ArmPattern::Fields(_) => None,
        }
    }

    /// A unit-sensitive backreference is a checked predicate before the
    /// authored guard. Both use ordinary match control and short-circuiting.
    pub(crate) fn condition(&self) -> Option<&Expr> {
        self.structural()
            .and_then(|p| p.condition())
            .or(self.guard.as_ref())
    }

    pub(crate) fn equality_guard(
        source: &mech_syntax::document::SyntaxNode,
        left: &str,
        right: &str,
        then: Option<Expr>,
    ) -> Expr {
        let comparison = Expr::Binary(
            Box::new(Expr::Name(left.into())),
            "==".into(),
            Box::new(Expr::Name(right.into())),
            Site::at(source),
        );
        let Some(then) = then else { return comparison };
        let boolean = |value| {
            let site = Site::at(source);
            site.get_or_init(|| Box::new(Kind::Bool));
            Expr::Literal(crate::source_semantics::ScalarLiteral::boolean(value), site)
        };
        let branch = |pattern, value| Arm {
            bare_integer: false,
            pattern: ArmPattern::Fields(vec![pattern]),
            parameters: Site::at(source),
            capture: None,
            block: Vec::new(),
            guard: None,
            guard_source: None,
            value,
        };
        Expr::Match(
            Box::new(comparison),
            vec![
                branch(Some(boolean(true)), then),
                branch(None, boolean(false)),
            ],
            Site::at(source),
        )
    }

    pub(crate) fn binding(&self) -> Option<&str> {
        match self.fields() {
            [Some(Expr::Name(name))] => Some(name),
            _ => None,
        }
    }

    pub(super) fn tuple_names(&self) -> impl Iterator<Item = (usize, &str)> {
        self.fields()
            .iter()
            .enumerate()
            .filter_map(|(i, field)| match field {
                Some(Expr::Name(name)) if self.fields().len() > 1 => Some((i, name.as_str())),
                _ => None,
            })
    }

    pub(super) fn can_bind(kind: &Kind) -> bool {
        !kind.affine() && !stores_context(kind) && !matches!(kind, Kind::Function(_))
    }
}

/// Source-only callbacks. A selector is an ordinal into these checked
/// targets in arm order. An explicit slot can forget the symbolic result
/// without losing the implementation that must actually run.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedChoice {
    pub targets: Vec<Arc<SelectedFunction>>,
    pub(super) output: Option<Box<Signal>>,
}

/// The receiving context applies inside the selected arm. The subject
/// has its own type and is evaluated exactly once before the first guard.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedMatch {
    pub callback: Option<Arc<CheckedChoice>>,
    /// Capture lexical dependencies before arm and generator bindings leave scope.
    pub(super) signal: Box<Signal>,
    pub activation: bool,
    pub subject: Kind,
    pub result: Kind,
    pub destination: Destination,
    pub exits: Vec<ArmExit>,
    pub effectful: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArmExit {
    /// Original lexical value at this arm, before projection to the receiving
    /// slot. The ordered inventory must use this same checked implementation.
    pub(super) function: Option<Arc<SelectedFunction>>,
    pub guarded: bool,
    pub result: Kind,
    pub destination: Destination,
    pub writes: bool,
}

impl Site<CheckedMatch> {
    pub(super) fn is_activation(&self) -> bool {
        self.source
            .as_ref()
            .is_some_and(|n| n.kind() == mech_syntax::document::SyntaxKind::ActivationScope)
    }
}

impl CheckedMatch {
    pub fn inputs(&self, arms: &[Arm]) -> &[Kind] {
        Self::subjects(&self.subject, self.activation, arms)
    }

    pub(super) fn subjects<'a>(subject: &'a Kind, activation: bool, arms: &[Arm]) -> &'a [Kind] {
        // A name binds the whole subject. Only a tuple pattern opens its
        // fields as separate lexical inputs.
        match subject {
            Kind::Tuple(items) if !activation && arms.iter().any(|arm| arm.fields().len() > 1) => {
                items
            }
            other => std::slice::from_ref(other),
        }
    }
}

/// Negation preserves axes and units but can change a lane's interval.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedUnary {
    pub operand: Kind,
    pub result: Kind,
}

/// Monomorphic operand and result kinds before a store. A receiving
/// annotation may differ in precision, scale and refinement from all three.
/// Specializations inside functions must never share an instantiation.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedBinary {
    pub left: Kind,
    pub right: Kind,
    pub result: Kind,
    // Matrix operations carry the same scalar lane plan. Graph edges
    // supply live operands, only immediate literals use the stored values.
    pub operation: Option<CheckedOperation>,
}

/// A range receives either two endpoints or a start, increment and end.
/// The resolved input representations and cardinality belong to one use.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedRange {
    /// A matrix subscript resolves signed endpoints against its own axis.
    pub relative: bool,
    pub terminal: mech_syntax::document::CanonicalOperator,
    pub inputs: Vec<Kind>,
    pub result: Kind,
}

/// Distribution evidence accompanies a selected call through specialization.
/// A linker may supply a different catalog, but may not change these ports.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedCatalog {
    /// A negative membership test uses the same lookup as the positive
    /// test, followed by the selected unary Boolean operator.
    pub negation: Option<Arc<CheckedCatalog>>,
    pub binding: super::catalog::CatalogBinding,
    pub rule: mech_core::ResolvedOutputSchemaRule,
    pub declaration: mech_core::FunctionTypeDeclaration,
    pub contract: mech_core::OperationContractDeclaration,
    pub overload: mech_core::ResolvedOverload,
}

/// Lexically selected target. Only a slot requires a binding at invocation.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Dispatch {
    Constructor,
    Machine,
    Catalog(Arc<CheckedCatalog>),
    Length,
    Enumerate,
    Replace,
    Fold(Box<CheckedCall>),
    IntervalMembership(Box<crate::source_semantics::IntervalMembership>),
    Component(crate::numeric_storage::Component),
    Linked(String),
    /// Contract before instantiating this invocation’s size arguments.
    Slot(Box<Signature>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedCall {
    pub(super) temporal: Box<[temporal::Decision]>,
    pub order: crate::source_semantics::ArgumentOrder,
    pub target: Dispatch,
    /// Parameter position and output collection. The signature and
    /// obligations still describe one invocation on a single element.
    pub collection_lift: Option<(usize, Box<Kind>)>,
    pub functions: Vec<Option<Arc<SelectedFunction>>>,
    pub summary: Summary,
    /// Lexical caller paths for the observations in summary order. These
    /// bindings can denote different values after a recursive call.
    pub observations: Box<[String]>,
    pub signature: Signature,
    pub inputs: Vec<Kind>,
    pub conversions: Vec<Destination>,
    pub sizes: CallSizes,
}

impl Site<CheckedCall> {
    /// A failed conversion belongs to the written argument, before reordering.
    /// Look it up only on failure. Receiver zero is supplied by its producer.
    pub(super) fn argument_error(&self, index: usize, error: CheckError) -> CheckError {
        use mech_syntax::document::{
            AstNode, FsmPipeSyntax, FunctionCallSyntax, ReceiverMemberSyntax, SyntaxKind,
        };
        let expression = || {
            let node = self.source.as_ref()?;
            let argument = match node.kind() {
                SyntaxKind::FunctionCall => FunctionCallSyntax::cast(node.clone())?
                    .arguments()?
                    .arguments()
                    .into_iter()
                    .nth(index)?,
                SyntaxKind::FsmPipe => FsmPipeSyntax::cast(node.clone())?
                    .instance()?
                    .arguments()?
                    .arguments()
                    .into_iter()
                    .nth(index)?,
                SyntaxKind::ReceiverMember => ReceiverMemberSyntax::cast(node.clone())?
                    .arguments()?
                    .arguments()
                    .into_iter()
                    .nth(index.checked_sub(1)?)?,
                _ => return None,
            };
            argument.syntax().first_child(SyntaxKind::Expression)
        };
        match expression() {
            Some(node) => error.occurrence(&node),
            None => error,
        }
    }

    pub(super) fn catalog_operator(&self) -> Option<catalog::CatalogOperator> {
        use mech_syntax::document::{AstNode, FactorSyntax, OperatorSyntax};
        let node = self.source.clone()?;
        if let Some(factor) = FactorSyntax::cast(node.clone()) {
            return factor
                .transpose()
                .map(|_| catalog::CatalogOperator::Transpose);
        }
        let op = OperatorSyntax::cast(node)?.semantic()?;
        crate::source_semantics::catalog_operator(op).map(|_| catalog::CatalogOperator::Symbol(op))
    }

    pub(super) fn is_machine(&self) -> bool {
        self.source
            .as_ref()
            .is_some_and(|n| n.kind() == mech_syntax::document::SyntaxKind::FsmPipe)
    }
}

/// The matrix may be nested inside an input or return value. A path refers
/// to the materialized argument/result edge of this particular invocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MatrixAxis {
    pub members: Box<[usize]>,
    pub axis: usize,
}

impl MatrixAxis {
    pub fn new(path: &[usize], axis: usize) -> Self {
        Self {
            members: path.into(),
            axis,
        }
    }
}

/// Size terms admit only these checked integer operations. A resolved
/// witness cannot name an unrelated catalog operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SizeOperation {
    Add,
    Multiply,
    Minimum,
    Maximum,
}

impl SizeOperation {
    pub fn name(self) -> &'static str {
        match self {
            Self::Add => "math/add",
            Self::Multiply => "math/mul",
            Self::Minimum => "compare/min",
            Self::Maximum => "compare/max",
        }
    }
}

/// Identities belong to one invocation. A result-only binder has no
/// relationship to an identically spelled binder at another call site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Extent {
    Constant(u64),
    Scalar(usize),
    InputAxis(usize, MatrixAxis),
    ResultAxis(MatrixAxis),
    Computed(SizeOperation, Box<[Extent; 2]>),
}

impl Extent {
    pub(super) fn depends_on(&self, input: usize) -> bool {
        match self {
            Self::Scalar(i) | Self::InputAxis(i, _) => *i == input,
            Self::Computed(_, args) => args.iter().any(|arg| arg.depends_on(input)),
            Self::Constant(_) | Self::ResultAxis(_) => false,
        }
    }

    pub(super) fn same_witness(
        &self,
        other: &Self,
        same: &impl Fn(usize, Option<&MatrixAxis>, usize, Option<&MatrixAxis>) -> bool,
    ) -> bool {
        match (self, other) {
            (Self::Constant(a), Self::Constant(b)) => a == b,
            (Self::Scalar(a), Self::Scalar(b)) => same(*a, None, *b, None),
            (Self::InputAxis(a, x), Self::InputAxis(b, y)) => same(*a, Some(x), *b, Some(y)),
            (Self::Scalar(a), Self::InputAxis(b, y)) => same(*a, None, *b, Some(y)),
            (Self::InputAxis(a, x), Self::Scalar(b)) => same(*a, Some(x), *b, None),
            (Self::Computed(x, a), Self::Computed(y, b)) => {
                x == y && a.iter().zip(b.iter()).all(|(i, j)| i.same_witness(j, same))
            }
            _ => false,
        }
    }

    pub(super) fn resolve(
        term: &Size,
        lookup: &mut impl FnMut(&String) -> Result<Self>,
    ) -> Result<Self> {
        let mut pair = |op, a, b| -> Result<Self> {
            Ok(Self::Computed(
                op,
                Box::new([Self::resolve(a, lookup)?, Self::resolve(b, lookup)?]),
            ))
        };
        match term {
            Size::Fixed(n) => Ok(Self::Constant(*n)),
            Size::Bind(name) | Size::Name(name) => lookup(name),
            Size::Add(a, b) => pair(SizeOperation::Add, a, b),
            Size::Mul(a, b) => pair(SizeOperation::Multiply, a, b),
            Size::Min(a, b) => pair(SizeOperation::Minimum, a, b),
            Size::Max(a, b) => pair(SizeOperation::Maximum, a, b),
            _ => Err("invalid live size expression".into()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ExtentCheck {
    pub(super) witness: Extent,
    pub(super) target: Extent,
}

/// Each required comparison has a measured axis (or a fixed value)
/// and a witness selected by the checker. Keep the obligations when
/// resolving their witnesses, so a lost proof cannot erase its own use.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SizeChecks {
    pub(super) obligations: Vec<ExtentCheck>,
    pub interval: Option<Box<CheckedInterval>>,
}

impl SizeChecks {
    /// Physical producer axes have already been checked for static conflicts.
    pub(crate) fn fixed_receiver(actual: &[Size], receiver: &[Size]) -> Self {
        let mut checks = Self::default();
        for (axis, (from, to)) in actual.iter().zip(receiver).enumerate() {
            if let Size::Fixed(width) = to
                && !matches!(from, Size::Fixed(_))
            {
                checks.require(
                    Extent::InputAxis(0, MatrixAxis::new(&[], axis)),
                    Extent::Constant(*width),
                );
            }
        }
        checks
    }

    /// The update row supplies one value per selector occurrence. Each
    /// unresolved axis compares two producer edges, even for repeated indices.
    pub(crate) fn scatter(selector: &[Size], update: &[Size]) -> Self {
        let mut checks = Self::default();
        for (i, (x, y)) in selector.iter().zip(update).enumerate() {
            if !matches!((x, y), (Size::Fixed(m), Size::Fixed(n)) if m == n) {
                let axis = MatrixAxis::new(&[], i);
                checks.require(Extent::InputAxis(0, axis.clone()), Extent::InputAxis(1, axis));
            }
        }
        checks
    }

    pub(crate) fn storage<'a>(&'a self, declared: &'a Kind) -> &'a Kind {
        self.interval.as_ref().map_or(declared, |v| &v.storage)
    }

    pub(crate) fn require(&mut self, target: Extent, witness: Extent) {
        self.obligations.push(ExtentCheck { witness, target });
    }

    pub fn is_empty(&self) -> bool {
        self.obligations.is_empty() && self.interval.is_none()
    }

    pub fn pairs(&self) -> impl ExactSizeIterator<Item = (&Extent, &Extent)> {
        self.obligations.iter().map(|check| (&check.witness, &check.target))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CallSizes {
    // Static scalar arguments can discharge otherwise live relationships.
    // Keep their formal positions independent of the resulting checks.
    constants: Box<[(usize, u64)]>,
    pub inputs: SizeChecks,
    pub returns: SizeChecks,
    /// An implicit argument needs a proof, never a speculative runtime
    /// range check. These extents refer to positions in the callee.
    pub intervals: Vec<(usize, CheckedInterval)>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedInterval {
    pub storage: Kind,
    pub bounds: Vec<(Extent, CheckedOperation)>,
}

impl CheckedInterval {
    /// Resolve each endpoint once per receiving occurrence. An implicit
    /// argument proves the comparisons statically. A store or result
    /// enforces them against the actual value on its executing path.
    pub(super) fn resolve(
        declaration: &Kind,
        known: impl Fn(&str) -> Option<u64>,
        mut resolve: impl FnMut(&Size) -> Result<Extent>,
    ) -> Result<Self> {
        let mut pending = Vec::new();
        let receiver = declaration.interval_receiver(known, |bound, op| {
            pending.push((resolve(bound)?, op));
            Ok(())
        })?;
        let Kind::Numeric(kind) = &receiver else {
            return Err("an integer receiver needs a concrete representation".into());
        };
        let mut bounds = Vec::new();
        for (extent, op) in pending {
            let operator = CheckedOperation::comparison(op).ok_or("invalid interval comparison")?;
            // The witness is an integer magnitude in the declared unit.
            let threshold = NumericKind::new(Repr::U64, kind.unit.clone())?;
            let compare = CheckedOperation::resolve(
                operator,
                &Number::unknown(kind.clone()),
                &Number::unknown(threshold),
                None,
                false,
            )
            .ok_or("unavailable interval comparison")??;
            bounds.push((extent, compare));
        }
        Ok(Self {
            storage: receiver,
            bounds,
        })
    }
}

impl CallSizes {
    /// Walk the declared relationships in formal order. The checker records
    /// the pairs and the verifier compares them against the same declaration.
    /// Neither pass needs to specialize kinds again or inspect expressions.
    fn visit_extents<'a>(
        declared: &'a Signature,
        specialized: &Signature,
        mut constant: impl FnMut(usize, &str) -> Option<u64>,
        mut require: impl FnMut(bool, Extent, Extent),
    ) -> Result<BTreeMap<&'a str, Extent>> {
        if declared.inputs.len() != specialized.inputs.len() {
            return Err("inconsistent call arity".into());
        }
        let dependent = declared
            .inputs
            .iter()
            .map(|p| &p.kind)
            .chain([declared.result.as_ref()])
            .any(|kind| {
                let mut found = false;
                kind.visit_sizes(&mut |_, _| found = true);
                found
            });
        if !dependent {
            return Ok(BTreeMap::new());
        }
        let mut witnesses = BTreeMap::new();
        let mut computed = Vec::new();
        for (i, p) in declared.inputs.iter().enumerate() {
            if let Some(name) = &p.name
                && matches!(&p.kind, Kind::Numeric(k) if k.repr == Repr::U64 && k.unit.is_scalar())
            {
                let value = constant(i, name).map_or(Extent::Scalar(i), Extent::Constant);
                witnesses.insert(name.as_str(), value);
            }
        }
        let inputs = declared
            .inputs
            .iter()
            .zip(&specialized.inputs)
            .enumerate()
            .map(|(i, (a, b))| (Some(i), &a.kind, &b.kind));
        let output = (None, declared.result.as_ref(), specialized.result.as_ref());
        for (input, formal, resolved) in inputs.chain([output]) {
            formal.visit_extent_pairs(resolved, |path, axis, size, extent| {
                // The argument or return store enforces each fixed axis.
                // It can witness a live scalar without measuring the row.
                let actual = match (input, extent) {
                    (_, Size::Fixed(n)) => Extent::Constant(*n),
                    (Some(i), _) => Extent::InputAxis(i, MatrixAxis::new(path, axis)),
                    (None, _) => Extent::ResultAxis(MatrixAxis::new(path, axis)),
                };
                let name = match size {
                    Size::Bind(name) | Size::Name(name) => name,
                    Size::Any | Size::Fixed(_) => return,
                    _ if matches!(extent, Size::Fixed(_)) => return,
                    _ => {
                        computed.push((input, actual, size));
                        return;
                    }
                };
                let witness = witnesses
                    .entry(name.as_str())
                    .or_insert_with(|| actual.clone());
                if *witness != actual {
                    require(input.is_some(), actual.clone(), witness.clone());
                    if input.is_some() && matches!(actual, Extent::Constant(_)) {
                        *witness = actual;
                    }
                }
            });
        }
        // Resolve after collecting every direct witness, independent of
        // parameter order. Never invert a live computed dimension.
        for (input, actual, term) in computed {
            require(
                input.is_some(),
                actual,
                Extent::resolve(term, &mut |name| {
                    witnesses
                        .get(name.as_str())
                        .cloned()
                        .ok_or_else(|| format!("missing live size witness for '{name}'"))
                })?,
            );
        }
        Ok(witnesses)
    }

    pub(super) fn verify_extents(
        &self,
        declared: &Signature,
        specialized: &Signature,
    ) -> Result<()> {
        let mut inputs = self.inputs.pairs();
        let mut returns = self.returns.pairs();
        let mut constants = self.constants.iter().peekable();
        let mut valid = true;
        Self::visit_extents(
            declared,
            specialized,
            |index, _| constants.next_if(|(i, _)| *i == index).map(|(_, n)| *n),
            |input, target, witness| {
                let pair = if input { inputs.next() } else { returns.next() };
                valid &= pair == Some((&witness, &target));
            },
        )?;
        if !valid
            || inputs.next().is_some()
            || returns.next().is_some()
            || constants.next().is_some()
        {
            return Err("inconsistent call extents".into());
        }
        Ok(())
    }

    /// Substitution chooses kinds. It cannot replace an obligation to
    /// compare the actual values, even if it chose a fixed representative.
    pub fn collect(
        declared: &Signature,
        specialized: &Signature,
        constants: &BTreeMap<String, u64>,
    ) -> Result<Self> {
        let mut checks = Self::default();
        let mut fixed = Vec::new();
        let witnesses = Self::visit_extents(
            declared,
            specialized,
            |index, name| {
                let n = *constants.get(name)?;
                fixed.push((index, n));
                Some(n)
            },
            |input, target, witness| {
                let list = if input {
                    &mut checks.inputs
                } else {
                    &mut checks.returns
                };
                list.require(target, witness);
            },
        )?;
        checks.constants = fixed.into_boxed_slice();
        // Use the original signature to bind each term. A specialized
        // reference can contain a caller spelling or an anonymous axis.
        let interval = |declared: &Kind, actual: &Kind| -> Result<Option<CheckedInterval>> {
            let Kind::Refinement(base, ..) = actual else {
                return Ok(None);
            };
            let Kind::Refinement(_, lo, hi, closed) = declared else {
                return Err("a dependent interval needs a declared witness".into());
            };
            let formal = Kind::Refinement(base.clone(), lo.clone(), hi.clone(), *closed);
            CheckedInterval::resolve(
                &formal,
                |key| match witnesses.get(key) {
                    Some(Extent::Constant(n)) => Some(*n),
                    _ => None,
                },
                |term| {
                    Extent::resolve(term, &mut |key| {
                        witnesses
                            .get(key.as_str())
                            .cloned()
                            .ok_or_else(|| format!("missing interval witness '{key}'"))
                    })
                },
            )
            .map(Some)
        };
        for (i, (p, actual)) in declared.inputs.iter().zip(&specialized.inputs).enumerate() {
            if let Some(plan) = interval(&p.kind, &actual.kind)? {
                checks.intervals.push((i, plan));
            }
        }
        checks.returns.interval = interval(&declared.result, &specialized.result)?.map(Box::new);
        Ok(checks)
    }

    pub fn interval(&self, i: usize) -> Option<&CheckedInterval> {
        self.intervals
            .iter()
            .find(|(index, _)| *index == i)
            .map(|(_, plan)| plan)
    }
}

/// A collection member uses its storage boundary. An exact key
/// keeps its original representation until the comparison projection.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CheckedKey {
    Stored,
    Exact(Box<NumericKind>),
}

impl CheckedKey {
    pub(super) fn covers(&self, domain: &Kind) -> bool {
        match (self, domain) {
            (Self::Stored, Kind::QuantityKey(_)) => false,
            (Self::Stored, _) => true,
            (Self::Exact(input), Kind::QuantityKey(target) | Kind::Numeric(target)) => {
                input.comparison_repr(target).is_ok()
            }
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedKeys {
    pub domain: Kind,
    pub inputs: Vec<CheckedKey>,
    // Empty sets and maps have no operands to supply their storage.
    pub empty_schema: Option<Box<mech_core::SchemaDraft>>,
}

/// A document can publish the physical column directly. Inside an
/// expression a single table member is the language's logical row.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum FieldUse {
    Member,
    Output,
    Write,
}

impl FieldUse {
    pub(super) fn axes(self, rows: &Size, fields: usize) -> [Size; 2] {
        if self == Self::Member && fields == 1 {
            [Size::Fixed(1), rows.clone()]
        } else {
            [rows.clone(), Size::Fixed(1)]
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedSelection {
    pub key: Option<CheckedKey>,
    pub base: Kind,
    /// Preserve a provider index or a signed/unsigned integer until the extent is known.
    pub ordinal: Option<Kind>,
    /// A matrix index gathers, a scalar index selects a single ordinal.
    pub indices: Option<Kind>,
    /// A closed tuple selector fixes the member even if the physical
    /// schemas agree and only the units or nominal identities differ.
    pub tuple_ordinal: Option<u64>,
    pub result: Kind,
}

impl CheckedSelection {
    pub(crate) fn transpose_column(&self) -> bool {
        matches!((&self.base, &self.result), (Kind::Table(_, rows), Kind::Matrix(_, axes))
            if rows != &Size::Fixed(1) && axes.as_slice() == FieldUse::Member.axes(rows, 1))
    }

    fn positional(kind: &Kind) -> bool {
        match kind {
            Kind::Index => true,
            Kind::Numeric(n) if n.unit.is_scalar() => n
                .repr
                .builtin()
                .is_some_and(|b| mech_core::is_positional_selector_schema(&b.schema_body())),
            _ => false,
        }
    }

    pub(super) fn positional_selector(ordinal: Option<&Kind>, indices: Option<&Kind>) -> bool {
        match (ordinal, indices) {
            (Some(input), None) => Self::positional(input),
            (None, Some(Kind::Matrix(cell, _))) => **cell == Kind::Bool || Self::positional(cell),
            _ => false,
        }
    }

    /// A live numeric input to a scalar matrix read keeps its physical
    /// representation. The resident applies the canonical ordinal rule at use.
    pub(super) fn live_position(base: &Kind, index: &Expr, kind: &Kind, write: bool) -> bool {
        !write
            && matches!(base, Kind::Matrix(..))
            && matches!(index, Expr::Name(_))
            && matches!(kind, Kind::Numeric(k) if k.unit.is_scalar() && matches!(k.repr, Repr::F32 | Repr::F64))
    }

    pub(super) fn ordinal_kind(kind: &Kind) -> bool {
        match kind {
            Kind::Index => true,
            Kind::Numeric(n) => n.unit.is_scalar() && n.repr.is_integer(),
            _ => false,
        }
    }

    /// Only a single matrix selector can carry row/column pairs. Each
    /// coordinate is positional in its own axis, never a flat ordinal.
    pub(super) fn gather_cell(source: &[Size], cell: &Kind, selector: &[Size]) -> bool {
        Self::ordinal_kind(cell)
            || (selector.is_empty() && Self::positional(cell))
            || matches!(cell, Kind::Tuple(fields) if source.len() == 2
                && selector.len() == 2 && fields.len() == 2
                && fields.iter().all(Self::positional))
    }

    /// An ordinal list and linear selection of a column by a vector use
    /// access/range. Other selector matrices retain their own two axes.
    pub(super) fn gather_axes(source: &[Size], selector: &[Size], range: bool) -> Vec<Size> {
        if range && selector.is_empty() {
            return vec![Size::Any, Size::Fixed(1)];
        }
        if let [Size::Fixed(1), width] = selector
            && (range
                || matches!(source, [height, Size::Fixed(1)] if !matches!(height, Size::Fixed(1))))
        {
            vec![width.clone(), Size::Fixed(1)]
        } else {
            selector.to_vec()
        }
    }

    pub(crate) fn column_gather(&self) -> bool {
        matches!((&self.indices, &self.result),
            (Some(Kind::Matrix(..)), Kind::Matrix(_, axes)) if matches!(axes.as_slice(), [_, Size::Fixed(1)]))
    }
}

/// A lone colon reads the elements in linear order. For a paired address
/// each absent input preserves its axis and two ordinals select one cell.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedAxes {
    pub base: Kind,
    pub inputs: Box<[Option<Kind>]>,
    pub populations: [Option<u64>; 2],
    pub result: Kind,
}

impl CheckedAxes {
    /// A paired selector constrains an unranked input to two live axes.
    /// Keep each extent dynamic until its producer supplies the shape.
    pub(super) fn rectangular(axes: &[Size]) -> Result<&[Size; 2]> {
        static OPEN: [Size; 2] = [Size::Any, Size::Any];
        match axes {
            [] => Ok(&OPEN),
            pair => pair
                .try_into()
                .map_err(|_| "expected a rectangular matrix".into()),
        }
    }

    pub(super) fn result(
        matrix: &Kind,
        inputs: &[Option<Kind>],
        populations: [Option<u64>; 2],
    ) -> Result<Kind> {
        for (axis, count) in populations.iter().enumerate() {
            if let Some(n) = count
                && !matches!(inputs.get(axis), Some(Some(mask @ Kind::Matrix(cell, _)))
                if **cell == Kind::Bool && aggregate::selector_extent(mask).is_none_or(|len| *n <= len))
            {
                return Err("inconsistent selector population".into());
            }
        }
        if matches!(matrix, Kind::String | Kind::Dynamic) && matches!(inputs, [None]) {
            return Ok(matrix.clone());
        }
        let Kind::Matrix(element, axes) = matrix else {
            return Err("axis selection requires a matrix".into());
        };
        if element.affine() || !(axes.is_empty() || axes.len() == 2) {
            return Err("axis selection requires a copyable rectangular matrix".into());
        }
        if matches!(inputs, [None]) {
            let count = aggregate::selector_extent(matrix).map_or(Size::Any, Size::Fixed);
            return Ok(Kind::Matrix(element.clone(), vec![count, Size::Fixed(1)]));
        }
        if inputs.len() != 2 {
            return Err("expected a paired matrix selector".into());
        }
        let mut result = Self::rectangular(axes)?.to_vec();
        let mut scalar = true;
        for ((size, input), population) in result.iter_mut().zip(inputs).zip(populations) {
            match input {
                None => scalar = false,
                Some(mask @ Kind::Matrix(cell, _)) if **cell == Kind::Bool => {
                    if let (Size::Fixed(n), Some(len)) = (&*size, aggregate::selector_extent(mask))
                        && *n != len
                    {
                        return Err("mask length differs from matrix extent".into());
                    }
                    scalar = false;
                    *size = population.map_or(Size::Any, Size::Fixed);
                }
                Some(selector @ Kind::Matrix(cell, _)) if CheckedSelection::ordinal_kind(cell) => {
                    scalar = false;
                    *size = aggregate::selector_extent(selector).map_or(Size::Any, Size::Fixed);
                }
                Some(input) if CheckedSelection::positional(input) => *size = Size::Fixed(1),
                _ => return Err("expected a positional matrix selector".into()),
            }
        }
        if scalar {
            Ok(element.as_ref().clone())
        } else {
            Ok(Kind::Matrix(element.clone(), result))
        }
    }
}

/// Stable occurrence identity follows the retained node. The checked payload
/// is owned by the concrete body, never by the shared syntax tree.
#[derive(Clone, Debug)]
pub(crate) struct Site<T> {
    pub source: Option<mech_syntax::document::SyntaxNode>,
    record: std::sync::OnceLock<Box<T>>,
}

impl<T> Site<T> {
    pub fn at(source: &mech_syntax::document::SyntaxNode) -> Self {
        Self {
            source: Some(source.clone()),
            record: Default::default(),
        }
    }
}
impl<T> Default for Site<T> {
    fn default() -> Self {
        Self {
            source: None,
            record: Default::default(),
        }
    }
}
impl<T: PartialEq> PartialEq for Site<T> {
    fn eq(&self, rhs: &Self) -> bool {
        // Scheduling compares equivalent handler bodies at distinct sites.
        // Each occurrence still owns its own anchor and specialization.
        self.record == rhs.record
    }
}
impl<T> std::ops::Deref for Site<T> {
    type Target = std::sync::OnceLock<Box<T>>;
    fn deref(&self) -> &Self::Target {
        &self.record
    }
}

pub(crate) type SelectionSite = Site<CheckedSelection>;
pub(crate) type UnarySite = Site<CheckedUnary>;

/// Retain the source pattern for the ordinary lexical collection builder.
#[derive(Clone, Debug)]
pub(crate) struct GeneratorPattern {
    pub syntax: mech_syntax::document::PatternSyntax,
    pub names: Vec<String>,
    pub annotations: BTreeMap<String, Kind>,
    pub root: Option<Kind>,
}

impl PartialEq for GeneratorPattern {
    fn eq(&self, other: &Self) -> bool {
        use mech_syntax::document::AstNode;
        self.syntax.syntax().text() == other.syntax.syntax().text()
            && self.annotations == other.annotations
            && self.names == other.names
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum IterationTarget {
    Matrix,
    Set,
    Map {
        unsigned_counts: bool,
        store: Site<CheckedCast>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Clause {
    Generator(GeneratorPattern, Expr),
    Define(Box<Statement>),
    Filter(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedGenerator {
    pub layout: crate::source_semantics::GeneratorLayout,
    pub source: Kind,
    pub conversion: Option<Box<CheckedCast>>,
    pub names: Vec<String>,
    pub item: Kind,
    /// Lexical slots in pattern order. A rest binding owns a row.
    pub fields: Vec<Kind>,
    pub refutable: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedIteration {
    /// Capture lexical dependencies before arm and generator bindings leave scope.
    pub(super) signal: Box<Signal>,
    pub order: crate::source_semantics::QualifierOrder,
    /// Each source is checked before its own pattern is bound.
    pub sources: Vec<CheckedGenerator>,
    /// Matrix yields concatenate horizontally unless the receiver explicitly
    /// stores whole matrices as elements. Keep the producer before that join.
    pub blocks: Option<Box<CheckedBlocks>>,
    pub result: Kind,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedBlocks {
    pub item: Kind,
    pub count: Size,
}

impl CheckedBlocks {
    pub(super) fn result(&self) -> Result<Kind> {
        let Kind::Matrix(element, axes) = &self.item else {
            return Err("expected a matrix block".into());
        };
        let (height, width) = match axes.as_slice() {
            [] => (Size::Any, Size::Any),
            [rows, columns] => (rows.clone(), columns.clone()),
            _ => return Err("matrix blocks require rank two".into()),
        };
        // The width of one yielded block may vary with its generator.
        // Only a fixed width and count prove the sum before execution.
        let columns = match (&self.count, width) {
            (Size::Fixed(n), Size::Fixed(m)) => {
                Size::Fixed(n.checked_mul(m).ok_or("matrix block width overflow")?)
            }
            (Size::Fixed(0), _) | (_, Size::Fixed(0)) => Size::Fixed(0),
            (Size::Fixed(_) | Size::Name(_), _) => Size::Any,
            _ => return Err("invalid block count".into()),
        };
        Ok(Kind::Matrix(element.clone(), vec![height, columns]))
    }
}

impl CheckedIteration {
    // A map comprehension first yields one row of pairs. The ordinary
    // pair-store plan owns key validation, conversion and publication.
    pub(super) fn pair_store(row: &Kind) -> Result<CheckedCast> {
        let Kind::Matrix(item, _) = row else {
            return Err("map entries must form a row".into());
        };
        let Kind::Tuple(fields) = item.as_ref() else {
            return Err("expected map entries".into());
        };
        let [key, value] = fields.as_slice() else {
            return Err("map entries must be pairs".into());
        };
        let map = Kind::Map(Box::new(key.clone()), Box::new(value.clone()));
        CheckedCast::initializer(row, &map)?.ok_or_else(|| "missing map conversion".into())
    }

    pub fn steps<'a>(&self, clauses: &'a [Clause]) -> Result<Vec<&'a Clause>> {
        self.order
            .indices
            .iter()
            .map(|&index| {
                clauses
                    .get(index)
                    .ok_or_else(|| "missing comprehension qualifier".into())
            })
            .collect()
    }

    /// Only irrefutable generators without a filter have a static product.
    /// A live axis keeps the result witness, even for a dependent source.
    pub(super) fn fixed_product(sources: &[CheckedGenerator]) -> Option<u64> {
        sources.iter().try_fold(1u64, |count, source| {
            if source.refutable {
                return None;
            }
            let Kind::Matrix(_, axes) = &source.source else {
                return None;
            };
            // The rank-free declaration <[T]> has no static extents.
            if axes.is_empty() {
                return None;
            }
            axes.iter().try_fold(count, |n, axis| match axis {
                Size::Fixed(extent) => n.checked_mul(*extent),
                _ => None,
            })
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedRepeat {
    pub(super) signal: Box<Signal>,
    // A checked seed does not establish a protected input on later trips.
    pub(super) back_edge: Option<Box<temporal::Decision>>,
    pub seed: Kind,
    pub counts: Option<Kind>,
    /// The literal count used in the write proof. Live elementwise
    /// counts always have a write-free step.
    pub trips: Option<u64>,
    /// Includes the evaluation of the other actuals on each invocation.
    pub per_step: Bound,
    pub ordered: bool,
}

impl CheckedRepeat {
    // This binding is local to the application block. It cannot be
    // spelled by source or captured as a free name.
    pub const CARRIER: &'static str = "<iteration carrier>";

    pub fn carrier_for(seed: &Kind, elementwise: bool) -> &Kind {
        match seed {
            Kind::Matrix(element, _) if elementwise => element,
            kind => kind,
        }
    }

    pub fn carrier(&self) -> &Kind {
        Self::carrier_for(&self.seed, self.counts.is_some())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedTag {
    anchor: crate::source_semantics::SourceSemanticAnchor,
    pub tag: crate::source_semantics::ResolvedTag,
    /// The value passed to pack_tag, before an enclosing Dynamic envelope
    /// or optional presence is added by the declared constructor.
    pub payload: Option<Kind>,
    pub result: Kind,
}

impl CheckedTag {
    pub(super) fn payload_context(body: &mech_core::SchemaBody) -> Result<Option<Kind>> {
        use mech_core::SchemaBody;
        match body {
            SchemaBody::Dynamic => Ok(None),
            SchemaBody::Option(inner) if **inner == SchemaBody::Dynamic => Ok(None),
            _ => payload_kind(body, &[]).map(Some),
        }
    }

    pub(super) fn resolve(
        node: &mech_syntax::document::SyntaxNode,
        tag: crate::source_semantics::ResolvedTag,
        payload: Option<Kind>,
        annotation: Option<&Kind>,
    ) -> Result<Self> {
        use crate::source_semantics::ResolvedTag;
        if let ResolvedTag::Variant(_) = &tag {
            match (tag.payload(), &payload) {
                (None, None) => (),
                (Some(body), Some(source)) => match Self::payload_context(body)? {
                    Some(target) if target == *source => (),
                    None if source.can_embed_dynamic() => (),
                    _ => return Err("invalid declared enum payload".into()),
                },
                _ => return Err("inconsistent enum payload".into()),
            }
        }
        let mut result = match (tag.kind(), &payload) {
            (atom @ Kind::Atom(_), Some(value)) => Kind::Tuple(vec![atom, value.clone()]),
            (kind, _) => kind,
        };
        if let Some(target) = annotation
            && target != &result
            && target != &Kind::Any
        {
            if !matches!(target, Kind::Option(inner) if **inner == result
                || (**inner == Kind::Dynamic && result.can_embed_dynamic()))
            {
                return Err("enum or atom literal does not satisfy its annotation".into());
            }
            result = target.clone();
        }
        let anchor = crate::source_semantics::SourceSemanticAnchor::for_node(node);
        Ok(Self {
            anchor,
            tag,
            payload,
            result,
        })
    }
}

/// Preserve the nominal declaration and any turn axes of a bound rest.
pub(crate) fn payload_kind(
    body: &mech_core::SchemaBody,
    dimensions: &[mech_core::DimensionParameterDeclaration],
) -> Result<Kind> {
    if let Some(k) = Kind::tag_kind(body) {
        return Ok(k);
    }
    let ty =
        mech_core::ResolvedType::from_schema_body(body, dimensions).map_err(|e| e.to_string())?;
    catalog::storage_kind(ty.kind())
}

/// Arguments are evaluated in source order. The seed of an uncounted
/// application precedes the entire list, even if its formal is last.
/// Resolve named and positional arguments in list order, then compose
/// that permutation with the seed position in the checked call.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CallLayout {
    pub names: Box<[String]>,
    pub first: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedTable {
    /// Includes the inferred destination of every unannotated field.
    pub fields: Vec<(String, Kind)>,
    pub plan: TablePlan,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TablePlan {
    /// Concrete producers of dynamic cells in row order.
    Rows {
        dynamic: Vec<Kind>,
    },
    Columns {
        inputs: Vec<Kind>,
        extent: Size,
    },
}

/// Scalar literals retain the document assembler's constant path. For
/// block literals, every row and the optional stack are catalog calls.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CheckedAssembly {
    Cells,
    Blocks {
        rows: Vec<CheckedCall>,
        stack: Option<Box<CheckedCall>>,
    },
}

/// A local occurrence annotation requests an explicit storage conversion.
/// Keep its checked plan distinct from an assignment or a declared input.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedCast {
    pub source: Kind,
    pub result: Kind,
    pub plan: CastPlan,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CastPlan {
    Convert(mech_core::ConversionPlan),
    CollectSet,
    PresentDynamic,
    TupleRows(Box<[mech_core::ConversionPlan]>),
}

impl CheckedCast {
    // A row vector and a column vector both supply one tuple per row.
    // A live filter must establish the count when it actually executes.
    fn tuple_rows(
        source: &Kind,
        items: &[Kind],
        fields: &[(String, Kind)],
        rows: &Size,
    ) -> Result<Self> {
        use mech_core::{DimensionExpr, KindExpr};
        let matrix = declared_type(source)?;
        let KindExpr::Matrix { dimensions, .. } = matrix.kind() else {
            return Err("expected a matrix of tuples".into());
        };
        let extent = mech_core::table_vector_axis(dimensions)
            .ok_or("table rows require a vector of tuples")?;
        let rows = match (rows, extent) {
            (Size::Fixed(n), DimensionExpr::Constant(actual)) if n != actual => {
                return Err(format!(
                    "table requires {n} rows but the vector has {actual}"
                ));
            }
            (Size::Any, DimensionExpr::Constant(n)) => Size::Fixed(*n),
            (Size::Fixed(_) | Size::Any, _) => rows.clone(),
            _ => return Err("unresolved table row count".into()),
        };
        if items.len() != fields.len() {
            return Err("tuple width differs from the table header".into());
        }
        let mut columns = Vec::with_capacity(fields.len());
        for (item, (name, field)) in items.iter().zip(fields) {
            let target = declared_type(field)?;
            if !matches!(
                target.kind(),
                KindExpr::Named(_) | KindExpr::Index | KindExpr::Id | KindExpr::IntegerInterval(_)
            ) {
                return Err(format!("expected a scalar table column {name}"));
            }
            columns.push(
                mech_core::plan_checked_store(&declared_type(item)?, &target)
                    .map_err(|e| format!("table column {name}: {e}"))?,
            );
        }
        Ok(Self {
            source: source.clone(),
            result: Kind::Table(fields.to_vec(), rows),
            plan: CastPlan::TupleRows(columns.into_boxed_slice()),
        })
    }

    // A set exposes canonical iteration order. It never transfers an
    // element owner or carries the source expression's input length.
    fn collect_set(source: &Kind, requested: &Kind) -> Option<Self> {
        let (Kind::Set(element) | Kind::ExactSet(element, _), Kind::Matrix(target, axes)) =
            (source, requested)
        else {
            return None;
        };
        if !matches!(
            axes.as_slice(),
            [] | [Size::Fixed(1) | Size::Any, Size::Any]
        ) || target.affine()
            || !target.accepts(element)
            || !matches!(
                target.as_ref(),
                Kind::Numeric(_) | Kind::Bool | Kind::String | Kind::Index
            )
        {
            return None;
        }
        Some(Self {
            source: source.clone(),
            result: Kind::Matrix(target.clone(), vec![Size::Fixed(1), Size::Any]),
            plan: CastPlan::CollectSet,
        })
    }

    // Formatting and a lossless widening use the stored integer. Keep
    // its interval on the checked producer for all subsequent uses.
    fn conversion_input(source: &Kind, target: &Kind) -> Result<mech_core::ResolvedType> {
        if let Kind::Numeric(n) = source
            && (target == &Kind::String
                || matches!(target, Kind::Numeric(to)
                if to.unit.is_scalar() && to.interval.is_none() && n.repr.lossless_to(to.repr)))
            && n.unit.is_scalar()
            && n.interval.is_some()
            && n.repr.is_integer()
        {
            return declared_type(&Kind::Numeric(NumericKind::scalar(n.repr)));
        }
        declared_type(source)
    }

    /// A declared receiver can require an aggregate store plan. Keep
    /// its input independent of the destination's key and value types.
    pub(super) fn initializer(source: &Kind, result: &Kind) -> Result<Option<Self>> {
        // Preserve the actual storage of a present value in the existing
        // optional Dynamic envelope. Absence follows ordinary option rules.
        if matches!(result, Kind::Option(item) if **item == Kind::Dynamic)
            && !matches!(source, Kind::Option(_))
            && source.can_embed_dynamic()
        {
            return Ok(Some(Self {
                source: source.clone(),
                result: result.clone(),
                plan: CastPlan::PresentDynamic,
            }));
        }
        if let Some(row) = Self::collect_set(source, result) {
            return Ok(Some(row));
        }
        if let (Kind::Matrix(item, _), Kind::Table(fields, rows)) = (source, result)
            && let Kind::Tuple(items) = item.as_ref()
        {
            return Self::tuple_rows(source, items, fields, rows).map(Some);
        }
        let result = match (source, result) {
            (Kind::Matrix(a, actual), Kind::Matrix(b, axes))
                if **a == Kind::String
                    && let Kind::Option(payload) = b.as_ref()
                    && matches!(payload.as_ref(), Kind::Numeric(n) if n.unit.is_scalar() && n.interval.is_none())
                    && (axes.is_empty() || axes == actual) =>
            {
                // Retain the text producer's axes even for an unranked receiver.
                Kind::Matrix(b.clone(), actual.clone())
            }
            (Kind::Bool | Kind::Numeric(_), Kind::String) => result.clone(),
            (Kind::String, Kind::Option(payload)) if matches!(payload.as_ref(), Kind::Numeric(n) if n.unit.is_scalar() && n.interval.is_none()) => {
                result.clone()
            }
            (Kind::Matrix(cell, _), Kind::Set(key) | Kind::ExactSet(key, _)) => {
                if source.affine() || result.affine() {
                    return Err("a set store requires copyable keys".into());
                }
                // A same-domain quantity or nominal key still needs its
                // semantic store. A storage cast cannot erase the key domain.
                if matches!(result, Kind::Set(_)) && cell == key && declared_type(cell).is_err() {
                    return Ok(None);
                }
                // Infer only key axes. The enclosing matrix contributes no
                // size witness for a collection that removes duplicates.
                match (cell.as_ref(), key.as_ref()) {
                    (Kind::Matrix(_, _), Kind::Matrix(_, _)) if key.accepts(cell) => match result {
                        Kind::ExactSet(_, count) => Kind::ExactSet(cell.clone(), *count),
                        _ => Kind::Set(cell.clone()),
                    },
                    _ => result.clone(),
                }
            }
            (Kind::Matrix(..), Kind::Map(key, _)) => {
                if source.affine()
                    || result.affine()
                    || !declared_type(key)?.satisfies(mech_core::BuiltinKindPredicate::Keyable)
                {
                    return Err("a map store requires copyable pairs and a keyable domain".into());
                }
                result.clone()
            }
            _ => return Ok(None),
        };
        let plan = mech_core::plan_checked_store(
            &Self::conversion_input(source, &result)?,
            &declared_type(&result)?,
        )
        .map_err(|error| error.to_string())?;
        Ok(Some(Self {
            source: source.clone(),
            result,
            plan: CastPlan::Convert(plan),
        }))
    }

    pub(super) fn new(source: &Kind, requested: &Kind) -> Result<Self> {
        if let Some(row) = Self::collect_set(source, requested) {
            return Ok(row);
        }
        // A storage conversion cannot discard a unit, owner, refinement or
        // nominal identity. Open destination axes preserve the source shape.
        let scalar = |kind: &Kind| {
            matches!(kind, Kind::Bool | Kind::String | Kind::Index)
                || matches!(kind, Kind::Numeric(n) if n.unit.is_scalar() && n.interval.is_none())
        };
        let result = match (source, requested) {
            (Kind::Matrix(a, actual), Kind::Matrix(b, axes))
                if scalar(a)
                    && scalar(b)
                    && (axes.is_empty()
                        || (axes.len() == actual.len()
                            && axes.iter().zip(actual).all(|(axis, extent)| {
                                matches!(axis, Size::Any) || axis == extent
                            }))) =>
            {
                Kind::Matrix(b.clone(), actual.clone())
            }
            (Kind::Numeric(n), Kind::String) if n.unit.is_scalar() && n.repr.is_integer() => {
                Kind::String
            }
            (Kind::Numeric(n), Kind::Numeric(to))
                if n.unit.is_scalar()
                    && n.repr.is_integer()
                    && scalar(requested)
                    && n.repr.lossless_to(to.repr) =>
            {
                requested.clone()
            }
            (a, b) if scalar(a) && scalar(b) => b.clone(),
            _ => return Err("incompatible local occurrence annotation".into()),
        };
        let plan = mech_core::plan_explicit_cast(
            &Self::conversion_input(source, &result)?,
            &declared_type(&result)?,
        )
        .map_err(|error| error.to_string())?;
        Ok(Self {
            source: source.clone(),
            result,
            plan: CastPlan::Convert(plan),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expr {
    Fsm(
        Box<crate::source_semantics::FsmLayout>,
        Vec<Expr>,
        Site<Vec<Kind>>,
    ),
    Pipe {
        initial: Box<Expr>,
        count: ApplicationCount<Box<Expr>>,
        step: Box<Expr>,
        checked: Site<CheckedRepeat>,
    },
    Name(String),
    Cast(String, Box<Kind>, Site<CheckedCast>),
    Port(String, Site<CheckedRead>),
    IndexLiteral(std::num::NonZeroU64),
    // Keep the magnitude open until the operation or receiving boundary
    // fixes its representation. A suffix is a checked conversion site.
    // Bounds are normalized for arithmetic. Keep the exact schema endpoint
    // as well, since e.g. 1..10 and 1..=9 have different public identities.
    Number(
        Box<Number>,
        Option<Box<Kind>>,
        Option<Box<mech_core::IntegerInterval>>,
    ),
    // An authored type survives fresh specialization. A previously
    // checked destination cannot supply the next instance's context.
    Empty(Site<Kind>, Option<Box<Kind>>),
    Tag {
        name: String,
        annotation: Option<Box<Kind>>,
        value: Option<Box<Expr>>,
        checked: Site<CheckedTag>,
    },
    Literal(crate::source_semantics::ScalarLiteral, Site<Kind>),
    Key(String),
    // The source type can have more information than the arithmetic
    // domain, including an open interval endpoint or a typed dimension.
    Kind(Site<crate::source_semantics::TypeLiteral>),
    Negate(Box<Expr>, UnarySite),
    Binary(Box<Expr>, String, Box<Expr>, Site<CheckedBinary>),
    Range(
        Vec<Expr>,
        mech_syntax::document::CanonicalOperator,
        Site<CheckedRange>,
    ),
    Match(Box<Expr>, Vec<Arm>, Site<CheckedMatch>),
    Call(String, Vec<Expr>, CallLayout, Site<CheckedCall>),
    Lambda(Vec<(String, Option<Param>)>, Box<Expr>, Site<CheckedLambda>),
    Index(Box<Expr>, Box<Expr>, SelectionSite),
    Axis(Box<Expr>, Box<[Option<Expr>]>, Site<CheckedAxes>),
    Field(Box<Expr>, Vec<String>, SelectionSite),
    Tuple(Vec<Expr>),
    Matrix(Vec<Vec<Expr>>, Site<CheckedAssembly>),
    Table {
        columns: Vec<(String, Option<Kind>)>,
        rows: Vec<Vec<Expr>>,
        checked: Site<CheckedTable>,
    },
    Record(Vec<(String, Option<Kind>, Expr)>),
    Set(Vec<Expr>, Site<CheckedKeys>),
    Map {
        checked: Site<CheckedKeys>,
        entries: Vec<(Expr, Expr)>,
        unsigned_counts: bool,
    },
    Comprehension {
        target: IterationTarget,
        checked: Site<CheckedIteration>,
        value: Box<Expr>,
        clauses: Vec<Clause>,
    },
}

/// One-based byte columns match the diagnostic coordinates of write sites.
pub(super) fn location(node: &mech_syntax::document::SyntaxNode) -> (usize, usize) {
    use mech_syntax::document::TokenFlags;
    // Operator nodes own the gap immediately before the token.
    let range = node.range();
    let mut start = range.start;
    if node
        .source()
        .byte_at(start)
        .is_some_and(|b| b.is_ascii_whitespace())
    {
        for token in node.tokens() {
            if !token.flags().contains(TokenFlags::TRIVIA)
                && token.text().is_ok_and(|text| !text.trim().is_empty())
            {
                start = token.range().start;
                break;
            }
        }
    }
    let (line, column) = node.source().line_index().line_and_byte_column(start);
    (line + 1, column.0 as usize + 1)
}

impl Statement {
    pub(super) fn diagnostic(&self, error: CheckError) -> CheckError {
        let Some(node) = &self.checked.source else {
            return error;
        };
        // A literal or bare name has no separate operation site. The
        // statement retains its receiving expression even in that case.
        let value = node.first_child(mech_syntax::document::SyntaxKind::Expression);
        error.definition(node).at(value.as_ref().unwrap_or(node))
    }
}

impl Expr {
    /// Previous operators in a left fold, nearest parent first. A single
    /// operation needs no allocation. Right operands are independent trees.
    pub(crate) fn binary_prefix(&self) -> Vec<&Self> {
        let mut steps = Vec::new();
        let mut e = self;
        while let Self::Binary(left, ..) = e {
            if !matches!(left.as_ref(), Self::Binary(..)) {
                break;
            }
            steps.push(left.as_ref());
            e = left;
        }
        steps
    }

    /// Refer to the retained occurrence. A repeated call on the same line
    /// can have a different receiver, argument or ownership obligation.
    pub(crate) fn occurrence(&self) -> Option<&mech_syntax::document::SyntaxNode> {
        let source = match self {
            Self::Call(_, _, _, site) => &site.source,
            Self::Port(_, site) => &site.source,
            Self::Literal(_, site) => &site.source,
            Self::Binary(_, _, _, site) => &site.source,
            Self::Range(_, _, site) => &site.source,
            Self::Match(_, _, site) => &site.source,
            Self::Set(_, site) => &site.source,
            Self::Matrix(_, site) => &site.source,
            Self::Table { checked, .. } => &checked.source,
            Self::Cast(_, _, site) => &site.source,
            Self::Negate(_, site) => &site.source,
            Self::Lambda(_, _, site) => &site.source,
            Self::Axis(_, _, site) => &site.source,
            Self::Index(_, _, site) | Self::Field(_, _, site) => &site.source,
            Self::Fsm(_, _, checked) => &checked.source,
            Self::Pipe { checked, .. } => &checked.source,
            Self::Tag { checked, .. } => &checked.source,
            Self::Comprehension { checked, .. } => &checked.source,
            _ => return None,
        };
        source.as_ref()
    }

    pub(super) fn diagnostic(&self, message: CheckError) -> CheckError {
        let Some(node) = self.occurrence() else {
            return message;
        };
        message.occurrence(node)
    }
}

impl Module {
    pub(super) fn lower_block(&self, body: Vec<syntax::Statement>) -> CheckResult<Vec<Statement>> {
        body.into_iter()
            .map(|stmt| self.lower_statement(stmt))
            .collect()
    }

    pub(super) fn lower_statement(&self, stmt: syntax::Statement) -> CheckResult<Statement> {
        use syntax::Form as S;
        let line = stmt.line;
        let form = match stmt.form {
            S::Define {
                name,
                annotation,
                mutable,
                value,
            } => {
                let (annotation, timing) = annotation
                    .map(|k| self.binding_position(&stmt.node, &k))
                    .transpose()?
                    .unwrap_or_default();
                Form::Define {
                    name,
                    annotation,
                    timing,
                    mutable,
                    value: self.resolve_operand(&value)?,
                }
            }
            S::Destructure { names, value } => Form::Destructure {
                names: names
                    .into_iter()
                    .map(|(name, node)| (name, Site::at(&node)))
                    .collect(),
                value: self.resolve_operand(&value)?,
            },
            S::ActivationMatch(alternatives) => {
                let mut arms = Vec::with_capacity(alternatives.len());
                for (choice, statements) in alternatives {
                    let block = self.lower_block(statements)?;
                    let mut arm = self.arm_pattern(&choice, true, Expr::Tuple(Vec::new()))?;
                    arm.block = block;
                    arms.push(arm);
                }
                let outputs = Arm::destinations(&arms)
                    .into_iter()
                    .map(|name| Expr::Name(name.to_owned()))
                    .collect::<Vec<_>>();
                let result = match outputs.as_slice() {
                    [one] => one.clone(),
                    _ => Expr::Tuple(outputs),
                };
                for arm in &mut arms {
                    arm.value = result.clone();
                }
                Form::Evaluate(Expr::Match(
                    Box::new(Expr::Name(ACTIVATION_PAYLOAD.into())),
                    arms,
                    Site::at(&stmt.node),
                ))
            }
            S::Update {
                target,
                operator,
                value,
            } => Form::Update {
                target: match self.resolve_operand(&target)? {
                    // Writes carry the selected protocol on their statement.
                    Expr::Port(path, _) => Expr::Name(path),
                    // Both [:] and [:,:] address the whole matrix for a
                    // write. Only a read through [:] produces a column.
                    Expr::Axis(base, selectors, site) if matches!(selectors.as_ref(), [None]) => {
                        Expr::Axis(base, Box::new([None, None]), site)
                    }
                    other => other,
                },
                checked: Site::at(&stmt.node),
                operator,
                value: self.resolve_operand(&value)?,
            },
            S::Function(f) => Form::Function(
                self.lower_function(f, line, &stmt.node)?,
                Site::at(&stmt.node),
            ),
            S::Assert(label, expr) => Form::Assert(label, self.resolve_operand(&expr)?),
            S::Evaluate(value) => Form::Evaluate(self.resolve_operand(&value)?),
            _ => return Err(format!("line {line}: expected a value statement").into()),
        };
        Ok(Statement {
            line,
            form,
            checked: Site::at(&stmt.node),
        })
    }

    pub(super) fn lower_match_arm(
        &self,
        arm: &syntax::Arm,
        tuple_subject: bool,
    ) -> CheckResult<Arm> {
        let lowered = self.lower_arm(arm, tuple_subject)?;
        if lowered.tuple_names().next().is_some() {
            lowered.parameters.get_or_init(|| {
                Box::new(
                    lowered
                        .tuple_names()
                        .map(|(i, name)| (i, name.to_owned()))
                        .collect(),
                )
            });
        }
        Ok(lowered)
    }

    fn lower_arm(&self, arm: &syntax::Arm, tuple_subject: bool) -> CheckResult<Arm> {
        self.arm_pattern(arm, tuple_subject, self.resolve_operand(&arm.value)?)
    }

    fn arm_pattern(&self, arm: &syntax::Arm, tuple_subject: bool, value: Expr) -> CheckResult<Arm> {
        let operand = |e: &Option<_>| e.as_ref().map(|n| self.resolve_operand(n)).transpose();
        use mech_syntax::document::{AstNode, PatternSyntax, PatternValueSyntax as P};
        let field = |p: &PatternSyntax| -> CheckResult<_> {
            match p.value() {
                Some(P::Wildcard(_)) => Ok(None),
                Some(P::Expression(e)) => self.resolve_operand(e.syntax()).map(Some),
                _ => Err(syntax::retained::unsupported(p.syntax()).into()),
            }
        };
        // Preserve the complete pattern, including its source occurrence,
        // until the subject's schema is known in this specialization.
        let pattern = if let Some(pattern) = &arm.pattern {
            match pattern.value() {
                Some(P::Tuple(tuple)) if !tuple_subject => ArmPattern::Fields(
                    tuple
                        .items()
                        .iter()
                        .map(field)
                        .collect::<CheckResult<_>>()?,
                ),
                Some(P::Wildcard(_)) => ArmPattern::Fields(vec![None]),
                // An annotated lexical name can select the payload of an
                // option. Resolve it in the subject's pattern scope.
                Some(P::Expression(e))
                    if !crate::source_semantics::is_tag_pattern(&e)
                        && crate::source_semantics::singleton_set_item(&e).is_none()
                        && !crate::source_semantics::is_absence_pattern(&e)
                        && !crate::source_semantics::standalone_pattern_variable(&e)
                            .is_some_and(|v| v.annotation().is_some()) =>
                {
                    ArmPattern::Fields(vec![Some(self.resolve_operand(e.syntax())?)])
                }
                Some(_) => ArmPattern::Structural(Site::at(pattern.syntax())),
                None => return Err(syntax::retained::unsupported(pattern.syntax()).into()),
            }
        } else {
            ArmPattern::Fields(vec![None])
        };
        Ok(Arm {
            bare_integer: crate::source_semantics::bare_decimal(&arm.value).is_some(),
            parameters: Site::at(&arm.value),
            capture: None,
            pattern,
            guard: operand(&arm.guard)?,
            guard_source: arm.guard.clone(),
            block: Vec::new(),
            value,
        })
    }

    pub(super) fn lower_function(
        &self,
        f: syntax::Function,
        line: usize,
        declaration: &mech_syntax::document::SyntaxNode,
    ) -> CheckResult<Function> {
        let signature = self.signature(&f, line)?;
        let outputs = f
            .output
            .into_iter()
            .chain(f.additional_outputs.into_iter().map(|(name, _)| name))
            .collect::<Vec<_>>();
        let body = match f.body {
            syntax::Body::Block(stmts) => {
                let mut block = self.lower_block(stmts)?;
                // Read the completed block's result in header order. A
                // single named result may already be an input binding.
                if !outputs.is_empty() {
                    let result = match outputs.as_slice() {
                        [name] => Expr::Name(name.clone()),
                        names => Expr::Tuple(names.iter().cloned().map(Expr::Name).collect()),
                    };
                    block.push(Statement {
                        line,
                        form: Form::Evaluate(result),
                        checked: Site::at(declaration),
                    });
                }
                Body::Block(block)
            }
            syntax::Body::Match(arms) => Body::Match(
                arms.into_iter()
                    .map(|arm| {
                        // With one tuple parameter the pattern describes fields of
                        // that value. With several parameters it lists the arguments.
                        let tuple_subject = signature.inputs.len() == 1
                            && matches!(signature.inputs[0].kind, Kind::Tuple(_));
                        let mut lowered = self.lower_arm(&arm, tuple_subject)?;
                        let recursive = self.is_recursive(&f.name);
                        if recursive {
                            lowered.capture = crate::source_semantics::recursive_arm_capture(
                                arm.pattern.as_ref(),
                                arm.guard.as_ref(),
                                &arm.value,
                                signature
                                    .inputs
                                    .iter()
                                    .filter(|p| {
                                        !matches!(p.kind, Kind::Context(_) | Kind::Function(_))
                                    })
                                    .filter_map(|p| p.name.as_deref()),
                            )?;
                        }
                        let mut parameters =
                            (recursive && lowered.capture.is_none()).then(Vec::new);
                        for (i, param) in signature.inputs.iter().enumerate() {
                            let Some(name) = param.name.as_deref() else {
                                continue;
                            };
                            if matches!(param.kind, Kind::Context(_) | Kind::Function(_)) {
                                continue;
                            }
                            // A pattern that repeats the formal is irrefutable.
                            // Keep its position so a recursive match can rebind
                            // the current visit instead of capturing the seed.
                            if let ArmPattern::Fields(fields) = &mut lowered.pattern
                                && fields.len() == signature.inputs.len()
                                && matches!(&fields[i], Some(Expr::Name(n)) if n == name)
                            {
                                fields[i] = None;
                                if let Some(bound) = &mut parameters {
                                    bound.push((i, name.to_owned()));
                                }
                            }
                        }
                        if let Some(bound) = parameters {
                            lowered.parameters.get_or_init(|| Box::new(bound));
                        }
                        Ok(lowered)
                    })
                    .collect::<CheckResult<_>>()?,
            ),
        };
        Ok(Function {
            module_inputs: Default::default(),
            name: f.name,
            outputs,
            signature,
            body,
        })
    }
}

/// The numeric payload is checked before applying the optional wrapper.
/// An immediate has no other use site that could supply this information.
pub(crate) struct NumericLiteral<'a> {
    pub number: Number,
    pub interval: Option<mech_core::IntegerInterval>,
    pub optional: Option<&'a Kind>,
}

impl Expr {
    pub(super) fn open_index_cell(&self) -> bool {
        matches!(self, Self::Number(n, None, _) if n.is_open() && n.unit().is_none())
    }

    /// Linear reads of an inline list, live row or range yield a column.
    /// A scatter consumes the selector's own layout in occurrence order.
    pub(super) fn linear_selector(&self, write: bool, axes: &[Size]) -> bool {
        matches!(self, Self::Range(..))
            || (!write
                && (axes.is_empty()
                    || matches!(axes, [Size::Fixed(1), Size::Name(_) | Size::Any])
                    || matches!(self, Self::Matrix(rows, _)
                        if rows.iter().flatten().all(Self::open_index_cell))))
    }

    /// Only an open, nonnegative integer range can inherit the ordinal
    /// context of a selector or argument. A generator alone supplies
    /// no numeric context to its source.
    pub(super) fn open_ordinal_range(&self) -> bool {
        matches!(self, Self::Range(bounds, _, _) if bounds.iter().all(|arg|
            matches!(arg, Self::Number(n, None, _)
                if n.is_open_integer_literal() && n.as_u64().is_some())))
    }

    pub(super) fn ordinal_range(&self) -> Option<Kind> {
        self.open_ordinal_range().then(|| {
            Kind::Matrix(
                Box::new(Kind::Numeric(NumericKind::scalar(Repr::U64))),
                vec![],
            )
        })
    }

    fn parent_place(&self) -> Option<&Self> {
        match self {
            Self::Index(base, ..) | Self::Axis(base, ..) | Self::Field(base, ..) => Some(base),
            _ => None,
        }
    }

    /// A place follows one owner through successive projections. Walk in
    /// evaluation order so that an inner selector can supply the next extent.
    pub(crate) fn place_path(&self) -> Option<(&str, Vec<&Self>)> {
        let mut root = self;
        let mut path = Vec::new();
        while let Some(parent) = root.parent_place() {
            path.push(root);
            root = parent;
        }
        let Self::Name(name) = root else { return None };
        path.reverse();
        Some((name, path))
    }

    pub(crate) fn place_root(&self) -> Option<&str> {
        let mut root = self;
        while let Some(parent) = root.parent_place() {
            root = parent;
        }
        match root {
            Expr::Name(name) => Some(name),
            _ => None,
        }
    }

    /// Both spellings address the same physical column and row. Keep the
    /// selection sites in source order because their intermediate types differ.
    pub(crate) fn table_cell(
        &self,
    ) -> Option<(&Self, &str, &Self, &SelectionSite, &SelectionSite)> {
        match self {
            Self::Field(base, key, field)
                if let [key] = key.as_slice()
                    && let Self::Index(table, i, site) = base.as_ref() =>
            {
                Some((table, key, i, site, field))
            }
            Self::Index(base, i, site)
                if let Self::Field(table, key, field) = base.as_ref()
                    && let [key] = key.as_slice() =>
            {
                Some((table, key, i, field, site))
            }
            _ => None,
        }
    }

    pub(crate) fn is_invocation(&self) -> bool {
        matches!(self, Self::Call(..) | Self::Pipe { .. })
    }

    /// Apply the spelling's own suffix before the receiving context.
    /// A signed minimum must be negated before checking the positive
    /// magnitude against its representation. Nominals need lexical rights
    /// and are resolved separately in their defining environment.
    pub(crate) fn numeric_literal(&self) -> CheckResult<Option<NumericLiteral<'_>>> {
        let (literal, negative) = match self {
            Expr::Negate(inner, _) => (inner.as_ref(), true),
            expr => (expr, false),
        };
        let Expr::Number(raw, suffix, schema) = literal else {
            return Ok(None);
        };
        let (payload, optional) = match suffix.as_deref() {
            Some(k @ Kind::Option(inner)) => (Some(inner.as_ref()), Some(k)),
            other => (other, None),
        };
        if let Some(interval) = schema
            && Some(&catalog::platform_kind(
                &mech_core::KindExpr::IntegerInterval(**interval),
            )?) != payload
        {
            return Err("interval literal disagrees with its checked storage".into());
        }
        let number = match payload {
            None if negative => raw.negate()?,
            None => (**raw).clone(),
            Some(Kind::Numeric(k)) => {
                let convert = |n: &Number| {
                    n.convert(k, Destination::Initializer).map_err(|reason| {
                        if reason == "floating overflow" {
                            CheckError::new("source-semantics/invalid-number-literal", reason)
                        } else {
                            Value::numeric_failure(n, Some(k), reason)
                        }
                    })
                };
                if negative && k.repr.domain().is_some_and(|d| d.lo < 0.into()) {
                    convert(&raw.negate()?)?
                } else if negative {
                    convert(raw)?.negate().map_err(|reason| {
                        CheckError::new("source-semantics/non-negatable-kind", reason)
                    })?
                } else {
                    convert(raw)?
                }
            }
            Some(_) => return Ok(None),
        };
        Ok(Some(NumericLiteral {
            number,
            interval: schema.as_deref().copied(),
            optional,
        }))
    }
}
