//! Check retained state-machine operands at the same boundaries as calls and
//! returns. A resumed arm knows its declared fields, never its predecessor's
//! current values, captured selectors or guard evidence.
use super::*;
use crate::source_semantics::SourceSemanticAnchor;
use mech_syntax::document::SyntaxNode;

pub(crate) type MachineValues = std::collections::HashMap<SourceSemanticAnchor, MachineValue>;

#[derive(Clone, Debug)]
pub(crate) struct MachineValue {
    pub bindings: Arc<BTreeMap<String, Kind>>,
    pub statement: Statement,
}

pub(crate) struct MachineArm<'m, 'a> {
    frame: Frame<'m>,
    bindings: Arc<BTreeMap<String, Kind>>,
    values: &'a mut MachineValues,
}

impl<'m, 'a> MachineArm<'m, 'a> {
    pub fn new(
        module: &'m Module,
        bindings: BTreeMap<String, Kind>,
        values: &'a mut MachineValues,
    ) -> Result<Self> {
        let mut frame = Frame::new(module, 1);
        frame.recording = true;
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
            let value = self.frame.receive(&expr, Some(kind), site)?;
            self.frame.transfer(&expr, &value, "machine transition")?;
            if site == Destination::Operand {
                self.frame.enter_guard(&expr)?;
            }
            Ok(())
        };
        check().map_err(|e| format!("line {line}, byte {column}: {e}"))?;
        let statement = Statement {
            line,
            form: Form::Evaluate(expr),
            checked: instruction::Site::at(node),
        };
        self.frame.record_value(&statement, kind, site, None);
        self.record(node, statement)
    }

    pub fn statement(&mut self, node: &SyntaxNode) -> Result<()> {
        let statement = self
            .frame
            .module
            .lower_block(vec![syntax::retained::statement(node)?])?
            .pop()
            .ok_or("missing machine statement")?;
        self.frame.statement(&statement, None)?;
        if let Form::Destructure { names, .. } = &statement.form {
            let mut after = self.bindings.clone();
            for (name, site) in names {
                let field = site.get().ok_or("unresolved machine tuple binding")?;
                Arc::make_mut(&mut after).insert(name.clone(), field.kind.clone());
            }
            self.record(node, statement)?;
            self.bindings = after;
            return Ok(());
        }
        let binding = if let Form::Define { name, .. } = &statement.form {
            Some((
                name.clone(),
                statement
                    .checked
                    .get()
                    .ok_or("unresolved machine local")?
                    .kind
                    .clone(),
            ))
        } else {
            None
        };
        self.record(node, statement)?;
        if let Some((name, kind)) = binding {
            Arc::make_mut(&mut self.bindings).insert(name, kind);
        }
        Ok(())
    }

    fn record(&mut self, node: &SyntaxNode, statement: Statement) -> Result<()> {
        let value = MachineValue {
            bindings: self.bindings.clone(),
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
