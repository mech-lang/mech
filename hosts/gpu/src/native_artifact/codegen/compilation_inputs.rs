//! Captured inputs for one native compilation.
#[cfg(feature = "canonical-native-program")]
use super::compilation_policy::CompactCompilationPolicy;
use cranelift_codegen::isa::{
    Aarch64CompilationOptions, Aarch64FieldPlacement, Aarch64MaskedFields,
};
use std::{collections::BTreeMap, env::VarError, ffi::OsString, sync::Arc};
#[derive(Clone)]
pub(in crate::native_artifact) struct CompilationInputs {
    raw_settings: Arc<BTreeMap<OsString, OsString>>,
    #[cfg(feature = "canonical-native-program")]
    compact_policy: CompactCompilationPolicy,
    #[cfg(feature = "canonical-native-program")]
    matrix_shapes: Arc<BTreeMap<String, [u64; 2]>>,
}

impl CompilationInputs {
    pub fn legacy() -> Self {
        Self::capture(std::env::vars_os())
    }

    pub fn capture(values: impl IntoIterator<Item = (OsString, OsString)>) -> Self {
        let values = values.into_iter();
        // Windows environment keys are case-insensitive.
        #[cfg(windows)]
        let values = values.map(|(key, value)| (key.to_ascii_uppercase(), value));
        let values: BTreeMap<_, _> = values
            .filter(|(key, _)| key.as_encoded_bytes().starts_with(b"MECH_"))
            .collect();
        Self {
            raw_settings: Arc::new(values),
            #[cfg(feature = "canonical-native-program")]
            compact_policy: CompactCompilationPolicy::default(),
    #[cfg(feature = "canonical-native-program")]
            matrix_shapes: Arc::default(),
        }
    }

    #[cfg(feature = "canonical-native-program")]
    pub fn with_compact_policy(mut self, policy: CompactCompilationPolicy) -> Self {
        self.compact_policy = policy;
        self
    }

    #[cfg(feature = "canonical-native-program")]
    pub fn with_matrix_shapes(
        mut self, shapes: impl IntoIterator<Item = (String, [u64; 2])>,
    ) -> Self {
        self.matrix_shapes = Arc::new(shapes.into_iter().collect());
        self
    }

    #[cfg(feature = "canonical-native-program")]
    pub fn compact_policy(&self) -> CompactCompilationPolicy {
        self.compact_policy
    }

    #[cfg(feature = "canonical-native-program")]
    pub fn matrix_shape(&self, port: &str) -> Option<[u64; 2]> {
        self.matrix_shapes.get(port).copied()
    }

    pub fn var_os(&self, key: &str) -> Option<OsString> {
        self.raw_settings.get(std::ffi::OsStr::new(key)).cloned()
    }

    pub fn var(&self, key: &str) -> Result<String, VarError> {
        self.var_os(key)
            .ok_or(VarError::NotPresent)?
            .into_string()
            .map_err(VarError::NotUnicode)
    }

    #[cfg(feature = "canonical-native-program")]
    const HISTORY_FEEDBACK: &str = "MECH_COMPACT_HISTORY_FEEDBACK";

    #[cfg(feature = "canonical-native-program")]
    pub fn history_feedback(&self) -> bool {
        self.var_os(Self::HISTORY_FEEDBACK).is_some_and(|v| v == "1")
    }

    #[cfg(feature = "canonical-native-program")]
    pub fn has_diagnostic_environment(&self) -> bool {
        // An explicit feedback opt-out affects request identity only. Other
        // compact settings can be presence switches, even with a zero value.
        self.raw_settings.iter().any(|(key, value)| {
            key.as_encoded_bytes().starts_with(b"MECH_COMPACT_")
                && !(key == Self::HISTORY_FEEDBACK && value == "0")
        })
    }

