//! Check retained state-machine operands at the same boundaries as calls and
//! returns. A resumed arm knows its declared fields, never its predecessor's
//! current values, captured selectors or guard evidence.
use super::CheckResult as Result;
use super::*;
use crate::source_semantics::SourceSemanticAnchor;
use mech_syntax::document::SyntaxNode;

pub(crate) type MachineValues = std::collections::HashMap<SourceSemanticAnchor, MachineValue>;

#[derive(Clone, Debug)]
pub(crate) struct MachineValue {
    pub bindings: Arc<BTreeMap<String, Kind>>,
    pub inputs: BTreeSet<String>,
    pub statement: Statement,
}

pub(crate) struct MachineArm<'m, 'a> {
    frame: Frame<'m>,
    bindings: Arc<BTreeMap<String, Kind>>,
    values: &'a mut MachineValues,
}

impl<'m, 'a> MachineArm<'m, 'a> {
    /// Project lexical fields from the declared payload type, without a
    /// current state value. The same pattern layout drives generators.
    pub fn tuple_bindings(node: &SyntaxNode, kind: &Kind) -> Result<Vec<(String, Kind)>> {
        let pattern = operands::binding_pattern(node, None)?;
        let layout = crate::source_semantics::GeneratorLayout::resolve(None, &pattern, kind)?;
        let projection = layout
            .project(&Value::unknown(kind))?
            .ok_or("inconsistent machine tuple fields")?;
        if projection.refutable {
            return Err("machine tuple bindings must be irrefutable".into());
        }
        Ok(pattern
            .names
            .into_iter()
            .zip(projection.fields.into_iter().map(|field| field.kind))
            .collect())
    }

    pub fn new(
        module: &'m Module,
        name: &'m str,
        bindings: BTreeMap<String, Kind>,
        values: &'a mut MachineValues,
    ) -> Result<Self> {
        let mut frame = Frame::new(module, 1);
        frame.enclosing_machine = Some(name);
        frame.recording = true;
        for (name, kind) in &module.declared_inputs {
            // Local machine parameters, payloads and statements take priority.
            frame
                .captures
                .insert(name.clone(), Some(Value::unknown(kind)));
        }
        frame.reads = Some(Default::default());
        for (name, kind) in &bindings {
            frame.bind(name, Value::unknown(kind), false, true)?;
        }
        Ok(Self {
            frame,
            bindings: Arc::new(bindings),
            values,
        })
    }

    // A failed guard must leave the state intact for the next arm.
    // Only the selected body can transfer its fields. Machine parameters
    // still belong to the caller, including on a later visit to this arm.
    pub fn select_payloads(&mut self, names: &BTreeSet<String>) -> Result<()> {
        for name in names {
            let binding = self
                .frame
                .locals
                .bindings
                .get_mut(name)
                .ok_or("missing machine payload binding")?;
            binding.borrowed = false;
        }
        Ok(())
    }

    pub fn receive(&mut self, node: &SyntaxNode, kind: &Kind, site: Destination) -> Result<()> {
        let (line, column) = instruction::location(node);
        self.frame.line = line;
        let expr = self.frame.module.resolve_operand(node)?;
        let mut check = || -> Result<()> {
            let raw = self.frame.expr(&expr, Some(kind), site)?;
            let value = self
                .frame
                .finish_receiver(&expr, raw, Some(kind), site)
                .map_err(|error| {
                    let code = match site {
                        Destination::Argument => "source-semantics/incompatible-fsm-state-payload",
                        Destination::Return => "source-semantics/incompatible-fsm-output",
                        _ => return error,
                    };
                    error.receiver(code)
                })?;
            self.frame.transfer(&expr, &value, "machine transition")?;
            if site == Destination::Operand {
                self.frame.enter_guard(&expr)?;
            }
            Ok(())
        };
        check().map_err(|e| {
            e.at(node)
                .context(format_args!("line {line}, byte {column}"))
        })?;
        let statement = Statement {
            line,
            form: Form::Evaluate(expr),
            checked: instruction::Site::at(node),
        };
        self.frame.record_value(&statement, kind, site, None);
        self.record(node, statement)
    }

    pub fn operand(
        &mut self,
        node: &SyntaxNode,
        receiver: Option<(&Kind, Destination)>,
    ) -> Result<()> {
        if let Some((kind, site)) = receiver {
            return self.receive(node, kind, site);
        }
        let statement = self
            .frame
            .module
            .lower_statement(syntax::retained::statement(node)?)?;
        self.frame.statement(&statement, None)?;
        let mut after = self.bindings.clone();
        for (name, _, site) in statement.definitions() {
            let field = site.get().ok_or("unresolved machine local")?;
            Arc::make_mut(&mut after).insert(name.clone(), field.kind.clone());
        }
        self.record(node, statement)?;
        self.bindings = after;
        Ok(())
    }

    fn record(&mut self, node: &SyntaxNode, statement: Statement) -> Result<()> {
        let value = MachineValue {
            bindings: self.bindings.clone(),
            inputs: self
                .frame
                .reads
                .replace(Default::default())
                .unwrap()
                .into_inner()
                .captures,
            statement,
        };
        if self
            .values
            .insert(SourceSemanticAnchor::for_node(node), value)
            .is_some()
        {
            return Err("duplicate machine operand".into());
        }
        Ok(())
    }

    pub fn finish(mut self, requests: &mut Vec<(String, Signature)>) -> Result<()> {
        if self.frame.flow.writes() != Bound::ZERO || !self.frame.flow.observations.is_empty() {
            return Err("machine operand needs an explicit provider contract".into());
        }
        requests.append(&mut self.frame.specializations);
        self.frame.finish().map(|_| ())
    }
}
