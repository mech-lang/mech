//! Runtime configuration for Mech.
//!
//! This module defines scalar runtime configuration only.
//!
//! It intentionally does not select concrete implementations for storage,
//! scheduling, module resolution, event sinks, transports, allocators, clocks,
//! or capability kernels. Those should be supplied through a RuntimeBuilder
//! using traits such as:
//!
//! - MechStore
//! - ModuleResolver
//! - Scheduler
//! - CapabilityKernel
//! - EventSink
//! - Transport
//! - IdGenerator
//!
//! RuntimeConfig should remain serializable, copyable in spirit, and free of
//! host callbacks or boxed trait objects.

mod profile;
pub use profile::*;
#[cfg(feature = "runtime")]
mod spec;
#[cfg(feature = "runtime")]
pub use spec::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use mech_core::{MResult, MechError, MechErrorKind};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeConfig {
    /// Human-readable runtime name.
    pub name: String,

    /// Retention policy for resident program evidence.
    #[cfg_attr(feature = "serde", serde(default))]
    pub resident_durability: ResidentDurabilityPolicy,

    /// Execution and resource limits.
    pub limits: RuntimeLimits,

    /// Diagnostics, tracing, profiling, and debug behavior.
    pub diagnostics: DiagnosticsConfig,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            name: "runtime".to_string(),
            resident_durability: ResidentDurabilityPolicy::default(),
            limits: RuntimeLimits::default(),
            diagnostics: DiagnosticsConfig::default(),
        }
    }
}

impl RuntimeConfig {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn with_limits(mut self, limits: RuntimeLimits) -> Self {
        self.limits = limits;
        self
    }

    pub fn with_resident_durability(
        mut self,
        resident_durability: ResidentDurabilityPolicy,
    ) -> Self {
        self.resident_durability = resident_durability;
        self
    }

    pub fn with_diagnostics(mut self, diagnostics: DiagnosticsConfig) -> Self {
        self.diagnostics = diagnostics;
        self
    }

    pub fn validate(&self) -> MResult<()> {
        self.limits.validate()?;
        Ok(())
    }