    pub fn aarch64_options(&self) -> Aarch64CompilationOptions {
        let bytes = self.var("MECH_ARM64_REUSE_I8_DEFINITIONS").ok();
        let words = self.var("MECH_ARM64_REUSE_I32_ARITHMETIC").ok();
        let scaled = self.var("MECH_ARM64_FOLD_MULTIPLIED_INDICES").ok();
        let enabled = |key| self.var_os(key).is_some_and(|value| value == "1");
        let present = |key| self.var_os(key).is_some();
        Aarch64CompilationOptions {
            reuse_prefetch_bases: enabled("MECH_ARM64_REUSE_PREFETCH_BASES"),
            loop_live_ranges: present("MECH_ARM64_LOOP_LIVE_RANGES"),
            subtract_branch: present("MECH_ARM64_SUBTRACT_BRANCH"),
            subtract_immediate_branch: present("MECH_ARM64_SUBTRACT_IMMEDIATE_BRANCH"),
            inspect_spill_cache: self.var_os("MECH_INSPECT_FP_SPILL_CACHE").map(Into::into),
            reuse_i8_loads: matches!(bytes.as_deref(), Some("1" | "all" | "load")),
            reuse_i8_compares: matches!(bytes.as_deref(), Some("1" | "all" | "compare")),
            reuse_i8_booleans: enabled("MECH_ARM64_REUSE_I8_BOOLEAN_DEFINITIONS"),
            reuse_i32_add: matches!(words.as_deref(), Some("1" | "all" | "add")),
            reuse_i32_sub: matches!(words.as_deref(), Some("1" | "all" | "sub")),
            reuse_i32_mul: matches!(words.as_deref(), Some("1" | "all" | "mul")),
            reuse_i32_shifts: enabled("MECH_ARM64_REUSE_I32_SHIFTS"),
            pack_narrow_halves: enabled("MECH_ARM64_PACK_NARROW_HALVES"),
            fold_shifted_extensions: enabled("MECH_ARM64_FOLD_SHIFTED_EXTENSIONS"),
            fold_multiplied_indices: matches!(scaled.as_deref(), Some("1" | "doubled")),
            fold_doubled_indices: scaled.as_deref() == Some("doubled"),
            ccmp_shared_boolean: present("MECH_ARM64_CCMP_SHARED_BOOLEAN"),
            ccmp_branch_select: present("MECH_ARM64_CCMP_BRANCH_SELECT"),
            extract_masked_fields: enabled("MECH_ARM64_EXTRACT_MASKED_FIELDS"),
            place_masked_fields: match self.var("MECH_ARM64_PLACE_MASKED_FIELDS").as_deref() {
                Ok("1") => Aarch64FieldPlacement::AllUses,
                Ok("single-use") => Aarch64FieldPlacement::SingleUse,
                _ => Aarch64FieldPlacement::Off,
            },
            masked_fields: match self.var("MECH_ARM64_INSERT_MASKED_FIELDS").as_deref() {
                Ok("1") => Aarch64MaskedFields::Narrow,
                Ok("wide") => Aarch64MaskedFields::Wide,
                Ok("wide-copy") => Aarch64MaskedFields::WideCopy,
                _ => Aarch64MaskedFields::Off,
            },
        }
    }

    #[cfg(feature = "canonical-native-program")]
    pub fn settings_report(&self) -> ([u8; 32], serde_json::Value) {
        use crate::native_artifact::identity::transcript::bytes;
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        bytes(&mut hash, b"mech-native-settings-v2");
        bytes(&mut hash, &(self.raw_settings.len() as u64).to_le_bytes());
        for (key, value) in self.raw_settings.iter() {
            bytes(&mut hash, key.as_encoded_bytes());
            bytes(&mut hash, value.as_encoded_bytes());
        }
        if !self.matrix_shapes.is_empty() {
            bytes(&mut hash, b"matrix-input-shapes");
            bytes(&mut hash, &(self.matrix_shapes.len() as u64).to_le_bytes());
            for (name, [rows, columns]) in self.matrix_shapes.iter() {
                bytes(&mut hash, name.as_bytes());
                bytes(&mut hash, &rows.to_le_bytes());
                bytes(&mut hash, &columns.to_le_bytes());
            }
        }
        let raw: [u8; 32] = hash.finalize().into();
        let digest = crate::native_artifact::identity::hex(&raw);
        let mut report = serde_json::json!({
            "raw_settings_sha256": digest,
            "raw_setting_count": self.raw_settings.len(),
            "sha256": digest,
            "scope": "captured settings and matrix input shapes",
        });
        if !self.matrix_shapes.is_empty() {
            report["matrix_input_shapes"] = serde_json::json!(self.matrix_shapes.as_ref());
        }
        (raw, report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "canonical-native-program")]
    #[test]
    fn matrix_shape_settings_are_order_independent_and_axis_sensitive() {
        let inputs = CompilationInputs::capture([]);
        let report = |a, b| inputs.clone().with_matrix_shapes([a, b]).settings_report();
        let a = ("a".to_owned(), [2, 3]);
        let b = ("b".to_owned(), [1, 6]);
        let (original, metadata) = report(a.clone(), b.clone());
        assert_eq!(metadata["matrix_input_shapes"]["a"], serde_json::json!([2, 3]));
        assert_eq!(original, report(b.clone(), a).0);
        assert_ne!(original, report(("a".to_owned(), [3, 2]), b).0);
        assert_ne!(original, inputs.settings_report().0);
    }

