//! The compact compiler's selected implementation choices.
use super::compilation_inputs::CompilationInputs;
use crate::native_artifact::{NativeCompileError, compiler::backend};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum CompileWorkers {
    Serial,
    One,
    Two,
    Three,
    Four,
}

impl CompileWorkers {
    pub fn count(self) -> usize {
        match self {
            Self::Serial => 0,
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum FinalCleanupSchedule {
    Disabled,
    Ordered,
    Routes,
    BatchedRoutes,
    LeanRoutes,
    Full,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum CleanupVerification {
    Separate,
    Combined,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum FunctionAlignment {
    BackendDefault,
    Bytes16,
    Bytes32,
    Bytes64,
    Bytes128,
}

impl FunctionAlignment {
    pub fn minimum_log2_flag(self) -> Option<&'static str> {
        match self {
            Self::BackendDefault => None,
            Self::Bytes16 => Some("4"),
            Self::Bytes32 => Some("5"),
            Self::Bytes64 => Some("6"),
            Self::Bytes128 => Some("7"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum PhaseBodySharing {
    Disabled,
    IdenticalBodies,
    IdenticalBodiesWithRelocations,
}

impl CompilationInputs {
    pub fn compile_workers(&self) -> CompileWorkers {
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
        if self.var_os("MECH_COMPACT_VERIFY_CLEANUP_ONCE").is_some() {
            CleanupVerification::Combined
        } else {
            CleanupVerification::Separate
        }
    }

    pub fn function_alignment(&self) -> Result<FunctionAlignment, NativeCompileError> {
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
        self.var_os("MECH_COMPACT_REUSE_EQUIVALENT_VECTOR_IR")
            .is_some()
    }

    pub fn direct_entry_literals(&self) -> bool {
        self.var_os("MECH_COMPACT_DIRECT_ENTRY_LITERALS").is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
