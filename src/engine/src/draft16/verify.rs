//! Check the completed specializations before creating any semantic graph
//! edges. This pass examines records and witness references only. It must
//! never resolve a name or repeat numeric inference.
use super::instruction::Site;
use super::*;
use mech_syntax::document::SyntaxNode;
use std::fmt::Debug;

struct Failure(Option<SyntaxNode>, String);
type Check<T = ()> = std::result::Result<T, Failure>;

impl Extent {
    fn in_scope<'a>(
        &self,
        input: impl Fn(usize) -> Option<&'a Kind> + Copy,
        output: Option<&Kind>,
    ) -> bool {
        fn axis(kind: &Kind, location: &MatrixAxis) -> bool {
            let mut visible = false;
            kind.visit_extent_pairs(kind, |path, axis, _, _| {
                visible |= location.members.as_ref() == path && location.axis == axis;
            });
            visible
        }
        match self {
            Self::Scalar(i) => {
                matches!(input(*i), Some(Kind::Numeric(n)) if n.repr == Repr::U64 && n.unit.is_scalar())
            }
            Self::InputAxis(i, a) => input(*i).is_some_and(|kind| axis(kind, a)),
            Self::ResultAxis(a) => output.is_some_and(|k| axis(k, a)),
            Self::Computed(_, pair) => pair.iter().all(|e| e.in_scope(input, output)),
            Self::Constant(_) => true,
        }
    }
}

impl instruction::CheckedInterval {
    fn verify<'a>(
        &self,
        input: impl Fn(usize) -> Option<&'a Kind> + Copy,
        destination: &Kind,
    ) -> Result<()> {
        use mech_syntax::document::CanonicalOperator::{GreaterThanEqual, LessThan, LessThanEqual};
        let Kind::Numeric(storage) = &self.storage else {
            return Err("invalid interval representation".into());
        };
        let mut lower = false;
        let mut upper = None;
        for (extent, op) in &self.bounds {
            if !extent.in_scope(input, None) {
                return Err("out-of-scope interval witness".into());
            }
            let CheckedOperation::Comparison(operator, comparison) = op else {
                return Err("invalid interval comparison".into());
            };
            if comparison.left.kind() != Some(storage)
                || !comparison
                    .right
                    .kind()
                    .is_some_and(|r| r.unit == storage.unit && r.repr == Repr::U64)
            {
                return Err("invalid interval comparison".into());
            }
            match operator {
                GreaterThanEqual if !lower => lower = true,
                LessThan | LessThanEqual if upper.is_none() => {
                    upper = Some(*operator == LessThanEqual)
                }
                _ => return Err("invalid interval polarity".into()),
            }
        }
        if let Kind::Refinement(base, lo, hi, closed) = destination {
            let live = |term: &Size| !matches!(term, Size::Fixed(_) | Size::Integer(_));
            if !base.accepts(&self.storage)
                || lower != live(lo)
                || upper != live(hi).then_some(*closed)
            {
                return Err("incomplete interval evidence".into());
            }
        } else if &self.storage != destination || self.bounds.is_empty() {
            return Err("inconsistent interval receiver".into());
        }
        Ok(())
    }
}

impl SizeChecks {
    fn verify<'a>(
        &self,
        input: impl Fn(usize) -> Option<&'a Kind> + Copy,
        output: Option<&Kind>,
        missing: &str,
    ) -> Result<()> {
        if let Some(plan) = &self.interval {
            plan.verify(input, output.ok_or(missing)?)?;
        } else if matches!(output, Some(Kind::Refinement(..))) {
            return Err("missing result interval".into());
        }
        for (witness, target) in self.pairs() {
            if !witness.in_scope(input, output) || !target.in_scope(input, output) {
                return Err("out-of-scope extent witness".into());
            }
        }
        Ok(())
    }
}

// An advertised callable is only a candidate. Check the write limit of
// the exact leased specialization at each verified use.
fn check_specialized_callback(
    slot: &Signature,
    signature: &Signature,
    summary: &Summary,
) -> Result<()> {
    let mut candidate = signature.clone();
    candidate.writes = summary.writes.limit();
    if !slot.accepts(&candidate) {
        return Err("incompatible checked callback target".into());
    }
    Ok(())
}

impl CheckedCall {
    fn verify(&self, count: usize) -> Result<()> {
        let params = &self.signature.inputs;
        if [
            params.len(),
            self.inputs.len(),
            self.functions.len(),
            self.conversions.len(),
        ]
        .iter()
        .any(|&n| n != count)
        {
            return Err("incomplete ordered argument list".into());
        }
        if let Dispatch::Fold(step) = &self.target {
            let [Kind::Matrix(cell, _), seed, Kind::Function(sig)] = self.inputs.as_slice() else {
                return Err("incomplete fold signature".into());
            };
            let expected = Self::fold_step(sig).map_err(|error| error.to_string())?;
            if step.as_ref() != &expected
                || &expected.inputs[0] != seed
                || &expected.inputs[1] != cell.as_ref()
                || seed != self.signature.result.as_ref()
                || self.signature.writes != Some(0)
                || params
                    .iter()
                    .map(|param| param.name.as_deref())
                    .ne(crate::source_semantics::FOLD_PARAMETERS.map(Some))
                || params
                    .iter()
                    .zip(&self.inputs)
                    .any(|(p, k)| p.consume || &p.kind != k)
                || self.summary != Summary::open(&self.signature)?
                || self.conversions != [Destination::Argument; 3]
            {
                return Err("inconsistent fold step".into());
            }
        }
        if matches!(self.target, Dispatch::Enumerate | Dispatch::Replace)
            && (self
                .target
                .collection_result(&self.inputs)
                .map_err(|error| error.to_string())?
                != *self.signature.result
                || params
                    .iter()
                    .zip(&self.inputs)
                    .any(|(p, k)| p.consume || &p.kind != k)
                || self.signature.writes != Some(0)
                || params.iter().any(|p| {
                    p.name.as_deref()
                        != matches!(self.target, Dispatch::Enumerate).then_some("values")
                })
                || self.summary != Summary::local(&self.signature, false)?
                || self.order != Default::default()
                || self
                    .conversions
                    .iter()
                    .any(|site| *site != Destination::Operand))
        {
            return Err("invalid collection intrinsic".into());
        }
        let lift = if matches!(self.target, Dispatch::Linked(_)) {
            Self::lifted_result(&self.signature, &self.inputs).map_err(|error| error.to_string())?
        } else {
            None
        };
        if self.collection_lift != lift {
            return Err("inconsistent function collection lift".into());
        }
        if let Some((i, _)) = lift {
            Self::check_lift_effects(&self.summary).map_err(|error| error.to_string())?;
            if self.conversions[i] != Destination::Argument {
                return Err("invalid lifted argument conversion".into());
            }
        }
        if !self.order.valid_for(count) {
            return Err("invalid call argument permutation".into());
        }
        let mut intervals = self.sizes.intervals.iter();
        for (i, p) in params.iter().enumerate() {
            if matches!(p.kind, Kind::Refinement(..)) {
                let Some((position, plan)) = intervals.next() else {
                    return Err("missing input interval".into());
                };
                if *position != i {
                    return Err("misbound input interval".into());
                }
                plan.verify(|j| params.get(j).map(|p| &p.kind), &p.kind)?;
            }
        }
        if intervals.next().is_some() {
            return Err("unexpected input interval".into());
        }
        if let Dispatch::Catalog(call) = &self.target {
            let selected = &call.overload;
            let [output] = selected.outputs.as_ref() else {
                return Err("incomplete catalog output".into());
            };
            if selected.candidate_ids.is_empty()
                || selected.conversions.len() != count
                || matches!(&call.binding,
                    catalog::CatalogBinding::Export(e) | catalog::CatalogBinding::InternalOperator(e)
                    if !call.binding.accepts(e))
                || call.contract.interaction != mech_core::ExternalInteraction::Pure
                || self.signature.writes != Some(0)
                || self.summary.writes != Bound::ZERO
                || !self.summary.requires.is_empty()
                || catalog::platform_kind(output.kind())? != *self.signature.result
            {
                return Err("inconsistent catalog selection".into());
            }
            for (input, conversion) in params.iter().zip(&selected.conversions) {
                if input.consume || catalog::platform_kind(conversion.target.kind())? != input.kind
                {
                    return Err("inconsistent catalog conversion".into());
                }
            }
        }
        if let Dispatch::Constructor = self.target
            && (count != 1
                || !matches!(&*self.signature.result,Kind::Nominal{repr,..} if **repr==params[0].kind))
        {
            return Err("inconsistent nominal representation".into());
        }
        for (conditions, result, missing) in [
            (&self.sizes.inputs, None, "missing input witness"),
            (
                &self.sizes.returns,
                Some(self.signature.result.as_ref()),
                "missing return obligation",
            ),
        ] {
            conditions.verify(|i| params.get(i).map(|p| &p.kind), result, missing)?;
        }
        if self.summary.observations().count() != self.observations.len() {
            return Err("incomplete call observations".into());
        }
        self.summary.verify_obligations(&self.signature)?;
        if let Dispatch::Slot(_) = &self.target
            && Summary::open(&self.signature)? != self.summary
        {
            return Err("incomplete open call obligations".into());
        }
        Ok(())
    }
}

impl instruction::CheckedMatch {
    pub(super) fn validate(&self, arms: &[Arm]) -> CheckResult<()> {
        if arms.len() != self.exits.len()
            || matches!(self.result, Kind::Any)
            || self.effectful != self.exits.iter().any(|exit| exit.writes)
        {
            return Err("inconsistent match result".into());
        }
        if let Some(choice) = &self.callback {
            let Kind::Function(slot) = &self.result else {
                return Err("unexpected match callback".into());
            };
            if choice.targets.len() != arms.len()
                || arms.iter().any(|arm| !arm.block.is_empty() || !matches!(arm.value, Expr::Name(_)))
                || choice
                    .output
                    .as_ref()
                    .is_some_and(|out| !out.valid_for(slot.inputs.len()))
            {
                return Err("inconsistent callback alternatives".into());
            }
        }
        for (arm, exit) in arms.iter().zip(&self.exits) {
            let guarded = exit.guarded;
            if arm.condition().is_some() != guarded
                || exit.destination != self.destination
                || (self.result != exit.result && !self.result.accepts(&exit.result))
            {
                return Err("inconsistent match exit".into());
            }
            let fields = arm
                .parameters
                .get()
                .into_iter()
                .flat_map(|p| p.iter())
                .map(|(i, name)| (*i, name.as_str()));
            if fields.ne(arm.tuple_names())
                || (self.effectful && arm.tuple_names().next().is_some())
            {
                return Err("inconsistent tuple match bindings".into());
            }
            if self.effectful
                && !self.activation
                && arm.structural().is_some_and(|p| !p.bindings().is_empty())
            {
                return Err("provider effects cannot capture structural bindings".into());
            }
        }
        Arm::check_coverage(arms, self.inputs(arms), self.activation)
    }
}

impl Arm {
    pub(super) fn check_coverage(
        arms: &[Arm],
        inputs: &[Kind],
        activation: bool,
    ) -> CheckResult<()> {
        use crate::structural_coverage::{
            StructuralCoveragePattern as Pattern, StructuralCoverageSpace as Space,
            StructuralPatternCoverage,
        };
        let mut coverage = StructuralPatternCoverage::new(Space::Tuple(
            inputs
                .iter()
                .map(|kind| match kind {
                    Kind::Bool => Space::Bool,
                    Kind::Enum { .. } => crate::source_semantics::structural_coverage_space(
                        &kind.tag_schema().expect("enum schema"),
                    ),
                    _ if inputs.len() == 1 => arms
                        .iter()
                        .find_map(Arm::structural)
                        .map_or(Space::Opaque, |pattern| pattern.space()),
                    _ => Space::Opaque,
                })
                .collect(),
        ));
        for arm in arms {
            if activation && coverage.is_complete() {
                let error = CheckError::new(
                    "source-semantics/unreachable-activation-arm",
                    "an unguarded irrefutable activation arm must be last",
                );
                return Err(match arm.parameters.source.as_ref() {
                    Some(source) => error.at(source),
                    None => error,
                });
            }
            let guarded = arm.condition().is_some();
            if let instruction::ArmPattern::Structural(site) = &arm.pattern {
                let [subject] = inputs else {
                    return Err("inconsistent structural match subject".into());
                };
                let node = site.source.as_ref().ok_or("missing pattern occurrence")?;
                let plan = arm.structural().ok_or("missing checked match pattern")?;
                if !plan.belongs_to(node, subject)
                    || plan.bindings().iter().any(|(_, kind)| !Arm::can_bind(kind))
                {
                    return Err(CheckError::from("inconsistent structural match pattern").at(node));
                }
                if !guarded {
                    coverage.cover(Pattern::Tuple(Box::new([plan.coverage()])));
                }
                continue;
            }
            if matches!(arm.fields(), [None]) {
                if !guarded {
                    coverage.cover_all();
                }
                continue;
            }
            if arm.fields().len() != inputs.len() {
                return Err("inconsistent match pattern arity".into());
            }
            let mut fields = Vec::with_capacity(inputs.len());
            for (p, k) in arm.fields().iter().zip(inputs) {
                fields.push(match (p, k) {
                    (None, _) => Pattern::Wildcard,
                    (Some(Expr::Name(_)), k) if Arm::can_bind(k) => Pattern::Wildcard,
                    (Some(Expr::Literal(literal, site)), k)
                        if site.get().is_some_and(|kind| kind.as_ref() == k) =>
                    {
                        use crate::source_semantics::LiteralPayload;
                        match (&literal.value, k) {
                            (LiteralPayload::Bool(b), Kind::Bool) => Pattern::Bool(*b),
                            (LiteralPayload::Text(_), Kind::String) => Pattern::Never,
                            _ => return Err("inconsistent match literal".into()),
                        }
                    }
                    (Some(Expr::IndexLiteral(_)), Kind::Index) => Pattern::Never,
                    (Some(value), Kind::Numeric(_)) if value.numeric_literal()?.is_some() => {
                        Pattern::Never
                    }
                    _ => return Err("inconsistent match literal".into()),
                });
            }
            if !guarded {
                coverage.cover(Pattern::Tuple(fields.into_boxed_slice()));
            }
        }
        if !coverage.is_complete() {
            // Specialize the same coverage matrix to a single variant by
            // covering its siblings. A guarded match still needs a fallback.
            let mut missing = Vec::new();
            if activation && let [Kind::Enum { variants, .. }] = inputs {
                for (id, variant) in variants.iter().enumerate() {
                    let mut check = coverage.clone();
                    for (ordinal, sibling) in variants.iter().enumerate() {
                        if ordinal != id {
                            check.cover(Pattern::Tuple(Box::new([Pattern::Enum {
                                ordinal: ordinal as u32,
                                payload: sibling
                                    .payload
                                    .as_ref()
                                    .map(|_| Box::new(Pattern::Wildcard)),
                            }])));
                        }
                    }
                    if !check.is_complete() {
                        missing.push(format!(":{}", variant.name));
                    }
                }
            }
            let message = if missing.is_empty() {
                "missing unguarded cases".to_owned()
            } else {
                format!("missing unguarded cases for {}", missing.join(", "))
            };
            return Err(CheckError::new(
                "source-semantics/non-exhaustive-match",
                message,
            ));
        }
        Ok(())
    }
}

/// A declaration followed by its checked writes in source traversal order.
/// Catalog-dependent choices are added only after verification.
pub(crate) struct VerifiedSlot {
    pub id: Arc<SelectorId>,
    pub signature: Signature,
    pub first: String,
    pub replacements: BTreeMap<mech_syntax::document::NodeId, String>,
}

struct Verify<'a> {
    slots: Vec<VerifiedSlot>,
    fresh_inputs: BTreeSet<mech_core::type_system::kind::Event>,
    module: &'a str,
    linked: &'a Verified<'a>,
    // Globals and handlers run in their own publication region. Every
    // concrete invocation must carry its own result ordering obligation.
    checks_before_return: bool,
    #[cfg(test)]
    dump: Option<&'a mut String>,
}

