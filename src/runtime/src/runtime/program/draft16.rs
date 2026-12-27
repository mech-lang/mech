//! Explicit reference sessions share the runtime's source resolver, admission
//! proof, provider registry, turn limits and detached output representation.
//! Type and effect decisions precede backend selection.
mod admission;

use super::{
    ActiveProgramExecution, ResidentAdmissionProof, ResidentRouteFailureClass,
    RuntimeProgramExecutionInfo, RuntimeProgramLoadOutcome, RuntimeProgramRoute,
    draft16_value::snapshot, invalid_active_program, route_failure,
};
use crate::{RuntimeValueSnapshot, runtime::MechRuntime};
use mech_core::{MResult, MechError};
use mech_engine::draft16::{
    ExecutionStats, Host, NumericBackend, Optimizations, Program, State, TurnEnvironment, Value,
};
use std::cell::{Cell, RefCell};
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
use std::time::Instant;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use web_time::Instant;

fn invalid(message: impl Into<String>) -> MechError {
    route_failure(ResidentRouteFailureClass::InvalidArtifact, message.into())
}
fn failed(message: impl Into<String>) -> MechError {
    route_failure(ResidentRouteFailureClass::ActivationFailure, message.into())
}

pub(crate) struct Options {
    backend: Option<Box<dyn NumericBackend>>,
    optimized: bool,
    pub(super) passes: Option<Optimizations>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            backend: Some(Box::new(mech_engine::resident::ResidentBackend::default())),
            optimized: true,
            passes: None,
        }
    }
}

// Keep output identity for an opaque or unrepresentable binding without
// substituting the observable empty tuple for its unavailable value.
type Outputs = Vec<(String, Option<RuntimeValueSnapshot>)>;
pub(crate) struct Session {
    program: Program,
    entry: String,
    state: State,
    host: Host<Value>,
    proof: ResidentAdmissionProof,
    pub(super) outputs: Outputs,
    pub(super) plan_len: usize,
    pub(super) result: Option<mech_core::OutputId>,
}

struct Environment<'a> {
    runtime: &'a MechRuntime,
    proof: &'a ResidentAdmissionProof,
    started: Instant,
    remaining: Cell<usize>,
    outputs: RefCell<Outputs>,
    result: Cell<Option<mech_core::OutputId>>,
}

impl TurnEnvironment for Environment<'_> {
    fn charge(&self, steps: usize) -> Result<(), String> {
        self.remaining.set(
            self.remaining
                .get()
                .checked_sub(steps)
                .ok_or("turn step limit exceeded")?,
        );
        self.check_time()
    }
    fn read(&self, resource: &str, path: &str) -> Result<Value, String> {
        self.sample(resource, path).map_err(|e| format!("{e:?}"))
    }
    fn before_write(&self, assignment: bool) -> Result<(), String> {
        if assignment {
            return Err("this provider supports deferred sends only".into());
        }
        Ok(())
    }
    fn before_commit(&self, state: &State) -> Result<(), String> {
        let mut outputs = self.outputs.borrow_mut();
        let output_id = |n: usize| {
            u32::try_from(n)
                .map(mech_core::OutputId::new)
                .map_err(|_| "too many published outputs")
        };
        for (name, v) in state.bindings() {
            let id = output_id(outputs.len())?;
            if state.result_binding() == Some(name) {
                self.result.set(Some(id));
            }
            outputs.push((name.to_owned(), self.project(v)?));
        }
        if let Some(result) = state.last()
            && self.result.get().is_none()
        {
            self.result.set(Some(output_id(outputs.len())?));
            let label = if state.get("ans").is_none() {
                "ans"
            } else {
                "#result"
            };
            outputs.push((label.into(), self.project(result)?));
        }
        self.check_time()?;
        self.proof
            .revalidate(self.runtime)
            .map_err(|e| format!("{e:?}"))
    }
}
impl Environment<'_> {
    fn project(&self, value: &Value) -> Result<Option<RuntimeValueSnapshot>, String> {
        let limits = &self.runtime.config.limits;
        if limits.max_output_bytes.is_some() || limits.max_output_elements.is_some() {
            let (elements, bytes) = payload_size(value)?;
            if limits.max_output_elements.is_some_and(|max| elements > max) {
                return Err(format!("output of {elements} elements exceeds limit"));
            }
            if limits.max_output_bytes.is_some_and(|max| bytes > max) {
                return Err(format!("output of {bytes} bytes exceeds limit"));
            }
        }
        let Some(projected) = snapshot(value).map_err(|e| format!("{e:?}"))? else {
            return Ok(None);
        };
        if let Some(budget) = &self.runtime.resident_memory_budget {
            let retained = projected
                .into_value()
                .admit_into_memory_budget(budget)
                .map_err(|e| format!("{e:?}"))?;
            return RuntimeValueSnapshot::from_value(retained)
                .map(Some)
                .map_err(|e| format!("{e:?}"));
        }
        Ok(Some(projected))
    }

    fn check_time(&self) -> Result<(), String> {
        super::super::limits::enforce_turn_duration_limit(
            self.runtime.config.limits.max_turn_duration_ms,
            self.started,
        )
        .map_err(|e| format!("{e:?}"))
    }
}

