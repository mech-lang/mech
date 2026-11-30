//! The compact compiler's selected implementation choices.
use super::compilation_inputs::CompilationInputs;
use crate::native_artifact::{NativeCompileError, compiler::backend, identity::transcript::bytes};
use sha2::{Digest, Sha256};

/// Configured worker budget for the experimental compact diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompileWorkers {
    Serial,
    One,
    Two,
    Three,
    Four,
}

impl CompileWorkers {
    pub(in crate::native_artifact) fn count(self) -> usize {
        match self {
            Self::Serial => 0,
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
}

/// Requested final cleanup schedule for the experimental compact diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalCleanupSchedule {
    Disabled,
    Ordered,
    Routes,
    BatchedRoutes,
    LeanRoutes,
    Full,
}

/// Verification schedule for enabled structural cleanup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CleanupVerification {
    Separate,
    Combined,
}

/// Minimum function alignment requested on applicable compact targets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FunctionAlignment {
    BackendDefault,
    Bytes16,
    Bytes32,
    Bytes64,
    Bytes128,
}

impl FunctionAlignment {
    pub(in crate::native_artifact) fn minimum_log2_flag(self) -> Option<&'static str> {
        match self {
            Self::BackendDefault => None,
            Self::Bytes16 => Some("4"),
            Self::Bytes32 => Some("5"),
            Self::Bytes64 => Some("6"),
            Self::Bytes128 => Some("7"),
        }
    }
}

/// Body sharing requested for eligible compact numeric definitions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PhaseBodySharing {
    Disabled,
    IdenticalBodies,
    IdenticalBodiesWithRelocations,
}

/// Overrides for the experimental compact diagnostic configuration.
///
/// An unset field inherits the captured legacy setting. Requests remain
/// subject to the compiler's target, observation, proof and applicability checks.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CompactCompilationPolicy {
    pub workers: Option<CompileWorkers>,
    pub final_cleanup: Option<FinalCleanupSchedule>,
    pub cleanup_verification: Option<CleanupVerification>,
    pub function_alignment: Option<FunctionAlignment>,
    pub phase_body_sharing: Option<PhaseBodySharing>,
    pub reuse_equivalent_vector_ir: Option<bool>,
    pub direct_entry_literals: Option<bool>,
}