impl Verify<'_> {
    fn record<'a, T: Debug>(&mut self, site: &'a Site<T>, what: &str) -> Check<&'a T> {
        let record = site.get().ok_or_else(|| {
            Failure(
                site.source.clone(),
                format!("{}: missing checked {what}", self.module),
            )
        })?;
        #[cfg(test)]
        if let Some(s) = self.dump.as_deref_mut() {
            use std::fmt::Write;
            let location = site.source.as_ref().map(|n| (n.id(), n.range()));
            writeln!(s, "{} {location:?} {what} {record:?}", self.module).unwrap();
        }
        Ok(record)
    }

    fn selector(&mut self, module: &Module, statement: &Statement) -> Check {
        let invalid = |reason: &str| Failure(statement.checked.source.clone(), reason.into());
        let record = statement.checked.get();
        let selected = record.and_then(|v| v.selector.as_deref());
        let (name, value, initial) = match &statement.form {
            Form::Define {
                name,
                value,
                mutable: true,
                ..
            } => (name, value, true),
            Form::Update {
                target: Expr::Name(name),
                value,
                operator,
                ..
            } if operator == "=" => (name, value, false),
            _ if selected.is_none() => return Ok(()),
            _ => return Err(invalid("misplaced checked selector")),
        };
        let Some(binding) =
            module.checked.bindings.get(name).filter(|binding| {
                binding.mutable && matches!(binding.value.kind, Kind::Function(_))
            })
        else {
            return if selected.is_none() {
                Ok(())
            } else {
                Err(invalid("selector does not name a mutable callable"))
            };
        };
        let decision = selected.ok_or_else(|| invalid("missing checked selector"))?;
        let occurrence = statement
            .checked
            .source
            .as_ref()
            .ok_or_else(|| invalid("missing selector occurrence"))?;
        if decision.slot.module != self.module
            || decision.slot.name != *name
            || binding.selector.as_ref() != Some(&decision.slot)
            || decision.occurrence != occurrence.id()
            || initial != (decision.slot.declaration == occurrence.id())
            || record.is_none_or(|r| {
                r.kind != binding.value.kind
                    || r.function.is_some()
                    || r.write.is_some()
                    || r.constant.is_some()
                    || r.conversion.is_some()
                    || r.site
                        != if initial {
                            Destination::Initializer
                        } else {
                            Destination::Assignment
                        }
            })
            || !matches!(&binding.value.kind, Kind::Function(sig) if *sig == decision.signature)
        {
            return Err(invalid("misbound checked selector"));
        }
        // Validate the original lexical entry, including private targets.
        // The checked body is still leased by resolve at each actual call.
        let Expr::Name(key) = value else {
            return Err(invalid("unnamed callback target"));
        };
        let Some(Export::Function(callable)) = module.symbols.get(key) else {
            return Err(invalid("invisible callback target"));
        };
        if decision.target.as_ref() != &SelectedFunction::from(callable)
            || !callable.fits_slot(&decision.signature)
        {
            return Err(invalid("inconsistent checked selector target"));
        }
        let target = &decision.target;
        let (_, _, summary) = self
            .linked
            .resolve(&target.origin, None, Some(&target.signature))
            .map_err(|why| invalid(&why))?;
        summary
            .verify_obligations(&target.signature)
            .and_then(|_| summary.check_slot_protocol())
            .and_then(|_| {
                check_specialized_callback(&decision.signature, &target.signature, summary)
            })
            .map_err(|why| invalid(&why))?;
        let prior = self.slots.iter_mut().find(|s| s.id == decision.slot);
        match (initial, prior) {
            (true, None) => self.slots.push(VerifiedSlot {
                id: decision.slot.clone(),
                signature: decision.signature.clone(),
                first: decision.target.origin.clone(),
                replacements: BTreeMap::new(),
            }),
            (false, Some(slot)) => {
                if slot
                    .replacements
                    .insert(decision.occurrence, decision.target.origin.clone())
                    .is_some()
                {
                    return Err(invalid("duplicate selector occurrence"));
                }
            }
            _ => return Err(invalid("duplicate or undeclared checked selector")),
        }
        Ok(())
    }

    fn block(
        &mut self,
        stmts: &[impl std::borrow::Borrow<Statement>],
        outputs: Option<&[String]>,
        region: Option<(&Module, &[ProviderAccess])>,
    ) -> Check {
        for (ordinal, stmt) in stmts.iter().enumerate() {
            let s = stmt.borrow();
            if let Some((module, _)) = region {
                self.selector(module, s)?;
            } else if s.checked.get().is_some_and(|record| record.selector.is_some()) {
                return Err(Failure(s.checked.source.clone(), "selector outside its defining module".into()));
            }
            if let Some(arms) = s.activation_arms() {
                for arm in arms {
                    self.block(&arm.block, None, region)?;
                }
            }
            match &s.form {
                Form::Define { value, .. } | Form::Evaluate(value) => {
                    if let Form::Evaluate(Expr::Field(base, keys, site)) = &s.form {
                        self.field(base, keys, site, FieldUse::Output)?;
                    } else {
                        self.expr(value)?;
                    }
                    let receiver = self.record(&s.checked, "receiver")?;
                    if let Form::Define { timing, .. } = &s.form {
                        self.fresh_inputs
                            .extend(timing.fresh_inputs().iter().cloned());
                    }
                    if let Form::Define { timing, .. } = &s.form
                        && match &receiver.temporal {
                            None => !timing.unrestricted(),
                            Some(decision) => {
                                timing.unrestricted()
                                    || !decision.matches(s.checked.source.as_ref(), None, timing)
                            }
                        }
                    {
                        return Err(Failure(
                            s.checked.source.clone(),
                            "missing or inconsistent temporal destination".into(),
                        ));
                    }
                    if let Some(cast) = receiver.conversion.as_deref()
                        && (receiver.site != Destination::Initializer
                            || receiver.kind != cast.result
                            || !matches!(&s.form, Form::Define { annotation: Some(k), .. }
                                if instruction::CheckedCast::initializer(&cast.source, k)
                                    .ok().flatten().as_ref() == Some(cast)))
                    {
                        return Err(Failure(
                            s.checked.source.clone(),
                            "inconsistent declared store".into(),
                        ));
                    }
                    let plan = &receiver.witnesses;
                    plan.checks
                        .verify(
                            |i| plan.sources.get(i).map(|(_, kind)| kind),
                            Some(&receiver.kind),
                            "missing receiver witness",
                        )
                        .map_err(|msg| Failure(s.checked.source.clone(), msg))?;
                }
                Form::Destructure { names, value } => {
                    use mech_syntax::document::{AstNode, TupleDestructureSyntax};
                    self.expr(value)?;
                    let tuple = self.record(&s.checked, "tuple receiver")?;
                    let error =
                        || Failure(s.checked.source.clone(), "invalid tuple receiver".into());
                    let source = s
                        .checked
                        .source
                        .clone()
                        .and_then(TupleDestructureSyntax::cast)
                        .ok_or_else(error)?;
                    let members = source.names();
                    let base = match &tuple.kind {
                        Kind::Nominal { origin, repr, .. }
                            if self
                                .linked
                                .module(self.module)
                                .is_some_and(|m| m.owns_origin(origin)) =>
                        {
                            repr.as_ref()
                        }
                        kind => kind,
                    };
                    let Kind::Tuple(fields) = base else {
                        return Err(error());
                    };
                    if tuple.site != Destination::Operand
                        || names.len() != members.len()
                        || names.len() > fields.len()
                        || tuple.write.is_some()
                    {
                        return Err(error());
                    }
                    for (((name, site), member), field) in names.iter().zip(members).zip(fields) {
                        let target = self.record(site, "tuple binding")?;
                        let named_result = outputs.is_some_and(|names| names.contains(name));
                        if site.source.as_ref().map(|node| node.id()) != Some(member.syntax().id())
                            || !member.syntax().text().is_ok_and(|text| text == *name)
                            || target.write.is_some()
                            || !target.witnesses.is_empty()
                            || if named_result {
                                target.site != Destination::Return
                            } else {
                                target.site != Destination::Initializer || &target.kind != field
                            }
                        {
                            return Err(Failure(
                                Some(member.syntax().clone()),
                                "inconsistent tuple binding".into(),
                            ));
                        }
                    }
                }
                Form::Update {
                    target,
                    operator,
                    value,
                    checked,
                } => {
                    if let Expr::Field(base, key, site) = target {
                        self.field(base, key, site, FieldUse::Write)?;
                    } else {
                        self.operand(target, true, None)?;
                    }
                    self.expr(value)?;
                    if matches!(target, Expr::Index(..) | Expr::Axis(..) | Expr::Field(..)) {
                        self.verify_place(
                            s,
                            target,
                            operator,
                            checked,
                            &stmts[..ordinal],
                            region.map(|(m, _)| m),
                        )?;
                    }
                    if let Expr::Name(name) = target
                        && name.starts_with('@')
                    {
                        let payload = self.record(&s.checked, "provider payload")?;
                        if !payload.write.as_ref().is_some_and(|write| {
                            name.split_once('/') == Some((&*write.context, &*write.path))
                                && matches!(
                                    (operator.as_str(), write.intent),
                                    ("<-", mech_core::ResourceIntent::Send)
                                        | ("=", mech_core::ResourceIntent::Assign)
                                )
                                && payload.site == Destination::Argument
                                && region.is_none_or(|(module, grants)| {
                                    module.context_provider(&write.context).is_some_and(
                                        |provider| {
                                            grants.iter().any(|grant| {
                                                grant.matches_port(
                                                    provider,
                                                    &write.path,
                                                    &write.operation,
                                                    write.intent,
                                                    &payload.kind,
                                                )
                                            })
                                        },
                                    )
                                })
                        }) {
                            return Err(Failure(
                                s.checked.source.clone(),
                                "inconsistent provider write evidence".into(),
                            ));
                        }
                    } else if operator != "=" {
                        self.binary(
                            checked,
                            operator.trim_end_matches('='),
                            "compound operation",
                        )?;
                    }
                }
                Form::Assert(_, guard) => {
                    if !self.checks_before_return {
                        return Err(Failure(
                            s.checked.source.clone(),
                            "missing assertion order".into(),
                        ));
                    }
                    self.expr(guard)?;
                }
                Form::Function(_, site) => {
                    let local = self.record(site, "local function")?;
                    self.function(&local.body, &local.summary)?;
                }
            }
        }
        Ok(())
    }

    // operand() checks each selector in isolation. Tie those sites to the
    // same mutable declaration, each other, and the final receiving edge.
    fn verify_place(
        &mut self,
        stmt: &Statement,
        target: &Expr,
        operator: &str,
        checked: &Site<CheckedBinary>,
        prior: &[impl std::borrow::Borrow<Statement>],
        module: Option<&Module>,
    ) -> Check {
        let error = || Failure(checked.source.clone(), "inconsistent matrix update".into());
        let (name, path) = target.place_path().ok_or_else(error)?;
        let mut parent = None;
        let mut logical = None;
        for (index, step) in path.iter().enumerate() {
            let last = index + 1 == path.len();
            let (base, result, mask) = match step {
                Expr::Axis(_, _, site) => {
                    let plan = site.get().ok_or_else(error)?;
                    if last && plan.inputs.len() != 2 {
                        return Err(error());
                    }
                    (
                        &plan.base,
                        &plan.result,
                        plan.inputs
                            .iter()
                            .flatten()
                            .any(|k| matches!(k, Kind::Matrix(cell, _) if **cell == Kind::Bool)),
                    )
                }
                Expr::Index(_, _, site) => {
                    let plan = site.get().ok_or_else(error)?;
                    (
                        &plan.base,
                        &plan.result,
                        matches!(&plan.indices, Some(Kind::Matrix(cell, _)) if **cell == Kind::Bool),
                    )
                }
                Expr::Field(_, _, site) => {
                    let plan = site.get().ok_or_else(error)?;
                    (&plan.base, &plan.result, false)
                }
                _ => return Err(error()),
            };
            if let Some(previous) = parent {
                if previous != base {
                    return Err(error());
                }
            } else {
                let local = prior
                    .iter()
                    .rev()
                    .flat_map(|stmt| stmt.borrow().definitions())
                    .find(|(key, ..)| *key == name);
                let valid = match local {
                    Some((_, mutable, site)) => {
                        mutable && site.get().is_some_and(|v| v.kind.accepts(base))
                    }
                    None => module
                        .and_then(|m| m.checked.bindings.get(name))
                        .is_some_and(|b| {
                            b.mutable
                                && b.dynamic_matrix
                                    .as_ref()
                                    .unwrap_or(&b.value.kind)
                                    .accepts(base)
                        }),
                };
                if !valid {
                    return Err(error());
                }
            }
            if mask {
                logical = Some(base);
            }
            parent = Some(result);
        }
        let result = parent.ok_or_else(error)?;
        let receiver = self.record(&stmt.checked, "indexed assignment")?;
        if receiver.write.is_some()
            || !receiver.witnesses.is_empty()
            || receiver.conversion.is_some()
            || if operator == "=" {
                receiver.site != Destination::Assignment
                    || (&receiver.kind != result
                        && !matches!(result, Kind::Matrix(cell, _) if receiver.kind == **cell))
            } else {
                receiver.site != Destination::Compound || &receiver.kind != result
            }
        {
            return Err(Failure(
                stmt.checked.source.clone(),
                "inconsistent indexed assignment".into(),
            ));
        }
        if operator != "="
            && !checked.get().is_some_and(|proof| {
                proof.left
                    == aggregate::arithmetic_target(
                        result,
                        logical,
                        matches!(target, Expr::Index(..)),
                        &proof.right,
                    )
            })
        {
            return Err(error());
        }
        Ok(())
    }

    fn binary(&mut self, site: &Site<CheckedBinary>, op: &str, what: &str) -> Check {
        fn lane(kind: &Kind) -> &Kind {
            match kind {
                Kind::Matrix(element, _) => element,
                _ => kind,
            }
        }
        let checked = self.record(site, what)?;
        let error = |msg: &str| Failure(site.source.clone(), format!("{msg} for {op}"));
        let result = lane(&checked.result);
        let arithmetic = CheckedOperation::arithmetic(op);
        let comparison = CheckedOperation::comparison(op);
        if let Some(numbers) = checked
            .operation
            .as_ref()
            .and_then(CheckedOperation::inputs)
        {
            for (source, resolved) in [&checked.left, &checked.right].into_iter().zip(numbers) {
                if !matches!(lane(source), Kind::Numeric(k) if Some(k) == resolved.kind()) {
                    return Err(error("wrong operand kind"));
                }
            }
        }
        if matches!(
            &checked.operation,
            Some(
                CheckedOperation::Arithmetic(..)
                    | CheckedOperation::Comparison(..)
                    | CheckedOperation::DirectComparison(..)
            )
        ) {
            fn axes(k: &Kind) -> Option<&[Size]> {
                match k {
                    Kind::Matrix(_, axes) => Some(axes),
                    _ => None,
                }
            }
            let (expected, _) = super::backend::matrix_axes(&checked.left, &checked.right)
                .map_err(|_| error("inconsistent operand axes"))?;
            if axes(&checked.result) != expected.as_deref() {
                return Err(error("wrong result axes"));
            }
        }
        match &checked.operation {
            Some(CheckedOperation::Arithmetic(selected, plan)) => {
                if Some(*selected) != arithmetic {
                    return Err(error("wrong primitive"));
                }
                if !matches!(result, Kind::Numeric(kind) if Some(kind) == plan.result.kind()) {
                    return Err(error("wrong result kind"));
                }
                plan.validate_ports(op).map_err(|message| error(&message))?;
            }
            Some(
                selected @ (CheckedOperation::Comparison(..)
                | CheckedOperation::DirectComparison(..)),
            ) => {
                let selected = match selected {
                    CheckedOperation::Comparison(selected, plan) => {
                        use mech_core::type_system::quantity::OperandStep;
                        if !plan.residual.is_scalar() || plan.steps != [OperandStep::Keep; 2] {
                            return Err(error("inconsistent comparison conversion"));
                        }
                        selected
                    }
                    CheckedOperation::DirectComparison(selected) => {
                        if Some(*selected) != eval::direct_comparison(lane(&checked.left), op)
                            || lane(&checked.left) != lane(&checked.right)
                        {
                            return Err(error("wrong direct comparison input"));
                        }
                        selected
                    }
                    CheckedOperation::Arithmetic(..)
                    | CheckedOperation::WholeEquality(..)
                    | CheckedOperation::Concatenate => {
                        unreachable!()
                    }
                };
                if Some(*selected) != comparison {
                    return Err(error("wrong primitive"));
                }
                if result != &Kind::Bool {
                    return Err(error("wrong result kind"));
                }
            }
            Some(CheckedOperation::WholeEquality(selected, call)) => {
                if Some(*selected) != CheckedOperation::equality(op)
                    || !eval::whole_equality(&checked.left)
                    || checked.left != checked.right
                    || checked.result != Kind::Bool
                    || *call.signature.result != checked.result
                    || call.inputs.iter().any(|k| *k != checked.left)
                    || call.signature.inputs.iter().any(|p| p.kind != checked.left)
                    || call.order != Default::default()
                {
                    return Err(error("inconsistent whole equality"));
                }
                self.call(call, 2, Some(catalog::CatalogOperator::Symbol(*selected)))
                    .map_err(|message| error(&message))?;
            }
            Some(CheckedOperation::Concatenate) => {
                if op != "+"
                    || checked.left != Kind::String
                    || checked.right != Kind::String
                    || checked.result != Kind::String
                {
                    return Err(error("wrong string concatenation ports"));
                }
            }
            None if comparison.is_some()
                || (arithmetic.is_some() && matches!(result, Kind::Numeric(_) | Kind::String)) =>
            {
                return Err(error("missing operand plan"));
            }
            None => {}
        }
        Ok(())
    }

    fn call(
        &self,
        call: &CheckedCall,
        count: usize,
        symbol: Option<catalog::CatalogOperator>,
    ) -> Result<()> {
        call.verify(count)?;
        let selected = match &call.target {
            Dispatch::Catalog(c) => Some(c),
            _ => None,
        };
        let binding = selected.map(|c| &c.binding);
        let negation = selected.and_then(|c| c.negation.as_deref());
        let map_membership = match (symbol, count) {
            (Some(op), 2) => op.map_membership(&call.inputs[call.order.parameter(1)]),
            _ => None,
        };
        if negation.is_some() != (map_membership == Some(catalog::MapMembership::Absent)) {
            return Err("inconsistent map membership negation".into());
        }
        let membership = symbol.and_then(|op| op.membership(call.inputs.get(1)?));
        if let Dispatch::IntervalMembership(test) = &call.target {
            if membership.as_ref() != Some(test.as_ref())
                || count != 2
                || *call.signature.result != Kind::Bool
                || call.signature.writes != Some(0)
                || call.summary != Summary::local(&call.signature, false)?
                || call.order != Default::default()
                || call.conversions != [Destination::Operand; 2]
                || call
                    .signature
                    .inputs
                    .iter()
                    .zip(&call.inputs)
                    .any(|(param, kind)| param.consume || param.kind != *kind)
            {
                return Err("inconsistent interval membership".into());
            }
        } else if membership.is_some() {
            return Err("missing interval membership".into());
        } else if let Some(operator) = symbol {
            let expected = if map_membership.is_some() {
                if call.order.parameter(0) != 1
                    || call.order.parameter(1) != 0
                    || *call.signature.result != Kind::Bool
                {
                    return Err("misbound membership key".into());
                }
                "map/contains-key"
            } else {
                catalog::operator_name(operator, call.inputs.iter())
            };
            let module = self
                .linked
                .module(self.module)
                .ok_or("missing operator module")?;
            let host = module.catalog.distribution.as_deref();
            if let Some(not) = negation
                && (not.negation.is_some()
                    || !not.binding.matches_operator("logic/not", host)
                    || not.overload.candidate_ids.is_empty()
                    || not.contract.interaction != mech_core::ExternalInteraction::Pure
                    || !matches!(not.overload.conversions.as_ref(), [input] if catalog::platform_kind(input.target.kind())? == Kind::Bool)
                    || !matches!(not.overload.outputs.as_ref(), [output] if catalog::platform_kind(output.kind())? == Kind::Bool))
            {
                return Err("misbound map membership negation".into());
            }
            if !binding.is_some_and(|b| b.matches_operator(expected, host)) {
                return Err("misbound catalog operator".into());
            }
        } else if matches!(
            binding,
            Some(
                catalog::CatalogBinding::Operator(_) | catalog::CatalogBinding::InternalOperator(_)
            )
        ) {
            return Err("missing catalog export for named call".into());
        }
        if call.summary.checks_before_return && !self.checks_before_return {
            return Err("missing forwarded assertion order".into());
        }
        match &call.target {
            Dispatch::Linked(origin) => {
                let (module, body, _) = self.linked.resolve(origin, Some(call), None)?;
                // An older open contract can supply no result proof. A linked
                // declaration with one cannot silently lose it at this site.
                if call.summary.output.is_none()
                    && module
                        .callable(&body.name)
                        .is_some_and(|declaration| declaration.summary.output.is_some())
                {
                    return Err(format!("missing checked temporal result for {origin}"));
                }
                let template = module
                    .functions
                    .get(&body.name)
                    .ok_or("missing checked declaration")?;
                call.sizes
                    .verify_extents(&template.signature, &call.signature)?;
            }
            Dispatch::Slot(contract) => call.sizes.verify_extents(contract, &call.signature)?,
            _ => {}
        }
        Ok(())
    }

    fn keys(&mut self, site: &Site<CheckedKeys>, count: usize) -> Check {
        let keys = self.record(site, "key projections")?;
        let empty = site
            .source
            .as_ref()
            .filter(|s| s.kind() == mech_syntax::document::SyntaxKind::EmptySet);
        if let Some(syntax) = empty {
            let expected = crate::source_semantics::checked_empty_set_schema(&keys.domain, syntax)
                .map_err(|e| Failure(Some(syntax.clone()), e.to_string()))?;
            if count != 0 || keys.empty_schema.as_deref() != Some(&expected) {
                return Err(Failure(
                    site.source.clone(),
                    "inconsistent empty set schema".into(),
                ));
            }
        } else if let Some(syntax) = site.source.as_ref()
            && syntax.kind() == mech_syntax::document::SyntaxKind::EmptyMap
        {
            let invalid = || Failure(site.source.clone(), "inconsistent empty map schema".into());
            let schema = keys.empty_schema.as_deref().ok_or_else(invalid)?;
            let kind =
                payload_kind(&schema.body, &schema.dimension_parameters).map_err(|_| invalid())?;
            let expected = crate::source_semantics::checked_empty_map_schema(Some(&kind), syntax)
                .map_err(|_| invalid())?;
            if count != 0
                || *schema != expected
                || !matches!(kind, Kind::Map(key, _) if *key == keys.domain)
            {
                return Err(invalid());
            }
        } else if keys.empty_schema.is_some() || count == 0 {
            return Err(Failure(
                site.source.clone(),
                "unexpected empty set schema".into(),
            ));
        }
        if keys.inputs.len() != count || !keys.inputs.iter().all(|p| p.covers(&keys.domain)) {
            return Err(Failure(
                site.source.clone(),
                "inconsistent key projections".into(),
            ));
        }
        Ok(())
    }

    fn field(
        &mut self,
        input: &Expr,
        keys: &[String],
        site: &instruction::SelectionSite,
        usage: FieldUse,
    ) -> Check {
        use mech_syntax::document::{AstNode, DotSubscriptSyntax, SwizzleSubscriptSyntax};
        let write = usage == FieldUse::Write;
        self.expr(input)?;
        let plan = self.record(site, "field selection")?;
        let syntax_matches = site.source.as_ref().is_some_and(|node| {
            if let [key] = keys {
                DotSubscriptSyntax::cast(node.clone())
                    .and_then(|sub| sub.identifier())
                    .is_some_and(|id| id.syntax().text().is_ok_and(|name| name == *key))
            } else {
                keys.len() > 1
                    && SwizzleSubscriptSyntax::cast(node.clone()).is_some_and(|sub| {
                        sub.identifiers()
                            .map(|id| id.syntax().text().ok())
                            .eq(keys.iter().cloned().map(Some))
                    })
            }
        });
        let base = match &plan.base {
            Kind::Nominal { repr, .. } => repr.as_ref(),
            base => base,
        };
        let member = |fields: &[(String, Kind)], key: &str, result: &Kind| {
            fields
                .iter()
                .find(|(name, _)| name == key)
                .is_some_and(|(_, kind)| {
                    if kind == result {
                        return true;
                    }
                    // A stored cell can retain concrete extents under an open
                    // declaration. Writes always use the declared destination.
                    // Only extents can differ, never units or refinements.
                    if write || !matches!(base, Kind::Record(_)) || !kind.accepts(result) {
                        return false;
                    }
                    match (kind, result) {
                        (Kind::Matrix(a, _), Kind::Matrix(b, _)) => a == b,
                        (Kind::Table(a, _), Kind::Table(b, _)) => a == b,
                        _ => false,
                    }
                })
        };
        let valid = |key: &str, result: &Kind| match (base, result) {
            (Kind::Dynamic, Kind::Dynamic) => !write && keys.len() == 1,
            (Kind::Record(fields), kind) => member(fields, key, kind),
            (Kind::Table(fields, rows), Kind::Matrix(element, axes)) if !write => {
                axes.as_slice() == usage.axes(rows, keys.len()) && member(fields, key, element)
            }
            _ => false,
        };
        let valid = match (keys, &plan.result) {
            ([key], result) => valid(key, result),
            (_, Kind::Tuple(fields)) => {
                keys.len() == fields.len()
                    && keys
                        .iter()
                        .zip(fields)
                        .all(|(name, kind)| valid(name, kind))
            }
            _ => false,
        };
        if !syntax_matches
            || !valid
            || plan.key.is_some()
            || plan.indices.is_some()
            || plan.ordinal.is_some()
            || plan.tuple_ordinal.is_some()
        {
            return Err(Failure(
                site.source.clone(),
                "inconsistent field selection".into(),
            ));
        }
        Ok(())
    }

    fn arms(&mut self, arms: &[Arm], inputs: &[&Kind], activation: bool) -> Check {
        for arm in arms {
            if let instruction::ArmPattern::Structural(site) = &arm.pattern {
                let plan = self.record(site, "structural match pattern")?;
                if (!activation && !plan.samples().is_empty())
                    || !matches!(inputs, [subject] if site.source.as_ref().is_some_and(|node| plan.belongs_to(node, subject)))
                {
                    return Err(Failure(
                        site.source.clone(),
                        "inconsistent structural match pattern".into(),
                    ));
                }
                for (sample, _) in plan.samples() {
                    self.expr(sample)?;
                }
            }
            for literal in arm.fields().iter().flatten() {
                self.expr(literal)?;
            }
            if let Some(guard) = arm.condition() {
                self.expr(guard)?;
            }
            self.expr(&arm.value)?;
        }
        Ok(())
    }

    fn expr(&mut self, e: &Expr) -> Check {
        self.operand(e, false, None)
    }

    fn operand(&mut self, e: &Expr, write: bool, selector: Option<&Kind>) -> Check {
        match e {
            Expr::Cast(_, target, checked) => {
                let cast = self.record(checked, "local conversion")?;
                if instruction::CheckedCast::new(&cast.source, target)
                    .as_ref()
                    .ok()
                    != Some(cast)
                {
                    return Err(Failure(
                        checked.source.clone(),
                        "inconsistent local conversion".into(),
                    ));
                }
            }
            Expr::Tag {
                value,
                checked,
                annotation,
                ..
            } => {
                let plan = self.record(checked, "tag constructor")?;
                let node = checked
                    .source
                    .as_ref()
                    .ok_or_else(|| Failure(None, "missing constructor location".into()))?;
                let expected = instruction::CheckedTag::resolve(
                    node,
                    plan.tag.clone(),
                    plan.payload.clone(),
                    annotation.as_deref(),
                );
                if plan.payload.is_some() != value.is_some() || expected.as_ref().ok() != Some(plan)
                {
                    return Err(Failure(
                        checked.source.clone(),
                        "inconsistent enum payload".into(),
                    ));
                }
                if let Some(x) = value {
                    self.expr(x)?;
                }
            }
            Expr::Call(name, args, layout, site) => {
                for x in args {
                    self.expr(x)?;
                }
                let call = self.record(site, "call")?;
                let machine = site.is_machine();
                if machine != matches!(call.target, Dispatch::Machine) {
                    return Err(Failure(
                        site.source.clone(),
                        "misbound machine dispatch".into(),
                    ));
                }
                if machine {
                    let declared = self
                        .linked
                        .module(self.module)
                        .and_then(|m| m.machines.get(name));
                    if !declared.is_some_and(|(_, signature)| signature == &call.signature)
                        || call.summary.writes != Bound::ZERO
                        || !call.summary.requires.is_empty()
                    {
                        return Err(Failure(
                            site.source.clone(),
                            "inconsistent machine contract".into(),
                        ));
                    }
                }
                if let Dispatch::Catalog(selected) = &call.target {
                    let module = self.linked.module(self.module);
                    let standalone = |valid| {
                        valid
                            && name == selected.binding.name()
                            && site.catalog_operator().is_none()
                    };
                    let valid = match &selected.binding {
                        catalog::CatalogBinding::Standalone(export) => standalone(
                            module
                                .is_some_and(|m| m.catalog.allows_standalone(export, &m.builtins)),
                        ),
                        catalog::CatalogBinding::Isolated(_, root) => {
                            standalone(module.and_then(Module::isolated_root) == Some(*root))
                        }
                        _ => true,
                    };
                    if !valid {
                        return Err(Failure(
                            site.source.clone(),
                            "misbound standalone call".into(),
                        ));
                    }
                }
                self.call(call, args.len(), site.catalog_operator())
                    .map_err(|msg| Failure(site.source.clone(), msg))?;
                let mut proofs = call.temporal.iter();
                for i in 0..args.len() {
                    let requirement = &call.signature.inputs[call.order.parameter(i)].temporal;
                    self.fresh_inputs
                        .extend(requirement.fresh_inputs().iter().cloned());
                    if !requirement.unrestricted()
                        && !proofs.next().is_some_and(|proof| {
                            proof.matches(site.source.as_ref(), Some(i), requirement)
                        })
                    {
                        return Err(Failure(
                            site.source.clone(),
                            "missing or inconsistent temporal argument".into(),
                        ));
                    }
                }
                if proofs.next().is_some() {
                    return Err(Failure(
                        site.source.clone(),
                        "unexpected temporal argument".into(),
                    ));
                }
                for (req, path) in call.summary.observations().zip(&call.observations) {
                    if !args.iter().enumerate().any(|(i, arg)| {
                        call.order.parameter(i) == req.input
                            && matches!(arg, Expr::Name(name) if path.strip_prefix(name.as_str())
                            .and_then(|p|p.strip_prefix('/')) == Some(req.access.path.as_str()))
                    }) {
                        return Err(Failure(
                            site.source.clone(),
                            "misbound call observation".into(),
                        ));
                    }
                }
                let labels = &layout.names;
                if layout.first >= args.len().max(1)
                    || (!labels.is_empty() && labels.len() != args.len())
                    || labels.iter().enumerate().any(|(i, label)| {
                        let source = if i == layout.first {
                            0
                        } else {
                            i + usize::from(i < layout.first)
                        };
                        !label.is_empty()
                            && super::call::parameter_label(
                                &call.signature.inputs[call.order.parameter(source)],
                            ) != Some(label.as_str())
                    })
                {
                    return Err(Failure(
                        site.source.clone(),
                        "misbound named argument".into(),
                    ));
                }
            }
            Expr::Axis(base, selectors, site) => {
                self.expr(base)?;
                let plan = self.record(site, "matrix axes")?;
                if selectors.len() != plan.inputs.len() {
                    return Err(Failure(
                        site.source.clone(),
                        "inconsistent matrix selector arity".into(),
                    ));
                }
                for (index, input) in selectors.iter().zip(plan.inputs.iter()) {
                    if index.is_some() != input.is_some() {
                        return Err(Failure(
                            site.source.clone(),
                            "inconsistent matrix selector".into(),
                        ));
                    }
                    if let Some(index) = index {
                        self.operand(index, false, input.as_ref())?;
                    }
                }
                let matrix = match &plan.base {
                    Kind::Nominal { origin, repr, .. }
                        if self
                            .linked
                            .module(self.module)
                            .is_some_and(|m| m.owns_origin(origin)) =>
                    {
                        repr.as_ref()
                    }
                    base => base,
                };
                let result =
                    instruction::CheckedAxes::result(matrix, &plan.inputs, plan.populations)
                        .map_err(|e| Failure(site.source.clone(), e))?;
                if result != plan.result
                    || (write && matches!(matrix, Kind::String | Kind::Dynamic))
                {
                    return Err(Failure(
                        site.source.clone(),
                        "inconsistent matrix selection result".into(),
                    ));
                }
            }
            Expr::Index(x, i, site) => {
                self.expr(x)?;
                let plan = self.record(site, "selection")?;
                let selector = match &plan.base {
                    Kind::Matrix(..) => plan.indices.as_ref(),
                    _ => None,
                };
                self.operand(i, false, selector)?;
                if matches!(plan.base, Kind::String | Kind::Dynamic) {
                    if write
                        || plan.result != plan.base
                        || plan.key.is_some()
                        || plan.tuple_ordinal.is_some()
                        || !instruction::CheckedSelection::positional_selector(
                            plan.ordinal.as_ref(),
                            plan.indices.as_ref(),
                        )
                    {
                        return Err(Failure(
                            site.source.clone(),
                            "inconsistent positional selection".into(),
                        ));
                    }
                    return Ok(());
                }
                let scalar = plan.key.is_none() && plan.indices.is_none();
                if plan.ordinal.is_some() != scalar
                    || scalar
                        && matches!(&plan.base, Kind::Matrix(cell, _) if **cell != plan.result)
                    || plan.ordinal.as_ref().is_some_and(|kind| {
                        !instruction::CheckedSelection::ordinal_kind(kind)
                            && !instruction::CheckedSelection::live_position(
                                &plan.base, i, kind, write,
                            )
                    })
                {
                    return Err(Failure(
                        site.source.clone(),
                        "inconsistent selector representation".into(),
                    ));
                }
                if let Some(indices) = &plan.indices {
                    let valid = match (indices, &plan.result) {
                        (Kind::Matrix(cell, axes), Kind::Matrix(element, result)) => {
                            let base = match &plan.base {
                                Kind::Nominal { repr, .. } => repr.as_ref(),
                                base => base,
                            };
                            matches!(base, Kind::Matrix(source, shape) if source == element &&
                            !element.affine() && match cell.as_ref() {
                                Kind::Bool => matches!(result.as_slice(), [Size::Fixed(_) | Size::Any, Size::Fixed(1)]),
                                kind if instruction::CheckedSelection::gather_cell(shape, kind, axes) =>
                                    instruction::CheckedSelection::gather_axes(shape, axes, i.linear_selector(write, axes)) == *result,
                                _ => false,
                            })
                        }
                        _ => false,
                    };
                    if !valid {
                        return Err(Failure(
                            site.source.clone(),
                            "inconsistent matrix selection".into(),
                        ));
                    }
                }
                match (&plan.base, &plan.key) {
                    (Kind::Map(key, result), Some(p))
                        if p.covers(key)
                            && plan.indices.is_none()
                            && &plan.result == result.as_ref() =>
                    {
                        ()
                    }
                    (Kind::Map(..), _) | (_, Some(_)) => {
                        return Err(Failure(
                            site.source.clone(),
                            "inconsistent map selection".into(),
                        ));
                    }
                    _ => (),
                }
            }
            Expr::Match(subject, arms, site) => {
                self.expr(subject)?;
                let plan = self.record(site, "match")?;
                if plan.activation != site.is_activation() {
                    return Err(Failure(
                        site.source.clone(),
                        "inconsistent match trigger".into(),
                    ));
                }
                self.arms(
                    arms,
                    &plan.inputs(arms).iter().collect::<Vec<_>>(),
                    plan.activation,
                )?;
                if let Kind::Function(slot) = &plan.result {
                    for (i, arm) in arms.iter().enumerate() {
                        let invalid = |why: &str| Failure(
                            arm.parameters.source.clone().or_else(|| site.source.clone()),
                            why.into(),
                        );
                        let original = plan.exits.get(i).and_then(|exit| exit.function.as_deref())
                            .ok_or_else(|| invalid("missing checked callback identity"))?;
                        let target = plan.callback.as_ref().and_then(|choice| choice.targets.get(i))
                            .ok_or_else(|| invalid("missing checked callback target"))?;
                        if original.origin != target.origin {
                            return Err(invalid("misordered checked callback target"));
                        }
                        if original.binding != target.binding {
                            return Err(invalid("stale checked callback binding"));
                        }
                        if original.signature != target.signature {
                            return Err(invalid("changed checked callback specialization"));
                        }
                        // The exact checked body supplies its obligations. A slot
                        // signature alone can neither identify it nor grant access.
                        let (_, _, summary) = self.linked.resolve(&target.origin, None, Some(&target.signature))
                            .map_err(|why| invalid(&why))?;
                        summary.verify_obligations(&target.signature).and_then(|_| summary.check_slot_protocol())
                            .map_err(|why| invalid(&why))?;
                        check_specialized_callback(slot, &target.signature, summary)
                            .map_err(|why| invalid(&why))?;
                        #[cfg(test)]
                        super::callback_probes::linked(site, i, target, summary);
                    }
                }
                plan.validate(arms)
                    .map_err(|message| Failure(site.source.clone(), message.to_string()))?;
            }
            Expr::Range(bounds, terminal, site) => {
                use mech_syntax::document::CanonicalOperator::{RangeExclusive, RangeInclusive};
                for x in bounds {
                    self.expr(x)?;
                }
                let checked = self.record(site, "range decision")?;
                if checked.terminal != *terminal
                    || !matches!(terminal, RangeExclusive | RangeInclusive)
                {
                    return Err(Failure(site.source.clone(), "wrong range primitive".into()));
                }
                let invalid = || Failure(site.source.clone(), "wrong range ports".into());
                let Kind::Matrix(element, axes) = &checked.result else {
                    return Err(invalid());
                };
                if !matches!(
                    axes.as_slice(),
                    [Size::Fixed(1), Size::Fixed(_) | Size::Any]
                ) || !matches!(bounds.len(), 2 | 3)
                    || checked.inputs.len() != bounds.len()
                {
                    return Err(invalid());
                }
                match element.as_ref() {
                    Kind::Index
                        if !checked.relative
                            && checked.inputs.iter().all(|k| k == &Kind::Index) => {}
                    Kind::Numeric(k)
                        if k.unit.is_scalar() && (k.repr.is_integer() || k.repr.is_float()) =>
                    {
                        if checked.relative
                            && (selector != Some(&checked.result)
                                || *k != NumericKind::scalar(Repr::U64))
                        {
                            return Err(invalid());
                        }
                        for source in &checked.inputs {
                            let Kind::Numeric(source) = source else {
                                return Err(invalid());
                            };
                            if !source.unit.is_scalar()
                                || if checked.relative {
                                    !(source.repr.is_integer() || source.repr.is_float())
                                } else {
                                    !source.repr.lossless_to(k.repr)
                                }
                            {
                                return Err(invalid());
                            }
                        }
                    }
                    _ => return Err(invalid()),
                }
            }
            Expr::Binary(..) => {
                for node in e
                    .binary_prefix()
                    .into_iter()
                    .rev()
                    .chain(std::iter::once(e))
                {
                    let Expr::Binary(x, operator, y, site) = node else {
                        unreachable!()
                    };
                    if !matches!(x.as_ref(), Expr::Binary(..)) {
                        self.expr(x)?;
                    }
                    self.expr(y)?;
                    self.binary(site, operator, "binary operation")?;
                }
            }
            Expr::Comprehension {
                target,
                checked,
                value,
                clauses,
            } => {
                let plan = self.record(checked, "iteration")?;
                let invalid = || {
                    Failure(
                        checked.source.clone(),
                        "inconsistent comprehension generators".into(),
                    )
                };
                if !plan
                    .order
                    .valid(clauses.len(), |i| matches!(clauses[i], Clause::Filter(_)))
                {
                    return Err(invalid());
                }
                let steps = plan.steps(clauses).map_err(|_| invalid())?;
                let mut sources = plan.sources.iter();
                let mut seen = BTreeMap::new();
                let mut names = BTreeSet::new();
                let mut filtered = false;
                for step in steps {
                    let (pattern, source) = match step {
                        Clause::Filter(test) => {
                            filtered = true;
                            self.expr(test)?;
                            continue;
                        }
                        Clause::Define(stmt) => {
                            let Form::Define {
                                name,
                                mutable: false,
                                ..
                            } = &stmt.form
                            else {
                                return Err(invalid());
                            };
                            if !names.insert(name) {
                                return Err(invalid());
                            }
                            self.block(std::slice::from_ref(stmt.as_ref()), None, None)?;
                            seen.remove(name);
                            continue;
                        }
                        Clause::Generator(pattern, source) => (pattern, source),
                    };
                    let binding = sources.next().ok_or_else(invalid)?;
                    let kind = &binding.source;
                    self.expr(source)?;
                    // Repeated reads of one lexical source cannot acquire
                    // different element kinds or axes between generators.
                    if let Expr::Name(name) = source
                        && seen.insert(name, kind).is_some_and(|k| k != kind)
                    {
                        return Err(invalid());
                    }
                    let base = match kind {
                        Kind::Nominal { origin, repr, .. }
                            if self
                                .linked
                                .module(self.module)
                                .is_some_and(|m| m.owns_origin(origin)) =>
                        {
                            repr.as_ref()
                        }
                        other => other,
                    };
                    let conversion = pattern.conversion(kind).map_err(|_| invalid())?;
                    let base = conversion.as_ref().map_or(base, |cast| &cast.result);
                    let projection = binding
                        .layout
                        .project(&Value::unknown(&binding.item))
                        .map_err(|_| invalid())?
                        .ok_or_else(invalid)?;
                    for (expr, _) in &binding.layout.comparisons {
                        self.expr(expr)?;
                    }
                    if !binding.layout.belongs_to(pattern, &binding.item)
                        || conversion != binding.conversion
                        || binding.layout.names != binding.names
                        || pattern
                            .names
                            .iter()
                            .filter(|n| !names.contains(*n))
                            .ne(&binding.names)
                        || binding.names.iter().any(|name| !names.insert(name))
                        || binding.refutable != projection.refutable
                        || projection
                            .fields
                            .iter()
                            .map(|field| &field.kind)
                            .ne(&binding.fields)
                        || aggregate::element_kind(base, None).as_deref() != Ok(&binding.item)
                    {
                        return Err(invalid());
                    }
                    // A qualifier can shadow a binding used by its own source.
                    // Later reads refer to a distinct lexical cell.
                    for name in &binding.names {
                        seen.remove(name);
                    }
                }
                if clauses.is_empty() || sources.next().is_some() {
                    return Err(invalid());
                }
                self.expr(value)?;
                if let IterationTarget::Map { store, .. } = target {
                    let conversion = self.record(store, "map yield")?;
                    if plan.blocks.is_some()
                        || !matches!(value.as_ref(), Expr::Tuple(fields) if fields.len() == 2)
                        || CheckedIteration::pair_store(&plan.result).as_ref().ok()
                            != Some(conversion)
                    {
                        return Err(invalid());
                    }
                }
                if matches!(target, IterationTarget::Set) {
                    return match &plan.result {
                        Kind::Set(key) if plan.blocks.is_none() && !key.affine() => Ok(()),
                        _ => Err(invalid()),
                    };
                }
                let Kind::Matrix(_, axes) = &plan.result else {
                    return Err(invalid());
                };
                let width = if let Some(blocks) = &plan.blocks {
                    if blocks.result().as_ref().ok() != Some(&plan.result) {
                        return Err(invalid());
                    }
                    &blocks.count
                } else {
                    let [Size::Fixed(1), width] = axes.as_slice() else {
                        return Err(invalid());
                    };
                    width
                };
                let fixed = (!filtered)
                    .then(|| CheckedIteration::fixed_product(&plan.sources))
                    .flatten();
                if fixed.is_some()
                    || plan.sources.len() > 1
                    || clauses.iter().any(|step| matches!(step, Clause::Define(_)))
                {
                    match (width, fixed) {
                        (Size::Fixed(n), Some(expected)) if *n == expected => (),
                        (Size::Name(_), None) => (),
                        _ => return Err(invalid()),
                    }
                }
            }
            Expr::Matrix(rows, _) | Expr::Table { rows, .. } => {
                for x in rows.iter().flatten() {
                    self.expr(x)?;
                }
                if let Expr::Table {
                    columns, checked, ..
                } = e
                {
                    let invalid =
                        || Failure(checked.source.clone(), "inconsistent table assembly".into());
                    if rows.iter().any(|row| row.len() != columns.len()) {
                        return Err(invalid());
                    }
                    let assembly = self.record(checked, "table assembly")?;
                    let fields = &assembly.fields;
                    if fields.len() != columns.len()
                        || fields
                            .iter()
                            .zip(columns)
                            .any(|((name, kind), (declared, expected))| {
                                name != declared
                                    || matches!(kind, Kind::Any | Kind::Context(_))
                                    || expected.as_ref().is_some_and(|expected| expected != kind)
                            })
                    {
                        return Err(invalid());
                    }
                    if let TablePlan::Rows { dynamic } = &assembly.plan {
                        let count = fields.iter().filter(|(_, k)| *k == Kind::Dynamic).count();
                        if rows.len().checked_mul(count) != Some(dynamic.len())
                            || !dynamic
                                .iter()
                                .all(crate::source_semantics::dynamic_table_input)
                        {
                            return Err(invalid());
                        }
                    }
                    if let TablePlan::Columns { inputs, extent } = &assembly.plan {
                        let syntax = checked.source.as_ref().ok_or_else(invalid)?;
                        if rows.len() != 1
                            || columns.iter().any(|(_, kind)| kind.is_none())
                            || crate::source_semantics::checked_table_extent(fields, inputs, syntax)
                                .as_ref()
                                .ok()
                                != Some(extent)
                        {
                            return Err(invalid());
                        }
                    }
                }
                if let Expr::Matrix(_, site) = e
                    && let CheckedAssembly::Blocks { rows: joins, stack } =
                        self.record(site, "matrix assembly")?
                {
                    use catalog::CatalogOperator::{Horizontal, Vertical};
                    let error =
                        || Failure(site.source.clone(), "inconsistent block assembly".into());
                    if rows.is_empty()
                        || joins.len() != rows.len()
                        || stack.is_some() != (rows.len() > 1)
                        || !joins
                            .iter()
                            .flat_map(|join| &join.inputs)
                            .any(|kind| matches!(kind, Kind::Matrix(..)))
                    {
                        return Err(error());
                    }
                    for (row, join) in rows.iter().zip(joins) {
                        self.call(join, row.len(), Some(Horizontal))
                            .map_err(|msg| Failure(site.source.clone(), msg))?;
                        if !matches!(*join.signature.result, Kind::Matrix(..)) {
                            return Err(error());
                        }
                    }
                    if let Some(stack) = stack {
                        self.call(stack, rows.len(), Some(Vertical))
                            .map_err(|msg| Failure(site.source.clone(), msg))?;
                        if !matches!(*stack.signature.result, Kind::Matrix(..))
                            || !stack
                                .inputs
                                .iter()
                                .eq(joins.iter().map(|join| join.signature.result.as_ref()))
                        {
                            return Err(error());
                        }
                    }
                }
            }
            Expr::Set(xs, _) | Expr::Tuple(xs) => {
                if let Expr::Set(_, checked) = e {
                    self.keys(checked, xs.len())?;
                }
                for x in xs {
                    self.expr(x)?;
                }
            }
            Expr::Record(fields) => {
                for (_, _, x) in fields {
                    self.expr(x)?;
                }
            }
            Expr::Map {
                entries, checked, ..
            } => {
                self.keys(checked, entries.len())?;
                for (k, v) in entries {
                    self.expr(k)?;
                    self.expr(v)?;
                }
            }
            Expr::Field(x, key, site) => self.field(x, key, site, FieldUse::Member)?,
            Expr::Fsm(layout, inputs, checked) => {
                let kinds = self.record(checked, "FSM operands")?;
                if kinds.len() != inputs.len()
                    || layout.declaration.stages.is_empty()
                    || layout.declaration.validate_operands(inputs.len()).is_err()
                    || kinds
                        .iter()
                        .any(|k| k.affine() || matches!(k, Kind::Context(_) | Kind::Function(_)))
                    || !checked
                        .source
                        .as_ref()
                        .is_some_and(|n| layout.anchor == crate::SourceSemanticAnchor::for_node(n))
                {
                    return Err(Failure(
                        checked.source.clone(),
                        "inconsistent FSM operands".into(),
                    ));
                }
                for input in inputs {
                    self.expr(input)?;
                }
            }
            Expr::Pipe {
                initial,
                count,
                step,
                checked,
            } => {
                self.expr(initial)?;
                let repeat = self.record(checked, "counted call")?;
                // A zero-trip body still needs a valid contract. Its
                // assertions do not become obligations on the caller.
                let outer = self.checks_before_return;
                self.checks_before_return |= matches!(count, ApplicationCount::Literal(0));
                self.expr(step)?;
                self.checks_before_return = outer;
                let Expr::Call(_, args, _, site) = step.as_ref() else {
                    return Err(Failure(
                        checked.source.clone(),
                        "missing iteration call".into(),
                    ));
                };
                let call = site.get().expect("verified call");
                let mut carriers = args.iter().enumerate().filter_map(|(i, arg)| {
                    matches!(arg, Expr::Name(name) if name == CheckedRepeat::CARRIER).then_some(i)
                });
                let source = carriers.next();
                let position = source.map(|i| call.order.parameter(i));
                let input = position.and_then(|i| call.inputs.get(i));
                let trips = match count {
                    ApplicationCount::Literal(n) => Some(*n),
                    ApplicationCount::Elements(expression) => {
                        self.expr(expression)?;
                        None
                    }
                };
                let required = position
                    .map(|i| &call.signature.inputs[i].temporal)
                    .filter(|timing| !timing.unrestricted() && !matches!(trips, Some(0 | 1)));
                let valid = match (required, &repeat.back_edge) {
                    (Some(timing), Some(proof)) => {
                        proof.matches(site.source.as_ref(), source, timing)
                    }
                    (None, None) => true,
                    _ => false,
                };
                if !valid
                    || repeat.trips != trips
                    || repeat.counts.is_some() != trips.is_none()
                    || carriers.next().is_some()
                    || input != Some(repeat.carrier())
                    || !repeat.carrier().accepts(&call.signature.result)
                    || repeat.per_step < call.summary.writes
                    || (!repeat.ordered
                        && (repeat.per_step != Bound::ZERO || !call.summary.requires.is_empty()))
                    || (trips.is_none() && repeat.ordered)
                {
                    return Err(Failure(
                        checked.source.clone(),
                        "inconsistent iteration boundary".into(),
                    ));
                }
            }
            Expr::Negate(x, site) => {
                self.expr(x)?;
                // A sign on a literal participates in parsing its magnitude.
                // Computed negation instead owns a checked result and axes.
                if !matches!(x.as_ref(), Expr::Number(..)) {
                    let checked = self.record(site, "negation")?;
                    let (operand, result) = match (&checked.operand, &checked.result) {
                        (Kind::Matrix(a, left), Kind::Matrix(b, right)) if left == right => {
                            (a.as_ref(), b.as_ref())
                        }
                        (a, b) => (a, b),
                    };
                    if !matches!((operand, result), (Kind::Numeric(input), Kind::Numeric(output))
                        if input.negated().as_ref() == Ok(output))
                    {
                        return Err(Failure(
                            site.source.clone(),
                            "inconsistent negation ports".into(),
                        ));
                    }
                }
            }
            Expr::Lambda(_, _, site) => {
                let f = self.record(site, "lambda")?;
                self.function(&f.body, &f.summary)?;
            }
            Expr::Port(_, checked) => {
                let read = self.record(checked, "provider input")?;
                if !matches!(read.action, ProviderAction::Sample | ProviderAction::Take) {
                    return Err(Failure(
                        checked.source.clone(),
                        "invalid provider input protocol".into(),
                    ));
                }
            }
            Expr::Empty(site, declaration) => {
                let storage = self.record(site, "empty literal")?;
                if !matches!(storage, Kind::Option(_))
                    || declaration.as_deref().is_some_and(|k| k != storage)
                {
                    return Err(Failure(
                        site.source.clone(),
                        "empty literal needs an option".into(),
                    ));
                }
            }
            Expr::Literal(literal, site) => {
                let kind = self.record(site, "scalar literal")?;
                if payload_kind(&literal.schema(), &[]).as_ref() != Ok(kind) {
                    return Err(Failure(
                        site.source.clone(),
                        "inconsistent scalar literal storage".into(),
                    ));
                }
            }
            Expr::Kind(site) => {
                self.record(site, "type literal")?;
            }
            Expr::Name(_) | Expr::Number(..) | Expr::Key(_) | Expr::IndexLiteral(_) => {}
        }
        Ok(())
    }

    fn function(&mut self, f: &Function, summary: &Summary) -> Check {
        for source in &f.module_inputs {
            let home = self
                .linked
                .module(self.module)
                .ok_or_else(|| Failure(None, "missing capture scope".into()))?;
            self.linked
                .constant_source(home, *source)
                .map_err(|msg| Failure(None, msg))?;
        }
        summary
            .verify_obligations(&f.signature)
            .map_err(|msg| Failure(None, msg))?;
        let outer = std::mem::replace(&mut self.checks_before_return, summary.checks_before_return);
        match &f.body {
            Body::Block(stmts) => {
                self.block(stmts, Some(&f.outputs), None)?;
                // Final reads come from the header, even when two
                // results or locals have the same physical kind.
                let last = stmts.last();
                let form = last.map(|s| &s.form);
                let source = || last.and_then(|s| s.checked.source.clone());
                match (f.outputs.as_slice(), form) {
                    ([], _) => {}
                    ([key], Some(Form::Evaluate(Expr::Name(name)))) if name == key => {}
                    ([_], _) => return Err(Failure(source(), "inconsistent named result".into())),
                    (keys, Some(Form::Evaluate(Expr::Tuple(values))))
                        if matches!(f.signature.result.as_ref(), Kind::Tuple(fields) if fields.len() == keys.len())
                            && values.len() == keys.len()
                            && values.iter().zip(keys).all(
                                |(value, key)| matches!(value, Expr::Name(name) if name == key),
                            ) => {}
                    _ => return Err(Failure(source(), "inconsistent named result tuple".into())),
                }
            }
            Body::Match(arms) => {
                let inputs = f
                    .signature
                    .inputs
                    .iter()
                    .map(|param| &param.kind)
                    .collect::<Vec<_>>();
                self.arms(arms, &inputs, false)?;
                if let [kind @ Kind::Enum { .. }] = inputs.as_slice() {
                    Arm::check_coverage(arms, std::slice::from_ref(*kind), false).map_err(
                        |message| {
                            Failure(
                                arms.first().and_then(|a| a.parameters.source.clone()),
                                message.to_string(),
                            )
                        },
                    )?;
                }
            }
        }
        self.checks_before_return = outer;
        Ok(())
    }

    fn module(&mut self, m: &Module, instances: &Instances) -> Check {
        // A checked import is a read-only view of the exact port selected
        // from the producer. Private names and changed receivers are invalid
        // even when another export happens to have the same physical schema.
        for (local, (owner, key)) in &m.value_imports {
            let port = m.dependencies.get(owner).and_then(|i| i.values.get(key));
            let producer = self
                .linked
                .module(owner)
                .and_then(|p| p.interface().values.get(key));
            let binding = m.checked.bindings.get(local);
            if port != producer
                || !matches!((port, binding),
                (Some(Export::Value(port)), Some(b)) if !b.mutable
                    && &b.value.kind == port.kind()
                    && b.value.number() == port.value().number()
                    && *b.signal == port.signal()
                    && port.producer().is_none_or(|event| Some(event) == m.kinds.bound_event(local)))
            {
                return Err(Failure(
                    Some(m.source.clone()),
                    format!("invalid imported value {owner}/{key} as {local}"),
                ));
            }
        }
        for (name, export) in &m.exports.values {
            if let Export::Value(port) = export
                && !m.checked.bindings.get(name).is_some_and(|binding| {
                    *port == ValuePort::publish(binding, m.kinds.bound_event(name))
                })
            {
                return Err(Failure(
                    Some(m.source.clone()),
                    format!("invalid exported value {name}"),
                ));
            }
        }
        if m.infer_peer_inputs {
            let mut inputs = BTreeSet::new();
            for (name, kind) in &m.host_inputs {
                if !inputs.insert(name)
                    || m.host_schemas.get(name).is_some_and(|schema| {
                        (m.ordered.is_none() && !schema.dimension_parameters.is_empty())
                            || schema.finalize_ref().is_err()
                            || super::catalog::input_kind(schema, true).as_ref().ok() != Some(kind)
                    })
                    || !m.checked.bindings.get(name).is_some_and(|binding| {
                        !binding.mutable && !binding.constant && &binding.value.kind == kind
                    })
                {
                    let scope = if m.ordered.is_some() {
                        "ordered"
                    } else {
                        "root"
                    };
                    return Err(Failure(
                        Some(m.source.clone()),
                        format!("invalid {scope} input {name}"),
                    ));
                }
            }
        }
        let globals = Some((m, m.global_requirements()));
        let mut expected = 0;
        for (machine, _) in m.machines.values() {
            let mut source = None;
            let scopes = machine
                .operand_scopes(|node, receiver| {
                    source = Some(node.clone());
                    let key = crate::SourceSemanticAnchor::for_node(node);
                    let operand = m
                        .machine_values
                        .get(&key)
                        .ok_or("missing checked machine operand")?;
                    let site = &operand.statement.checked;
                    if site
                        .source
                        .as_ref()
                        .map(crate::SourceSemanticAnchor::for_node)
                        != Some(key)
                        || receiver.is_some_and(|(kind, dest)| {
                            !site
                                .get()
                                .is_some_and(|record| &record.kind == kind && record.site == dest)
                        })
                    {
                        return Err("misbound machine operand".into());
                    }
                    expected += 1;
                    Ok(&operand.statement)
                })
                .map_err(|error| Failure(source, error.to_string()))?;
            // A place can depend on an earlier local in this arm. Never
            // borrow a declaration from another arm or from a later step.
            for scope in scopes {
                self.block(&scope, None, globals)?;
            }
        }
        if expected != m.machine_values.len() {
            return Err(Failure(
                Some(m.source.clone()),
                "orphan machine operand".into(),
            ));
        }
        self.block(&m.globals, None, globals)?;
        // These are the same plans reused at activation and after state
        // migration. Do not emit a state whose predicate has been dropped
        // or rebound to a different witness since declaration checking.
        let mut retained = 0;
        // Cross-file assignments can depend on a previous root's live
        // bounds. Check the actual predecessor's evidence before counting
        // the intervals introduced by this root.
        if let Some(prior) = self
            .linked
            .predecessor(m)
            .map_err(|why| Failure(Some(m.source.clone()), why))?
        {
            for (name, plan) in prior.retained_intervals() {
                if !m
                    .retained_intervals()
                    .get(name)
                    .is_some_and(|inherited| Arc::ptr_eq(inherited, plan))
                {
                    return Err(Failure(
                        Some(m.source.clone()),
                        format!("inconsistent inherited interval for {name}"),
                    ));
                }
                retained += 1;
            }
        }
        for stmt in &m.globals {
            if let Form::Define {
                name,
                mutable: true,
                ..
            } = &stmt.form
            {
                // block() verified and recorded the receiver above.
                let required = stmt
                    .checked
                    .get()
                    .map(|r| &r.witnesses)
                    .filter(|plan| plan.checks.interval.is_some());
                if m.retained_intervals().get(name).map(Arc::as_ref) != required {
                    return Err(Failure(
                        stmt.checked.source.clone(),
                        format!("inconsistent retained interval for {name}"),
                    ));
                }
                retained += usize::from(required.is_some());
            }
        }
        if retained != m.retained_intervals().len() {
            return Err(Failure(None, "unexpected retained interval".into()));
        }
        if m.handlers.len() != m.handler_contracts.len()
            || m.schedule.iter().any(|&index| index >= m.handlers.len())
            || !m.schedule.windows(2).all(|pair| pair[0] < pair[1])
        {
            return Err(Failure(
                Some(m.source.clone()),
                "inconsistent handler schedule".into(),
            ));
        }
        for (index, (handler, contract)) in m.handlers.iter().zip(&m.handler_contracts).enumerate()
        {
            let scheduled = m.schedule.binary_search(&index).is_ok();
            if scheduled != contract.components.is_empty()
                || (!scheduled && !m.matches_components(index, &contract.components))
            {
                return Err(Failure(
                    Some(handler.syntax.clone()),
                    "inconsistent packet activation composition".into(),
                ));
            }
            let mut fields = BTreeMap::new();
            if handler.producers != contract.producers
                || handler.trigger.leaves().into_iter().any(|(name, _)| {
                    m.kinds.event(name).ok().as_ref() != contract.producers.get(name)
                })
                || m.trigger_payload(handler, &mut fields)
                    .ok()
                    .map(|v| v.map(|(k, _)| k))
                    != Some(contract.payload.clone())
                || fields
                    .iter()
                    .any(|(key, payload)| m.types.enum_fields.get(key) != Some(payload))
            {
                return Err(Failure(
                    Some(handler.syntax.clone()),
                    "inconsistent handler producer".into(),
                ));
            }
            self.fresh_inputs.clear();
            self.block(&handler.body, None, Some((m, &contract.required)))?;
            if m.required_samples(handler, &contract.observations, &self.fresh_inputs)
                .as_ref()
                .ok()
                != Some(&contract.live_samples)
            {
                return Err(Failure(
                    Some(handler.syntax.clone()),
                    "missing or inconsistent live sample obligation".into(),
                ));
            }
        }
        for f in instances.values().flat_map(|set| &set.bodies) {
            // A specialization may change the storage type, but never which
            // arguments are rebound at a recursive arm. Compare the retained
            // declaration without repeating capture analysis.
            if m.is_recursive(&f.body.name)
                && let Some(Body::Match(declared)) = m.functions.get(&f.body.name).map(|f| &f.body)
            {
                let Body::Match(arms) = &f.body.body else {
                    return Err(Failure(None, "missing recursive match".into()));
                };
                if arms.len() != declared.len() {
                    return Err(Failure(None, "missing recursive arm".into()));
                }
                for (arm, source) in arms.iter().zip(declared) {
                    if arm.parameters != source.parameters || arm.capture != source.capture {
                        return Err(Failure(
                            source.parameters.source.clone(),
                            "inconsistent recursive arm bindings".into(),
                        ));
                    }
                }
            }
            self.function(&f.body, &f.summary)?;
        }
        Ok(())
    }
}