// Physical payload, independent of display spelling and unit scale. The
// snapshot allocator separately charges its backing and schema overhead.
fn payload_size(value: &Value) -> Result<(u64, u64), String> {
    use mech_engine::draft16::Repr::*;
    if let Some(items) = value.items() {
        return items
            .iter()
            .try_fold((0u64, 0u64), |(count, bytes), element| {
                let (n, b) = payload_size(element)?;
                Ok((
                    count.checked_add(n).ok_or("element count overflow")?,
                    bytes.checked_add(b).ok_or("payload size overflow")?,
                ))
            });
    }
    let bytes = if let Some(n) = value.number().and_then(|n| n.kind()) {
        match n.repr {
            U8 | I8 => 1,
            U16 | I16 => 2,
            U32 | I32 | F32 => 4,
            U64 | I64 | F64 | C32 => 8,
            U128 | I128 | C64 | R64 => 16,
            Cr64 => 32,
        }
    } else if let Some(text) = value.text() {
        text.len() as u64
    } else {
        u64::from(value.boolean().is_some())
    };
    Ok((1, bytes))
}

impl Session {
    pub(super) fn require_drained(&self) -> MResult<()> {
        if self.host.pending().is_empty() {
            Ok(())
        } else {
            Err(invalid_active_program(
                "a committed Platform action is awaiting delivery or resolution",
            ))
        }
    }

    fn evaluate(&mut self, runtime: &MechRuntime, event: Option<&str>) -> MResult<()> {
        self.require_drained()?;
        self.proof.revalidate(runtime)?;
        let environment = Environment {
            runtime,
            proof: &self.proof,
            started: Instant::now(),
            remaining: Cell::new(runtime.config.limits.max_steps_per_turn_as_usize()?),
            outputs: Default::default(),
            result: Default::default(),
        };
        match event {
            Some(event) => self.program.trigger_in(
                &self.entry,
                event,
                &mut self.host,
                &mut self.state,
                Some(&environment),
            ),
            None => self
                .program
                .run_in(&self.entry, &mut self.host, &mut self.state, &environment),
        }
        .map_err(failed)?;
        self.result = environment.result.get();
        self.outputs = environment.outputs.into_inner();
        Ok(())
    }
}

impl MechRuntime {
    /// Select the numeric executor for the next checked module. None selects the interpreter.
    pub fn configure_platform(
        &mut self,
        backend: Option<Box<dyn NumericBackend>>,
        optimized: bool,
    ) {
        self.platform_options = Options {
            backend,
            optimized,
            passes: None,
        };
    }

    /// Select individual type-directed passes for the next compilation.
    /// The selected numeric kernel policy and admission checks stay fixed.
    pub fn set_platform_optimizations(&mut self, passes: Optimizations) {
        self.platform_options.passes = Some(passes);
    }

    pub fn platform_stats(&self) -> Option<(&'static str, ExecutionStats)> {
        let ActiveProgramExecution::Platform(s) = &self.active_program else {
            return None;
        };
        Some((s.program.backend_name(), s.program.execution_stats()))
    }

    /// Includes the staged prefix of the last attempted turn, even on abort.
    pub fn platform_staging_stats(&self) -> Option<mech_core::type_system::turn::StagingStats> {
        let ActiveProgramExecution::Platform(s) = &self.active_program else {
            return None;
        };
        Some(s.host.staging_stats())
    }

    /// A detached snapshot carries the storage representation. Print the
    /// semantic kind in its declaring scope, including scaled units.
    pub fn platform_result_kind(&self) -> Option<String> {
        let ActiveProgramExecution::Platform(s) = &self.active_program else {
            return None;
        };
        s.program
            .module(&s.entry)?
            .format_kind(s.state.last()?.kind())
            .ok()
    }

    pub fn platform_result_number(&self) -> Option<&mech_engine::draft16::Number> {
        let result = self.platform_state()?.last()?;
        matches!(result.kind(), mech_engine::draft16::Kind::Numeric(_))
            .then(|| result.number())
            .flatten()
    }

    fn platform_state(&self) -> Option<&State> {
        let ActiveProgramExecution::Platform(s) = &self.active_program else {
            return None;
        };
        Some(&s.state)
    }