    pub fn apply_patch(mut self, patch: &crate::RuntimeConfigPatch) -> MResult<Self> {
        if let Some(name) = &patch.name {
            self.name = name.clone();
        }

        if let Some(value) = patch.resident_durability {
            self.resident_durability = value;
        }

        if let Some(value) = patch.limits.max_steps_per_turn {
            self.limits.max_steps_per_turn = Some(value);
        }
        if let Some(value) = patch.limits.max_output_elements {
            self.limits.max_output_elements = Some(value);
        }
        if let Some(value) = patch.limits.max_retained_nodes {
            self.limits.max_retained_nodes = Some(value);
        }
        if let Some(value) = patch.limits.max_output_bytes {
            self.limits.max_output_bytes = Some(value);
        }
        if let Some(value) = patch.limits.max_cloned_bytes {
            self.limits.max_cloned_bytes = Some(value);
        }
        if let Some(value) = patch.limits.max_temporary_bytes {
            self.limits.max_temporary_bytes = Some(value);
        }
        if let Some(value) = patch.limits.max_compute_work {
            self.limits.max_compute_work = Some(value);
        }
        if let Some(value) = patch.limits.max_comparison_work {
            self.limits.max_comparison_work = Some(value);
        }
        if let Some(value) = patch.limits.max_turn_duration_ms {
            self.limits.max_turn_duration_ms = Some(value);
        }
        if let Some(value) = patch.limits.max_memory_bytes {
            self.limits.max_memory_bytes = Some(value);
        }
        if let Some(value) = patch.limits.max_tasks {
            self.limits.max_tasks = Some(value);
        }
        if let Some(value) = patch.limits.max_actors {
            self.limits.max_actors = Some(value);
        }
        if let Some(value) = patch.limits.max_actor_mailbox_len {
            self.limits.max_actor_mailbox_len = Some(value);
        }
        if let Some(value) = patch.limits.max_source_bytes {
            self.limits.max_source_bytes = Some(value);
        }
        if let Some(value) = patch.limits.max_in_memory_events {
            self.limits.max_in_memory_events = Some(value);
        }

        if let Some(value) = patch.diagnostics.trace_enabled {
            self.diagnostics.trace_enabled = value;
        }
        if let Some(value) = patch.diagnostics.profile_enabled {
            self.diagnostics.profile_enabled = value;
        }
        if let Some(value) = patch.diagnostics.debug_enabled {
            self.diagnostics.debug_enabled = value;
        }
        if let Some(value) = &patch.diagnostics.log_level {
            self.diagnostics.log_level = match value.as_str() {
                "error" => LogLevel::Error,
                "warn" => LogLevel::Warn,
                "info" => LogLevel::Info,
                "debug" => LogLevel::Debug,
                "trace" => LogLevel::Trace,
                other => {
                    return Err(MechError::new(
                        InvalidRuntimeConfigValue {
                            field: "runtime.diagnostics.log-level",
                            reason: format!("unknown log level `{other}`"),
                        },
                        None,
                    ));
                }
            };
        }

        self.validate()?;
        Ok(self)
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResidentDurabilityPolicy {
    #[default]
    Volatile,
    Retained,
    AsynchronousDurable,
    SynchronousDurable,
    ReplicatedDurable,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeLimits {
    /// Default maximum interpreter steps per task or actor turn.
    ///
    /// None means no explicit step limit.
    pub max_steps_per_turn: Option<u64>,

    /// Maximum logical elements in a resident operation's output.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub max_output_elements: Option<u64>,
    /// Maximum simultaneously live nodes admitted by a resident operation.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub max_retained_nodes: Option<u64>,
    /// Maximum size of a resident operation's output, in bytes.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub max_output_bytes: Option<u64>,
    /// Maximum bytes a resident operation may clone.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub max_cloned_bytes: Option<u64>,
    /// Maximum temporary workspace admitted by a resident operation, in bytes.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub max_temporary_bytes: Option<u64>,

    /// Resident work policy. Omitted entries use the resident target defaults.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub max_compute_work: Option<u64>,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub max_comparison_work: Option<u64>,

    /// Default maximum wall-clock time per task or actor turn, in milliseconds.
    ///
    /// None means no explicit wall-clock limit.
    pub max_turn_duration_ms: Option<u64>,

    /// Memory budget for runtime-managed allocations, in bytes.
    ///
    /// Resident activation, replacement, and turns share one aggregate account
    /// for admitted backing and payload capacity. It includes String growth,
    /// canonical ownership, captured input/state/effect copies, and temporary
    /// staging before materialization. Old and candidate owners coexist under
    /// the same ceiling; exported canonical values retain their charge until
    /// their last owning clone is dropped. Operation output/work limits remain
    /// separate and unchanged.
    ///
    /// The same value remains the default context byte budget. Independently
    /// constructed runtimes have independent accounts. This is not a process
    /// RSS limit or a ceiling on compiler or caller-owned allocations. None
    /// leaves the aggregate ceiling unconfigured; no default host quota is
    /// installed.
    pub max_memory_bytes: Option<u64>,

    /// Maximum number of tasks allowed to exist at once.
    pub max_tasks: Option<u64>,

    /// Maximum number of actors allowed to exist at once.
    pub max_actors: Option<u64>,

    /// Maximum queued messages per actor.
    pub max_actor_mailbox_len: Option<u64>,

    /// Maximum bytes accepted for one source/module.
    pub max_source_bytes: Option<u64>,

    /// Maximum runtime events retained in memory.
    ///
    /// Durable event retention is a store concern, not a config enum here.
    pub max_in_memory_events: Option<u64>,
}

impl Default for RuntimeLimits {
    fn default() -> Self {
        Self {
            max_steps_per_turn: Some(10_000),
            max_output_elements: None,
            max_retained_nodes: None,
            max_output_bytes: None,
            max_cloned_bytes: None,
            max_temporary_bytes: None,
            max_compute_work: None,
            max_comparison_work: None,
            max_turn_duration_ms: Some(1_000),
            max_memory_bytes: None,
            max_tasks: Some(10_000),
            max_actors: Some(10_000),
            max_actor_mailbox_len: Some(10_000),
            max_source_bytes: Some(10 * 1024 * 1024),
            max_in_memory_events: Some(100_000),
        }
    }
}

impl RuntimeLimits {
    #[cfg(feature = "resident-routing")]
    pub(crate) fn resident_limits(&self) -> mech_engine::resident::ResidentExecutionLimits {
        use mech_engine::resident::{ResidentExecutionLimits, ResidentWorkLimits};
        let defaults = ResidentExecutionLimits::DEFAULT;
        ResidentExecutionLimits {
            work: ResidentWorkLimits {
                compute: self.max_compute_work.unwrap_or(defaults.work.compute),
                comparison: self.max_comparison_work.unwrap_or(defaults.work.comparison),
            },
            output_elements: self.max_output_elements.unwrap_or(defaults.output_elements),
            retained_nodes: self.max_retained_nodes.unwrap_or(defaults.retained_nodes),
            output_bytes: self.max_output_bytes.unwrap_or(defaults.output_bytes),
            cloned_bytes: self.max_cloned_bytes.unwrap_or(defaults.cloned_bytes),
            temporary_bytes: self.max_temporary_bytes.unwrap_or(defaults.temporary_bytes),
        }
    }

    /// Unbounded limits for trusted local use.
    ///
    /// This is not suitable for untrusted plugins, network-loaded code,
    /// multi-tenant runtimes, or user-submitted scripts.
    pub fn trusted() -> Self {
        Self {
            max_steps_per_turn: None,
            max_output_elements: Some(u64::MAX),
            max_retained_nodes: Some(u64::MAX),
            max_output_bytes: Some(u64::MAX),
            max_cloned_bytes: Some(u64::MAX),
            max_temporary_bytes: Some(u64::MAX),
            max_compute_work: Some(u64::MAX),
            max_comparison_work: Some(u64::MAX),
            max_turn_duration_ms: None,
            max_memory_bytes: None,
            max_tasks: None,
            max_actors: None,
            max_actor_mailbox_len: None,
            max_source_bytes: None,
            max_in_memory_events: None,
        }
    }

    pub fn validate(&self) -> MResult<()> {
        require_nonzero_opt("limits.max_steps_per_turn", self.max_steps_per_turn)?;
        self.max_steps_per_turn_as_usize()?;
        require_nonzero_opt("limits.max_turn_duration_ms", self.max_turn_duration_ms)?;
        require_nonzero_opt("limits.max_memory_bytes", self.max_memory_bytes)?;
        require_nonzero_opt("limits.max_tasks", self.max_tasks)?;
        require_nonzero_opt("limits.max_actors", self.max_actors)?;
        require_nonzero_opt("limits.max_actor_mailbox_len", self.max_actor_mailbox_len)?;
        require_nonzero_opt("limits.max_source_bytes", self.max_source_bytes)?;
        require_nonzero_opt("limits.max_in_memory_events", self.max_in_memory_events)?;
        Ok(())
    }

    /// Returns the interpreter step limit in its native counter type.
    ///
    /// A missing limit uses the 10,000-round fallback. An explicitly unlimited
    /// policy uses the largest counter supported by the execution target.
    pub fn max_steps_per_turn_as_usize(&self) -> MResult<usize> {
        match self.max_steps_per_turn {
            Some(u64::MAX) => Ok(usize::MAX),
            Some(value) => usize::try_from(value).map_err(|_| {
                MechError::new(
                    InvalidRuntimeConfigValue {
                        field: "limits.max_steps_per_turn",
                        reason: "must fit the target architecture".to_string(),
                    },
                    None,
                )
            }),
            None => Ok(10_000),
        }
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticsConfig {
    /// Whether interpreter/runtime tracing is enabled.
    pub trace_enabled: bool,

    /// Whether profiling is enabled.
    pub profile_enabled: bool,

    /// Whether debug diagnostics are enabled.
    pub debug_enabled: bool,

    /// Whether to include verbose event data in diagnostics.
    pub log_level: LogLevel,
}

impl Default for DiagnosticsConfig {
    fn default() -> Self {
        Self {
            trace_enabled: false,
            profile_enabled: false,
            debug_enabled: false,
            log_level: LogLevel::Info,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InvalidRuntimeConfigValue {
    pub field: &'static str,
    pub reason: String,
}

impl MechErrorKind for InvalidRuntimeConfigValue {
    fn name(&self) -> &str {
        "InvalidRuntimeConfigValue"
    }

    fn message(&self) -> String {
        format!(
            "Invalid runtime config field `{}`: {}",
            self.field, self.reason
        )
    }
}

#[derive(Debug, Clone)]
pub struct InvalidRuntimeConfigError {
    pub field: &'static str,
    pub reason: &'static str,
}

impl MechErrorKind for InvalidRuntimeConfigError {
    fn name(&self) -> &str {
        "InvalidRuntimeConfig"
    }
    fn message(&self) -> String {
        format!(
            "Invalid runtime config field `{}`: {}",
            self.field, self.reason
        )
    }
}

fn require_nonzero_opt(field: &'static str, value: Option<u64>) -> MResult<()> {
    if matches!(value, Some(0)) {
        return Err(MechError::new(
            InvalidRuntimeConfigError {
                field,
                reason: "must be greater than zero",
            },
            None,
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        let config = RuntimeConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn trusted_limits_are_unbounded() {
        let limits = RuntimeLimits::trusted();

        assert_eq!(limits.max_steps_per_turn, None);
        assert_eq!(limits.max_turn_duration_ms, None);
        assert_eq!(limits.max_memory_bytes, None);
    }

    #[cfg(all(feature = "source", feature = "resident-routing"))]
    #[test]
    fn resident_work_policy_accepts_unlimited_and_independent_finite_values() {
        let parsed = crate::parse_config_document(
            "limits",
            r#"config := {runtime: {limits: {max-steps-per-turn: "unlimited" max-compute-work: "unlimited" max-comparison-work: 7 max-output-elements: "unlimited" max-retained-nodes: 37 max-output-bytes: 23 max-cloned-bytes: "unlimited" max-temporary-bytes: 64 max-turn-duration-ms: "unlimited"}}}"#,
            Default::default(),
        )
        .unwrap();
        let config = RuntimeConfig::default()
            .apply_patch(&parsed.runtime)
            .unwrap();
        assert_eq!(
            config.limits.max_steps_per_turn_as_usize().unwrap(),
            usize::MAX
        );
        assert_eq!(config.limits.resident_limits().work.compute, u64::MAX);
        assert_eq!(config.limits.resident_limits().work.comparison, 7);
        assert_eq!(config.limits.resident_limits().output_elements, u64::MAX);
        assert_eq!(config.limits.resident_limits().retained_nodes, 37);
        assert_eq!(config.limits.resident_limits().output_bytes, 23);
        assert_eq!(config.limits.resident_limits().cloned_bytes, u64::MAX);
        assert_eq!(config.limits.resident_limits().temporary_bytes, 64);
        assert_eq!(config.limits.max_turn_duration_ms, Some(u64::MAX));
        assert_eq!(
            RuntimeLimits::default().resident_limits(),
            mech_engine::resident::ResidentExecutionLimits::DEFAULT
        );
    }

    #[test]
    fn zero_limit_is_invalid() {
        let mut config = RuntimeConfig::default();
        config.limits.max_steps_per_turn = Some(0);

        assert!(config.validate().is_err());
    }

    #[test]
    fn step_limit_must_fit_the_target_architecture() {
        let mut config = RuntimeConfig::default();
        let target_max = u64::try_from(usize::MAX).unwrap();

        config.limits.max_steps_per_turn = Some(target_max);
        assert!(config.validate().is_ok());

        if let Some(too_large) = target_max.checked_add(1) {
            config.limits.max_steps_per_turn = Some(too_large);
            assert!(config.validate().is_err());
        }
    }

    #[test]
    fn missing_step_limit_uses_existing_fallback() {
        let mut limits = RuntimeLimits::default();
        limits.max_steps_per_turn = None;

        assert_eq!(limits.max_steps_per_turn_as_usize().unwrap(), 10_000);
    }
}
