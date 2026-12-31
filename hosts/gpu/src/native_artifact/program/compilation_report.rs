//! Optional host measurements for the compact compiler diagnostic.
use super::compact::profile_inputs::SelectedProfiles;
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use crate::native_artifact::codegen::compilation_policy::CompactCompilationPolicy;
use crate::native_artifact::codegen::route_work::RouteWorkCollector;
use crate::native_artifact::identity::{hex, transcript::bytes};
use cranelift_codegen::isa::TargetIsa;
use cranelift_object::ObjectProduct;
use sha2::{Digest, Sha256};
use std::time::Instant;

#[cfg(test)]
#[path = "compilation_report_tests.rs"]
mod tests;

/// Opaque inputs for an experimental native diagnostic compilation.
#[doc(hidden)]
#[derive(Clone)]
pub struct NativeCompilerConfiguration(pub(super) CompilationInputs);

impl NativeCompilerConfiguration {
    /// Request a guarded specialization for logical shapes known by the caller.
    /// This supplies no input values and does not remove the ordinary entry.
    pub fn with_matrix_input_shapes(
        self, shapes: impl IntoIterator<Item = (String, [u64; 2])>,
    ) -> Self {
        Self(self.0.with_matrix_shapes(shapes))
    }

    /// Capture the current legacy settings once.
    pub fn from_legacy_environment() -> Self {
        Self(CompilationInputs::legacy())
    }

    /// Capture explicit native settings once.
    pub fn capture(
        values: impl IntoIterator<Item = (std::ffi::OsString, std::ffi::OsString)>,
    ) -> Self {
        Self(CompilationInputs::capture(values))
    }

    /// Replace the experimental compact policy requests for this configuration.
    /// Unset fields inherit its captured legacy settings.
    pub fn with_compact_policy(self, policy: CompactCompilationPolicy) -> Self {
        Self(self.0.with_compact_policy(policy))
    }
}

/// Optional measurements alongside the existing compact native artifact.
#[doc(hidden)]
#[derive(Default)]
pub struct NativeCompilationReport {
    source_revision: Option<String>,
    inputs: Option<serde_json::Value>,
    target: Option<String>,
    flags: Vec<(&'static str, String)>,
    phase_observer: bool,
    workers: Option<usize>,
    active_attempt: Option<usize>,
    stages: Vec<serde_json::Value>,
    attempts: Vec<serde_json::Value>,
    sizes: Option<serde_json::Value>,
    pub(super) admission_inventory: Option<serde_json::Value>,
}

impl NativeCompilationReport {
    /// Return host measurements and the available selections from the existing descriptor.
    pub fn json(&self, metadata: &serde_json::Value) -> serde_json::Value {
        let decisions = [
            "numeric_phases",
            "word_collections",
            "word_pack_sites",
            "physical_unit",
            "cleanup",
            "overwrite_result_reuse",
            "guarded_consuming_sites",
            "seeded_histograms",
            "calls",
            "native_worker_entries",
        ];
        let selection: serde_json::Map<_, _> = decisions
            .into_iter()
            .filter_map(|name| {
                metadata
                    .get(name)
                    .map(|value| (name.to_owned(), value.clone()))
            })
            .collect();
        let mut report = serde_json::json!({
            "schema": "mech.native-compilation-report.v3",
            "source_revision": self.source_revision, "configuration": self.inputs,
            "target_triple": self.target, "backend": "cranelift", "codegen_flags": self.flags,
            "phase_observer": self.phase_observer, "compile_workers": self.workers,
            "stages": self.stages, "object_attempts": self.attempts, "object_sizes": self.sizes,
            "selection": selection, "selection_scope": "available compact descriptor decisions",
            "construction": {
                "available": false, "reason": "requires a separate construction-census run",
            },
            "peak_process_rss": {
                "available": false, "reason": "requires a process-level measurement",
            },
        });
        if let Some(inventory) = &self.admission_inventory {
            report["checked_admission_inventory"] = inventory.clone();
        }
        report
    }
}

pub(super) struct Measurements<'a>(pub Option<&'a mut NativeCompilationReport>);