    /// Check a replacement before changing a live slot. A failed check
    /// leaves both the slot and pending delivery state untouched.
    pub fn replace_platform_callback(
        &mut self,
        slot: &str,
        module: &str,
        export: &str,
    ) -> MResult<()> {
        if let ActiveProgramExecution::ResidentPure(active) = &mut self.active_program {
            return active
                .instance
                .select_callback(slot, module, export)
                .map_err(|_| {
                    invalid(format!(
                        "no compatible linked replacement {module}/{export} for {slot}"
                    ))
                });
        }
        self.with_platform(|s, runtime| {
            s.require_drained()?;
            s.proof.revalidate(runtime)?;
            let contract = s
                .program
                .module(module)
                .ok_or_else(|| invalid("unknown replacement module"))?
                .interface()
                .function(export)
                .map_err(invalid)?;
            if contract.summary.requires.iter().any(|r| r.assignment) {
                return Err(invalid("the replacement requires an assignment protocol"));
            }
            s.program
                .replace(&mut s.state, slot, module, export)
                .map_err(invalid)
        })
    }

    pub(super) fn require_artifact_executor(&self) -> MResult<()> {
        let name = self
            .platform_options
            .backend
            .as_ref()
            .map_or("interpreter", |b| b.name());
        if name != "resident" {
            return Err(route_failure(
                ResidentRouteFailureClass::SemanticUnsupported,
                format!("the {name} executor does not support this resident artifact"),
            ));
        }
        Ok(())
    }

    pub(super) fn install_platform(
        &mut self,
        mut program: Program,
        entry: &str,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        let module = program
            .module(entry)
            .ok_or_else(|| invalid("missing Platform entry"))?;
        let plan_len = module.statement_count();
        let (host, proof, info) = self.admit_platform(module)?;
        let options = std::mem::take(&mut self.platform_options);
        program.set_optimized(options.optimized);
        if let Some(passes) = options.passes {
            program.set_optimizations(passes);
        }
        program.set_executor(options.backend);
        let mut session = Box::new(Session {
            program,
            entry: entry.into(),
            state: State::default(),
            host,
            proof,
            outputs: vec![],
            result: None,
            plan_len,
        });
        session.evaluate(self, None)?;
        let initial_value = session
            .result
            .and_then(|id| session.outputs.get(id.get() as usize))
            .and_then(|(_, v)| v.clone())
            .unwrap_or_else(RuntimeValueSnapshot::empty);
        self.program_execution_info = info.clone();
        // Acceptance precedes delivery. Even a failed dispatch leaves the
        // successor and the ordered outbox installed.
        let delivery = session.dispatch(self);
        self.active_program = ActiveProgramExecution::Platform(session);
        delivery?;
        Ok(RuntimeProgramLoadOutcome {
            route: info.route,
            initial_value,
            info,
        })
    }

    pub(super) fn step_platform(&mut self) -> MResult<()> {
        let ActiveProgramExecution::Platform(session) = &self.active_program else {
            unreachable!()
        };
        if !session
            .program
            .module(&session.entry)
            .is_some_and(|m| m.has_handler("tick"))
        {
            session.require_drained()?;
            return Err(super::unsupported_route(
                "the reference evaluator can only step an explicit tick handler",
            ));
        }
        self.trigger_platform("tick")
    }

    pub fn trigger_platform(&mut self, event: &str) -> MResult<()> {
        self.with_platform(|session, runtime| {
            let evaluation = runtime
                .config
                .limits
                .resident_limits()
                .with(|| session.evaluate(runtime, Some(event)));
            let info = &mut runtime.program_execution_info;
            if let Err(error) = evaluation {
                info.resident_rejected_turns = info.resident_rejected_turns.saturating_add(1);
                return Err(error);
            }
            info.resident_accepted_turns = info.resident_accepted_turns.saturating_add(1);
            session.dispatch(runtime)
        })
    }

    pub(super) fn retry_platform(&mut self) -> MResult<()> {
        self.with_platform(Session::dispatch)
    }

    fn with_platform(
        &mut self,
        run: impl FnOnce(&mut Session, &mut Self) -> MResult<()>,
    ) -> MResult<()> {
        if !matches!(self.active_program, ActiveProgramExecution::Platform(_)) {
            return Err(invalid_active_program(
                "requires an active Platform source program",
            ));
        }
        let ActiveProgramExecution::Platform(mut session) =
            std::mem::take(&mut self.active_program)
        else {
            unreachable!()
        };
        let result = run(&mut session, self);
        self.active_program = ActiveProgramExecution::Platform(session);
        result
    }
}

#[cfg(test)]
mod tests;