impl CompactCompilationPolicy {
    pub(in crate::native_artifact) fn report_identity(self) -> ([u8; 32], serde_json::Value) {
        let Self {
            workers,
            final_cleanup,
            cleanup_verification,
            function_alignment,
            phase_body_sharing,
            reuse_equivalent_vector_ir,
            direct_entry_literals,
        } = self;
        let workers = workers.map(|mode| match mode {
            CompileWorkers::Serial => (1, "serial"),
            CompileWorkers::One => (2, "one"),
            CompileWorkers::Two => (3, "two"),
            CompileWorkers::Three => (4, "three"),
            CompileWorkers::Four => (5, "four"),
        });
        let final_cleanup = final_cleanup.map(|mode| match mode {
            FinalCleanupSchedule::Disabled => (1, "disabled"),
            FinalCleanupSchedule::Ordered => (2, "ordered"),
            FinalCleanupSchedule::Routes => (3, "routes"),
            FinalCleanupSchedule::BatchedRoutes => (4, "batched_routes"),
            FinalCleanupSchedule::LeanRoutes => (5, "lean_routes"),
            FinalCleanupSchedule::Full => (6, "full"),
        });
        let cleanup_verification = cleanup_verification.map(|mode| match mode {
            CleanupVerification::Separate => (1, "separate"),
            CleanupVerification::Combined => (2, "combined"),
        });
        let function_alignment = function_alignment.map(|mode| match mode {
            FunctionAlignment::BackendDefault => (1, "backend_default"),
            FunctionAlignment::Bytes16 => (2, "bytes_16"),
            FunctionAlignment::Bytes32 => (3, "bytes_32"),
            FunctionAlignment::Bytes64 => (4, "bytes_64"),
            FunctionAlignment::Bytes128 => (5, "bytes_128"),
        });
        let phase_body_sharing = phase_body_sharing.map(|mode| match mode {
            PhaseBodySharing::Disabled => (1, "disabled"),
            PhaseBodySharing::IdenticalBodies => (2, "identical_bodies"),
            PhaseBodySharing::IdenticalBodiesWithRelocations => {
                (3, "identical_bodies_with_relocations")
            }
        });
        let boolean_tag = |enabled| if enabled { 2 } else { 1 };
        let mut hash = Sha256::new();
        bytes(&mut hash, b"mech-compact-policy-v1");
        for tag in [
            workers.map_or(0, |(tag, _)| tag),
            final_cleanup.map_or(0, |(tag, _)| tag),
            cleanup_verification.map_or(0, |(tag, _)| tag),
            function_alignment.map_or(0, |(tag, _)| tag),
            phase_body_sharing.map_or(0, |(tag, _)| tag),
            reuse_equivalent_vector_ir.map_or(0, boolean_tag),
            direct_entry_literals.map_or(0, boolean_tag),
        ] {
            bytes(&mut hash, &[tag]);
        }
        let requested = serde_json::json!({
            "workers": workers.map(|(_, name)| name),
            "final_cleanup": final_cleanup.map(|(_, name)| name),
            "cleanup_verification": cleanup_verification.map(|(_, name)| name),
            "function_alignment": function_alignment.map(|(_, name)| name),
            "phase_body_sharing": phase_body_sharing.map(|(_, name)| name),
            "reuse_equivalent_vector_ir": reuse_equivalent_vector_ir,
            "direct_entry_literals": direct_entry_literals,
        });
        (hash.finalize().into(), requested)
    }
}

impl CompilationInputs {
    pub fn compile_workers(&self) -> CompileWorkers {
        if let Some(workers) = self.compact_policy().workers {
            return workers;
        }
        let count = self
            .var("MECH_COMPACT_COMPILE_THREADS")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(0);
        match count {
            0 => CompileWorkers::Serial,
            1 => CompileWorkers::One,
            2 => CompileWorkers::Two,
            3 => CompileWorkers::Three,
            _ => CompileWorkers::Four,
        }
    }

    pub fn final_cleanup(&self) -> FinalCleanupSchedule {
        if let Some(schedule) = self.compact_policy().final_cleanup {
            return schedule;
        }
        match self.var_os("MECH_COMPACT_FINISH_CFG_CLEANUP").as_deref() {
            None => FinalCleanupSchedule::Disabled,
            Some(mode) if mode == "ordered" => FinalCleanupSchedule::Ordered,
            Some(mode) if mode == "routes" => FinalCleanupSchedule::Routes,
            Some(mode) if mode == "batched-routes" => FinalCleanupSchedule::BatchedRoutes,
            Some(mode) if mode == "lean-routes" => FinalCleanupSchedule::LeanRoutes,
            Some(_) => FinalCleanupSchedule::Full,
        }
    }

    pub fn cleanup_verification(&self) -> CleanupVerification {
        if let Some(verification) = self.compact_policy().cleanup_verification {
            return verification;
        }
        if self.var_os("MECH_COMPACT_VERIFY_CLEANUP_ONCE").is_some() {
            CleanupVerification::Combined
        } else {
            CleanupVerification::Separate
        }
    }

    pub fn function_alignment(&self) -> Result<FunctionAlignment, NativeCompileError> {
        if let Some(alignment) = self.compact_policy().function_alignment {
            return Ok(alignment);
        }
        match self.var("MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2").as_deref() {
            Err(_) => Ok(FunctionAlignment::BackendDefault),
            Ok("4") => Ok(FunctionAlignment::Bytes16),
            Ok("5") => Ok(FunctionAlignment::Bytes32),
            Ok("6") => Ok(FunctionAlignment::Bytes64),
            Ok("7") => Ok(FunctionAlignment::Bytes128),
            Ok(_) => Err(backend(
                "compact function alignment must be 16, 32, 64 or 128 bytes",
            )),
        }
    }