type Lease<'a> = std::sync::RwLockReadGuard<'a, super::Instances>;

pub(crate) struct SelectorScope<'a> {
    pub slots: Vec<VerifiedSlot>,
    pub visible: Vec<(&'a Callable, bool)>,
}

/// Read leases on the very cache entries that passed verification. The
/// compiler must never specialize or replace bodies during emission.
pub(crate) struct Verified<'a>(
    BTreeMap<&'a str, (&'a Module, Lease<'a>)>,
    BTreeMap<&'a str, SelectorScope<'a>>,
);
impl<'program> Verified<'program> {
    pub(crate) fn selectors(&self, module: &Module) -> Option<&SelectorScope<'program>> {
        let (owner, _lease) = self.0.get(module.name.as_str())?;
        if !std::ptr::eq(*owner, module) {
            return None;
        }
        self.1.get(module.name.as_str())
    }

    pub fn module(&self, name: &str) -> Option<&Module> {
        Some(self.0.get(name)?.0)
    }

    fn predecessor(&self, module: &Module) -> Result<Option<&Module>> {
        let Some(root) = &module.ordered else {
            return Ok(None);
        };
        let prior = root
            .previous
            .as_ref()
            .and_then(|owner| self.module(&owner.name));
        if !module.follows(prior) {
            return Err("inconsistent ordered predecessor".into());
        }
        Ok(prior)
    }

    /// Only a checked closed initializer in the defining lexical chain
    /// can supply a capture. Import names never enter this chain.
    pub(crate) fn constant_source<'a>(
        &'a self,
        module: &'a Module,
        source: ConstantSource,
    ) -> Result<(&'a Module, &'a Statement)> {
        // Each verified predecessor has an ordinal exactly one smaller.
        // Retain one link per root, walking only as far as the producer.
        let mut owner = module;
        while owner.ordered.as_ref().map_or(0, |r| r.ordinal) != source.owner {
            owner = self.predecessor(owner)?.ok_or("invalid capture owner")?;
        }
        let stmt = owner
            .globals
            .get(source.index)
            .ok_or("invalid constant source")?;
        if !stmt.definitions().any(|(name, mutable, _)| {
            !mutable
                && owner
                    .constant_sources
                    .get(name)
                    .is_some_and(|(declared, _)| *declared == source)
        }) {
            return Err("invalid constant binding".into());
        }
        Ok((owner, stmt))
    }

    pub fn resolve(
        &self,
        origin: &str,
        site: Option<&CheckedCall>,
        selected: Option<&Signature>,
    ) -> Result<(&Module, &Function, &Summary)> {
        let (home, key) = origin.rsplit_once('/').ok_or("missing module origin")?;
        let (module, instances) = self
            .0
            .get(home)
            .ok_or_else(|| format!("unlinked function {origin}"))?;
        let key = module
            .implementation_name(key)
            .ok_or_else(|| format!("missing implementation {origin}"))?;
        // A direct call carries its specialization at the call site. A
        // forwarded target carries it at the binding or argument. Dynamic
        // selectors are restricted to concrete, linked declarations.
        let signature = match site {
            Some(call) if matches!(call.target, Dispatch::Linked(_)) => &call.signature,
            _ => selected.ok_or("missing checked target signature")?,
        };
        let instance = instances
            .get(key)
            .and_then(|list| list.resolve(signature))
            .ok_or_else(|| format!("missing checked specialization of {origin}"))?;
        if let Some(CheckedCall {
            target: Dispatch::Slot(contract),
            ..
        }) = site
        {
            check_specialized_callback(contract, signature, &instance.summary)?;
        }
        if let Some(call) = site
            && (!call.summary.permits(&instance.summary)
                || matches!(call.target, Dispatch::Linked(_))
                    && call.summary.output.is_some()
                    && call.summary.output != instance.summary.output)
        {
            return Err(format!(
                "call obligations do not cover the checked implementation of {origin}"
            ));
        }
        Ok((module, &instance.body, &instance.summary))
    }
}