    #[cfg(feature = "canonical-native-program")]
    #[test]
    fn explicitly_disabled_feedback_keeps_request_identity_without_selecting_diagnostics() {
        let key = CompilationInputs::HISTORY_FEEDBACK;
        let absent = CompilationInputs::capture([]);
        let disabled = CompilationInputs::capture([(key.into(), "0".into())]);
        let enabled = CompilationInputs::capture([(key.into(), "1".into())]);
        assert!(!absent.history_feedback());
        assert!(!absent.has_diagnostic_environment());
        assert!(!disabled.history_feedback());
        assert!(!disabled.has_diagnostic_environment());
        assert_ne!(absent.settings_report().0, disabled.settings_report().0);
        assert!(enabled.history_feedback());
        assert!(enabled.has_diagnostic_environment());
        assert_ne!(enabled.settings_report().0, disabled.settings_report().0);

        let malformed = CompilationInputs::capture([(key.into(), "invalid".into())]);
        assert!(!malformed.history_feedback());
        assert!(malformed.has_diagnostic_environment());
        let other = CompilationInputs::capture([
            (key.into(), "0".into()),
            ("MECH_COMPACT_BRANCH_ON_ZERO".into(), "0".into()),
        ]);
        assert!(other.has_diagnostic_environment());
    }

    #[test]
    fn raw_settings_remain_lossless_and_shareable() {
        fn require_send_sync<T: Send + Sync>() {}
        require_send_sync::<CompilationInputs>();
        let key = "MECH_COMPACT_ROOT_TAIL_PROFILE";
        let path = OsString::from("a deliberately unresolved profile.json");
        let original = CompilationInputs::capture([
            (key.into(), path.clone()),
            ("UNRELATED_SETTINGS".into(), "ignored".into()),
        ]);
        let cloned = original.clone();
        assert_eq!(original.var_os(key), Some(path.clone()));
        assert_eq!(cloned.var_os(key), Some(path));
        assert_eq!(cloned.var_os("UNRELATED_SETTINGS"), None);
    }

    #[test]
    fn empty_value_is_present_and_missing_value_is_absent() {
        let setting = "MECH_COMPACT_FOLD_REDUNDANT_ZERO";
        let present = CompilationInputs::capture([(setting.into(), "".into())]);
        let absent = CompilationInputs::capture([]);
        assert_eq!(present.var_os(setting), Some("".into()));
        assert_eq!(present.var(setting).unwrap(), "");
        assert!(matches!(absent.var(setting), Err(VarError::NotPresent)));
    }

    #[cfg(unix)]
    #[test]
    fn non_unicode_value_keeps_its_original_bytes() {
        use std::os::unix::ffi::OsStringExt;
        let key = "MECH_COMPACT_PHASE_BLOCK_LAYOUT";
        let original = OsString::from_vec(vec![255]);
        let inputs = CompilationInputs::capture([(key.into(), original.clone())]);
        assert_eq!(inputs.var_os(key), Some(original.clone()));
        assert!(matches!(inputs.var(key), Err(VarError::NotUnicode(value)) if value == original));
    }
}