    pub fn phase_body_sharing(&self) -> PhaseBodySharing {
        if let Some(sharing) = self.compact_policy().phase_body_sharing {
            return sharing;
        }
        if self.var_os("MECH_COMPACT_SHARE_PHASE_BODIES").is_none() {
            PhaseBodySharing::Disabled
        } else if self
            .var_os("MECH_COMPACT_SHARE_PHASE_RELOCATIONS")
            .is_some()
        {
            PhaseBodySharing::IdenticalBodiesWithRelocations
        } else {
            PhaseBodySharing::IdenticalBodies
        }
    }

    pub fn reuse_equivalent_vector_ir(&self) -> bool {
        self.compact_policy()
            .reuse_equivalent_vector_ir
            .unwrap_or_else(|| {
                self.var_os("MECH_COMPACT_REUSE_EQUIVALENT_VECTOR_IR")
                    .is_some()
            })
    }

    pub fn direct_entry_literals(&self) -> bool {
        self.compact_policy()
            .direct_entry_literals
            .unwrap_or_else(|| self.var_os("MECH_COMPACT_DIRECT_ENTRY_LITERALS").is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_identity_uses_the_canonical_tags_and_names() {
        use crate::native_artifact::identity::hex;
        let request = CompactCompilationPolicy {
            workers: Some(CompileWorkers::Three),
            final_cleanup: Some(FinalCleanupSchedule::LeanRoutes),
            cleanup_verification: Some(CleanupVerification::Combined),
            function_alignment: Some(FunctionAlignment::Bytes32),
            phase_body_sharing: Some(PhaseBodySharing::Disabled),
            reuse_equivalent_vector_ir: Some(true),
            direct_entry_literals: Some(false),
        };
        let (digest, fields) = request.report_identity();
        // Length-prefixed domain followed by the seven tags [4, 5, 2, 3, 1, 2, 1].
        assert_eq!(
            hex(&digest),
            "d5aa81dc7df679e6d473ed2f95adc1aa1c48dd9128cdc1178bf97b8667c30a27"
        );
        assert_eq!(
            fields,
            serde_json::json!({
                "workers": "three",
                "final_cleanup": "lean_routes",
                "cleanup_verification": "combined",
                "function_alignment": "bytes_32",
                "phase_body_sharing": "disabled",
                "reuse_equivalent_vector_ir": true,
                "direct_entry_literals": false,
            })
        );
    }

    fn capture(values: &[(&str, &str)]) -> CompilationInputs {
        CompilationInputs::capture(
            values
                .iter()
                .map(|&(key, value)| (key.into(), value.into())),
        )
    }

    #[test]
    fn workers_preserve_usize_parsing_and_cap() {
        use CompileWorkers::*;
        assert_eq!(capture(&[]).compile_workers(), Serial);
        let overflow = format!("{}0", usize::MAX);
        for (raw, expected) in [
            ("0", Serial),
            ("", Serial),
            ("-1", Serial),
            (" 2", Serial),
            (&overflow, Serial),
            ("1", One),
            ("+2", Two),
            ("3", Three),
            ("4", Four),
            ("99", Four),
        ] {
            let workers = capture(&[("MECH_COMPACT_COMPILE_THREADS", raw)]).compile_workers();
            assert_eq!(workers, expected, "{raw:?}");
        }
    }

    #[test]
    fn final_schedule_preserves_exact_legacy_os_modes() {
        use FinalCleanupSchedule::*;
        assert_eq!(capture(&[]).final_cleanup(), Disabled);
        for (raw, expected) in [
            ("ordered", Ordered),
            ("routes", Routes),
            ("batched-routes", BatchedRoutes),
            ("lean-routes", LeanRoutes),
            ("", Full),
            ("routes ", Full),
            ("ORDERED", Full),
            ("unexpected", Full),
        ] {
            assert_eq!(
                capture(&[("MECH_COMPACT_FINISH_CFG_CLEANUP", raw)]).final_cleanup(),
                expected,
            );
        }
    }

    #[test]
    fn alignment_recognizes_only_the_existing_flags() {
        use FunctionAlignment::*;
        assert_eq!(capture(&[]).function_alignment().unwrap(), BackendDefault);
        for (raw, expected) in [
            ("4", Bytes16),
            ("5", Bytes32),
            ("6", Bytes64),
            ("7", Bytes128),
        ] {
            let alignment = capture(&[("MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2", raw)])
                .function_alignment()
                .unwrap();
            assert_eq!(alignment, expected);
            assert_eq!(alignment.minimum_log2_flag(), Some(raw));
        }
        for raw in ["", "04", "+5", "8"] {
            let error = capture(&[("MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2", raw)])
                .function_alignment()
                .unwrap_err();
            assert_eq!(
                error,
                backend("compact function alignment must be 16, 32, 64 or 128 bytes")
            );
        }
    }

    #[test]
    fn legacy_switches_use_presence_and_relocations_require_body_sharing() {
        let bodies = ("MECH_COMPACT_SHARE_PHASE_BODIES", "0");
        let relocs = ("MECH_COMPACT_SHARE_PHASE_RELOCATIONS", "");
        let switches = [
            ("MECH_COMPACT_VERIFY_CLEANUP_ONCE", ""),
            ("MECH_COMPACT_REUSE_EQUIVALENT_VECTOR_IR", "0"),
            ("MECH_COMPACT_DIRECT_ENTRY_LITERALS", "false"),
        ];
        let absent = capture(&[]);
        assert_eq!(absent.cleanup_verification(), CleanupVerification::Separate);
        assert!(!absent.reuse_equivalent_vector_ir());
        assert!(!absent.direct_entry_literals());
        let present = capture(&switches);
        assert_eq!(
            present.cleanup_verification(),
            CleanupVerification::Combined
        );
        assert!(present.reuse_equivalent_vector_ir());
        assert!(present.direct_entry_literals());
        assert_eq!(
            capture(&[relocs]).phase_body_sharing(),
            PhaseBodySharing::Disabled
        );
        assert_eq!(
            capture(&[bodies]).phase_body_sharing(),
            PhaseBodySharing::IdenticalBodies
        );
        assert_eq!(
            capture(&[bodies, relocs]).phase_body_sharing(),
            PhaseBodySharing::IdenticalBodiesWithRelocations,
        );
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn non_unicode_values_follow_each_legacy_rule() {
        use std::ffi::OsString;
        #[cfg(unix)]
        let raw = {
            use std::os::unix::ffi::OsStringExt;
            OsString::from_vec(vec![0xff])
        };
        #[cfg(windows)]
        let raw = {
            use std::os::windows::ffi::OsStringExt;
            OsString::from_wide(&[0xd800])
        };
        let inputs = CompilationInputs::capture(
            [
                "MECH_COMPACT_COMPILE_THREADS",
                "MECH_COMPACT_FINISH_CFG_CLEANUP",
                "MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2",
                "MECH_COMPACT_VERIFY_CLEANUP_ONCE",
            ]
            .map(|key| (key.into(), raw.clone())),
        );
        assert_eq!(inputs.compile_workers(), CompileWorkers::Serial);
        assert_eq!(inputs.final_cleanup(), FinalCleanupSchedule::Full);
        assert_eq!(
            inputs.function_alignment().unwrap(),
            FunctionAlignment::BackendDefault
        );
        assert_eq!(inputs.cleanup_verification(), CleanupVerification::Combined);
    }
}
