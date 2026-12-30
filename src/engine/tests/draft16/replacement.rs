//! Replacements are checked against the slot's retained type before touching
//! committed state. Foreign code supplies a trusted contract and returns
//! immutable send intents. It does not receive a mutable provider handle.
use super::eval::schema;
use super::*;

#[derive(Debug)]
pub struct SendIntent {
    pub input: usize,
    pub path: String,
    pub payload: Value,
}

pub type HostBody = fn(&[Value]) -> Result<(Value, Vec<SendIntent>)>;

#[derive(Debug)]
pub(super) struct Foreign {
    contract: Callable,
    body: HostBody,
}

impl Program {
    fn install(
        &self,
        state: &mut State,
        slot: &str,
        contract: &Callable,
        implementation: Data,
    ) -> Result<()> {
        let module = self
            .modules
            .values()
            .find(|m| {
                state
                    .instance
                    .as_ref()
                    .is_some_and(|id| Arc::ptr_eq(id, &m.instance))
            })
            .ok_or("unknown or inactive instance")?;
        let binding = state
            .bindings
            .get_mut(slot)
            .ok_or_else(|| format!("unknown callback slot {slot}"))?;
        if !binding.mutable || !matches!(binding.value.kind, Kind::Function(_)) {
            return Err(format!("{slot} is not a replaceable function"));
        }
        contract.signature.validate()?;
        contract.summary.validate(&contract.signature)?;
        contract.summary.check_slot_protocol()?;
        let candidate = Value {
            kind: Kind::Function(contract.signature.clone()),
            data: implementation,
        };
        let mut frame = Frame::new(module, 0);
        let next = frame
            .convert(candidate, &binding.value.kind, Destination::Assignment)
            .map_err(|e| format!("replacement of {slot} with {}: {e}", contract.origin))?;
        self.verify_specializations(frame.specializations)
            .map_err(|error| error.to_string())?;
        binding.value = next;
        Ok(())
    }

    /// Install an exported, linked implementation, retaining the original
    /// slot's promise for every call, including the next replacement.
    pub fn replace(&self, state: &mut State, slot: &str, module: &str, name: &str) -> Result<()> {
        let implementation = self
            .modules
            .get(module)
            .ok_or("unlinked replacement module")?
            .interface()
            .function(name)?;
        self.install(
            state,
            slot,
            implementation,
            Data::Function(Arc::new(implementation.into())),
        )
    }

    /// The host attests that the body is pure apart from the declared
    /// deferred sends. Observation and isolated transfers need a participant
    /// or an input snapshot, and are not admitted by this foreign interface.
    pub fn replace_host(
        &self,
        state: &mut State,
        slot: &str,
        contract: Callable,
        body: HostBody,
    ) -> Result<()> {
        if contract
            .summary
            .requires
            .iter()
            .any(|r| r.recovery != Recovery::Deferred || r.assignment)
            || contract
                .signature
                .inputs
                .iter()
                .any(|p| p.consume || p.kind.affine() || p.kind.has_parameters())
            || contract.signature.result.affine()
            || stores_context(&contract.signature.result)
        {
            return Err("unsupported foreign ownership or recovery contract".into());
        }
        let implementation = Data::Host(Arc::new(Foreign {
            contract: contract.clone(),
            body,
        }));
        self.install(state, slot, &contract, implementation)
    }
}

impl Frame<'_> {
    pub(super) fn foreign(
        &mut self,
        foreign: &Foreign,
        values: &[Value],
        slot: &Signature,
    ) -> CheckResult<Value> {
        let (returned, actions) = (foreign.body)(values)?;
        let contract = &foreign.contract;
        let count = Bound::Finite(
            actions
                .len()
                .try_into()
                .map_err(|_| "too many foreign actions")?,
        );
        if count > contract.summary.writes {
            return Err("host violated its write contract".into());
        }
        for action in actions {
            let Some(Value {
                data: Data::Context(id),
                ..
            }) = values.get(action.input)
            else {
                return Err("invalid context input".into());
            };
            let access = Access {
                operation: ":write".into(),
                path: action.path.clone(),
                payload: Some(action.payload.kind.clone()),
            };
            if !contract
                .summary
                .requires
                .iter()
                .any(|r| r.input == action.input && r.access.covers(&access))
            {
                return Err(format!("unclassified host operation at {}", action.path).into());
            }
            let tag = schema(&action.payload.kind);
            self.tx
                .as_deref_mut()
                .ok_or("missing provider turn")?
                .write(id, &action.path, &tag, action.payload, false)?;
        }
        let kind = contract.signature.result_for(&returned.kind)?;
        if !kind.accepts(&returned.kind) {
            return Err("host violated its result contract".into());
        }
        self.convert(returned, &slot.result, Destination::Return)
    }
}