impl Measurements<'_> {
    pub(super) fn begin(&mut self, source_revision: impl FnOnce() -> String, observe: bool) {
        if let Some(report) = self.0.as_deref_mut() {
            *report = NativeCompilationReport::default();
            report.source_revision = Some(source_revision());
            report.phase_observer = observe;
        }
    }

    pub(super) fn finish_inputs(
        &mut self,
        inputs: &CompilationInputs,
        selected: &SelectedProfiles,
    ) {
        let Some(report) = self.0.as_deref_mut() else {
            return;
        };
        let (raw, mut settings) = inputs.settings_report();
        let (policy, requested) = inputs.compact_policy().report_identity();
        let (resolved, rows) = selected.report_identity();
        let mut combined = Sha256::new();
        bytes(&mut combined, b"mech-native-inputs-v3");
        bytes(&mut combined, &raw);
        bytes(&mut combined, &policy);
        bytes(&mut combined, &resolved);
        settings["typed_policy"] = requested;
        settings["typed_policy_sha256"] = hex(&policy).into();
        settings["resolved_profiles_sha256"] = hex(&resolved).into();
        settings["resolved_profiles"] = rows.into();
        settings["sha256"] = hex(&combined.finalize()).into();
        settings["scope"] = "captured settings, matrix shapes, typed policy and resolved profiles".into();
        report.inputs = Some(settings);
    }

    pub(super) fn stage<T>(&mut self, name: &'static str, work: impl FnOnce() -> T) -> T {
        let start = self.0.as_ref().map(|_| Instant::now());
        let result = work();
        if let (Some(report), Some(start)) = (&mut self.0, start) {
            report.stages.push(serde_json::json!({
                "stage": name, "attempt": report.active_attempt, "elapsed_ns": start.elapsed().as_nanos() as u64,
            }));
        }
        result
    }

    pub(super) fn start_attempt(&mut self, direct_literals: bool) {
        if let Some(report) = &mut self.0 {
            report.active_attempt = Some(report.attempts.len());
            report
                .attempts
                .push(serde_json::json!({"direct_entry_literals": direct_literals}));
        }
    }

    pub(super) fn route_collector(&self) -> Option<RouteWorkCollector> {
        self.0.as_ref().map(|_| RouteWorkCollector::new())
    }

    pub(super) fn record_route_work(&mut self, work: Option<&RouteWorkCollector>) {
        if let Some(work) = work
            && let Some(report) = &mut self.0
            && let Some(attempt) = report.active_attempt
        {
            report.attempts[attempt]["route_sequence_work"] = work.json();
        }
    }

    pub(super) fn checked_resources(&mut self) -> Option<&mut serde_json::Value> {
        let report = self.0.as_deref_mut()?;
        let index = report.active_attempt?;
        Some(&mut report.attempts[index]["checked_resources"])
    }

    pub(super) fn finish_attempt<T>(
        &mut self,
        result: &Result<T, crate::native_artifact::NativeCompileError>,
    ) {
        if let Some(report) = &mut self.0
            && let Some(at) = report.active_attempt.take()
        {
            let row = &mut report.attempts[at];
            row["status"] = serde_json::json!(if result.is_ok() { "emitted" } else { "failed" });
            if let Err(error) = result {
                row["error"] = serde_json::json!(error.to_string());
            }
        }
    }

    pub(super) fn module(
        &mut self,
        isa: &dyn TargetIsa,
        flags: &[(&'static str, &str)],
        workers: usize,
    ) {
        if let Some(report) = &mut self.0 {
            report.target = Some(isa.triple().to_string());
            report.flags = flags
                .iter()
                .map(|&(key, value)| (key, value.to_owned()))
                .collect();
            report.workers = Some(workers);
        }
    }

    pub(super) fn object(&mut self, product: &ObjectProduct) -> u64 {
        // ObjectProduct has one symbol per retained definition and excludes
        // discarded candidates. Include final layout padding and inline data.
        let code: u64 = product.functions.values().flatten()
            .filter(|(_, defined)| *defined)
            .map(|(id, _)| product.object.symbol(*id).size)
            .sum();
        if let Some(report) = &mut self.0 {
            let constants: u64 = product
                .data_objects
                .values()
                .flatten()
                .filter(|(_, defined)| *defined)
                .map(|(id, _)| product.object.symbol(*id).size)
                .sum();
            report.sizes = Some(serde_json::json!({
                "function_body_bytes": code,
                "constant_data_definition_bytes": constants,
                "scope": "emitted function symbols including inline literals; compact module constant data symbols",
            }));
        }
        code
    }

    pub(super) fn object_bytes(&mut self, bytes: usize) {
        if let Some(report) = &mut self.0
            && let Some(sizes) = &mut report.sizes
        {
            sizes["object_file_bytes"] = serde_json::json!(bytes);
        }
    }
}