impl Program {
    pub(crate) fn verify_checked<E>(
        &self,
        error: impl Fn(Option<&SyntaxNode>, String) -> E,
    ) -> std::result::Result<Verified<'_>, E> {
        // Acquire once, then check calls against the same bodies that
        // emission will read. Never reacquire an instance lock in a cycle.
        let mut all = BTreeMap::new();
        for (name, module) in &self.modules {
            let instances = module
                .instances
                .read()
                .map_err(|_| error(None, "unavailable checked instances".into()))?;
            all.insert(name.as_str(), (module, instances));
        }
        let mut linked = Verified(all, BTreeMap::new());
        let mut selectors = BTreeMap::new();
        for (name, (module, instances)) in &linked.0 {
            let mut check = Verify {
                slots: Vec::new(),
                fresh_inputs: BTreeSet::new(),
                module: name,
                linked: &linked,
                checks_before_return: true,
                #[cfg(test)]
                dump: None,
            };
            check.module(module, instances)
                .map_err(|Failure(site, msg)| error(site.as_ref(), msg))?;
            let mut visible = Vec::new();
            if !check.slots.is_empty() {
                let mut seen = BTreeSet::new();
                for callable in module.linked_callables() {
                    let origin = callable.origin.as_str();
                    if !seen.insert(origin) {
                        continue;
                    }
                    let (home, key) = origin.rsplit_once('/')
                        .ok_or_else(|| error(Some(&module.source), "missing callback origin".into()))?;
                    let public = linked.module(home).is_some_and(|owner| {
                        owner.implementation_name(key).is_some_and(|leaf| {
                            owner.interface().function(leaf).is_ok_and(|d| d.origin == origin)
                        })
                    });
                    visible.push((callable, public));
                }
            }
            selectors.insert(*name, SelectorScope { slots: check.slots, visible });
        }
        linked.1 = selectors;
        Ok(linked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dynamic_enum_requires_its_own_payload_and_storage() {
        let source = "<event> := :data<*>\nfirst<event> := :data(true)\nsecond<event> := :data(1u64)\nsecond";
        let document = syntax::parse_document(source).unwrap();
        for replace in [false, true] {
            let mut module = crate::CanonicalSourceFrontend
                .with_nominal_origin(
                    mech_core::CanonicalNominalPath::new(vec!["source".to_owned()]).unwrap(),
                )
                .check_module(&document, "codes", &[], None)
                .unwrap();
            let Form::Define {
                value: Expr::Tag { checked, .. },
                ..
            } = &module.globals[0].form
            else {
                panic!("missing first constructor")
            };
            let other = checked.get().unwrap().clone();
            let Form::Define {
                value: Expr::Tag { checked, .. },
                ..
            } = &mut module.globals[1].form
            else {
                panic!("missing second constructor")
            };
            let node = checked.source.clone().unwrap();
            *checked = Site::at(&node);
            if replace {
                checked.set(other).unwrap();
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|n, msg| (n.unwrap().range(), msg))
                .err()
                .expect("a dynamic receiver cannot replace missing or displaced proof");
            assert_eq!(range, node.range());
            assert!(
                message.contains("tag constructor") || message.contains("enum payload"),
                "{message}"
            );
        }
    }

    #[test]
    fn structural_match_keeps_its_own_payload_decisions() {
        let source = "<event> := :wrap<bool>\nvalue<event> := :wrap(true)\nresult := value? | :wrap(true) => 1 | :wrap(false) => 2 | * => 3.\nresult";
        let document = syntax::parse_document(source).unwrap();
        for replace in [false, true] {
            let mut module = crate::CanonicalSourceFrontend
                .with_nominal_origin(
                    mech_core::CanonicalNominalPath::new(vec!["source".to_owned()]).unwrap(),
                )
                .check_module(&document, "codes", &[], None)
                .unwrap();
            let Form::Define {
                value: Expr::Match(_, arms, _),
                ..
            } = &mut module.globals[1].form
            else {
                panic!("missing structural match")
            };
            let other = arms[0].structural().unwrap().clone();
            let instruction::ArmPattern::Structural(site) = &mut arms[1].pattern else {
                panic!("missing payload pattern")
            };
            let node = site.source.clone().unwrap();
            *site = Site::at(&node);
            if replace {
                site.set(Box::new(other)).unwrap();
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|n, msg| (n.unwrap().range(), msg))
                .err()
                .expect("a wildcard cannot cover missing or displaced evidence");
            assert_eq!(range, node.range());
            assert!(message.contains("structural match pattern"), "{message}");
        }
    }

    #[test]
    fn optional_parse_checks_payload_and_absence_independently() {
        for arms in ["n<i64> => n", "_ => 0i64", "n<u64> => 0i64 | _ => 0i64"] {
            let source = format!("p<i64?> := \"42\"\nx := p? | {arms}.\nx");
            assert!(Module::compile("bad", &source, &[]).is_err(), "{source}");
        }
        let source = "p<i64?> := \"-2x\"\nx := p? | n<i64> => n | _ => 0i64.\nx";
        let module = Module::compile("main", source, &[]).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        program.verify_checked(|_, msg| msg).unwrap();
    }

    #[test]
    fn expression_match_requires_complete_unguarded_evidence() {
        for source in [
            "flag := true\nx := (flag)? | true => true.\nx",
            "flag := true\nx := (flag)? | true => true | false => 3u64.\nx",
        ] {
            assert!(Module::compile("bad", source, &[]).is_err(), "{source}");
        }
        let source = "flag := true\nx := (flag)? | true => true | false => false.\nx";
        for change in 0..6 {
            let mut module = Module::compile("main", source, &[]).unwrap();
            let Form::Define {
                value: Expr::Match(_, arms, site),
                ..
            } = &mut module.globals[1].form
            else {
                panic!("missing expression match")
            };
            let node = site.source.clone().unwrap();
            match change {
                0 => *site = Site::at(&node),
                1 => arms[1].guard = arms[0].fields()[0].clone(),
                2 => arms[1].pattern = arms[0].pattern.clone(),
                index => {
                    let mut plan = site.get().unwrap().clone();
                    match index {
                        3 => plan.result = Kind::String,
                        4 => plan.destination = Destination::Argument,
                        _ => plan.effectful = true,
                    }
                    *site = Site::at(&node);
                    site.set(plan).unwrap();
                }
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|n, msg| (n.unwrap().range(), msg))
                .err()
                .expect("damaged match accepted");
            assert_eq!(range, node.range());
            assert!(message.contains("match"), "{message}");
        }
    }

    #[test]
    fn inferred_inputs_require_a_lexical_peer_and_a_read_only_slot() {
        let check = |source: &str| {
            let document = syntax::parse_document(source).unwrap();
            crate::CanonicalSourceFrontend.check_ordered_module_with_read_schemas(
                &document,
                "main",
                &[],
                None,
                None,
                |_, _| Ok(None),
            )
        };
        let source = "x := 3u64 + sample\ny := sample + 1u64\ny";
        let branch = |alternate: &str| {
            check(&format!(
                "flag := true\nx := (flag)? | true => sample + 1u64 | false => {alternate}.\nx"
            ))
        };
        for alternative in ["0u64", "2u64 + sample"] {
            let module = branch(alternative).unwrap();
            assert_eq!(
                module.host_inputs,
                vec![(
                    "sample".to_owned(),
                    Kind::Numeric(NumericKind::scalar(Repr::U64))
                )]
            );
        }
        assert!(branch("sample == false").is_err());
        assert!(Module::compile("hidden", source, &[]).is_err());
        let module = check(source).unwrap();
        assert_eq!(
            module.host_inputs,
            vec![(
                "sample".to_owned(),
                Kind::Numeric(NumericKind::scalar(Repr::U64))
            )]
        );
        for source in [
            "x := later + 1\nlater := 2\nx",
            "x := one + two\nx",
            "x := sample + 1<m>\nx",
            "x := sample + 1\nsample = 2\nx",
            "f(x<f64>) => <f64> := secret + x.\nf(1.0)",
        ] {
            assert!(check(source).is_err(), "{source}");
        }
        for duplicate in [true, false] {
            let mut module = check(source).unwrap();
            if duplicate {
                module.host_inputs.push(module.host_inputs[0].clone());
            } else {
                module.host_inputs[0].1 = Kind::Bool;
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let message = program
                .verify_checked(|_, why| why)
                .err()
                .expect("bad host input");
            assert!(
                message.contains("invalid ordered input sample"),
                "{message}"
            );
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_decoded_contract_keeps_constant_and_tick_separate() {
        use mech_core::type_system::kind::{Contract, Event};
        let producer = Module::compile(
            "clock",
            concat!(
                "configure(n<u64 ~ :fixed>) => <u64 ~ :fixed> := n.\n",
                "identity(x<u64>) => <u64> := x.\n",
                "rate<u64> := 60\n~count<u64> := 1\n~> tick { count += 1u64 }\n",
                "<+ rate\n<+ count\n<+ identity\n<+ configure\n"
            ),
            &[],
        )
        .unwrap();
        let encoded = producer.interface().encode().unwrap();
        let decoded = Interface::decode(&encoded).unwrap();
        assert_eq!(decoded.version, 20);
        assert_eq!(decoded, *producer.interface());
        let Export::Value(ValuePort::Checked(rate)) = &decoded.values["rate"] else {
            panic!()
        };
        assert_eq!(rate.number.as_ref().unwrap().as_u64(), Some(60));
        for interface in [producer.interface(), &decoded] {
            let check = |body: &str| {
                Module::compile(
                    "client",
                    &format!("+> clock\n{body}"),
                    std::slice::from_ref(interface),
                )
            };
            let good=check("scale := clock/configure(clock/rate)\nseconds := clock/identity(clock/count) / scale\nseconds").unwrap();
            assert_eq!(good.checked().stability("scale"), Some(Contract::Constant));
            assert_eq!(
                good.checked().stability("seconds"),
                Some(Contract::On([Event::Tick].into()))
            );
            let error = check("clock/configure(clock/count)")
                .unwrap_err()
                .to_string();
            for message in [":fixed", ":on(tick)", "line 5"] {
                assert!(error.contains(message), "{error}");
            }
            let mut linked = Program::default();
            linked.link(producer.clone()).unwrap();
            linked.link(good).unwrap();
            linked.verify_checked(|_, message| message).unwrap();
        }
        let mut changed = decoded.clone();
        changed.version = 19;
        assert!(changed.encode().is_err());
        changed.version = 18;
        assert!(changed.encode().is_err());
        let mut changed = decoded.clone();
        let Export::Function(f) = changed.values.get_mut("configure").unwrap() else {
            panic!()
        };
        f.summary.output = None;
        assert!(changed.encode().is_err());
        let mut changed = decoded.clone();
        let Export::Value(ValuePort::Checked(port)) = changed.values.get_mut("count").unwrap()
        else {
            panic!()
        };
        port.signal = Signal::contract(&Contract::Fixed);
        let client = Module::compile(
            "client",
            "+> clock\nclock/configure(clock/count)",
            &[changed],
        )
        .unwrap();
        let mut linked = Program::default();
        linked.link(producer).unwrap();
        assert!(linked.link(client).is_err());
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_decoded_output_evidence_matches_each_named_result() {
        let module = Module::compile(
            "rates",
            "pair(x<u64>) => (a<u64 ~ :constant>, b<u64>) :=\n  a := 1u64\n  b := x.\n<+ pair",
            &[],
        )
        .unwrap();
        Interface::decode(&module.interface().encode().unwrap()).unwrap();
        for damage in ["missing", "extra", "swapped"] {
            let mut wire = serde_json::to_value(module.interface()).unwrap();
            let parts = wire
                .pointer_mut("/values/pair/Function/summary/output/parts")
                .unwrap()
                .as_array_mut()
                .unwrap();
            assert_eq!(parts.len(), 2);
            match damage {
                "missing" => {
                    parts.pop();
                }
                "extra" => parts.push(parts[0].clone()),
                _ => parts.swap(0, 1),
            }
            assert!(
                Interface::decode(&serde_json::to_vec(&wire).unwrap()).is_err(),
                "{damage}"
            );
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_reexport_binds_to_the_original_producer_after_decoding() {
        use mech_core::type_system::kind::{Contract, Event};
        let sensor = |module| {
            Module::compile(
                module,
                concat!(
                    "gps<u64> := 1\n~count<u64> := 0\n~> gps { count += 1u64 }\n",
                    "forward(x<u64 ~ {:on(gps), :fresh(gps)}>) => <u64 ~ :fresh(gps)> := x.\n",
                    "identity(x<u64>) => <u64> := x.\n",
                    "<+ gps\n<+ count\n<+ forward\n<+ identity\n",
                ),
                &[],
            )
            .unwrap()
        };
        let origin = sensor("north");
        let other = sensor("south");
        let decode = |m: &Module| Interface::decode(&m.interface().encode().unwrap()).unwrap();
        let event = Event::Named {
            module: "north".into(),
            name: "gps".into(),
        };
        for api in [origin.interface().clone(), decode(&origin)] {
            let relay = Module::compile(
                "relay",
                concat!(
                    "+> fix := north/gps\n+> n := north/count\n",
                    "+> forward := north/forward\n+> id := north/identity\n",
                    "<+ fix\n<+ n\n<+ forward\n<+ id\n",
                ),
                &[api],
            )
            .unwrap();
            let dependencies = [decode(&relay), decode(&other)];
            let client = |bound: &str| {
                Module::compile(
                    "consumer",
                    &format!(
                        "+> relay\n+> south\nresult<u64 ~ :on({bound})> := relay/id(relay/n)\nresult"
                    ),
                    &dependencies,
                )
            };
            let good = client("relay/fix").unwrap();
            assert_eq!(
                good.checked().stability("result"),
                Some(Contract::On([event.clone()].into()))
            );
            assert!(
                client("south/gps")
                    .unwrap_err()
                    .to_string()
                    .contains("temporal-contract")
            );
            let requirement = &dependencies[0]
                .function("forward")
                .unwrap()
                .signature
                .inputs[0]
                .temporal;
            assert_eq!(requirement.fresh_inputs(), std::slice::from_ref(&event));
            let mut linked = Program::default();
            for module in [origin.clone(), other.clone(), relay, good] {
                linked.link(module).unwrap();
            }
            linked.verify_checked(|_, message| message).unwrap();
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_legacy_value_without_a_contract_remains_unrestricted() {
        let module = Module::compile("data", "x := 42u64\n<+ x", &[]).unwrap();
        let mut legacy = module.interface().clone();
        let Export::Value(port) = legacy.values.get_mut("x").unwrap() else {
            panic!()
        };
        *port = ValuePort::Legacy(port.kind().clone());
        legacy.version = 18;
        let old = Interface::decode(&legacy.encode().unwrap()).unwrap();
        Module::compile(
            "client",
            "+> data\nresult := data/x\nresult",
            std::slice::from_ref(&old),
        )
        .unwrap();
        let error = Module::compile(
            "client",
            "+> data\nresult<u64 ~ :fixed> := data/x\nresult",
            &[old],
        )
        .unwrap_err();
        assert!(error.to_string().contains("unrestricted"), "{error}");
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_imported_call_cannot_drop_or_redirect_the_forwarded_argument() {
        use crate::{CanonicalSourceFrontend, SourceSemanticAnchor};

        for damage in ["missing", "redirected", "intact"] {
            let frontend = CanonicalSourceFrontend;
            let lib = syntax::parse_document("pick(a<*T>, b<T>) => <T> := b.\n<+ pick").unwrap();
            let producer = frontend.check_module(&lib, "rates", &[], None).unwrap();
            let api = Interface::decode(&producer.interface().encode().unwrap()).unwrap();
            let document = syntax::parse_document(
                "+> rates\n~count := 0u64\n~> tick { count += 1u64 }\nrate<u64 ~ :constant> := rates/pick(count, 60u64)\nrate",
            ).unwrap();
            let mut client = frontend
                .check_module(&document, "main", &[api], None)
                .unwrap();
            let site = client
                .globals
                .iter_mut()
                .find_map(|s| match &mut s.form {
                    Form::Define {
                        name,
                        value: Expr::Call(_, _, _, site),
                        ..
                    } if name == "rate" => Some(site),
                    _ => None,
                })
                .unwrap();
            let anchor = SourceSemanticAnchor::for_node(site.source.as_ref().unwrap());
            let mut call = site.get().unwrap().clone();
            assert_eq!(call.summary.output.as_deref(), Some(&Signal::formal(1)));
            let reason = match damage {
                "missing" => {
                    call.summary.output = None;
                    "missing checked temporal result"
                }
                "redirected" => {
                    call.summary.output = Some(Box::new(Signal::formal(0)));
                    "call obligations do not cover the checked implementation"
                }
                _ => "",
            };
            *site = Site::at(site.source.as_ref().unwrap());
            site.set(call).unwrap();
            let mut program = Program::default();
            program.link(producer).unwrap();
            program.link(client).unwrap();
            let before = crate::source_semantics::TEST_EMISSIONS.get();
            let result = frontend.compile_resolved_sources(
                &[(1, "rates", lib), (0, "main", document)],
                1,
                &program,
                Arc::new(mech_core::FunctionCatalog::empty()),
                Default::default(),
            );
            if damage == "intact" {
                result.unwrap().compile_artifact().unwrap();
            } else {
                let error = result.err().expect("damaged result summary was emitted");
                assert_eq!(error.anchor, anchor, "{damage}");
                assert!(error.message.contains(reason), "{damage} {error:?}");
                assert_eq!(crate::source_semantics::TEST_EMISSIONS.get(), before);
            }
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_verifier_requires_the_original_argument_decision() {
        for damage in 0..3 {
            let mut module = Module::compile(
                "clock",
                include_str!("../../tests/fixtures/temporal/03-fixed-call.mec"),
                &[],
            )
            .unwrap();
            let site = module
                .globals
                .iter_mut()
                .find_map(|stmt| match &mut stmt.form {
                    Form::Define {
                        name,
                        value: Expr::Call(_, _, _, site),
                        ..
                    } if name == "scale" => Some(site),
                    _ => None,
                })
                .unwrap();
            let mut call = site.get().unwrap().clone();
            match damage {
                0 => call.temporal = Default::default(),
                1 => call.temporal[0].source = None,
                _ => call.temporal[0].actual = Signal::default(),
            }
            let source = site.source.clone().unwrap();
            *site = Site::at(&source);
            site.set(call).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (span, why) = program
                .verify_checked(|node, why| (node.map(SyntaxNode::range), why))
                .err()
                .unwrap();
            assert_eq!(span, Some(source.range()));
            assert!(why.contains("temporal argument"), "{why}");
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_live_obligation_must_reference_its_actual_observation() {
        let source = concat!(
            include_str!("../../tests/fixtures/temporal/10-fresh-consumer.mec"),
            r#"
@feed := sensor://flight/events{:read(row<f64>)}
gps := @feed/row
~fix<m> := 0
~> gps { fix = correct(gps * 1<m>, 1<m>) }
fix"#
        );
        for changed in [None, Some("@other/row".to_string())] {
            let mut module = Module::compile("flight", source, &[]).unwrap();
            let contract = &mut module.handler_contracts[0];
            assert_eq!(
                contract
                    .live_samples
                    .get(&contract.producers["gps"])
                    .map(String::as_str),
                Some("@feed/row")
            );
            contract.live_samples.clear();
            if let Some(port) = changed {
                contract
                    .live_samples
                    .insert(contract.producers["gps"].clone(), port);
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let why = program.verify_checked(|_, why| why).err().unwrap();
            assert!(why.contains("live sample obligation"), "{why}");
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_combined_activation_keeps_both_verified_components() {
        use mech_core::type_system::temporal::ObservationBinding;
        let doc = syntax::parse_document(
            r#"@feed := sensor://flight/events{:read(row<f64>), :read(accel<f64>)}
~p<f64> := 0
~v<f64> := 0
~> gps { x<f64 ~ :fresh(gps)> := @feed/row
  p = x }
~> imu { y<f64 ~ :fresh(imu)> := @feed/accel
  v = y }
~> both { x<f64 ~ :fresh(gps)> := @feed/row
  p = x
  y<f64 ~ :fresh(imu)> := @feed/accel
  v = y }
(p, v)
"#,
        )
        .unwrap();
        let supplies = [
            ("gps", "row", "gps"),
            ("imu", "accel", "imu"),
            ("both", "row", "gps"),
            ("both", "accel", "imu"),
        ]
        .map(|(activation, path, producer)| ObservationBinding {
            base_uri: "sensor://flight/events".into(),
            path: path.into(),
            activation: ("main".into(), activation.into()),
            producer: ("main".into(), producer.into()),
        });
        let check = |bindings| {
            crate::CanonicalSourceFrontend
                .with_activation_observations(bindings)
                .check_module(&doc, "main", &[], None)
        };
        for i in 0..supplies.len() {
            let mut incorrect = supplies.clone();
            incorrect[i].producer.0 = "unrelated".into();
            assert!(check(incorrect).is_err());
        }
        let original = check(supplies).unwrap();
        assert_eq!(original.schedule, [0, 1]);
        assert_eq!(original.handler_contracts[2].components, [0, 1]);
        for invalid in [
            vec![],
            vec![0],
            vec![1, 0],
            vec![0, 0],
            vec![0, 2],
            vec![0, usize::MAX],
        ] {
            let mut module = original.clone();
            module.handler_contracts[2].components = invalid;
            let mut program = Program::default();
            program.link(module).unwrap();
            let error = program.verify_checked(|_, why| why).err().unwrap();
            assert!(error.contains("packet activation composition"), "{error}");
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_joint_obligations_require_the_exact_ports_and_activation() {
        use mech_core::type_system::temporal::ObservationBinding;
        let source = include_str!("../../tests/fixtures/temporal/15-joint-observations.mec");
        let document = syntax::parse_document(source).unwrap();
        let observations =
            [("row", "gps"), ("accel", "imu")].map(|(path, producer)| ObservationBinding {
                base_uri: "sensor://flight/events".into(),
                path: path.into(),
                activation: ("main".into(), "both".into()),
                producer: ("main".into(), producer.into()),
            });
        let check = |bindings| {
            crate::CanonicalSourceFrontend
                .with_activation_observations(bindings)
                .check_module(&document, "main", &[], None)
        };
        for mutation in 0..3 {
            let mut changed = observations.clone();
            match mutation {
                0 => changed[0].activation.1 = "other".into(),
                1 => changed[0].producer.0 = "other".into(),
                _ => changed[0].path = "other".into(),
            }
            assert!(check(changed).is_err());
        }
        let original = check(observations.clone()).unwrap();
        for mutation in 0..4 {
            let mut module = original.clone();
            let contract = &mut module.handler_contracts[0];
            assert_eq!(contract.live_samples.len(), 2);
            match mutation {
                0 => {
                    contract.live_samples.pop_first();
                }
                1 => {
                    *contract.live_samples.values_mut().next().unwrap() = "@feed/accel".into();
                }
                2 => {
                    module.observation_bindings.remove(&observations[1]);
                }
                _ => {
                    contract.observations.clear();
                }
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let error = program.verify_checked(|_, why| why).err().unwrap();
            assert!(error.contains("live sample obligation"), "{error}");
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_handler_cannot_change_producer_after_checking() {
        let mut module = Module::compile(
            "clock",
            include_str!("../../tests/fixtures/temporal/03-fixed-call.mec"),
            &[],
        )
        .unwrap();
        *module.handler_contracts[0]
            .producers
            .values_mut()
            .next()
            .unwrap() = mech_core::type_system::kind::Event::Named {
            module: "other".into(),
            name: "tick".into(),
        };
        let mut program = Program::default();
        program.link(module).unwrap();
        let why = program.verify_checked(|_, why| why).err().unwrap();
        assert!(why.contains("handler producer"), "{why}");
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn temporal_checked_initializer_precedes_the_first_tick() {
        for (source, start) in [
            (
                include_str!("../../tests/fixtures/temporal/01-implicit.mec"),
                0,
            ),
            (
                include_str!("../../tests/fixtures/temporal/02-qualified.mec"),
                0,
            ),
            (
                include_str!("../../tests/fixtures/temporal/03-fixed-call.mec"),
                1,
            ),
        ] {
            let module = Module::compile("clock", source, &[]).unwrap();
            let initial = |name| {
                module
                    .checked()
                    .initializer(name)
                    .unwrap()
                    .number()
                    .unwrap()
                    .as_u64()
                    .unwrap()
            };
            assert_eq!(initial("count"), start);
            assert_eq!(initial("rate"), 60);
            assert_eq!(initial("count") / initial("rate"), 0);
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn decoded_value_exports_pin_the_producer_and_exclude_write_authority() {
        let producer = |expr| {
            Module::compile(
                "data",
                &format!("~reading := {expr}\nsecret := 2u64\n<+ reading"),
                &[],
            )
            .unwrap()
        };
        let source = producer("41u64");
        let interface = Interface::decode(&source.interface().encode().unwrap()).unwrap();
        assert!(matches!(interface.values["reading"], Export::Value(_)));
        assert!(!interface.values.contains_key("secret"));
        let check = |body: &str| {
            Module::compile(
                "app",
                &format!("+> data\n{body}"),
                std::slice::from_ref(&interface),
            )
        };
        assert!(check("data/secret").is_err());
        assert!(check("data/reading = 2u64").is_err());
        let mut program = Program::default();
        program.link(producer("true")).unwrap();
        let error = program
            .link(check("data/reading + 1u64").unwrap())
            .unwrap_err();
        assert!(
            error
                .message
                .contains("incompatible implementation of data"),
            "{error}"
        );
        let mut damaged = check("data/reading + 1u64").unwrap();
        damaged.value_imports.get_mut("data/reading").unwrap().1 = "secret".into();
        let mut bad = Program::default();
        bad.link(producer("41u64")).unwrap();
        bad.link(damaged).unwrap();
        assert!(
            bad.verify_checked(|_, why| why)
                .err()
                .unwrap()
                .contains("data/secret")
        );
        let mut obsolete = interface.clone();
        obsolete.version = 17;
        assert!(obsolete.encode().is_err());
        let mut program = Program::default();
        program.link(source).unwrap();
        program.link(check("data/reading + 1u64").unwrap()).unwrap();
        assert!(program.verify_checked(|_, why| why).is_ok());
        let owned = "<ticket!> ::= <u64>\nx := ticket(1u64)\n<+ x";
        assert!(Module::compile("tokens", owned, &[]).is_err());
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn enum_interfaces_validate_declared_and_nested_payload_schemas() {
        let document = syntax::parse_document(
            "<state> := :idle | :data<u64>\npass(x<state>) => <state> := x.\n<+ <state>\n<+ pass",
        )
        .unwrap();
        let module = crate::CanonicalSourceFrontend
            .with_nominal_origin(
                mech_core::CanonicalNominalPath::new(vec!["source".to_owned()]).unwrap(),
            )
            .check_module(&document, "codes", &[], None)
            .unwrap();
        let valid = module.interface();
        let decoded = Interface::decode(&valid.encode().unwrap()).unwrap();
        assert_eq!(&decoded, valid);
        for named in [true, false] {
            let mut bad = decoded.clone();
            let k = if named {
                &mut bad.kinds.get_mut("state").unwrap().kind
            } else {
                let Export::Function(f) = bad.values.get_mut("pass").unwrap() else {
                    panic!()
                };
                f.signature.result.as_mut()
            };
            let Kind::Enum { variants, .. } = k else {
                panic!()
            };
            std::sync::Arc::make_mut(variants)[1].name = variants[0].name.clone();
            let wire = serde_json::to_vec(&bad).unwrap();
            assert!(
                Interface::decode(&wire)
                    .unwrap_err()
                    .contains("invalid enum declaration schema")
            );
        }
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn interface_keeps_arity_roles_labels_and_dependencies() {
        let source = r#"<pair> := <(f64, f64) => f64>
<single> := <((f64, f64)) => f64>
<make> := <(<*T>, string) => T>
<width> := <(n<u64>) => [f64]:1,n>
<get> := <(x<[f64]:1,*n>, i<u64:1..=n>) => f64>
<chain> := <f64 => f64 => f64>
<+ <pair>
<+ <single>
<+ <make>
<+ <width>
<+ <get>
<+ <chain>"#;
        let module = Module::compile("api", source, &[]).unwrap();
        let decoded = Interface::decode(&module.interface().encode().unwrap()).unwrap();
        assert_eq!(&decoded, module.interface());
        let function = |name: &str| {
            let Kind::Function(f) = &decoded.kinds[name].kind else {
                panic!("expected an arrow")
            };
            f
        };
        assert_eq!(function("pair").inputs.len(), 2);
        let single = &function("single").inputs;
        assert_eq!(single.len(), 1);
        assert!(matches!(&single[0].kind,Kind::Tuple(fields) if fields.len()==2));
        assert!(matches!(function("make").inputs[0].kind, Kind::Meta(_)));
        assert!(matches!(*function("make").result, Kind::Parameter(_)));
        assert!(matches!(*function("chain").result, Kind::Function(_)));
        assert_eq!(function("width").inputs[0].name.as_deref(), Some("n"));
        assert!(
            matches!(&*function("width").result, Kind::Matrix(_, axes) if axes == &[Size::Fixed(1), Size::Name("n".into())])
        );
        let get = &function("get").inputs;
        assert_eq!(get[0].name.as_deref(), Some("x"));
        assert_eq!(get[1].name.as_deref(), Some("i"));
        assert!(
            matches!(&get[1].kind,Kind::Refinement(_,Size::Fixed(1), Size::Name(n), true) if n=="n")
        );
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn recursive_instances_share_widths_but_recheck_element_types_at_link() {
        let library = Module::compile(
            "rows",
            "step(v<[*T]:1,*n>, done<bool>) => <f64>\n  ├ (*, true) => 7.0\n  └ (*, *) => step([1 2], true).\n<+ step",
            &[],
        )
        .unwrap();
        let public = Interface::decode(&library.interface().encode().unwrap()).unwrap();
        let client = |name: &str, row: &str| {
            Module::compile(
                name,
                &format!("+> rows/step\nout := step({row}, false)"),
                std::slice::from_ref(&public),
            )
            .unwrap()
        };
        let mut program = Program::default();
        program.link(library.clone()).unwrap();
        program.link(client("first", "[4 5 6]")).unwrap();
        let cached = library.instances.read().unwrap()["step"].bodies[0].clone();
        for _ in 0..2 {
            let error = program.link(client("invalid", "[true false]")).unwrap_err();
            assert!(
                error
                    .message
                    .contains("changed specialization on recursive entry to step"),
                "{error}"
            );
            assert!(program.module("invalid").is_none());
        }
        program.link(client("second", "[4 5 6 7]")).unwrap();
        let instances = library.instances.read().unwrap();
        let checked = &instances["step"];
        assert_eq!(checked.bodies.len(), 1);
        assert!(Arc::ptr_eq(&cached, &checked.bodies[0]));
    }

    #[cfg(feature = "artifact-codec")]
    #[test]
    fn cached_instances_replay_requests_across_decoded_interfaces() {
        fn public(module: &Module) -> Interface {
            Interface::decode(&module.interface().encode().unwrap()).unwrap()
        }
        let library = Module::compile("lib", "plus(x<*T>) => <T> := x + 1.\n<+ plus", &[]).unwrap();
        let bridge = Module::compile(
            "bridge",
            "+> lib/plus\nforward(x<*T>) => <T> := plus(x).\n<+ forward",
            &[public(&library)],
        )
        .unwrap();
        let mut program = Program::default();
        program.link(library).unwrap();
        program.link(bridge.clone()).unwrap();
        let client = |name: &str, arg: &str| {
            Module::compile(
                name,
                &format!("+> bridge/forward\nout := forward({arg})"),
                &[public(&bridge)],
            )
            .unwrap()
        };
        // An unsuccessful link may still have checked the intermediate
        // specialization. Its producer must be checked again on a cache hit.
        let first = program.link(client("app", r#""text""#)).unwrap_err();
        assert!(
            first.message.contains("specialization of lib/plus"),
            "{first}"
        );
        let entry = || bridge.instances.read().unwrap()["forward"].bodies[0].clone();
        let cached = entry();
        assert_eq!(program.link(client("app", r#""text""#)).unwrap_err(), first);
        assert!(Arc::ptr_eq(&cached, &entry()));
        assert!(program.module("app").is_none());
        for (name, arg) in [("byte", "3u8"), ("again", "8u8"), ("number", "3.0")] {
            program.link(client(name, arg)).unwrap();
        }
        assert_eq!(bridge.instances.read().unwrap()["forward"].bodies.len(), 3);
        assert_eq!(
            program.module("lib").unwrap().instances.read().unwrap()["plus"]
                .bodies
                .len(),
            2
        );
    }

    #[test]
    fn interval_membership_requires_the_original_domain_and_polarity() {
        for damage in ["target", "polarity", "domain", "operand", "result"] {
            let mut module = Module::compile("app", "ok := 2 ∈ ⟨u8:1..4⟩", &[]).unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &mut module.globals[0].form
            else {
                panic!()
            };
            let syntax = site.source.clone().unwrap();
            let mut plan = site.get().unwrap().clone();
            assert!(matches!(plan.target, Dispatch::IntervalMembership(_)));
            assert_eq!(plan.inputs[0], Kind::Numeric(NumericKind::scalar(Repr::U8)));
            match damage {
                "target" => plan.target = Dispatch::Length,
                "domain" | "polarity" => {
                    let source = if damage == "domain" {
                        "2 ∈ ⟨u8:1..5⟩"
                    } else {
                        "2 ∉ ⟨u8:1..4⟩"
                    };
                    let other = Module::compile("app", &format!("ok := {source}"), &[]).unwrap();
                    let Form::Define {
                        value: Expr::Call(_, _, _, other),
                        ..
                    } = &other.globals[0].form
                    else {
                        panic!()
                    };
                    plan.target = other.get().unwrap().target.clone();
                }
                "operand" => plan.inputs[0] = Kind::Numeric(NumericKind::scalar(Repr::U16)),
                _ => plan.signature.result = Box::new(Kind::String),
            }
            *site = Site::at(&syntax);
            site.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (at, reason) = program
                .verify_checked(|site, reason| (site.unwrap().range(), reason))
                .err()
                .expect("corrupt interval evidence must fail before graph construction");
            assert_eq!(at, syntax.range());
            assert!(reason.contains("interval membership"), "{damage}: {reason}");
        }
    }

    #[test]
    fn map_absence_requires_the_checked_operand_order_and_negation() {
        for damage in ["order", "missing", "replacement"] {
            let mut module = Module::compile("app", r#"x := "b" ∉ {"a": 1u64}"#, &[]).unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let node = site.source.clone().unwrap();
            let mut call = site.get().unwrap().clone();
            assert_eq!(call.order.parameter(0), 1);
            assert_eq!(call.order.parameter(1), 0);
            let Dispatch::Catalog(selected) = &mut call.target else {
                panic!()
            };
            let not = &mut Arc::make_mut(selected).negation;
            assert_eq!(not.as_ref().unwrap().binding.name(), "logic/not");
            match damage {
                "order" => call.order = Default::default(),
                "missing" => *not = None,
                _ => {
                    Arc::make_mut(not.as_mut().unwrap()).binding =
                        catalog::CatalogBinding::Operator("logic/or")
                }
            }
            *site = Site::at(&node);
            site.set(call).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (at, reason) = program
                .verify_checked(|n, reason| (n.unwrap().range(), reason))
                .err()
                .expect("a damaged lookup cannot be emitted");
            assert_eq!(at, node.range());
            assert!(
                reason.contains("membership") || reason.contains("operator"),
                "{damage}: {reason}"
            );
        }
    }

    #[test]
    fn logical_operators_keep_the_selected_export_at_their_own_site() {
        for (source, expected) in [
            ("true ∨ false", "logic/or"),
            ("true && false", "logic/and"),
            ("true ⊻ false", "logic/xor"),
            ("¬false", "logic/not"),
            ("1u64 ∨ 2", "bits/or"),
            ("1 ∧ 2u64", "bits/and"),
            ("1u64 ^^ 2u64", "bits/xor"),
            ("1u64 ∈ {1u64}", "set/element-of"),
            ("2u64 ∉ {1u64}", "set/not-element-of"),
            (r#""a" ∈ {"a": 1u64}"#, "map/contains-key"),
            (r#""b" ∉ {"a": 1u64}"#, "map/contains-key"),
            ("[1u64 2u64] === [1u64 2u64]", "compare/seq"),
            ("1u64 !== 2u64", "compare/sneq"),
            ("[1u64 2u64]'", "matrix/transpose"),
            ("[1u64 2u64] ** [3u64 4u64]'", "matrix/matmul"),
        ] {
            let mut module = Module::compile("app", &format!("x := {source}"), &[]).unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!("{source}")
            };
            let node = site.source.clone().unwrap();
            let mut call = site.get().unwrap().clone();
            let Dispatch::Catalog(selected) = &mut call.target else {
                panic!("{source}")
            };
            assert_eq!(
                selected.binding,
                catalog::CatalogBinding::Operator(expected)
            );
            Arc::make_mut(selected).binding = catalog::CatalogBinding::Operator("logic/replaced");
            *site = Site::at(&node);
            site.set(call).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let failure = program
                .verify_checked(|n, message| (n.unwrap().range(), message))
                .err()
                .expect("a different primitive cannot reuse the same ports");
            assert_eq!(failure, (node.range(), "misbound catalog operator".into()));
        }
        for source in [
            "true ∨ 1u64",
            "1u32 ∧ 2u32",
            "¬1u64",
            "1 ∧ 2",
            "1.5 ⊕ 2u64",
            "1u64 === 1i64",
            "[1u64] !== [1u64 2u64]",
            "compare/seq(1u64,1u64)",
        ] {
            assert!(Module::compile("app", &format!("x := {source}"), &[]).is_err());
        }
    }

    #[test]
    fn isolated_calls_keep_their_declaration_local_to_the_checked_root() {
        use mech_syntax::document::{AstNode, SyntaxKind};

        fn find(node: SyntaxNode, kind: SyntaxKind) -> Option<SyntaxNode> {
            if node.kind() == kind {
                return Some(node);
            }
            node.children().find_map(|child| find(child, kind))
        }

        let document = syntax::parse_document("x := math/neg(11)").unwrap();
        let argument = find(document.syntax().clone(), SyntaxKind::Expression).unwrap();
        let definition = find(document.syntax().clone(), SyntaxKind::VariableDefine).unwrap();
        let empty = Arc::new(mech_core::FunctionCatalog::empty());
        for root in [&argument, &definition] {
            let check = |source, catalog| {
                let scope = crate::source_semantics::CatalogScope::new(catalog).unwrap();
                let mut module = Module::empty("app", source, scope).unwrap();
                module.open_document = true;
                let expr = module.resolve_operand(&argument).unwrap();
                Frame::new(&module, 0).receive(&expr, None, Destination::Operand)?;
                Ok::<_, CheckError>(expr)
            };
            let expr = check(root, None).expect("maintained standalone declaration");
            let Expr::Call(_, _, _, site) = &expr else {
                panic!("expected a call")
            };
            let Dispatch::Catalog(selection) = &site.get().unwrap().target else {
                panic!("expected a checked declaration")
            };
            assert_eq!(selection.binding.name(), "math/neg");
            assert!(selection.binding.available(None));
            assert!(!selection.binding.available(Some(&empty)));
            assert!(check(root, Some(empty.clone())).is_err());
            assert!(check(document.syntax(), None).is_err());

            // A checked standalone occurrence cannot confer a grant when
            // copied into a module that selected a different function.
            let mut module = Module::compile("app", "+> math/abs\nx := 1", &[]).unwrap();
            let Form::Define { value, .. } = &mut module.globals.last_mut().unwrap().form else {
                panic!("expected definition")
            };
            *value = expr;
            let mut program = Program::default();
            program.link(module).unwrap();
            let message = program
                .verify_checked(|_, message| message.to_owned())
                .err()
                .unwrap();
            assert_eq!(message, "misbound standalone call");
        }
    }

    #[test]
    fn standalone_calls_keep_their_spelling_and_cannot_grant_an_export() {
        use mech_core::FunctionCatalog;
        let source = "x := math/sqrt(4.0)";
        let mut module = Module::compile("app", source, &[]).unwrap();
        let empty = Arc::new(FunctionCatalog::empty());
        assert!(Module::compile_with_catalog("app", source, &[], empty.clone()).is_err());
        for invalid in [
            "x := math/not-declared(4.0)",
            "+> root := math/sqrt\nx := math/sqrt(4.0)",
            "+> math/abs\nx := math/sqrt(4.0)",
        ] {
            assert!(Module::compile("app", invalid, &[]).is_err(), "{invalid}");
        }
        let Form::Define {
            value: Expr::Call(name, _, _, site),
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!("expected call")
        };
        let Dispatch::Catalog(call) = &site.get().unwrap().target else {
            panic!("expected catalog call")
        };
        assert!(call.binding.available(None));
        assert!(!call.binding.available(Some(&empty)));
        let node = site.source.clone().unwrap();
        *name = "math/abs".into();
        let mut program = Program::default();
        program.link(module).unwrap();
        assert_eq!(
            program
                .verify_checked(|n, msg| (n.unwrap().range(), msg))
                .err()
                .unwrap(),
            (node.range(), "misbound standalone call".into())
        );
    }

    #[cfg(feature = "integer_bits")]
    #[test]
    fn only_standalone_operators_can_defer_a_catalog_export() {
        use catalog::CatalogBinding::{Export, Operator};
        use mech_core::{FunctionCatalog, FunctionCatalogBuilder, FunctionExposure};

        let symbolic = "x := 1u64 ⊕ 2u64";
        let empty = Arc::new(FunctionCatalog::empty());
        assert!(Module::compile_with_catalog("app", symbolic, &[], empty.clone()).is_err());
        let primitive = Operator("bits/xor");
        assert!(primitive.resolve(&empty).is_none());

        let mut builder = FunctionCatalogBuilder::new();
        crate::intrinsics::bits::install_source(&mut builder).unwrap();
        let host = Arc::new(builder.build().unwrap());
        let export = host.module_export("bits", "xor").unwrap();
        assert_eq!(primitive.resolve(&host), Some(export));
        let mut alternate = export.clone();
        alternate.item = Some("alternate".into());
        assert!(primitive.accepts(&alternate));
        assert!(!Export(export.clone()).accepts(&alternate));
        alternate.module = None;
        alternate.item = None;
        alternate.exposure = FunctionExposure::Internal;
        assert!(!primitive.accepts(&alternate));
        assert!(!Export(alternate.clone()).accepts(&alternate));

        for (source, message) in [
            (symbolic, "misbound catalog operator"),
            (
                "+> bits\nx := bits/xor(1u64, 2u64)",
                "missing catalog export for named call",
            ),
        ] {
            let mut module =
                Module::compile_with_catalog("app", source, &[], host.clone()).unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!("{source}")
            };
            let node = site.source.clone().unwrap();
            let mut call = site.get().unwrap().clone();
            let Dispatch::Catalog(selected) = &mut call.target else {
                panic!("{source}")
            };
            assert_eq!(selected.binding, Export(export.clone()));
            Arc::make_mut(selected).binding = primitive.clone();
            *site = Site::at(&node);
            site.set(call).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let failure = program
                .verify_checked(|n, message| (n.unwrap().range(), message))
                .err()
                .expect("a configured occurrence must retain its export");
            assert_eq!(failure, (node.range(), message.to_owned()));
        }
    }

    #[test]
    fn lifted_scalar_call_retains_the_formal_position_and_both_matrix_axes() {
        let source = "combine(a<u64>, b<u64>) => <u64> := 10 * a + b.\n\
            xs := [1u64 2u64 3u64; 4u64 5u64 6u64]\n\
            ys := combine(b: xs, a: 7u64)";
        let module = Module::compile("app", source, &[]).unwrap();
        let Form::Define {
            value: Expr::Call(_, _, _, site),
            ..
        } = &module.globals.last().unwrap().form
        else {
            panic!("expected call")
        };
        let mut call = site.get().unwrap().clone();
        assert_eq!(call.collection_lift.as_ref().unwrap().0, 1);
        let (i, result) = call.collection_lift.as_mut().unwrap();
        let Kind::Matrix(_, axes) = result.as_mut() else {
            panic!("missing output")
        };
        assert_eq!(&axes[..], &[Size::Fixed(2), Size::Fixed(3)]);
        *i = 0;
        assert!(call.verify(2).is_err());
        let (i, result) = call.collection_lift.as_mut().unwrap();
        *i = 1;
        let Kind::Matrix(_, axes) = result.as_mut() else {
            unreachable!()
        };
        axes.swap(0, 1);
        assert!(call.verify(2).is_err());
        call.collection_lift = None;
        assert!(call.verify(2).is_err());
    }

    #[test]
    fn set_lift_cannot_inherit_an_exact_count_or_change_the_element_store() {
        let module = Module::compile(
            "app",
            "positive(n<f64>) => <bool> := n > 0.\nxs<{f64}:2> := [1 2]\nys := positive(xs)",
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Call(_, _, _, site),
            ..
        } = &module.globals.last().unwrap().form
        else {
            panic!("expected call")
        };
        let call = site.get().unwrap();
        assert!(matches!(&call.inputs[..], [Kind::ExactSet(_, 2)]));
        assert_eq!(
            call.collection_lift,
            Some((0, Box::new(Kind::Set(Box::new(Kind::Bool)))))
        );
        call.verify(1).unwrap();
        let mut forged = call.clone();
        forged.collection_lift = Some((0, Box::new(Kind::ExactSet(Box::new(Kind::Bool), 2))));
        assert!(forged.verify(1).is_err());
        let mut forged = call.clone();
        forged.conversions[0] = Destination::Operand;
        assert!(forged.verify(1).is_err());
        let mut forged = call.clone();
        forged.collection_lift = None;
        assert!(forged.verify(1).is_err());
    }

    #[test]
    fn row_set_peers_keep_the_producer_width_and_open_only_the_call_port() {
        let prefix = "<node> := <[u64]:1,_>\n\
            key(n<u64>) => <node> := [8u64 n].\n\
            seen<{node}> := {key(1)}\n\
            fixed := {key(4)}\n";
        for (value, fixed) in [("seen ∪ {key(4)}", 1), ("fixed ∪ seen", 0)] {
            let source = format!("{prefix}also := {value}");
            let module = Module::compile("rows", &source, &[]).unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &module.globals.last().unwrap().form
            else {
                panic!("{source}")
            };
            let call = site.get().unwrap();
            let width = |kind: &Kind| {
                let Kind::Set(key) = kind else {
                    panic!("not a set")
                };
                let Kind::Matrix(_, axes) = key.as_ref() else {
                    panic!("not a row")
                };
                assert_eq!(axes[0], Size::Fixed(1));
                axes[1].clone()
            };
            assert_eq!(width(&call.inputs[fixed]), Size::Fixed(2));
            assert_eq!(width(&call.inputs[1 - fixed]), Size::Any);
            for param in &call.signature.inputs {
                assert_eq!(width(&param.kind), Size::Any);
            }
            assert_eq!(width(&call.signature.result), Size::Any);
            call.verify(2).unwrap();
        }
        for value in [
            "fixed ∪ {[8u64 4u64 7u64]}",
            "seen ∪ {(3u64,key(4))}",
            "seen ∪ {[8i64 4i64]}",
        ] {
            let source = format!("{prefix}also := {value}");
            assert!(Module::compile("rows", &source, &[]).is_err(), "{source}");
        }
    }

    #[test]
    fn closed_scalar_sets_supply_dimension_evidence_to_the_set_scheme() {
        use mech_core::{DimensionExpr, KindExpr};
        for members in ["1, 2, 1", "true, true, false", "\"a\", \"a\", \"b\""] {
            let source = format!("x := {{{members}}} ∪ {{{members}}}");
            let module = Module::compile("app", &source, &[]).unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &module.globals.last().unwrap().form
            else {
                panic!("expected set call")
            };
            let Dispatch::Catalog(call) = &site.get().unwrap().target else {
                panic!("expected catalog operation")
            };
            assert!(call.overload.conversions.iter().all(|input| matches!(
                input.target.kind(),
                KindExpr::Set {
                    cardinality: DimensionExpr::Constant(2),
                    ..
                }
            )));
        }
    }

    #[test]
    fn checked_set_arguments_keep_their_integer_domain_and_only_closed_counts() {
        use mech_core::{DimensionExpr, KindExpr};
        for prefix in ["", "~"] {
            let source =
                format!("{prefix}ids := {{2⟨u8:1..10⟩, 2⟨u8:1..10⟩, 5⟨u8:1..10⟩}}\nx := ids ∪ ids");
            let module = Module::compile("app", &source, &[]).unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &module.globals.last().unwrap().form
            else {
                panic!("expected set call")
            };
            let Dispatch::Catalog(call) = &site.get().unwrap().target else {
                panic!("expected catalog operation")
            };
            for input in &call.overload.conversions {
                let KindExpr::Set {
                    element,
                    cardinality,
                } = input.target.kind()
                else {
                    panic!("expected set argument")
                };
                assert!(matches!(**element, KindExpr::IntegerInterval(_)));
                if prefix.is_empty() {
                    assert_eq!(*cardinality, DimensionExpr::Constant(2));
                } else {
                    assert!(matches!(cardinality, DimensionExpr::Parameter(_)));
                }
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            program.verify_checked(|_, message| message).unwrap();
        }
    }

    #[test]
    fn catalog_argument_names_bind_to_the_selected_declaration() {
        use mech_core::{FunctionCatalogBuilder, FunctionExport, FunctionExposure};
        struct Metadata;
        impl mech_core::CanonicalFunctionSpecializer for Metadata {
            fn specialize_invocation(
                &self,
                _: &mech_core::SpecializationInvocation,
                _: &mut mech_core::SpecializationContext<'_>,
            ) -> mech_core::MResult<mech_core::SpecializedFunction> {
                panic!("checking a declaration cannot execute its kernel")
            }
        }
        let mut catalog = FunctionCatalogBuilder::new();
        let name = "math/add";
        let operation = catalog
            .insert_maintained_specializer_with_contracts(
                name,
                vec![mech_core::maintained_operation_contract(name, 2, false).unwrap()],
                Arc::new(Metadata),
            )
            .unwrap();
        catalog
            .insert_export(FunctionExport {
                operation,
                canonical_name: name.into(),
                module: Some("math".into()),
                item: Some("add".into()),
                exposure: FunctionExposure::ModuleOnly,
            })
            .unwrap();
        let catalog = Arc::new(catalog.build().unwrap());
        let source = "+> math\nx := math/add(right: 2u8, left: 3u8)";
        let module = Module::compile_with_catalog("app", source, &[], catalog.clone()).unwrap();
        let Form::Define {
            value: Expr::Call(_, _, _, site),
            ..
        } = &module.globals.last().unwrap().form
        else {
            panic!("expected catalog call")
        };
        let call = site.get().unwrap();
        assert_eq!(call.order.parameter(0), 1);
        assert_eq!(call.order.parameter(1), 0);
        let mut program = Program::default();
        program.link(module).unwrap();
        program.verify_checked(|_, message| message).unwrap();
        let duplicate = source.replace("left:", "right:");
        let error = Module::compile_with_catalog("app", &duplicate, &[], catalog).unwrap_err();
        assert!(error.contains("duplicate-call-argument"), "{error}");
    }

    #[test]
    fn combination_count_is_checked_independently_of_lane_promotion() {
        for input in ["1..=3", "[1f64 2f64 3f64]"] {
            let source = format!(
                "+> combinatorics\nids := {input}\nx := combinatorics/n-choose-k(ids,4u64)"
            );
            let error = Module::compile("app", &source, &[]).unwrap_err();
            assert!(error.contains("no larger than the input"), "{error}");
        }
    }

    #[test]
    fn combination_result_axes_follow_live_counts_and_input_extents() {
        for (input, count) in [
            ("[x | x <- 1..=4]", "2u64"),
            ("[1 2 3 4]", "(true ? | true => 2 | false => 1)"),
        ] {
            let source = format!(
                "+> combinatorics\nxs := {input}\nk := {count}\nresult := combinatorics/n-choose-k(xs, k)"
            );
            let module = Module::compile("app", &source, &[]).unwrap();
            let result = module.globals.last().unwrap().checked.get().unwrap();
            assert!(
                matches!(&result.kind, Kind::Matrix(_, axes) if axes.as_slice() == [Size::Any, Size::Any]),
                "{source}: {:?}",
                result.kind
            );
            let mut program = Program::default();
            program.link(module).unwrap();
            program.verify_checked(|_, msg| msg).unwrap();
        }
        for count in ["0", "1.5", "-1"] {
            let source = format!(
                "+> combinatorics\nxs := [x | x <- 1..=4]\nresult := combinatorics/n-choose-k(xs, {count})"
            );
            assert!(Module::compile("app", &source, &[]).is_err(), "{source}");
        }
    }

    #[test]
    fn catalog_length_keeps_the_open_matrix_conversion_for_unranked_inputs() {
        for length in ["ids_length", "sequence/length(ids)"] {
            let source =
                format!("+> sequence\nmeasure(ids<[u64]>) => count<u64> :=\n  count := {length}.");
            let module = Module::compile("rows", &source, &[]).unwrap();
            let instance = module.instances.read().unwrap()["measure"].bodies[0].clone();
            let Body::Block(stmts) = &instance.body.body else {
                panic!()
            };
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &stmts[0].form
            else {
                panic!()
            };
            let call = site.get().unwrap();
            assert!(matches!(&call.target, Dispatch::Catalog(selected)
                if selected.binding.name() == "sequence/length"));
            assert!(matches!(&call.inputs[0], Kind::Matrix(_, axes) if axes.is_empty()));
            assert!(
                matches!(&call.signature.inputs[0].kind, Kind::Matrix(_, axes)
                if axes.as_slice() == [Size::Any, Size::Any])
            );
            call.verify(1).unwrap();
        }
    }

    #[test]
    fn catalog_call_requires_selected_conversion_and_overload() {
        let module = Module::compile("app", "+> math\nx := math/sqrt(4.0)", &[]).unwrap();
        let Form::Define {
            value: Expr::Call(_, _, _, site),
            ..
        } = &module.globals.last().unwrap().form
        else {
            panic!()
        };
        let original = site.get().unwrap();
        original.verify(1).unwrap();
        for missing in ["overload", "conversion", "output"] {
            let mut call = original.clone();
            let Dispatch::Catalog(target) = &mut call.target else {
                panic!()
            };
            let selection = &mut Arc::make_mut(target).overload;
            match missing {
                "overload" => selection.candidate_ids = Box::default(),
                "conversion" => selection.conversions = Box::default(),
                _ => selection.outputs = Box::default(),
            }
            assert!(call.verify(1).unwrap_err().contains("catalog"), "{missing}");
        }
    }

    #[test]
    fn machine_operands_require_their_own_decisions_before_emission() {
        let source = "#Wait(i<u64>) => <u64>\n  | :Ready(i<u64>).\n#Wait(i) -> :Ready(i)\n  :Ready(j) => j.\nout := #Wait(3u64)\n";
        let base = Module::compile("app", source, &[]).unwrap();
        assert_eq!(base.machine_values.len(), 2);
        for key in base.machine_values.keys() {
            for swapped in [false, true] {
                let mut module = Module::compile("app", source, &[]).unwrap();
                module.machine_values.remove(key).unwrap();
                if swapped {
                    let other = module.machine_values.values().next().unwrap().clone();
                    module.machine_values.insert(*key, other);
                }
                let mut program = Program::default();
                program.link(module).unwrap();
                let (span, message) = program
                    .verify_checked(|node, message| (node.unwrap().range(), message))
                    .err()
                    .expect("invalid machine operand");
                assert_eq!(span, key.range);
                assert!(message.contains("machine operand"), "{message}");
            }
        }
    }

    #[test]
    fn machine_indexed_updates_require_their_own_arms_mutable_binding() {
        let source = r#"#Write(a<[f64]:2,1>) => <[f64]:2,1>
  | :First(x<[f64]:2,1>)
  | :Second(x<[f64]:2,1>)
  | :Done(x<[f64]:2,1>).
#Write(a) -> :First(a)
  :First(x) -> {
    ~next := x
    next[1u64] = 1.0
  } -> :Second(next)
  :Second(x) -> {
    ~next := x
    next[2u64] = 2.0
  } -> :Done(next)
  :Done(x) => x.
out := #Write([0.0; 0.0])
"#;
        for damage in ["none", "immutable", "other-arm-only"] {
            let mut module = Module::compile("app", source, &[]).unwrap();
            let second = module
                .machine_values
                .iter_mut()
                .filter(|(_, v)| matches!(&v.statement.form, Form::Define { name, .. } if name == "next"))
                .max_by_key(|(anchor, _)| anchor.range.start)
                .unwrap()
                .1;
            let Form::Define { name, mutable, .. } = &mut second.statement.form else {
                unreachable!()
            };
            match damage {
                "immutable" => *mutable = false,
                "other-arm-only" => *name = "unrelated".into(),
                _ => {}
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let result = program.verify_checked(|_, message| message);
            if damage == "none" {
                assert!(result.is_ok());
            } else {
                assert_eq!(result.err().unwrap(), "inconsistent matrix update");
            }
        }
    }

    #[test]
    fn machine_contract_and_invocation_must_agree_before_emission() {
        let source = "#Wait(i<u64>) => <u64>\n  | :Ready(i<u64>).\n#Wait(i) -> :Ready(i)\n  :Ready(j) => j.\nout := #Wait(3u64)\n";
        for change_target in [true, false] {
            let mut module = Module::compile("app", source, &[]).unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let node = site.source.clone().unwrap();
            let mut call = site.get().unwrap().clone();
            let reason = if change_target {
                call.target = Dispatch::Length;
                "misbound machine dispatch"
            } else {
                call.signature.result = Box::new(Kind::Bool);
                "inconsistent machine contract"
            };
            *site = Site::at(&node);
            site.set(call).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let failure = program
                .verify_checked(|n, message| (n.unwrap().range(), message))
                .err()
                .expect("machine evidence must agree with the declaration");
            assert_eq!(failure, (node.range(), reason.to_owned()));
        }
    }

    #[test]
    fn collection_calls_keep_argument_labels_and_verify_the_fold_step() {
        let module = Module::compile(
            "calls",
            r#"add-item(state<u64>, item<u64>) => <u64> := state + item.
numbered := sequence/enumerate(values: [1u64 2u64])
total := sequence/fold(step: add-item, values: [1u64 2u64], seed: 0)"#,
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Call(_, _, _, site),
            ..
        } = &module.globals.last().unwrap().form
        else {
            panic!("expected a fold call");
        };
        let mut call = site.get().unwrap().clone();
        call.verify(3).unwrap();
        let Dispatch::Fold(step) = &mut call.target else {
            panic!("missing fold step");
        };
        step.inputs[1] = Kind::Bool;
        assert_eq!(call.verify(3).unwrap_err(), "inconsistent fold step");
        let mut program = Program::default();
        program.link(module).unwrap();
        program.verify_checked(|_, message| message).unwrap();
    }

    fn incomplete_call(drop: impl FnOnce(&mut CheckedCall), expected: &str) {
        let mut module = Module::compile(
            "rows",
            r#"+> sequence
keep(x<[f64]:1,3>, mask<[bool]:1,3>) => <[f64]:1,*k> :=
  [x[j] | j <- 1..=x_length, mask[j]].
take(n<u64>, xs<[f64]:1,n>, other<[f64]:1,*m>, last<[f64]:1,n>) => <[f64]:1,n> := other.
~q<[bool]:1,3> := [true true true]
~n<u64> := 3
~> tick {
  n = 2u64
  q[2] = false
}
a := keep([1 2 3],q)
b := keep([4 5 6],q)
out := take(n,a,b,a)"#,
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Call(_, _, _, site),
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!()
        };
        let source = site.source.clone().unwrap();
        let mut call = site.get().unwrap().clone();
        assert!(!call.sizes.inputs.is_empty(), "{:?}", call.sizes);
        assert!(!call.sizes.returns.is_empty(), "{:?}", call.sizes);
        call.verify(4).unwrap();
        drop(&mut call);
        *site = Site::at(&source);
        site.set(call).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, message| (node.unwrap().range(), message))
            .err()
            .expect("a partial call plan must never reach graph emission");
        assert_eq!(range, source.range());
        assert!(message.contains(expected), "{message}");
    }

    #[test]
    fn empty_literal_requires_its_checked_optional_destination() {
        for changed in [false, true] {
            let mut module = Module::compile("empty", "slot<u8?> := _", &[]).unwrap();
            let Form::Define {
                value: Expr::Empty(site, _),
                ..
            } = &mut module.globals[0].form
            else {
                panic!("expected an empty literal")
            };
            let node = site.source.clone().unwrap();
            assert!(matches!(site.get().map(Box::as_ref), Some(Kind::Option(_))));
            *site = Site::at(&node);
            if changed {
                site.set(Box::new(Kind::Bool)).unwrap();
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|site, why| (site.unwrap().range(), why))
                .err()
                .expect("unverified literal must not reach emission");
            assert_eq!(range, node.range());
            assert!(message.contains("empty literal"), "{message}");
        }
    }

    #[test]
    fn iteration_requires_the_proven_count_and_effectful_step() {
        let source = r#"+> @out := cli/stdout
log(@o<@{:write(line<string>)}>, s<string>) => (r<string>) :=
  @o/line <- s
  r := s.
result := "x" |3> log(@out, _)"#;
        for damage in ["count", "purity", "bound", "carrier"] {
            let mut module = Module::compile("steps", source, &[]).unwrap();
            let Form::Define {
                value:
                    Expr::Pipe {
                        count,
                        step,
                        checked,
                        ..
                    },
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let anchor = checked.source.clone().unwrap();
            let mut repeat = checked.get().unwrap().clone();
            match damage {
                "count" => *count = ApplicationCount::Literal(4),
                "purity" => repeat.ordered = false,
                "bound" => repeat.per_step = Bound::ZERO,
                _ => {
                    let Expr::Call(_, args, _, _) = step.as_mut() else {
                        panic!()
                    };
                    // The substitute has a valid destination of its own.
                    // Only its use in place of the carrier is invalid.
                    let empty = Site::at(&anchor);
                    empty
                        .set(Box::new(Kind::Option(Box::new(Kind::String))))
                        .unwrap();
                    args[1] = Expr::Empty(empty, None);
                }
            }
            *checked = Site::at(&anchor);
            checked.set(repeat).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, msg| (node.unwrap().range(), msg))
                .err()
                .expect("invalid step contract must stop graph emission");
            assert_eq!(range, anchor.range(), "{damage}");
            assert!(
                message.contains("inconsistent iteration boundary"),
                "{damage}: {message}"
            );
        }
    }

    #[test]
    fn iteration_rejects_lost_temporal_back_edge_before_emission() {
        let mut module = Module::compile(
            "steps",
            "next(x<u64 ~ :fixed>) => <u64 ~ :fixed> := x + 1u64.\nresult := 5u64 |3> next",
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Pipe { checked, .. },
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!()
        };
        let source = checked.source.clone().unwrap();
        let mut repeat = checked.get().unwrap().clone();
        assert!(repeat.back_edge.take().is_some());
        *checked = Site::at(&source);
        checked.set(repeat).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, message| (node.unwrap().range(), message))
            .err()
            .expect("the incomplete iteration must fail before emission");
        assert_eq!(range, source.range());
        assert!(
            message.contains("inconsistent iteration boundary"),
            "{message}"
        );
    }

    #[test]
    fn iteration_rejects_lost_count_or_call_evidence_before_emission() {
        for (drop_count, reason) in [
            (true, "inconsistent iteration boundary"),
            (false, "incomplete ordered argument list"),
        ] {
            let mut module = Module::compile(
                "steps",
                "next(x<m>) => <m> := x + 1<m>.\nresult := 10<m> |[2]> next",
                &[],
            )
            .unwrap();
            let Form::Define {
                value: Expr::Pipe { checked, step, .. },
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let source = checked.source.clone().unwrap();
            let mut repeat = checked.get().unwrap().clone();
            if drop_count {
                repeat.counts = None;
            } else {
                let Expr::Call(_, _, _, site) = step.as_mut() else {
                    panic!()
                };
                let mut call = site.get().unwrap().clone();
                call.conversions.clear();
                *site = Site::at(&source);
                site.set(call).unwrap();
            }
            *checked = Site::at(&source);
            checked.set(repeat).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, message| (node.unwrap().range(), message))
                .err()
                .expect("the incomplete iteration must fail before emission");
            assert_eq!(range, source.range());
            assert!(message.contains(reason), "{message}");
        }
    }

    #[test]
    fn generic_failure_evidence_cannot_erase_a_forwarded_result_check() {
        let mut module = Module::compile("guards",
            "checked(n<f64>) => <f64> :=\n  valid! := n > 0\n  n.\nforward(n<f64>) => <f64> := checked(n).\n~n<f64> := 2\nresult := forward(n)", &[]).unwrap();
        let Form::Define {
            value: Expr::Call(_, _, _, site),
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!()
        };
        let source = site.source.clone().unwrap();
        let mut call = site.get().unwrap().clone();
        assert!(call.summary.may_fail);
        // Keep the same signature and possible failure. Removing only
        // the requirement to run a check before yielding must be detected.
        call.summary = Summary::local(&call.signature, true).unwrap();
        *site = Site::at(&source);
        site.set(call).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.map(|n| n.range()), msg))
            .err()
            .expect("lost result order");
        assert_eq!(range, Some(source.range()));
        assert!(message.contains("call obligations"), "{message}");
    }

    #[test]
    fn replacing_a_whole_call_contract_cannot_erase_an_observation() {
        for slot in [false, true] {
            let prefix = r#"@feed := sensor://measurement/sample{:read(value<m_f64>)}
<reader> := <@{:read(value<m_f64>)}>
measure(@input<reader>) => <m> := (@input/value)."#;
            let call = if slot {
                "~pick<(@input<reader>) => m> := measure\nout := pick(@feed)"
            } else {
                "out := measure(@feed)"
            };
            let mut module = Module::compile("client", &format!("{prefix}\n{call}"), &[]).unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let source = site.source.clone().unwrap();
            let mut call = site.get().unwrap().clone();
            assert_eq!(call.observations.as_ref(), &["@feed/value"]);
            call.summary = Summary::local(&call.signature, false).unwrap();
            call.observations = Box::default();
            *site = Site::at(&source);
            site.set(call).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, message| (node.unwrap().range(), message))
                .err()
                .expect("a self-consistent but unrelated summary replaced the checked call");
            assert_eq!(range, source.range());
            assert!(message.contains("call obligations"), "{message}");
        }
    }

    #[test]
    fn call_observations_require_the_checked_context_and_occurrence() {
        for (replacement, reason) in [
            (None, "incomplete call observations"),
            (Some("@other/value"), "misbound call observation"),
        ] {
            let mut module = Module::compile(
                "client",
                r#"@feed := sensor://measurement/sample{:read(value<m_f64>)}
<reader> := <@{:read(value<m_f64>)}>
measure(@input<reader>) => <m> := (@input/value).
out := measure(@feed)"#,
                &[],
            )
            .unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let source = site.source.clone().unwrap();
            let mut call = site.get().unwrap().clone();
            assert_eq!(call.observations.as_ref(), &["@feed/value"]);
            call.observations = replacement.into_iter().map(str::to_owned).collect();
            *site = Site::at(&source);
            site.set(call).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, message| (node.unwrap().range(), message))
                .err()
                .expect("changed reads must fail before emission");
            assert_eq!(range, source.range());
            assert!(message.contains(reason), "{message}");
        }
    }

    fn check_write_view(view: &str, body: &str) -> Result<Module> {
        let source = format!("@p := sensor://panel/main{{{view}}}\n{body}");
        let doc = syntax::parse_document(&source).map_err(|e| e.to_string())?;
        crate::CanonicalSourceFrontend
            .check_module_with_read_schemas(&doc, "app", &[], None, |_, _| Ok(None))
            .map_err(|error| error.to_string())
    }

    #[test]
    fn repeated_trigger_contracts_sum_writes_and_reject_moved_authority() {
        let mut module = check_write_view(
            ":write(level), :write(other)",
            "~> tick { @p/level <- 1u64 }\n~> tick { @p/other <- true }\ntrue",
        )
        .unwrap();
        assert_eq!(module.handler_writes("tick"), Some(Bound::Finite(2)));
        assert_eq!(module.handler_writes("absent"), None);
        let mut valid = Program::default();
        valid.link(module.clone()).unwrap();
        assert!(valid.verify_checked(|_, why| why).is_ok());

        let at = module.handlers[0].body[0]
            .checked
            .source
            .as_ref()
            .unwrap()
            .range();
        module.handler_contracts.swap(0, 1);
        let mut damaged = Program::default();
        damaged.link(module).unwrap();
        let (range, message) = damaged
            .verify_checked(|e, why| (e.unwrap().range(), why))
            .err()
            .expect("another handler on the same trigger cannot authorize this write");
        assert_eq!(range, at);
        assert!(message.contains("provider write evidence"), "{message}");
    }

    #[test]
    fn inferred_writes_require_concrete_evidence_in_their_own_region() {
        let compile = || {
            check_write_view(
                ":write(level)",
                "@p/level <- 1u64\n~> tick { @p/level <- 2u64 }\ntrue",
            )
            .unwrap()
        };
        let mut valid = Program::default();
        valid.link(compile()).unwrap();
        assert!(valid.verify_checked(|_, why| why).is_ok());
        for handler in [false, true] {
            for remove in [false, true] {
                let mut module = compile();
                let (stmt, grants) = if handler {
                    (
                        &module.handlers[0].body[0],
                        &mut module.handler_contracts[0].required,
                    )
                } else {
                    (&module.globals[0], &mut module.requirements)
                };
                let at = stmt.checked.source.as_ref().unwrap().range();
                assert!(grants[0].access.payload.is_some());
                grants[0].access.payload = (!remove).then_some(Kind::Bool);
                let mut damaged = Program::default();
                damaged.link(module).unwrap();
                let (range, message) = damaged
                    .verify_checked(|e, why| (e.unwrap().range(), why))
                    .err()
                    .expect("damaged write contract");
                assert_eq!(range, at);
                assert!(message.contains("provider write evidence"), "{message}");
            }
        }
    }

    #[test]
    fn custom_send_uses_one_lexical_operation_at_every_stage() {
        for view in [":write(*), :move(level)", ":move(level), :write(*)"] {
            let mut module =
                check_write_view(view, "@alias := @p\n@alias/level <- true\n@p/other <- true")
                    .unwrap();
            let grants = &mut module.requirements;
            assert_eq!(grants.len(), 2);
            let grant = grants
                .iter_mut()
                .find(|g| g.access.path == "level")
                .unwrap();
            let request = grant.request("alias", &BTreeSet::new()).unwrap();
            assert_eq!(request.operation, "move");
            assert_eq!(request.intent, mech_core::ResourceIntent::Send);
            assert_eq!(request.context_name, "main");
            // The same path, intent and payload cannot stand in for a
            // different declared operation, even with a wider grant.
            grant.access.operation = ":write".into();
            let at = module.globals[0].checked.source.as_ref().unwrap().range();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|s, m| (s.unwrap().range(), m))
                .err()
                .expect("operation substitution must fail before emission");
            assert_eq!(range, at);
            assert!(message.contains("provider write evidence"), "{message}");
        }
        assert!(check_write_view(":move(level)", "@p/level = true").is_err());
        assert!(check_write_view(":move(level)", "@p/other <- true").is_err());
        let error =
            check_write_view(":move(level), :write(level)", "@p/level <- true").unwrap_err();
        assert!(error.contains("resolves to both"), "{error}");
    }

    #[test]
    fn inferred_writes_respect_explicit_payloads_and_narrowed_views() {
        let compile = check_write_view;
        for (operation, path) in [(":write", "*"), (":read", "level")] {
            let body = format!("@alias := @p\n@wide := @alias{{{operation}({path})}}");
            let message = compile(":write(level)", &body).unwrap_err();
            assert!(
                message.contains(&format!("@alias does not authorize {operation} at {path}")),
                "{message}"
            );
        }
        for view in [":write(*), :write(level<m>)", ":write(level<m>), :write(*)"] {
            for alias in ["@a := @p", "@a := @p{:write(level)}"] {
                assert!(compile(view, &format!("{alias}\n@a/level <- 3<m>")).is_ok());
                assert!(compile(view, &format!("{alias}\n@a/level <- 3<s>")).is_err());
            }
        }
        for (view, body) in [
            (":write(level)", "@p/other <- 7u64"),
            (":write(level)", "@p/level"),
            (":read(level)", "@p/level"),
            (":consume(level)", "@p/level"),
            (
                ":write(level)",
                "<ticket!> ::= <u64>\n@p/level <- ticket(1u64)",
            ),
        ] {
            assert!(compile(view, body).is_err(), "{body}");
        }
    }

    #[test]
    fn changed_provider_intent_is_rejected_at_the_original_site() {
        let mut module = Module::compile(
            "app",
            "@p := sensor://panel/main{:write(level<m>)}\n@p/level = 7<m>",
            &[],
        )
        .unwrap();
        let site = &mut module.globals.last_mut().unwrap().checked;
        let source = site.source.clone().unwrap();
        let mut plan = site.get().unwrap().clone();
        plan.write.as_mut().unwrap().intent = mech_core::ResourceIntent::Send;
        *site = Site::at(&source);
        site.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("changed provider intent");
        assert_eq!(range, source.range());
        assert!(
            message.contains("inconsistent provider write evidence"),
            "{message}"
        );
    }

    #[test]
    fn empty_sets_require_the_contextual_key_and_zero_cardinality() {
        for source in [
            "x := {}",
            "x<{c64}> := {}",
            "<ticket!> ::= <u64>\nx<{ticket}> := {}",
        ] {
            assert!(Module::compile("keys", source, &[]).is_err(), "{source}");
        }
        let source = "<node> := <[u64]:1,_>\n<nodes> := <{node}>\nclosed<nodes> := {}";
        for change in 0..3 {
            let mut module = Module::compile("keys", source, &[]).unwrap();
            let Form::Define {
                value: Expr::Set(_, checked),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let syntax = checked.source.clone().unwrap();
            let mut plan = checked.get().unwrap().clone();
            assert!(matches!(&plan.domain, Kind::Matrix(_, axes)
                if axes.as_slice() == [Size::Fixed(1), Size::Any]));
            match change {
                0 => plan.empty_schema = None,
                1 => plan.domain = Kind::Bool,
                _ => {
                    let mech_core::SchemaBody::Set { cardinality, .. } =
                        &mut plan.empty_schema.as_mut().unwrap().body
                    else {
                        panic!()
                    };
                    *cardinality =
                        mech_core::CardinalitySpec::Exact(mech_core::DimensionExpr::Constant(1));
                }
            }
            *checked = Site::at(&syntax);
            checked.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, msg) = program
                .verify_checked(|node, msg| (node.unwrap().range(), msg))
                .err()
                .expect("damaged empty set");
            assert_eq!(range, syntax.range());
            assert!(msg.contains("empty set"), "{msg}");
        }
    }

    #[test]
    fn a_mixed_key_projection_cannot_disappear_before_packing() {
        let mut module = Module::compile("keys", "out := {1<m>: 1, 1<ft>: 2}", &[]).unwrap();
        let Form::Define {
            value: Expr::Map { checked, .. },
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!()
        };
        let source = checked.source.clone().unwrap();
        let mut plan = checked.get().unwrap().clone();
        plan.inputs[1] = CheckedKey::Stored;
        *checked = Site::at(&source);
        checked.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, msg) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("dropped comparison scale");
        assert_eq!(range, source.range());
        assert!(msg.contains("inconsistent key projections"), "{msg}");
    }

    #[test]
    fn comprehension_generators_check_inner_bindings_without_expanding_the_product() {
        let module = Module::compile(
            "generators",
            "seed := [1u64 2u64]\nanswer := [x * 10u64 + y | x <- seed, y <- 1..=x, y == x]",
            &[],
        )
        .unwrap();
        assert!(module.checked().get("answer").unwrap().items().is_none());
        let mut program = Program::default();
        program.link(module).unwrap();
        for optimized in [false, true] {
            program.set_optimized(optimized);
            let mut state = State::default();
            program
                .run("generators", &mut Host::default(), &mut state)
                .unwrap();
            let values = state.get("answer").unwrap().items().unwrap();
            assert_eq!(values.len(), 2);
            assert_eq!(values[0].number().unwrap().as_u64(), Some(11));
            assert_eq!(values[1].number().unwrap().as_u64(), Some(22));
            assert!(state.get("x").is_none() && state.get("y").is_none());
        }
        let source =
            "<ticket!> ::= <u64>\na := ticket(1)\nxs := [a]\nys := [x | x <- xs, j <- [1 2]]";
        let error = Module::compile("owners", source, &[])
            .err()
            .expect("an inner source cannot duplicate its enclosing owner");
        assert!(error.contains("repeated transfer of x"), "{error}");
    }

    #[test]
    fn matrix_block_plans_require_the_yield_shape_and_count() {
        for change in ["missing", "count", "height", "element"] {
            let mut module =
                Module::compile("blocks", "joined := [[i; i] | i <- [1u64 2u64]]", &[]).unwrap();
            let Form::Define {
                value: Expr::Comprehension { checked, .. },
                ..
            } = &mut module.globals[0].form
            else {
                panic!()
            };
            let syntax = checked.source.clone().unwrap();
            let mut plan = checked.get().unwrap().clone();
            let blocks = plan.blocks.as_mut().unwrap();
            let Kind::Matrix(element, axes) = &mut blocks.item else {
                panic!()
            };
            assert_eq!(axes, &[Size::Fixed(2), Size::Fixed(1)]);
            assert_eq!(blocks.count, Size::Fixed(2));
            match change {
                "missing" => plan.blocks = None,
                "count" => blocks.count = Size::Fixed(1),
                "height" => axes[0] = Size::Fixed(1),
                _ => **element = Kind::Bool,
            }
            *checked = Site::at(&syntax);
            checked.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let error = program
                .verify_checked(|site, msg| (site.unwrap().range(), msg))
                .err()
                .expect("damaged block evidence must not reach emission");
            assert_eq!(error.0, syntax.range());
            assert!(error.1.contains("comprehension"), "{change}: {error:?}");
        }
    }

    #[test]
    fn checked_qualifier_order_keeps_filter_prefixes_and_bindings_private() {
        let source = "values := [2u64 1u64]\nanswer := [cell | i <- [1u64 3u64 2u64], i <= 2u64, cell := values[i], cell > 0u64]";
        let mut program = Program::default();
        program
            .link(Module::compile("guards", source, &[]).unwrap())
            .unwrap();
        let mut state = State::default();
        program
            .run("guards", &mut Host::default(), &mut state)
            .unwrap();
        let output = state.get("answer").unwrap().items().unwrap();
        assert_eq!(
            output
                .iter()
                .map(|v| v.number().unwrap().as_u64().unwrap())
                .collect::<Vec<_>>(),
            [2, 1]
        );
        assert!(state.get("cell").is_none() && state.get("i").is_none());

        for change in 0..5 {
            let mut module = Module::compile("guards", source, &[]).unwrap();
            let Form::Define {
                value:
                    Expr::Comprehension {
                        checked, clauses, ..
                    },
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let syntax = checked.source.clone().unwrap();
            let mut plan = checked.get().unwrap().clone();
            match change {
                0 => plan.order.indices.swap(1, 3),
                3 => plan.order.indices.swap(1, 2),
                1 => plan.order.indices[2] = 0,
                2 => {
                    plan.order.indices.pop();
                }
                _ => {
                    let Clause::Define(stmt) = &mut clauses[2] else {
                        panic!()
                    };
                    stmt.checked = Site::at(stmt.checked.source.as_ref().unwrap());
                }
            }
            *checked = Site::at(&syntax);
            checked.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let error = program
                .verify_checked(|_, msg| msg)
                .err()
                .expect("damaged qualifier accepted");
            assert!(
                error.contains("qualifier")
                    || error.contains("generators")
                    || error.contains("receiver"),
                "{error}"
            );
        }
        let error = Module::compile(
            "cycle",
            "answer := [i | x := y, y := x, i <- [1u64 2u64]]",
            &[],
        )
        .err()
        .unwrap();
        assert!(error.contains("cyclic-comprehension-qualifiers"), "{error}");
    }

    #[test]
    fn comprehension_generators_forbid_writers_in_every_source() {
        let logger = "<logger> := <@{:write(line<string>)}>\n+> @out := cli/stdout\nlog(@o<logger>, x<string>) => (y<string>) :=\n  @o/line <- x\n  y := x.";
        for qualifiers in [
            "x <- [log(@out, \"one\")], y <- [1 2]",
            "x <- [1 2], y <- [log(@out, \"two\")]",
        ] {
            let source = format!("{logger}\nanswers := [x | {qualifiers}]");
            let error = Module::compile("writers", &source, &[])
                .err()
                .expect("a generator must not write");
            assert!(
                error.contains("external writes forbidden in a comprehension"),
                "{error}"
            );
        }
    }

    #[test]
    fn shadowing_cannot_hide_a_transfer_of_an_enclosing_owner() {
        for (body, reason) in [
            ("out := [x | x <- x]\nagain := x", "stale owner x"),
            ("out := [x | i <- [1 2], x <- x]", "repeated transfer of x"),
            ("out := [x | x <- x, i <- [1 2]]", "repeated transfer of x"),
        ] {
            let source = format!("<ticket!> ::= <u64>\nx := [ticket(1)]\n{body}");
            let reason_found = Module::compile("owners", &source, &[])
                .err()
                .expect("a shadow cannot duplicate an owner");
            assert!(reason_found.contains(reason), "{body}: {reason_found}");
        }
    }

    #[test]
    fn generator_cannot_drop_a_preceding_qualifier_comparison() {
        let mut module = Module::compile(
            "compare",
            "out := [x | x <- [1u64 2u64], x <- [2u64 3u64]]",
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Comprehension { checked, .. },
            ..
        } = &mut module.globals[0].form
        else {
            panic!("expected comprehension")
        };
        let source = checked.source.clone().unwrap();
        let mut plan = checked.get().unwrap().clone();
        assert_eq!(plan.sources[1].layout.comparisons.len(), 1);
        plan.sources[1].layout.comparisons.clear();
        *checked = Site::at(&source);
        checked.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let error = program.verify_checked(|_, reason| reason).err().unwrap();
        assert!(
            error.contains("inconsistent comprehension generators"),
            "{error}"
        );
    }

    #[test]
    fn generator_comparisons_require_their_own_lexical_layout() {
        let mut module = Module::compile(
            "pairs",
            "pairs := [(1u64,2u64) (3u64,3u64)]\nall := [x | (x,*) <- pairs]\nsame := [x | (x,x) <- pairs]",
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Comprehension { checked, .. },
            ..
        } = &module.globals[1].form
        else {
            panic!("expected unfiltered source")
        };
        let other = checked.get().unwrap().sources[0].layout.clone();
        let Form::Define {
            value: Expr::Comprehension { checked, .. },
            ..
        } = &mut module.globals[2].form
        else {
            panic!("expected equality filter")
        };
        let source = checked.source.clone().unwrap();
        let mut plan = checked.get().unwrap().clone();
        assert!(plan.sources[0].refutable);
        assert_eq!(plan.sources[0].names, ["x"]);
        plan.sources[0].layout = other;
        plan.sources[0].refutable = false;
        *checked = Site::at(&source);
        checked.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("exchanging equal-typed layouts must fail before the yield");
        assert_eq!(range, source.range());
        assert!(message.contains("inconsistent comprehension generators"));
    }

    #[test]
    fn tuple_generator_bindings_preserve_scope_ownership_and_field_order() {
        let pairs = "edges := [(1u64,2u64) (2u64,3u64)]";
        for source in [
            "answer := [a | (a,b,c) <- edges]",
            "answer := [a | (a,b) <- [1u64 2u64]]",
            "answer := [a | (a,b) <- edges]\nleak := b",
        ] {
            assert!(Module::compile("pairs", &format!("{pairs}\n{source}"), &[]).is_err());
        }
        let owners = "<ticket!> ::= <u64>\nxs := [(ticket(1),ticket(2))]";
        let result = "out := [(b,a) | (a,b) <- xs]";
        Module::compile("pairs", &format!("{owners}\n{result}"), &[]).unwrap();
        for (body, reason) in [
            ("out := [(a,a) | (a,b) <- xs]", "stale owner"),
            (
                "out := [b | (a,b) <- xs, j <- [1 2]]",
                "repeated transfer of b",
            ),
        ] {
            let err = Module::compile("pairs", &format!("{owners}\n{body}"), &[]).unwrap_err();
            assert!(err.contains(reason), "{err}");
        }

        let mut module = Module::compile(
            "pairs",
            &format!("{pairs}\nanswer := [a | (a,b) <- edges]"),
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Comprehension { checked, .. },
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!("expected comprehension")
        };
        let source = checked.source.clone().unwrap();
        let mut plan = checked.get().unwrap().clone();
        plan.sources[0].names.swap(0, 1);
        *checked = Site::at(&source);
        checked.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("exchanging two u64 bindings changes the result");
        assert_eq!(range, source.range());
        assert!(message.contains("inconsistent comprehension generators"));
    }

    #[test]
    fn annotated_generators_require_the_checked_payload_filter_and_conversion() {
        for source in [
            "out := [n | n<u16> <- [20u64 22u64]]",
            "x<u64?> := 20u64\nout := [n | n<f64> <- [x]]",
            "out := [n | n<u32> <- [\"20\" \"22\"]]",
        ] {
            assert!(Module::compile("items", source, &[]).is_err(), "{source}");
        }
        for remove_parse in [false, true] {
            let mut module = Module::compile(
                "items",
                "out := [n | n<u64> <- [\"20\" \"bad\" \"22\"]]",
                &[],
            )
            .unwrap();
            let Form::Define {
                value: Expr::Comprehension { checked, .. },
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!("expected comprehension")
            };
            let site = checked.source.clone().unwrap();
            let mut plan = checked.get().unwrap().clone();
            let generator = &mut plan.sources[0];
            assert!(generator.refutable && generator.conversion.is_some());
            if remove_parse {
                generator.conversion = None;
            } else {
                generator.refutable = false;
            }
            *checked = Site::at(&site);
            checked.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, msg| (node.unwrap().range(), msg))
                .err()
                .expect("a typed numeric pattern must parse and filter");
            assert_eq!(range, site.range());
            assert!(message.contains("inconsistent comprehension generators"));
        }
    }

    #[test]
    fn nested_generator_slots_are_verified_at_the_source() {
        let mut module = Module::compile(
            "nested",
            "out := [head | ([head | rest], flag) <- [([1 2 3], true) ([4 5 6], false)]]",
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Comprehension { checked, .. },
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!("expected comprehension")
        };
        let site = checked.source.clone().unwrap();
        let mut plan = checked.get().unwrap().clone();
        let generator = &mut plan.sources[0];
        assert_eq!(generator.names, ["head", "rest", "flag"]);
        assert!(matches!(
            generator.fields.as_slice(),
            [Kind::Numeric(_), Kind::Matrix(_, _), Kind::Bool]
        ));
        generator.fields.swap(0, 1);
        *checked = Site::at(&site);
        checked.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("a scalar cannot supply the rest binding");
        assert_eq!(range, site.range());
        assert!(message.contains("inconsistent comprehension generators"));
    }

    #[test]
    fn tuple_rows_verify_count_width_and_column_orientation() {
        let source = "rows := [(1u64, 2u64) (3u64, 4u64)]\nt<|x<u64> y<u64>|:2> := rows\nselected := t.y\nt.y";
        let module = Module::compile("app", source, &[]).unwrap();
        for (index, expected) in [(2, [1, 2]), (3, [2, 1])] {
            let Kind::Matrix(_, axes) = &module.globals[index].checked.get().unwrap().kind else {
                panic!("expected a table projection")
            };
            assert_eq!(axes.as_slice(), &expected.map(Size::Fixed));
        }
        invalid_field(source, |_, plan| {
            let Kind::Matrix(_, axes) = &mut plan.result else {
                panic!()
            };
            axes.reverse();
        });
        for invalid in [
            source.replace("|:2", "|:3"),
            source.replace(" y<u64>", ""),
            source.replace("x<u64>", "x<m>"),
        ] {
            assert!(Module::compile("app", &invalid, &[]).is_err(), "{invalid}");
        }
    }

    #[test]
    fn table_field_evidence_must_match_the_source_before_publication() {
        for (source, corrupt) in [
            ("t := | n<u8> | 1u8 |", 0),
            ("t := | n<u8> | 1u8 |", 1),
            ("t := ╭─────╮\n│ n   │\n├─────┤\n│ 1u8 │\n╰─────╯", 2),
            ("t := ╭─────╮\n│ n   │\n├─────┤\n│ 1u8 │\n╰─────╯", 3),
        ] {
            let mut module = Module::compile("table", source, &[]).unwrap();
            let Form::Define {
                value: Expr::Table { checked, .. },
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!("expected a table")
            };
            let location = checked.source.clone().unwrap();
            let mut plan = checked.get().unwrap().clone();
            match corrupt {
                0 => plan.fields[0].1 = Kind::Bool,
                1 => plan.fields[0].0 = "other".into(),
                2 => plan.fields.clear(),
                _ => plan.fields[0].1 = Kind::Any,
            }
            *checked = Site::at(&location);
            checked.set(plan).unwrap();

            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, msg| (node.unwrap().range(), msg))
                .err()
                .expect("a missing or inconsistent table field was accepted");
            assert_eq!(range, location.range());
            assert!(message.contains("inconsistent table assembly"));
        }
    }

    #[test]
    fn dynamic_table_requires_a_checked_input_for_every_cell() {
        let source = "t := | fill<*> | \"none\" | 7u64 |";
        let mut module = Module::compile("paint", source, &[]).unwrap();
        let Form::Define {
            value: Expr::Table { checked, .. },
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!("expected a table")
        };
        let location = checked.source.clone().unwrap();
        let mut plan = checked.get().unwrap().clone();
        let TablePlan::Rows { dynamic } = &mut plan.plan else {
            panic!("expected dynamic cells")
        };
        assert_eq!(dynamic.len(), 2);
        assert_ne!(dynamic[0], dynamic[1]);
        dynamic.pop();
        *checked = Site::at(&location);
        checked.set(plan).unwrap();

        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("a missing cell kind must be rejected");
        assert_eq!(range, location.range());
        assert!(message.contains("inconsistent table assembly"));
    }

    #[test]
    fn table_column_extent_is_verified_against_the_vector_inputs() {
        let source = "a := [1u64 2u64]\nb := [true; false]\nt := | name<u64> active<bool> | a b |";
        let mut module = Module::compile("columns", source, &[]).unwrap();
        let Form::Define {
            value: Expr::Table { checked, .. },
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!("expected a table")
        };
        let location = checked.source.clone().unwrap();
        let mut plan = checked.get().unwrap().clone();
        let TablePlan::Columns { extent, .. } = &mut plan.plan else {
            panic!("expected column vectors")
        };
        assert_eq!(*extent, Size::Fixed(2));
        *extent = Size::Fixed(1);
        *checked = Site::at(&location);
        checked.set(plan).unwrap();

        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("a table cannot claim fewer rows than its vectors");
        assert_eq!(range, location.range());
        assert!(message.contains("inconsistent table assembly"));
    }

    #[test]
    fn set_row_conversions_preserve_keys_and_require_a_fresh_width() {
        for target in ["[bool]", "[u64]:2,1"] {
            let source = format!("items := {{1u64, 2u64}}\nvalues := items<{target}>");
            assert!(Module::compile("sets", &source, &[]).is_err(), "{source}");
        }
        let mut module =
            Module::compile("sets", "items := {1u64, 2u64}\nvalues := items<[u64]>", &[]).unwrap();
        let Form::Define {
            value: Expr::Cast(_, _, checked),
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!("expected conversion")
        };
        let source = checked.source.clone().unwrap();
        let mut cast = checked.get().unwrap().clone();
        let Kind::Matrix(_, axes) = &mut cast.result else {
            panic!("expected row")
        };
        assert_eq!(axes, &[Size::Fixed(1), Size::Any]);
        axes[1] = Size::Fixed(2);
        *checked = Site::at(&source);
        checked.set(cast).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("the width must be witnessed by the collection");
        assert_eq!(range, source.range());
        assert!(message.contains("inconsistent local conversion"));
    }

    #[test]
    fn map_yields_retain_the_checked_pair_conversion() {
        let source = "mapping := {n: 1 | n <- [2u64 3u64], n > 1u64}\nmapping";
        let mut module = Module::compile("main", source, &[]).unwrap();
        let Form::Define {
            value:
                Expr::Comprehension {
                    target: IterationTarget::Map { store, .. },
                    ..
                },
            ..
        } = &mut module.globals[0].form
        else {
            panic!("missing map comprehension")
        };
        let site = store.source.clone().unwrap();
        let mut cast = store.get().unwrap().clone();
        let count = Kind::Numeric(NumericKind::scalar(Repr::U64));
        assert!(matches!(&cast.result, Kind::Map(k, v) if **k == count && **v == count));
        cast.source = Kind::String;
        *store = Site::at(&site);
        store.set(cast).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let message = program
            .verify_checked(|_, msg| msg)
            .err()
            .expect("changed entry producer");
        assert!(message.contains("inconsistent comprehension"), "{message}");
    }

    #[test]
    fn checked_set_yields_cannot_be_relabelled_as_rows() {
        let mut module = Module::compile(
            "sets",
            "open := {1u64, 2u64}\nanswer := {item | item <- open, item == 1u64}",
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Comprehension { checked, .. },
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!("expected comprehension")
        };
        let source = checked.source.clone().unwrap();
        let mut plan = checked.get().unwrap().clone();
        let Kind::Set(element) = &plan.result else {
            panic!("expected set")
        };
        assert_eq!(plan.sources[0].source, plan.result);
        plan.result = Kind::Matrix(element.clone(), vec![Size::Fixed(1), Size::Fixed(1)]);
        *checked = Site::at(&source);
        checked.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("a set cannot use row extent evidence");
        assert_eq!(range, source.range());
        assert!(message.contains("inconsistent comprehension generators"));
    }

    #[test]
    fn changed_comprehension_generators_stop_at_the_original_occurrence() {
        for damage in ["count", "scalar", "element", "binding", "item", "width"] {
            let mut module = Module::compile(
                "generators",
                "left := [1u32 2u32]\nright := [3u32 4u32]\nanswer := [x + y | x <- left, y <- right]",
                &[],
            )
            .unwrap();
            let Form::Define {
                value: Expr::Comprehension { checked, .. },
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!("expected comprehension")
            };
            let source = checked.source.clone().unwrap();
            let mut plan = checked.get().unwrap().clone();
            match damage {
                "count" => {
                    plan.sources.pop();
                }
                "scalar" => plan.sources[0].source = Kind::Bool,
                "binding" => plan.sources[0].names[0] = "y".into(),
                "item" => plan.sources[1].item = Kind::Bool,
                "element" => {
                    let Kind::Matrix(element, _) = &mut plan.sources[1].source else {
                        panic!("expected matrix")
                    };
                    **element = Kind::Bool;
                }
                "width" => {
                    let Kind::Matrix(_, axes) = &mut plan.result else {
                        panic!("expected matrix")
                    };
                    assert_eq!(axes[1], Size::Fixed(4));
                    axes[1] = Size::Fixed(2);
                }
                _ => unreachable!(),
            }
            *checked = Site::at(&source);
            checked.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, msg| (node.unwrap().range(), msg))
                .err()
                .expect("inconsistent generator evidence reached emission");
            assert_eq!(range, source.range());
            assert!(
                message.contains("inconsistent comprehension generators"),
                "{damage}: {message}"
            );
        }
    }

    fn invalid_field(
        source: &str,
        change: impl FnOnce(&mut String, &mut instruction::CheckedSelection),
    ) {
        let mut module = Module::compile("fields", source, &[]).unwrap();
        let (name, site) = match &mut module.globals.last_mut().unwrap().form {
            Form::Update {
                target: Expr::Field(_, name, site),
                ..
            }
            | Form::Evaluate(Expr::Field(_, name, site)) => (name, site),
            _ => panic!("expected field selection"),
        };
        let node = site.source.clone().unwrap();
        let mut plan = site.get().unwrap().clone();
        change(&mut name[0], &mut plan);
        *site = Site::at(&node);
        site.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|n, msg| (n.unwrap().range(), msg))
            .err()
            .expect("inconsistent field selection reached emission");
        assert_eq!(range, node.range());
        assert!(
            message.contains("inconsistent field selection"),
            "{message}"
        );
    }

    #[test]
    fn checked_matrix_edits_retain_the_seed_without_proving_subsequent_reads() {
        let source =
            "~a := [10i32 20i32]\na[[1 1]] += 2i32\ntotal := a[1] + a[2]\nanswer := total<f64>";
        let module = Module::compile("sample", source, &[]).unwrap();
        let state = module.checked();
        let first = |v: &Value| v.items().unwrap()[0].number().unwrap().as_i64();
        assert_eq!(first(state.initializer("a").unwrap()), Some(10));
        assert_eq!(first(state.get("a").unwrap()), Some(14));
        assert!(!state.get("total").unwrap().number().unwrap().is_known());
        let Form::Define {
            value: Expr::Cast(_, _, site),
            ..
        } = &module.globals[3].form
        else {
            panic!()
        };
        let cast = site.get().unwrap();
        assert_eq!(&cast.source, state.get("total").unwrap().kind());
        assert!(matches!(&cast.source, Kind::Numeric(n)
            if n.repr == Repr::I32 && n.interval.is_some()));
        assert_eq!(cast.result, Kind::Numeric(NumericKind::scalar(Repr::F64)));
        let mut program = Program::default();
        program.link(module).unwrap();
        program.verify_checked(|_, error| error).unwrap();
        for invalid in ["a[0]", "a[1m] = 1", "a[1.5] = 1", "a[[1 1]] += 0.5"] {
            let source = format!("~a := [10i32 20i32]\n{invalid}");
            assert!(Module::compile("bad", &source, &[]).is_err(), "{source}");
        }
    }

    #[test]
    fn paired_matrix_update_checks_the_selected_shape_and_each_occurrence() {
        let matrix = "~xs := [1.0 2.0; 3.0 4.0]";
        for (store, expected) in [
            (
                "xs[[2 1],[1 2]] = [10.0 20.0;30.0 40.0]",
                [10.0, 30.0, 20.0, 40.0],
            ),
            ("xs[[2 1],2] = [10.0;30.0]", [1.0, 3.0, 30.0, 10.0]),
        ] {
            let module = Module::compile("axes", &format!("{matrix}\n{store}"), &[]).unwrap();
            let items = module
                .checked()
                .get("xs")
                .unwrap()
                .items()
                .unwrap()
                .iter()
                .map(|v| v.number().unwrap().as_f64().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(items, expected, "{store}");
        }
        let source = format!("{matrix}\nxs[[1 1],:] += [10.0 20.0; 30.0 40.0]");
        let mut module = Module::compile("axes", &source, &[]).unwrap();
        let snapshot = module.checked().get("xs").unwrap();
        let items = snapshot
            .items()
            .unwrap()
            .iter()
            .map(|v| v.number().unwrap().as_f64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(items, [41.0, 3.0, 62.0, 4.0]);
        let Form::Update { checked, .. } = &mut module.globals[1].form else {
            panic!("expected update")
        };
        let mut damaged = checked.get().unwrap().clone();
        damaged.left = Kind::Bool;
        let syntax = checked.source.clone().unwrap();
        *checked = Site::at(&syntax);
        checked.set(damaged).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        assert_eq!(
            program.verify_checked(|_, msg| msg).err().unwrap(),
            "inconsistent matrix update"
        );
        for statement in [
            "xs[[1 3],:] = [1.0 2.0;3.0 4.0]",
            "xs[1,:] = [1.0 2.0 3.0]",
            "xs[1,1] = 1<m>",
        ] {
            assert!(
                Module::compile("axes", &format!("{matrix}\n{statement}"), &[]).is_err(),
                "{statement}"
            );
        }
        assert!(Module::compile("axes", "xs := [1.0 2.0]\nxs[1,1] = 2.0", &[]).is_err());
    }

    #[test]
    fn nested_matrix_updates_require_every_view_and_the_final_receiver() {
        let source = "~xs := [10.0 20.0;30.0 40.0]\nxs[[1 1],:][:,1] += 2.0";
        let original = Module::compile("nested", source, &[]).unwrap();
        let cells = original.checked().get("xs").unwrap().items().unwrap();
        assert_eq!(cells[0].number().unwrap().as_f64().unwrap(), 14.0);
        for damage in ["missing", "root", "view", "axis", "receiver", "operand"] {
            let mut module = original.clone();
            let stmt = &mut module.globals[1];
            let Form::Update {
                target: Expr::Axis(parent, _, last),
                checked,
                ..
            } = &mut stmt.form
            else {
                panic!()
            };
            let Expr::Axis(root, _, first) = parent.as_mut() else {
                panic!()
            };
            match damage {
                "missing" => *first = Site::at(first.source.as_ref().unwrap()),
                "root" => **root = Expr::Name("other".to_owned()),
                "view" | "axis" => {
                    let mut plan = last.get().unwrap().clone();
                    if damage == "view" {
                        // Column selection hides this change from the result.
                        let Kind::Matrix(_, axes) = &mut plan.base else {
                            panic!()
                        };
                        axes[1] = Size::Fixed(3);
                    } else {
                        plan.inputs[1] = Some(Kind::Bool);
                    }
                    *last = Site::at(last.source.as_ref().unwrap());
                    last.set(plan).unwrap();
                }
                "receiver" => {
                    let mut receiver = stmt.checked.get().unwrap().clone();
                    receiver.kind = Kind::Bool;
                    stmt.checked = Site::at(stmt.checked.source.as_ref().unwrap());
                    stmt.checked.set(receiver).unwrap();
                }
                _ => {
                    let mut plan = checked.get().unwrap().clone();
                    plan.left = Kind::Bool;
                    *checked = Site::at(checked.source.as_ref().unwrap());
                    checked.set(plan).unwrap();
                }
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let error = program
                .verify_checked(|node, reason| (node.is_some(), reason))
                .err()
                .expect(damage);
            assert!(error.0, "{damage}: {}", error.1);
        }
        for invalid in [
            "xs[1,:][2,1] += 1",
            "xs[1,:][[true;false],:] += 1",
            "xs[1,1][1] += 1",
        ] {
            let source = format!("~xs := [1 2;3 4]\n{invalid}");
            assert!(Module::compile("bad", &source, &[]).is_err(), "{invalid}");
        }
    }

    #[test]
    fn coordinates_use_their_own_axis_and_preserve_the_selector_grid() {
        let matrix = "xs := [1u64 2u64 3u64; 4u64 5u64 6u64]";
        let source = format!("{matrix}\nids := [(1,-1) (-1,-2); (-2,1) (1,-1)]\nout := xs[ids]");
        let mut module = Module::compile("grid", &source, &[]).unwrap();
        let result = module.checked().get("out").unwrap();
        assert!(matches!(result.kind(), Kind::Matrix(_, axes)
            if axes.as_slice() == [Size::Fixed(2), Size::Fixed(2)]));
        let cells = result
            .items()
            .unwrap()
            .iter()
            .map(|cell| cell.number().unwrap().as_u64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(cells, [3, 1, 5, 3]);
        let mut program = Program::default();
        program.link(module.clone()).unwrap();
        program.verify_checked(|_, msg| msg).unwrap();

        let Form::Define {
            value: Expr::Index(_, _, site),
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!()
        };
        let mut plan = site.get().unwrap().clone();
        let Some(Kind::Matrix(cell, _)) = &mut plan.indices else {
            panic!()
        };
        let Kind::Tuple(fields) = cell.as_mut() else {
            panic!()
        };
        fields[1] = Kind::Bool;
        *site = Site::at(&site.source.clone().unwrap());
        site.set(plan).unwrap();
        let mut corrupt = Program::default();
        corrupt.link(module).unwrap();
        let error = corrupt.verify_checked(|_, msg| msg).err().unwrap();
        assert!(error.contains("matrix selection"), "{error}");

        for ids in [
            "[(3,1)]",
            "[(1,-4)]",
            "[(0,1)]",
            "[(true,1)]",
            "[(1,1m)]",
            "[(1,2,3)]",
            "[(1,2)],:",
        ] {
            let source = format!("{matrix}\nout := xs[{ids}]");
            assert!(Module::compile("grid", &source, &[]).is_err(), "{ids}");
        }
    }

    #[test]
    fn paired_integer_selection_keeps_both_axis_counts_and_order() {
        let matrix = "xs := [1u64 2u64 3u64;4u64 5u64 6u64]";
        for (index, shape) in [
            (":", [6, 1]),
            (":,:", [2, 3]),
            ("[2 1],[3 2 1]", [2, 3]),
            ("1..=2,:", [2, 3]),
            ("1,[3]", [1, 1]),
            (":,[3 2]", [2, 2]),
        ] {
            let source = format!("{matrix}\nout := xs[{index}]");
            let module = Module::compile("axes", &source, &[]).unwrap();
            let value = module.checked().get("out").unwrap();
            assert!(
                matches!(value.kind(), Kind::Matrix(_, axes) if axes.as_slice() == shape.map(Size::Fixed))
            );
            if matches!(index, ":" | ":,:" | "[2 1],[3 2 1]") {
                let items = value
                    .items()
                    .unwrap()
                    .iter()
                    .map(|v| v.number().unwrap().as_u64().unwrap())
                    .collect::<Vec<_>>();
                let expected = if index == "[2 1],[3 2 1]" {
                    [6, 3, 5, 2, 4, 1]
                } else {
                    [1, 4, 2, 5, 3, 6]
                };
                assert_eq!(items, expected);
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            program.verify_checked(|_, msg| msg).unwrap();
        }
        for index in ["[3],:", ":,[4]", "1,[1f64 2f64]", "[1<m>],1"] {
            let source = format!("{matrix}\nout := xs[{index}]");
            assert!(Module::compile("axes", &source, &[]).is_err(), "{index}");
        }
    }

    #[test]
    fn paired_selectors_check_each_axis_and_retain_the_element_kind() {
        let matrix = "xs := [1u64 2u64 3u64;4u64 5u64 6u64]";
        for (index, expected) in [("2,-2", 5), ("-2,3u64", 3), ("2f32,1f64", 4)] {
            let source = format!("{matrix}\nout := xs[{index}]");
            let mut module = Module::compile("axes", &source, &[]).unwrap();
            assert_eq!(
                module
                    .checked()
                    .get("out")
                    .unwrap()
                    .number()
                    .unwrap()
                    .as_u64(),
                Some(expected)
            );
            let Form::Define {
                value: Expr::Axis(_, _, site),
                ..
            } = &mut module.globals[1].form
            else {
                panic!("expected axes")
            };
            let node = site.source.clone().unwrap();
            let mut plan = site.get().unwrap().clone();
            plan.result = Kind::Bool;
            *site = Site::at(&node);
            site.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let message = program.verify_checked(|_, msg| msg).err().unwrap();
            assert_eq!(message, "inconsistent matrix selection result");
        }
        for index in ["3,1", "1,4", "0,1", "1,-4", "1,2<m>", "1,4294967296u64"] {
            let source = format!("{matrix}\nout := xs[{index}]");
            assert!(Module::compile("axes", &source, &[]).is_err(), "{index}");
        }
    }

    #[test]
    fn provider_index_selects_without_becoming_an_arithmetic_operand() {
        let check = |selector: &str| {
            let source = format!(
                "lookup(slot<index>) => result<u64> :=\n  xs := [7u64 8u64 9u64]\n  result := xs[{selector}]."
            );
            Module::compile("main", &source, &[])
        };
        assert!(check("slot + 1u64").is_err());
        let module = check("slot").unwrap();
        let syntax = {
            let mut versions = module.instances.write().unwrap();
            let body = &mut versions.get_mut("lookup").unwrap().bodies[0];
            let Body::Block(statements) = &mut Arc::make_mut(body).body.body else {
                panic!("expected result block")
            };
            let Form::Define {
                value: Expr::Index(_, _, site),
                ..
            } = &mut statements[1].form
            else {
                panic!("expected indexed read")
            };
            let syntax = site.source.clone().unwrap();
            let mut plan = site.get().unwrap().clone();
            assert_eq!(plan.ordinal, Some(Kind::Index));
            plan.ordinal = Some(Kind::Bool);
            *site = Site::at(&syntax);
            site.set(plan).unwrap();
            syntax
        };
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, message| (node.unwrap().range(), message))
            .err()
            .expect("invalid selector reached emission");
        assert_eq!(range, syntax.range());
        assert!(message.contains("selector representation"), "{message}");
    }

    #[test]
    fn signed_ordinals_check_both_ends_and_keep_integer_evidence() {
        for index in [
            "0",
            "-4",
            "4u64",
            "-4294967296",
            "4294967296u64",
            "1.5",
            "-1<m>",
            "1f64",
            "1f64 + 0",
            "3 / 2",
            "1.5 + 0.5",
            "1 - 1",
        ] {
            let source = format!("xs := [7u64 8u64 9u64]\nout := xs[{index}]");
            assert!(Module::compile("rows", &source, &[]).is_err(), "{index}");
        }
        for (index, value, repr) in [
            ("-1", 9, Repr::I64),
            ("1 + 0", 7, Repr::I64),
            ("1 - 2", 9, Repr::I64),
            ("-3i32", 7, Repr::I32),
            ("2u64", 8, Repr::U64),
        ] {
            let source = format!("xs := [7u64 8u64 9u64]\nout := xs[{index}]");
            let mut module = Module::compile("rows", &source, &[]).unwrap();
            let out = module.checked().get("out").unwrap();
            assert_eq!(out.number().unwrap().as_u64(), Some(value));
            let Form::Define {
                value: Expr::Index(_, _, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let syntax = site.source.clone().unwrap();
            let mut plan = site.get().unwrap().clone();
            assert_eq!(plan.ordinal, Some(Kind::Numeric(NumericKind::scalar(repr))));
            plan.ordinal = None;
            *site = Site::at(&syntax);
            site.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let msg = program
                .verify_checked(|_, msg| msg)
                .err()
                .expect("missing ordinal representation");
            assert!(msg.contains("selector representation"), "{msg}");
        }
    }

    #[test]
    fn logical_selection_records_population_and_rejects_corrupt_axes() {
        let source = "xs := [7u64 8u64 9u64]\nout := xs[[true false true]]";
        let mut module = Module::compile("rows", source, &[]).unwrap();
        let Form::Define {
            value: Expr::Index(_, _, site),
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!()
        };
        let syntax = site.source.clone().unwrap();
        let mut plan = site.get().unwrap().clone();
        let Kind::Matrix(_, axes) = &mut plan.result else {
            panic!()
        };
        assert_eq!(axes.as_slice(), [Size::Fixed(2), Size::Fixed(1)]);
        axes.swap(0, 1);
        *site = Site::at(&syntax);
        site.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let msg = program
            .verify_checked(|_, msg| msg)
            .err()
            .expect("corrupt mask axes");
        assert!(msg.contains("inconsistent matrix selection"), "{msg}");
        let live = Module::compile(
            "rows",
            "xs := [7u64 8u64 9u64]\n~keep := [true false true]\nout := xs[keep]",
            &[],
        )
        .unwrap();
        let output = live.checked().get("out").unwrap();
        assert!(
            matches!(output.kind(), Kind::Matrix(_, axes) if axes.as_slice() == [Size::Any, Size::Fixed(1)])
        );
        let short = source.replace("true false true", "true false");
        assert!(
            Module::compile("rows", &short, &[])
                .err()
                .unwrap()
                .contains("mask length")
        );
    }

    #[test]
    fn indexed_assignment_checks_the_receiver_separately_from_the_selection() {
        let source = "~xs<[string]> := 1..=4\nxs[[true false true false]] = \"x\"\nys := xs[1..=3]";
        let mut module = Module::compile("app", source, &[]).unwrap();
        let Form::Define {
            value: Expr::Index(_, _, site),
            ..
        } = &module.globals[2].form
        else {
            panic!("missing selection")
        };
        assert_eq!(
            site.get().unwrap().result,
            Kind::Matrix(Box::new(Kind::String), vec![Size::Fixed(3), Size::Fixed(1)])
        );
        let receiver = &mut module.globals[1].checked;
        let mut plan = receiver.get().unwrap().clone();
        assert_eq!(plan.kind, Kind::String);
        plan.kind = Kind::Bool;
        *receiver = Site::at(&receiver.source.clone().unwrap());
        receiver.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let error = program
            .verify_checked(|_, message| message)
            .err()
            .expect("mismatched receiver");
        assert!(error.contains("indexed assignment"), "{error}");

        for invalid in [
            source.replace("\"x\"", "true"),
            source.replace("= \"x\"", "+= \"x\""),
            source.replace("true false true false", "true false"),
            source.replace("1..=4", "[1m 2m 3m 4m]"),
        ] {
            assert!(Module::compile("bad", &invalid, &[]).is_err(), "{invalid}");
        }
    }

    #[test]
    fn filters_preserve_integral_lanes_without_fixing_the_population() {
        let source =
            "seed := 1..=3\nids := [x | x <- seed, x != 2]\nxs := [30 40 50]\nout := xs[ids]";
        let module = Module::compile("rows", source, &[]).unwrap();
        let ids = module.checked().get("ids").unwrap().kind();
        let Kind::Matrix(element, axes) = ids else {
            panic!()
        };
        assert_eq!(**element, Kind::Numeric(NumericKind::scalar(Repr::F64)));
        assert!(matches!(axes.as_slice(), [Size::Fixed(1), Size::Name(_)]));
        let Form::Define {
            value: Expr::Index(_, _, site),
            ..
        } = &module.globals.last().unwrap().form
        else {
            panic!()
        };
        let site = site.get().unwrap();
        assert_eq!(
            site.indices,
            Some(Kind::Matrix(
                Box::new(Kind::Numeric(NumericKind::scalar(Repr::U64))),
                axes.clone()
            ))
        );
        assert_eq!(
            site.result,
            Kind::Matrix(element.clone(), vec![axes[1].clone(), Size::Fixed(1)])
        );
        let mut program = Program::default();
        program.link(module).unwrap();
        program.verify_checked(|_, msg| msg).unwrap();

        for invalid in [
            source.replace("1..=3", "1.0..=3"),
            source.replace("1..=3", "1..0.5..=3"),
            source.replace("seed :=", "~seed :="),
            source.replace("ids :=", "~ids :="),
            source.replace("[x |", "[x / 2 |"),
            source.replace("x <- seed", "x<f64> <- seed"),
        ] {
            assert!(Module::compile("rows", &invalid, &[]).is_err(), "{invalid}");
        }
    }

    #[test]
    fn immutable_integer_grids_receive_an_ordinal_view_only_at_selection() {
        let source = "~xs<[u64]:1,2> := [3 4]\nids := [1 1]\n~> tick { xs[ids] += 1u64 }\nxs";
        let module = Module::compile("rows", source, &[]).unwrap();
        let row = |repr| {
            Kind::Matrix(
                Box::new(Kind::Numeric(NumericKind::scalar(repr))),
                vec![Size::Fixed(1), Size::Fixed(2)],
            )
        };
        assert_eq!(module.checked().get("ids").unwrap().kind(), &row(Repr::F64));
        let Form::Update {
            target: Expr::Index(_, _, site),
            ..
        } = &module
            .handlers
            .iter()
            .find(|h| h.trigger.single() == Some("tick"))
            .unwrap()
            .body[0]
            .form
        else {
            panic!("expected a scatter")
        };
        assert_eq!(site.get().unwrap().indices.as_ref(), Some(&row(Repr::U64)));
        let mut program = Program::default();
        program.link(module).unwrap();
        program.verify_checked(|_, msg| msg).unwrap();

        for replacement in [
            "ids<[f64]:1,2> := [1 1]",
            "ids := [1f64 1f64]",
            "ids := [1.0 1]",
            "ids := [1 1.5]",
            "~ids := [1 1]",
            "ids := [0 1]",
            "ids := [1 3]",
        ] {
            let invalid = source.replace("ids := [1 1]", replacement);
            assert!(Module::compile("rows", &invalid, &[]).is_err(), "{invalid}");
        }
    }

    #[test]
    fn ordinal_lists_read_a_column_without_reshaping_stored_selectors() {
        let source = "xs := [1u64 2u64 3u64]\nordinals := [3u64 1u64]\n\
            direct := xs[[3 1]]\nvia-matrix := xs[ordinals]\nvia-range := xs[1..=2]";
        let module = Module::compile("app", source, &[]).unwrap();
        for (name, dimensions) in [
            ("direct", [2, 1]),
            ("via-matrix", [1, 2]),
            ("via-range", [2, 1]),
        ] {
            let value = module.checked().get(name).unwrap();
            assert!(
                matches!(value.kind(), Kind::Matrix(_, axes) if axes.as_slice() == dimensions.map(Size::Fixed)),
                "{name}"
            );
        }
        let mut program = Program::default();
        program.link(module).unwrap();
        program.verify_checked(|_, msg| msg).unwrap();
    }

    #[test]
    fn linear_gather_of_a_column_keeps_column_orientation() {
        for (source, expected) in [("[3u64; 5u64; 7u64]", [2, 1]), ("[3u64 5u64 7u64]", [1, 2])] {
            let text = format!("xs := {source}\nindex := [3u64 1u64]\nout := xs[index]");
            let mut module = Module::compile("app", &text, &[]).unwrap();
            let Form::Define {
                value: Expr::Index(_, _, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let syntax = site.source.clone().unwrap();
            let mut plan = site.get().unwrap().clone();
            let Kind::Matrix(_, axes) = &mut plan.result else {
                panic!()
            };
            assert_eq!(axes.as_slice(), expected.map(Size::Fixed).as_slice());
            axes.swap(0, 1);
            *site = Site::at(&syntax);
            site.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let msg = program
                .verify_checked(|_, msg| msg)
                .err()
                .expect("corrupt gather axes");
            assert!(msg.contains("inconsistent matrix selection"), "{msg}");
        }
    }

    #[test]
    fn record_field_selection_keeps_its_name_and_result() {
        let source = "record := {value: 1u32, other: 7u32}\nrecord.value";
        // Both fields have the same physical schema.
        invalid_field(source, |name, _| *name = "other".into());
        invalid_field(source, |_, plan| plan.result = Kind::Bool);
    }

    #[test]
    fn open_fields_cannot_change_fixed_axes_or_narrow_writes() {
        let read = "r<{xs<[u32]:1,*>}> := {xs: [2u32 3u32]}\nr.xs";
        let write = "~r<{xs<[u32]:1,*>}> := {xs: [2u32 3u32]}\nr.xs = [4u32 5u32]";
        for (source, axis) in [(read, 0), (write, 1)] {
            invalid_field(source, |_, plan| {
                let Kind::Matrix(_, axes) = &mut plan.result else {
                    panic!("expected matrix field")
                };
                // The read must preserve height one. The store must retain
                // the open width even when this producer has two elements.
                axes[axis] = Size::Fixed(2);
            });
        }
        invalid_field(read, |_, plan| {
            let Kind::Matrix(element, _) = &mut plan.result else {
                panic!("expected matrix field")
            };
            **element = Kind::Numeric(NumericKind::scalar(Repr::U8));
        });
    }

    #[test]
    fn reified_kind_requires_its_checked_public_encoding() {
        let mut module = Module::compile("app", "x := <u8>\nx", &[]).unwrap();
        let Form::Define {
            value: Expr::Kind(site),
            ..
        } = &mut module.globals[0].form
        else {
            panic!("missing type literal");
        };
        let source = site.source.clone().unwrap();
        assert!(site.get().is_some());
        *site = Site::at(&source);
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, error) = program
            .verify_checked(|node, message| (node.unwrap().range(), message))
            .err()
            .expect("unchecked type literal");
        assert_eq!(range, source.range());
        assert!(error.contains("type literal"), "{error}");
    }

    #[test]
    fn scalar_literals_require_their_checked_wrapper_and_kind() {
        for substitute in [None, Some(Kind::Bool), Some(Kind::String)] {
            let mut module =
                Module::compile("app", "<flag> := <bool>\nx := true<flag?>\nx", &[]).unwrap();
            let Form::Define {
                value: Expr::Literal(_, site),
                ..
            } = &mut module.globals[0].form
            else {
                panic!("missing checked boolean literal");
            };
            let source = site.source.clone().unwrap();
            assert_eq!(
                site.get().unwrap().as_ref(),
                &Kind::Option(Box::new(Kind::Bool))
            );
            *site = Site::at(&source);
            if let Some(other) = substitute {
                site.set(Box::new(other)).unwrap();
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, error) = program
                .verify_checked(|node, message| (node.unwrap().range(), message))
                .err()
                .expect("unchecked or changed literal");
            assert_eq!(range, source.range());
            assert!(error.contains("scalar literal"), "{error}");
        }
    }

    #[test]
    fn an_integer_suffix_must_agree_with_the_declared_interval() {
        for text in ["2u8<u8:1..4>", "2u8⟨u8:1..4⟩"] {
            let source = format!("answer := {text}\nanswer");
            let module = Module::compile("app", &source, &[]).unwrap();
            let Form::Define {
                value: Expr::Number(_, _, Some(interval)),
                ..
            } = &module.globals[0].form
            else {
                panic!("missing exact interval")
            };
            assert!(matches!(
                **interval,
                mech_core::IntegerInterval::Unsigned {
                    lower: 1,
                    upper: 4,
                    upper_inclusive: false,
                    ..
                }
            ));
        }
        for text in ["2u16<u8:1..4>", "4u8<u8:1..4>", "256u8<u8:1..4>"] {
            assert!(Module::compile("app", text, &[]).is_err(), "{text}");
        }
    }

    #[test]
    fn literal_interval_keeps_the_exact_public_endpoint() {
        let m = Module::compile("app", "answer := 9⟨u8:1..10⟩\nanswer", &[]).unwrap();
        let Form::Define {
            value: Expr::Number(_, _, Some(interval)),
            ..
        } = &m.globals[0].form
        else {
            panic!("missing exact interval");
        };
        assert!(matches!(
            **interval,
            mech_core::IntegerInterval::Unsigned {
                lower: 1,
                upper: 10,
                upper_inclusive: false,
                ..
            }
        ));
    }

    #[test]
    fn a_named_argument_needs_its_checked_position() {
        let mut module = Module::compile(
            "app",
            "diff(a<f64>, b<f64>) => <f64> := a - b.\nout := diff(b: 1, a: 3)",
            &[],
        )
        .unwrap();
        let Form::Define {
            value: Expr::Call(_, _, _, site),
            ..
        } = &mut module.globals.last_mut().unwrap().form
        else {
            panic!()
        };
        let source = site.source.clone().unwrap();
        let mut plan = site.get().unwrap().clone();
        plan.order = Default::default();
        *site = Site::at(&source);
        site.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("missing named argument mapping");
        assert_eq!(range, source.range());
        assert!(message.contains("misbound named argument"), "{message}");
    }

    #[test]
    fn ordered_intervals_require_the_original_predecessor_evidence() {
        let frontend = crate::CanonicalSourceFrontend::default();
        let check = |name, source, prior| {
            frontend
                .check_ordered_module_with_read_schemas(
                    &syntax::parse_document(source).unwrap(),
                    name,
                    &[],
                    None,
                    prior,
                    |_, _| Ok(None),
                )
                .unwrap()
        };
        let first = check("first", "~n<u64> := 4\n~v<u64:1..=n> := 3\nv", None);
        let second = check("second", "answer := v", Some(&first));
        let mut program = Program::default();
        program.link(first).unwrap();
        program.link(second).unwrap();
        program
            .verify_checked(|_, why| why)
            .unwrap_or_else(|why| panic!("{why}"));
        let evidence = &mut program
            .modules
            .get_mut("second")
            .unwrap()
            .checked
            .retained_intervals;
        evidence.remove("v").unwrap();
        let message = program
            .verify_checked(|_, why| why)
            .err()
            .expect("a missing inherited interval must fail verification");
        assert!(message.contains("inherited interval for v"), "{message}");
    }

    #[test]
    fn a_missing_retained_interval_stops_at_the_declaring_place() {
        let mut module =
            Module::compile("bounds", "~n<u64> := 4\n~v<u64:1..=n> := 3\nv", &[]).unwrap();
        let range = module.globals[1].checked.source.as_ref().unwrap().range();
        module.checked.retained_intervals.remove("v").unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (where_, error) = program
            .verify_checked(|node, why| (node.unwrap().range(), why))
            .err()
            .expect("missing retained evidence before emission");
        assert_eq!(range, where_);
        assert!(
            error.contains("inconsistent retained interval for v"),
            "{error}"
        );
    }

    #[test]
    fn missing_or_corrupted_intervals_stop_before_emission() {
        for (damage, expected) in [
            ("input", "missing input interval"),
            ("predicate", "incomplete interval evidence"),
            ("result", "missing result interval"),
            ("witness", "out-of-scope interval witness"),
        ] {
            let mut module = Module::compile(
                "index",
                r#"pick(w<u64>, i<u64:1..=w>) => <u64:1..=w> := i.
~width<u64> := 4
j<u64:1..=width> := 2
out := pick(width,j)"#,
                &[],
            )
            .unwrap();
            let Form::Define {
                value: Expr::Call(_, _, _, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!()
            };
            let source = site.source.clone().unwrap();
            let mut call = site.get().unwrap().clone();
            call.verify(2).unwrap();
            match damage {
                "input" => call.sizes.intervals.clear(),
                "predicate" => call.sizes.intervals[0].1.bounds.clear(),
                "result" => call.sizes.returns.interval = None,
                "witness" => {
                    call.sizes.returns.interval.as_mut().unwrap().bounds[0].0 = Extent::Scalar(2)
                }
                _ => unreachable!(),
            }
            *site = Site::at(&source);
            site.set(call).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, msg| (node.unwrap().range(), msg))
                .err()
                .expect("a damaged interval must not reach graph emission");
            assert_eq!(range, source.range());
            assert!(message.contains(expected), "{message}");
        }
    }

    #[test]
    fn missing_argument_conversion() {
        incomplete_call(
            |call| {
                call.conversions.pop().unwrap();
            },
            "ordered argument",
        );
    }

    #[test]
    fn incomplete_extent_pairs_fail_at_the_call() {
        incomplete_call(
            |call| {
                call.sizes.inputs.obligations.pop().unwrap();
            },
            "inconsistent call extents",
        );
        incomplete_call(
            |call| {
                call.sizes.returns.obligations.pop().unwrap();
            },
            "inconsistent call extents",
        );
    }

    #[test]
    fn call_extent_obligations_reject_a_wrong_axis_or_reordering() {
        incomplete_call(
            |call| {
                call.sizes.inputs.obligations[0].target = Extent::InputAxis(1, MatrixAxis::new(&[], 0));
            },
            "inconsistent call extents",
        );
        incomplete_call(
            |call| {
                call.sizes.inputs.obligations.swap(0, 1);
            },
            "inconsistent call extents",
        );
    }

    #[test]
    fn call_extent_obligations_cannot_be_erased_or_redirected() {
        for input in [true, false] {
            for erase in [true, false] {
                incomplete_call(
                    |call| {
                        let checks = if input {
                            &mut call.sizes.inputs
                        } else {
                            &mut call.sizes.returns
                        };
                        if erase {
                            checks.obligations.clear();
                        } else {
                            // The other argument has the same physical rank
                            // and type, but no relationship to n.
                            checks.obligations[0].witness = Extent::InputAxis(2, MatrixAxis::new(&[], 1));
                        }
                    },
                    "inconsistent call extents",
                );
            }
        }
    }

    #[test]
    fn a_return_axis_cannot_prove_an_input() {
        incomplete_call(
            |call| {
                call.sizes.inputs.obligations[0].witness = Extent::ResultAxis(MatrixAxis::new(&[], 1));
            },
            "out-of-scope extent witness",
        );
    }

    #[test]
    fn interval_checks_keep_their_source() {
        missing_witness("x<u64:1..=n> := 2", "out-of-scope interval witness");
    }

    #[test]
    fn fixed_receiver_and_scatter_keep_different_witnesses_in_axis_order() {
        let live = [Size::Any, Size::Any];
        let fixed = [Size::Fixed(2), Size::Fixed(3)];
        let first = MatrixAxis::new(&[], 0);
        let second = MatrixAxis::new(&[], 1);
        let receiver = SizeChecks::fixed_receiver(&live, &fixed);
        let scatter = SizeChecks::scatter(&live, &fixed);
        assert!(receiver.pairs().eq([
            (&Extent::Constant(2), &Extent::InputAxis(0, first.clone())),
            (&Extent::Constant(3), &Extent::InputAxis(0, second.clone())),
        ]));
        assert!(scatter.pairs().eq([
            (&Extent::InputAxis(1, first.clone()), &Extent::InputAxis(0, first)),
            (&Extent::InputAxis(1, second.clone()), &Extent::InputAxis(0, second)),
        ]));
        assert!(SizeChecks::fixed_receiver(&fixed, &live).is_empty());
        assert!(SizeChecks::scatter(&fixed, &fixed).is_empty());
        assert_eq!(SizeChecks::scatter(&fixed, &live).pairs().len(), 2);
    }

    #[test]
    fn receiver_checks_keep_their_source() {
        missing_witness("row<[f64]:1,n> := [1 2]", "out-of-scope extent witness");
    }

    fn missing_witness(declaration: &str, expected: &str) {
        let mut module = Module::compile(
            "receiver",
            &format!("~n<u64> := 2\n~> tick {{ n = 1u64 }}\n{declaration}"),
            &[],
        )
        .unwrap();
        let site = &mut module.globals.last_mut().unwrap().checked;
        let source = site.source.clone().unwrap();
        let mut value = site.get().unwrap().clone();
        value.witnesses.sources.pop().unwrap();
        *site = Site::at(&source);
        site.set(value).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, reason) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("absent live receiver witness");
        assert_eq!(range, source.range());
        assert_eq!(reason, expected);
    }

    /// Tamper with an already checked site. No mutation should reach the
    /// graph builder, even if it preserves the physical lane width.
    fn invalid_binary(source: &str, change: impl FnOnce(&mut CheckedBinary), reason: &str) {
        let mut module = Module::compile("ops", source, &[]).unwrap();
        let site = match &mut module.globals.last_mut().unwrap().form {
            Form::Define {
                value: Expr::Binary(_, _, _, site),
                ..
            } => site,
            Form::Update { checked, .. } => checked,
            _ => panic!("expected binary site"),
        };
        let node = site.source.clone().unwrap();
        let mut plan = site.get().unwrap().clone();
        change(&mut plan);
        *site = Site::at(&node);
        site.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|n, msg| (n.unwrap().range(), msg))
            .err()
            .expect("corrupted binary decision passed verification");
        assert_eq!(range, node.range());
        assert!(message.contains(reason), "{message}");
    }

    #[test]
    fn structural_equality_reuses_the_scalar_catalog_contract() {
        for expression in [
            "(true, 7) == (true, 7)",
            "[:Point :Point] == [:Point :Point]",
            ":some(7) != :some(8)",
            "{a: 1, b: 2} == {a: 1, b: 2}",
            "{1: 2, 3: 4} == {1: 2, 3: 4}",
            "(|a<u8>|1u8|) == (|a<u8>|1u8|)",
        ] {
            let source = format!("p := {expression}");
            let module =
                Module::compile("ops", &source, &[]).unwrap_or_else(|e| panic!("{source}: {e}"));
            assert_eq!(
                module.globals.last().unwrap().checked.get().unwrap().kind,
                Kind::Bool
            );
            let mut program = Program::default();
            program.link(module).unwrap();
            program.verify_checked(|_, message| message).unwrap();
            invalid_binary(
                &source,
                |p| p.right = Kind::String,
                "inconsistent whole equality",
            );
            invalid_binary(
                &source,
                |p| {
                    let Some(CheckedOperation::WholeEquality(_, call)) = &mut p.operation else {
                        panic!("expected structural comparison")
                    };
                    let Dispatch::Catalog(selected) = &mut call.target else {
                        panic!("expected catalog")
                    };
                    Arc::make_mut(selected).binding =
                        catalog::CatalogBinding::Operator("compare/seq");
                },
                "misbound catalog operator",
            );
        }
        assert!(Module::compile("ops", "p := (true, 7) == (true, false)", &[]).is_err());
    }

    #[test]
    fn boolean_and_string_comparisons_keep_the_broadcast_axes() {
        for (expression, shape) in [
            ("[false true] == true", [1, 2]),
            ("false != [true; false]", [2, 1]),
            ("[1<index> 2<index>] >= 2<index>", [1, 2]),
            ("[true false] == [true; false]", [2, 2]),
            (r#"["yes" "no"] == "yes""#, [1, 2]),
            (r#""yes" != ["yes"; "no"]"#, [2, 1]),
        ] {
            let source = format!("mask := {expression}");
            let module = Module::compile("ops", &source, &[]).unwrap();
            let checked = module.globals.last().unwrap().checked.get().unwrap();
            assert_eq!(
                checked.kind,
                Kind::Matrix(Box::new(Kind::Bool), shape.map(Size::Fixed).to_vec())
            );
            let mut program = Program::default();
            program.link(module).unwrap();
            program.verify_checked(|_, message| message).unwrap();
            invalid_binary(&source, |p| p.result = Kind::Bool, "wrong result axes");
        }
        invalid_binary(
            "mask := [false true] == true",
            |p| p.right = Kind::String,
            "wrong direct comparison input",
        );
        invalid_binary(
            "mask := [1<index> 2<index>] >= 2<index>",
            |p| p.right = Kind::Numeric(NumericKind::scalar(Repr::U64)),
            "wrong direct comparison input",
        );
        for source in [
            "mask := [false true] == 1",
            "mask := [true false] < true",
            "mask := 1<index> < 2u64",
        ] {
            assert!(Module::compile("ops", source, &[]).is_err(), "{source}");
        }
    }

    #[test]
    fn a_declared_set_store_cannot_reuse_the_matrix_cell_count() {
        let source = "out<{u64}:2> := [3u64 1u64 3u64]";
        let mut module = Module::compile("app", source, &[]).unwrap();
        let receiver = &mut module.globals[0].checked;
        let site = receiver.source.clone().unwrap();
        let mut plan = receiver.get().unwrap().clone();
        let store = plan.conversion.as_mut().unwrap();
        assert!(matches!(
            store.plan,
            CastPlan::Convert(mech_core::ConversionPlan {
                step: mech_core::ConversionStep::MatrixToSet(_),
                ..
            })
        ));
        let Kind::ExactSet(key, 2) = &store.result else {
            panic!("expected the declared distinct count")
        };
        let forged = Kind::ExactSet(key.clone(), 3);
        store.result = forged.clone();
        plan.kind = forged;
        *receiver = Site::at(&site);
        receiver.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let message = program
            .verify_checked(|_, msg| msg)
            .err()
            .expect("forged set size");
        assert!(message.contains("inconsistent declared store"), "{message}");
    }

    #[test]
    fn a_declared_pair_store_checks_both_fields_on_the_conversion_edge() {
        for rhs in ["pairs", "[(1.0, 2.0) (2.0, 3.0)]"] {
            let source = format!("pairs := [(1.0, 2.0) (2.0, 3.0)]\nout<{{i64:i64}}> := {rhs}");
            let mut module = Module::compile("app", &source, &[]).unwrap();
            let receiver = &mut module.globals[1].checked;
            let site = receiver.source.clone().unwrap();
            let mut plan = receiver.get().unwrap().clone();
            let store = plan.conversion.as_mut().unwrap();
            let CastPlan::Convert(mech_core::ConversionPlan {
                step: mech_core::ConversionStep::MatrixToMap { key, value },
                ..
            }) = &store.plan
            else {
                panic!("missing map conversion")
            };
            assert!(
                key.step.contains_checked_narrowing() && value.step.contains_checked_narrowing()
            );
            assert_eq!(store.result, plan.kind);
            store.source = Kind::Bool;
            *receiver = Site::at(&site);
            receiver.set(plan).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let message = program
                .verify_checked(|_, msg| msg)
                .err()
                .expect("corrupted producer");
            assert!(message.contains("inconsistent declared store"), "{message}");
        }
        for pairs in ["[1.0 2.0]", "[(1<m>, 2.0)]", "[(1.0, 2.0, 3.0)]"] {
            let source = format!("out<{{i64:i64}}> := {pairs}");
            assert!(Module::compile("app", &source, &[]).is_err(), "{source}");
        }
    }

    #[test]
    fn an_annotated_string_store_keeps_the_producer_kind() {
        for (expression, source_kind) in [
            ("1 < 2", Kind::Bool),
            ("7u64", Kind::Numeric(NumericKind::scalar(Repr::U64))),
        ] {
            let source = format!(
                "producer := {expression}\ntext<string> := producer\nmask := text == \"true\""
            );
            let module = Module::compile("app", &source, &[]).unwrap();
            let receiver = module.globals[1].checked.get().unwrap();
            let cast = receiver.conversion.as_ref().unwrap();
            assert_eq!(cast.source, source_kind);
            assert_eq!(cast.result, Kind::String);
            let mut program = Program::default();
            program.link(module).unwrap();
            program.verify_checked(|_, message| message).unwrap();
        }
        for source in [
            "label(x<string>) => <string> := x.\ntext := label(true)",
            "v<m> := 1\ntext<string> := v",
        ] {
            assert!(Module::compile("app", source, &[]).is_err(), "{source}");
        }
    }

    #[test]
    fn string_concatenation_requires_checked_string_ports() {
        for source in [
            r#"seed := "ab"; x := seed + seed"#,
            r#"~x := "ab"; x += "cd""#,
        ] {
            invalid_binary(source, |p| p.operation = None, "missing operand plan");
            invalid_binary(
                source,
                |p| p.right = Kind::Bool,
                "wrong string concatenation ports",
            );
        }
    }

    #[test]
    fn computed_negation_requires_the_checked_operand_and_result_at_its_occurrence() {
        for source in ["a<m> := 1\nb := -a", "a<[m]:1,2> := [1 2]\nb := -a"] {
            for change in ["missing", "result", "operand"] {
                let mut module = Module::compile("ops", source, &[]).unwrap();
                let Form::Define {
                    value: Expr::Negate(_, site),
                    ..
                } = &mut module.globals.last_mut().unwrap().form
                else {
                    panic!("missing negation")
                };
                let node = site.source.clone().unwrap();
                let mut plan = site.get().unwrap().clone();
                *site = Site::at(&node);
                if change == "operand" {
                    let lane = match &mut plan.operand {
                        Kind::Matrix(k, _) => k.as_mut(),
                        kind => kind,
                    };
                    *lane = Kind::Refinement(
                        Box::new(lane.clone()),
                        Size::Fixed(0),
                        Size::Fixed(1),
                        true,
                    );
                } else if change == "result" {
                    plan.result = Kind::Numeric(NumericKind::scalar(Repr::F32));
                }
                if change != "missing" {
                    site.set(plan).unwrap();
                }
                let mut program = Program::default();
                program.link(module).unwrap();
                let (range, message) = program
                    .verify_checked(|n, msg| (n.unwrap().range(), msg))
                    .err()
                    .expect("missing or changed negation passed verification");
                assert_eq!(range, node.range());
                assert!(message.contains("negation"), "{message}");
            }
        }
    }

    #[test]
    fn recursive_arm_bindings_follow_the_declared_argument_order() {
        let source = "down(n<f64>, step<f64>) => <f64>\n  | (0, *) => 0\n  | (n, step) => 1 + down(n - step, step).\ndown(2, 1)";
        for missing in [true, false] {
            let module = Module::compile("count", source, &[]).unwrap();
            let site = {
                let mut versions = module.instances.write().unwrap();
                let body = &mut versions.get_mut("down").unwrap().bodies[0];
                let Body::Match(arms) = &mut Arc::make_mut(body).body.body else {
                    panic!("expected a pattern body")
                };
                let parameters = &mut arms[1].parameters;
                let site = parameters.source.clone().unwrap();
                let mut reversed = parameters.get().unwrap().clone();
                *parameters = Site::at(&site);
                if !missing {
                    reversed.swap(0, 1);
                    parameters.set(reversed).unwrap();
                }
                site.range()
            };
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, msg| (node.unwrap().range(), msg))
                .err()
                .expect("a damaged binding must fail before graph emission");
            assert_eq!(range, site);
            assert_eq!(message, "inconsistent recursive arm bindings");
        }
    }

    #[test]
    fn named_results_preserve_header_order_even_with_identical_representations() {
        for (source, expected) in [
            (
                "pair(x<m>) = (a<m>, b<m>) :=\n  b := 2; a := x.\n\npair(3<m>)",
                "inconsistent named result tuple",
            ),
            (
                "pair(x<m>) = a<m> :=\n  b := 2<m>; a := x.\n\npair(3<m>)",
                "inconsistent named result",
            ),
        ] {
            let module = Module::compile("pairs", source, &[]).unwrap();
            let site = {
                let mut versions = module.instances.write().unwrap();
                let body = &mut versions.get_mut("pair").unwrap().bodies[0];
                let Body::Block(stmts) = &mut Arc::make_mut(body).body.body else {
                    panic!("expected result block")
                };
                let last = stmts.last_mut().unwrap();
                match &mut last.form {
                    Form::Evaluate(Expr::Tuple(fields)) => fields.swap(0, 1),
                    Form::Evaluate(Expr::Name(name)) => *name = "b".into(),
                    _ => panic!("expected header return"),
                }
                last.checked.source.as_ref().unwrap().range()
            };
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, msg| (node.unwrap().range(), msg))
                .err()
                .expect("wrong return values must fail before graph emission");
            assert_eq!(range, site);
            assert_eq!(message, expected);
        }
    }

    #[test]
    fn unranked_tuple_members_retain_independent_producer_axes() {
        let module = Module::compile("pairs",
            "pair<([f64],[f64])> := ([1.0 2.0], [3.0;4.0;5.0])\n(left, right) := pair\nresult := left[2] + right[3]",
            &[]).unwrap();
        for stmt in &module.globals[..2] {
            let Kind::Tuple(fields) = &stmt.checked.get().unwrap().kind else {
                panic!("expected a pair")
            };
            for (field, expected) in fields.iter().zip([[1, 2], [3, 1]]) {
                assert!(
                    matches!(field, Kind::Matrix(_, axes) if axes.as_slice() == expected.map(Size::Fixed))
                );
            }
        }
        let mut program = Program::default();
        program.link(module).unwrap();
        program.verify_checked(|_, message| message).unwrap();
    }

    #[test]
    fn tuple_match_parameters_must_follow_the_source_fields() {
        let source = "pair := (20u64, 22u64)\nresult := pair?\n  | (left, right) => left + right.";
        for missing in [false, true] {
            let mut module = Module::compile("pairs", source, &[]).unwrap();
            let Form::Define {
                value: Expr::Match(_, arms, site),
                ..
            } = &mut module.globals.last_mut().unwrap().form
            else {
                panic!("expected a tuple match")
            };
            let span = site.source.as_ref().unwrap().range();
            let parameters = &mut arms[0].parameters;
            let mut fields = parameters.get().unwrap().clone();
            let syntax = parameters.source.clone().unwrap();
            *parameters = Site::at(&syntax);
            if !missing {
                fields.swap(0, 1);
                parameters.set(fields).unwrap();
            }
            let mut program = Program::default();
            program.link(module).unwrap();
            let (range, message) = program
                .verify_checked(|node, msg| (node.unwrap().range(), msg))
                .err()
                .expect("damaged tuple match reached emission");
            assert_eq!(span, range);
            assert!(message.contains("tuple match bindings"), "{message}");
        }
        for invalid in [
            source.replace("(left, right) => left + right", "(left, left) => left"),
            format!("{source}\nleaked := right"),
        ] {
            assert!(
                Module::compile("invalid", &invalid, &[]).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn tuple_bindings_must_match_the_retained_occurrences() {
        let mut module = Module::compile("pairs", "(x, y) := (1<m>, 2<m>)", &[]).unwrap();
        let Form::Destructure { names, .. } = &mut module.globals[0].form else {
            panic!("expected tuple bindings")
        };
        let first = names[0].1.source.as_ref().unwrap().range();
        names.swap(0, 1);
        let mut program = Program::default();
        program.link(module).unwrap();
        let (range, message) = program
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("a reordered tuple binding must fail before graph emission");
        assert_eq!(range, first);
        assert_eq!(message, "inconsistent tuple binding");
    }

    #[test]
    fn substituted_primitive_is_rejected() {
        invalid_binary(
            "x := 1<m> + 2<m>",
            |p| {
                let Some(CheckedOperation::Arithmetic(op, _)) = &mut p.operation else {
                    panic!()
                };
                *op = mech_syntax::document::CanonicalOperator::Subtract;
            },
            "wrong primitive",
        );
    }

    #[test]
    fn source_checks_keep_numeric_diagnostics_at_the_failed_boundary() {
        for (body, code, reason) in [
            ("x := 1.0 / 0.0", "zero-divisor", "division by zero"),
            ("x := 1.0e309", "non-finite-result", "floating overflow"),
            (
                "x := 1.0e308 * 2.0",
                "non-finite-result",
                "floating overflow",
            ),
            (
                "x<u8> := 0.1",
                "invalid-number-literal",
                "fractional result",
            ),
            (
                "v := 0.1\nx<u8> := v",
                "fractional-integer-store",
                "fractional result",
            ),
            (
                "~a := -1<i32>\na += 0.5",
                "non-numeric-arithmetic-kind",
                "fractional result cannot be stored as i32",
            ),
            (
                "x<u8:1..=2> := 3",
                "integer-interval-violation",
                "outside interval",
            ),
            (
                "x<[u32]:1,2> := [1 2]\nout := x - 2",
                "integer-interval-violation",
                "no valid result in u32",
            ),
            (
                "x := 7u32 % 2f64",
                "invalid-modulus-kind",
                "remainder requires",
            ),
        ] {
            let message = Module::compile("app", body, &[]).unwrap_err();
            assert!(
                message.contains(reason) && message.contains(&format!("[source-semantics/{code}]")),
                "{body}: {message}"
            );
        }
    }

    #[test]
    fn changed_numeric_ports_are_rejected_before_emission() {
        use mech_core::type_system::quantity::OperandStep;
        for (s, port) in [
            ("a<m_f32> := 1\nb<m_f64> := 2\nx := a + b", 0),
            ("a<m_f64> := 1\nb<cm_f64> := 2\nx := a + b", 1),
        ] {
            invalid_binary(
                s,
                |checked| {
                    let Some(CheckedOperation::Arithmetic(_, p)) = &mut checked.operation else {
                        panic!()
                    };
                    assert_ne!(p.steps[port], OperandStep::Keep);
                    p.steps[port] = OperandStep::Keep;
                },
                "inconsistent operand conversion",
            );
        }
        invalid_binary(
            "a<m> := 1\nb<cm> := 1\nx := a / b",
            |checked| {
                let Some(CheckedOperation::Arithmetic(_, p)) = &mut checked.operation else {
                    panic!()
                };
                p.residual = Unit::one();
            },
            "incorrect residual scale",
        );
        invalid_binary(
            "a<m> := 1\nx := a == 1<m>",
            |checked| checked.right = Kind::Bool,
            "wrong operand kind",
        );
        invalid_binary(
            "x := 1<m> < 2<m>",
            |checked| {
                let Some(CheckedOperation::Comparison(_, p)) = &mut checked.operation else {
                    panic!()
                };
                p.steps[0] = OperandStep::Scale;
            },
            "inconsistent comparison conversion",
        );
    }

    #[test]
    fn value_ranges_keep_their_lane_context_and_cardinality() {
        for (source, repr, shape) in [
            ("samples := 0..=96", Repr::F64, [1, 97]),
            ("samples := 0.5..=2.5", Repr::F64, [1, 3]),
            ("samples := 1..2..=8", Repr::F64, [1, 4]),
            ("samples := 1..2..6", Repr::F64, [1, 3]),
            ("samples := 1u64..2..=6", Repr::U64, [1, 3]),
            ("ids<[u64]:1,10> := 1..=10", Repr::U64, [1, 10]),
            ("ids := 1..=10u64", Repr::U64, [1, 10]),
        ] {
            let module =
                Module::compile("app", source, &[]).unwrap_or_else(|e| panic!("{source}: {e}"));
            let checked = module.globals.last().unwrap().checked.get().unwrap();
            assert_eq!(
                checked.kind,
                Kind::Matrix(
                    Box::new(Kind::Numeric(NumericKind::scalar(repr))),
                    shape.map(Size::Fixed).to_vec()
                ),
                "{source}"
            );
            let mut program = Program::default();
            program.link(module).unwrap();
            program.verify_checked(|_, message| message).unwrap();
        }
        for (range, count) in [("2..=3", 2), ("1..8", 7), ("1..2..=8", 4), ("1..2..8", 4)] {
            let source = format!(
                "last(values<[f64]:1,{count}>) = result<f64> :=\n  result := values[{count}].\n\nanswer := last({range})\n"
            );
            let module =
                Module::compile("app", &source, &[]).unwrap_or_else(|e| panic!("{source}: {e}"));
            let mut program = Program::default();
            program.link(module).unwrap();
            program.verify_checked(|_, message| message).unwrap();
        }
    }

    #[test]
    fn value_ranges_and_catalog_ordinal_ranges_keep_their_lane_context() {
        for (source, repr, shape) in [
            (
                "+> combinatorics\nids := combinatorics/n-choose-k(1..=10,2)",
                Repr::U64,
                [2, 45],
            ),
            (
                "+> combinatorics\nids := combinatorics/n-choose-k([1.0 2.0 3.0],2)",
                Repr::F64,
                [2, 3],
            ),
        ] {
            let module =
                Module::compile("app", source, &[]).unwrap_or_else(|e| panic!("{source}: {e}"));
            let checked = module.globals.last().unwrap().checked.get().unwrap();
            assert_eq!(
                checked.kind,
                Kind::Matrix(
                    Box::new(Kind::Numeric(NumericKind::scalar(repr))),
                    shape.map(Size::Fixed).to_vec()
                ),
                "{source}"
            );
            let mut program = Program::default();
            program.link(module).unwrap();
            program.verify_checked(|_, message| message).unwrap();
        }
        // A stored count, even if integral today, is never an open literal.
        let mixed = "+> combinatorics\nk := 2.0\nids := combinatorics/n-choose-k(1u64..=10u64,k)";
        assert!(Module::compile("app", mixed, &[]).is_err());
        let too_many = "+> combinatorics\nids := 1..=3\nx := combinatorics/n-choose-k(ids,4u64)";
        let err = Module::compile("app", too_many, &[]).unwrap_err();
        assert!(err.contains("no larger than the input"), "{err}");
    }

    #[test]
    fn range_decisions_are_verified_before_emission() {
        use mech_syntax::document::CanonicalOperator::RangeExclusive;
        for source in [
            "ids<[u64]:1,3> := 1..=3",
            "ids<[u64]:1,3> := 1..2..=5",
            "ids := 1<index>..=3<index>",
            "ids := 1<index>..2<index>..=5<index>",
        ] {
            for fault in [
                "missing", "terminal", "result", "input", "arity", "relative",
            ] {
                let mut module = Module::compile("ops", source, &[]).unwrap();
                let Form::Define {
                    value: Expr::Range(_, _, site),
                    ..
                } = &mut module.globals.last_mut().unwrap().form
                else {
                    panic!()
                };
                let node = site.source.clone().unwrap();
                let mut plan = site.get().unwrap().clone();
                *site = Site::at(&node);
                let reason = match fault {
                    "missing" => "missing checked range decision",
                    "relative" => {
                        plan.relative = true;
                        "wrong range ports"
                    }
                    "terminal" => {
                        plan.terminal = RangeExclusive;
                        "wrong range primitive"
                    }
                    "result" => {
                        plan.result = Kind::Bool;
                        "wrong range ports"
                    }
                    "input" => {
                        plan.inputs[0] = Kind::Numeric(NumericKind::scalar(Repr::F64));
                        "wrong range ports"
                    }
                    _ => {
                        plan.inputs.pop();
                        "wrong range ports"
                    }
                };
                if fault != "missing" {
                    site.set(plan).unwrap();
                }
                let mut program = Program::default();
                program.link(module).unwrap();
                let (range, message) = program
                    .verify_checked(|n, msg| (n.unwrap().range(), msg))
                    .err()
                    .expect("corrupt range decision");
                assert_eq!(range, node.range());
                assert!(message.contains(reason), "{message}");
            }
        }
    }

    #[cfg(feature = "resident-artifact")]
    #[test]
    fn resident_assembly_does_not_export_a_function() {
        use mech_core::{FunctionCatalog, FunctionCatalogBuilder};
        let mut builder = FunctionCatalogBuilder::new();
        crate::install_intrinsic_resident(&mut builder).unwrap();
        let host = Arc::new(builder.build().unwrap());
        let source = "a := [1u64 2u64]\nb := [a a; a a]";
        let module = Module::compile_with_catalog("app", source, &[], host.clone()).unwrap();
        let Kind::Matrix(_, axes) = &module.globals[1].checked.get().unwrap().kind else {
            panic!("expected a matrix");
        };
        assert_eq!(axes.as_slice(), &[Size::Fixed(2), Size::Fixed(4)]);
        let mut program = Program::default();
        program.link(module).unwrap();
        program.verify_checked(|_, message| message).unwrap();
        let empty = Arc::new(FunctionCatalog::empty());
        assert!(Module::compile_with_catalog("app", source, &[], empty).is_err());
        for op in ["horzcat", "vertcat"] {
            let call = format!("a := [1u64 2u64]\nb := matrix/{op}(a,a)");
            assert!(Module::compile_with_catalog("app", &call, &[], host.clone()).is_err());
        }
    }

    #[test]
    fn block_matrix_keeps_both_concatenations_and_transpose() {
        let source = "a := [1u64 2u64]'\nb := [3u64 4u64]'\nx := [a b; b a]\ny := x'";
        let mut module = Module::compile("app", source, &[]).unwrap();
        for (stmt, expected) in module.globals.iter().zip([[2, 1], [2, 1], [4, 2], [2, 4]]) {
            let Kind::Matrix(element, axes) = &stmt.checked.get().unwrap().kind else {
                panic!("expected a flat matrix");
            };
            assert_eq!(**element, Kind::Numeric(NumericKind::scalar(Repr::U64)));
            assert_eq!(axes.as_slice(), expected.map(Size::Fixed).as_slice());
        }
        let mut good = Program::default();
        good.link(module.clone()).unwrap();
        good.verify_checked(|_, message| message).unwrap();
        assert!(Module::compile("bad", "a := [1u64 2u64]'\nb := [a 3u64]", &[]).is_err());
        let Form::Define {
            value: Expr::Matrix(_, site),
            ..
        } = &mut module.globals[2].form
        else {
            panic!("expected a checked matrix");
        };
        let node = site.source.clone().unwrap();
        let mut plan = site.get().unwrap().clone();
        let CheckedAssembly::Blocks { stack, .. } = &mut *plan else {
            panic!()
        };
        *stack = None;
        *site = Site::at(&node);
        site.set(plan).unwrap();
        let mut broken = Program::default();
        broken.link(module).unwrap();
        let failure = broken
            .verify_checked(|n, msg| (n.unwrap().range(), msg))
            .err()
            .expect("missing stack");
        assert_eq!(
            failure,
            (node.range(), "inconsistent block assembly".into())
        );
    }

    #[test]
    fn matrix_lane_plan_is_required() {
        invalid_binary(
            "a<[m]:1,2> := [1 2]\nx := a + a",
            |p| p.operation = None,
            "missing operand plan",
        );
    }

    #[test]
    fn broadcast_cannot_use_a_single_operand_shape() {
        invalid_binary(
            "a<[m]:1,2> := [1 2]\nb<[m]:3,1> := [3;4;5]\nx := a + b",
            |p| p.result = p.left.clone(),
            "wrong result axes",
        );
    }

    #[test]
    fn comparison_of_open_literals_has_a_plan() {
        invalid_binary(
            "ok := 1 < 2",
            |p| p.operation = None,
            "missing operand plan",
        );
    }

    #[test]
    fn compound_store_checks_the_selected_primitive() {
        invalid_binary(
            "~x<m> := 1\nx += 2<m>",
            |p| p.operation = None,
            "missing operand plan",
        );
    }

    #[test]
    fn conversion_cannot_change_the_checked_operation_result() {
        invalid_binary(
            "x := 1<m> + 2<m>",
            |p| p.result = Kind::Bool,
            "wrong result kind",
        );
    }

    #[test]
    fn specialization_dump_and_missing_operation() {
        let mut m = Module::compile(
            "units",
            "add(x<m>, y<cm>) => <m> := x + y.\na<m> := add(1<m>,25<cm>)\nb<m> := a + 1<m>",
            &[],
        )
        .unwrap();
        let dump = |m: &Module| {
            let mut text = String::new();
            let linked = Verified(BTreeMap::from([(
                "units",
                (m, m.instances.read().unwrap()),
            )]), BTreeMap::new());
            Verify {
                slots: Vec::new(),
                fresh_inputs: BTreeSet::new(),
                module: "units",
                linked: &linked,
                checks_before_return: true,
                dump: Some(&mut text),
            }
            .module(m, &linked.0["units"].1)
            .map(|_| text)
        };
        let text = dump(&m).ok().unwrap();
        assert_eq!(dump(&m).ok().unwrap(), text);
        for key in [
            "ResolvedBinary",
            "conversions",
            "CallSizes",
            "receiver",
            "residual",
        ] {
            assert!(text.contains(key), "{key}");
        }
        eprintln!("{text}");
        let Form::Define {
            value: Expr::Binary(_, _, _, site),
            ..
        } = &mut m.globals.last_mut().unwrap().form
        else {
            panic!()
        };
        let source = site.source.clone().unwrap();
        *site = Site::at(&source);
        let mut graph = Program::default();
        graph.link(m).unwrap();
        let error = graph
            .verify_checked(|node, msg| (node.unwrap().range(), msg))
            .err()
            .expect("incomplete site");
        assert_eq!(error.0, source.range());
        assert!(error.1.contains("missing checked binary"));
    }
}
