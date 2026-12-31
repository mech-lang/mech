use std::collections::{BTreeMap, btree_map::Entry};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use mech_core::MResult;
use mech_gpu::native_artifact::{
    CleanupVerification, CompactCompilationPolicy, CompileWorkers, FinalCleanupSchedule,
    FunctionAlignment, NativeCompilerConfiguration, PhaseBodySharing,
};
use mech_runtime::{
    ConfigProfileOptions, ConfigValue, evaluate_config_document, resolver::SourceDocument,
};
use mech_syntax::document::{ParseConfig, Revision};

use super::super::build_error;

const SCHEMA: &str = "mech.compact-compiler-config.v1";
const LAYOUT: &str = "MECH_COMPACT_PHASE_BLOCK_LAYOUT";
const WEIGHTS: &str = "MECH_COMPACT_PHASE_REGISTER_WEIGHTS";
const ROOT_TAIL: &str = "MECH_COMPACT_ROOT_TAIL_PROFILE";

type Fields = BTreeMap<String, ConfigValue>;

#[derive(Debug)]
pub(super) struct ProfilePin {
    pub(super) relative: String,
    pub(super) sha256: String,
}

// Keys are the exact UTF-8 paths passed to the existing compiler selectors.
pub(super) type ProfilePins = BTreeMap<String, ProfilePin>;

pub(super) struct SavedConfig {
    pub(super) text: Arc<str>,
    pub(super) compiler: NativeCompilerConfiguration,
    pub(super) pins: ProfilePins,
}

impl SavedConfig {
    pub(super) fn load(path: &Path) -> MResult<Self> {
        let path = std::path::absolute(path)?;
        let text: Arc<str> = fs::read_to_string(&path)
            .map_err(|err| format!("reading compiler configuration {}: {err}", path.display()))
            .or_else(build_error)?
            .into();
        let name = path.display().to_string();
        let source = SourceDocument::parse_resolved(
            &name,
            Revision(0),
            Arc::clone(&text),
            ParseConfig::default(),
        )
        .map_err(|err| format!("retaining compiler configuration {name}: {err}"))
        .or_else(build_error)?;
        let value = evaluate_config_document(name, &source, ConfigProfileOptions::default())?;
        let Some(parent) = path.parent() else {
            return build_error("compiler configuration requires a parent directory");
        };
        let ConfigInputs {
            policy,
            legacy,
            pins,
        } = lower(&value, parent)?;
        let compiler = NativeCompilerConfiguration::capture(
            legacy
                .into_iter()
                .map(|(name, value)| (name.into(), value.into())),
        )
        .with_compact_policy(policy);
        Ok(Self {
            text,
            compiler,
            pins,
        })
    }
}

#[derive(Debug)]
struct ConfigInputs {
    policy: CompactCompilationPolicy,
    legacy: BTreeMap<String, String>,
    pins: ProfilePins,
}

fn lower(value: &ConfigValue, parent: &Path) -> MResult<ConfigInputs> {
    let root = fields(value, "config", &["schema", "policy", "legacy", "profiles"])?;
    if string(root, "schema", "config")? != SCHEMA {
        return build_error(format!("compiler configuration schema must be `{SCHEMA}`"));
    }
    let policy = root
        .get("policy")
        .map(lower_policy)
        .transpose()?
        .unwrap_or_default();
    let mut legacy = root
        .get("legacy")
        .map(lower_legacy)
        .transpose()?
        .unwrap_or_default();
    let mut pins = ProfilePins::new();
    if let Some(value) = root.get("profiles") {
        lower_profiles(value, parent, &mut legacy, &mut pins)?;
    }
    Ok(ConfigInputs {
        policy,
        legacy,
        pins,
    })
}

fn fields<'a>(value: &'a ConfigValue, context: &str, allowed: &[&str]) -> MResult<&'a Fields> {
    let ConfigValue::Map(fields) = value else {
        return build_error(format!("`{context}` must be a map"));
    };
    if let Some(unknown) = fields.keys().find(|name| !allowed.contains(&name.as_str())) {
        return build_error(format!("unknown field `{unknown}` in `{context}`"));
    }
    Ok(fields)
}

fn string<'a>(fields: &'a Fields, name: &str, context: &str) -> MResult<&'a str> {
    match fields.get(name) {
        Some(ConfigValue::String(value)) => Ok(value),
        _ => build_error(format!("`{context}.{name}` requires a string")),
    }
}

fn list<'a>(value: &'a ConfigValue, context: &str) -> MResult<&'a [ConfigValue]> {
    match value {
        ConfigValue::List(entries) => Ok(entries),
        _ => build_error(format!("`{context}` must be a list")),
    }
}

fn policy_field<T>(
    fields: &Fields,
    name: &str,
    expected: &str,
    parse: impl FnOnce(&ConfigValue) -> Option<T>,
) -> MResult<Option<T>> {
    match fields.get(name) {
        None | Some(ConfigValue::Null) => Ok(None),
        Some(value) => parse(value)
            .map(Some)
            .ok_or_else(|| format!("`policy.{name}` expects {expected}"))
            .or_else(build_error),
    }
}

fn named<T: Copy>(value: &ConfigValue, options: &[(&str, T)]) -> Option<T> {
    let ConfigValue::String(name) = value else {
        return None;
    };
    options
        .iter()
        .find_map(|(word, option)| (*word == name.as_str()).then_some(*option))
}

fn lower_policy(value: &ConfigValue) -> MResult<CompactCompilationPolicy> {
    let fields = fields(
        value,
        "policy",
        &[
            "workers",
            "final_cleanup",
            "cleanup_verification",
            "function_alignment",
            "phase_body_sharing",
            "reuse_equivalent_vector_ir",
            "direct_entry_literals",
        ],
    )?;
    let boolean = |value: &ConfigValue| match value {
        ConfigValue::Bool(value) => Some(*value),
        _ => None,
    };
    Ok(CompactCompilationPolicy {
        workers: policy_field(
            fields,
            "workers",
            "a worker count from 0 through 4",
            |value| {
                Some(match value {
                    ConfigValue::Integer(0) => CompileWorkers::Serial,
                    ConfigValue::Integer(1) => CompileWorkers::One,
                    ConfigValue::Integer(2) => CompileWorkers::Two,
                    ConfigValue::Integer(3) => CompileWorkers::Three,
                    ConfigValue::Integer(4) => CompileWorkers::Four,
                    _ => return None,
                })
            },
        )?,
        final_cleanup: policy_field(fields, "final_cleanup", "a cleanup schedule", |value| {
            named(
                value,
                &[
                    ("disabled", FinalCleanupSchedule::Disabled),
                    ("ordered", FinalCleanupSchedule::Ordered),
                    ("routes", FinalCleanupSchedule::Routes),
                    ("batched_routes", FinalCleanupSchedule::BatchedRoutes),
                    ("lean_routes", FinalCleanupSchedule::LeanRoutes),
                    ("full", FinalCleanupSchedule::Full),
                ],
            )
        })?,
        cleanup_verification: policy_field(
            fields,
            "cleanup_verification",
            ":separate or :combined",
            |value| {
                named(
                    value,
                    &[
                        ("separate", CleanupVerification::Separate),
                        ("combined", CleanupVerification::Combined),
                    ],
                )
            },
        )?,
        function_alignment: policy_field(
            fields,
            "function_alignment",
            ":backend_default or 16, 32, 64, or 128 bytes",
            |value| {
                Some(match value {
                    ConfigValue::String(name) if name == "backend_default" => {
                        FunctionAlignment::BackendDefault
                    }
                    ConfigValue::Integer(16) => FunctionAlignment::Bytes16,
                    ConfigValue::Integer(32) => FunctionAlignment::Bytes32,
                    ConfigValue::Integer(64) => FunctionAlignment::Bytes64,
                    ConfigValue::Integer(128) => FunctionAlignment::Bytes128,
                    _ => return None,
                })
            },
        )?,
        phase_body_sharing: policy_field(
            fields,
            "phase_body_sharing",
            "a phase-body sharing mode",
            |value| {
                named(
                    value,
                    &[
                        ("disabled", PhaseBodySharing::Disabled),
                        ("identical_bodies", PhaseBodySharing::IdenticalBodies),
                        (
                            "identical_bodies_with_relocations",
                            PhaseBodySharing::IdenticalBodiesWithRelocations,
                        ),
                    ],
                )
            },
        )?,
        reuse_equivalent_vector_ir: policy_field(
            fields,
            "reuse_equivalent_vector_ir",
            "true or false",
            boolean,
        )?,
        direct_entry_literals: policy_field(
            fields,
            "direct_entry_literals",
            "true or false",
            boolean,
        )?,
    })
}

fn lower_legacy(value: &ConfigValue) -> MResult<BTreeMap<String, String>> {
    let mut settings = BTreeMap::new();
    for value in list(value, "legacy")? {
        let fields = fields(value, "legacy entry", &["name", "value"])?;
        let name = string(fields, "name", "legacy entry")?;
        let value = string(fields, "value", "legacy entry")?;
        if !LEGACY_SETTINGS.contains(&name) {
            return build_error(format!("unsupported legacy compiler setting `{name}`"));
        }
        if name == "MECH_COMPACT_HISTORY_FEEDBACK" && !matches!(value, "0" | "1") {
            return build_error("history feedback must be zero or one");
        }
        if name == "MECH_COMPACT_HISTORY_WORKERS"
            && !value.parse::<usize>().is_ok_and(|n| {
                n == 0 || mech_gpu::native_artifact::compact_runtime::supports_history_workers(n)
            })
        {
            return build_error(
                "history workers must divide the available stripe count or be zero to disable",
            );
        }
        match settings.entry(name.to_owned()) {
            Entry::Vacant(entry) => {
                entry.insert(value.to_owned());
            }
            Entry::Occupied(_) => {
                return build_error(format!("duplicate legacy compiler setting `{name}`"));
            }
        }
    }
    Ok(settings)
}

fn lower_profiles(
    value: &ConfigValue,
    parent: &Path,
    legacy: &mut BTreeMap<String, String>,
    pins: &mut ProfilePins,
) -> MResult<()> {
    let profiles = fields(
        value,
        "profiles",
        &["phase_block_layout", "phase_register_weights", "root_tail"],
    )?;
    for (name, setting) in [
        ("phase_block_layout", LAYOUT),
        ("phase_register_weights", WEIGHTS),
    ] {
        if let Some(value) = profiles.get(name) {
            let context = format!("profiles.{name}");
            let mut selectors = Vec::new();
            for value in list(value, &context)? {
                let binding = fields(value, &context, &["symbol", "path", "sha256"])?;
                let symbol = string(binding, "symbol", &context)?;
                if symbol.is_empty()
                    || symbol.contains(['@', ';'])
                    || symbol.chars().any(|c| c.is_ascii_control())
                {
                    return build_error(format!("invalid symbol `{symbol}` in `{context}`"));
                }
                let path = pin_profile(binding, &context, parent, true, pins)?;
                selectors.push(format!("{symbol}@{path}"));
            }
            if !selectors.is_empty() {
                legacy.insert(setting.to_owned(), selectors.join(";"));
            }
        }
    }
    if let Some(value) = profiles.get("root_tail") {
        let context = "profiles.root_tail";
        let binding = fields(value, context, &["path", "sha256"])?;
        let path = pin_profile(binding, context, parent, false, pins)?;
        legacy.insert(ROOT_TAIL.to_owned(), path);
    }
    Ok(())
}

fn pin_profile(
    fields: &Fields,
    context: &str,
    parent: &Path,
    ordered_selector: bool,
    pins: &mut ProfilePins,
) -> MResult<String> {
    let relative = string(fields, "path", context)?;
    let sha256 = string(fields, "sha256", context)?;
    let safe_component = |part: &str| {
        let bytes = part.as_bytes();
        let drive_prefix =
            bytes.first().is_some_and(u8::is_ascii_alphabetic) && bytes.get(1) == Some(&b':');
        let windows_alias = cfg!(windows)
            && (part.contains(':') || matches!(part.trim_end_matches(' '), "" | "." | ".."));
        !matches!(part, "" | "." | "..") && !drive_prefix && !windows_alias
    };
    if relative.contains(['\\', ';'])
        || relative.chars().any(|c| c.is_ascii_control())
        || !relative
            .strip_prefix("profiles/")
            .is_some_and(|tail| tail.split('/').all(safe_component))
    {
        return build_error(format!("invalid profile path `{relative}` in `{context}`"));
    }
    if sha256.len() != 64
        || !sha256
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return build_error(format!("invalid SHA-256 pin for profile `{relative}`"));
    }
    let path = parent.join(relative);
    let Some(expanded) = path.to_str() else {
        return build_error(format!(
            "expanded path for profile `{relative}` is not valid UTF-8"
        ));
    };
    if ordered_selector && expanded.contains(';') {
        return build_error(format!(
            "expanded path for profile `{relative}` contains a semicolon"
        ));
    }
    match pins.entry(expanded.to_owned()) {
        Entry::Vacant(entry) => {
            entry.insert(ProfilePin {
                relative: relative.to_owned(),
                sha256: sha256.to_owned(),
            });
        }
        Entry::Occupied(entry) if entry.get().sha256 != sha256 => {
            return build_error(format!("conflicting SHA-256 pins for profile `{relative}`"));
        }
        Entry::Occupied(_) => {}
    }
    Ok(expanded.to_owned())
}

// Frozen compiler consumers from the reviewed input inventory. Package-only
// controls, diagnostics, typed requests, and profile selector keys stay out.
const LEGACY_SETTINGS: &[&str] = &[
    "MECH_ADJACENT_ADDRESSES",
    "MECH_ARM64_CCMP_BRANCH_SELECT",
    "MECH_ARM64_CCMP_SHARED_BOOLEAN",
    "MECH_ARM64_EXTRACT_MASKED_FIELDS",
    "MECH_ARM64_FOLD_MULTIPLIED_INDICES",
    "MECH_ARM64_FOLD_SHIFTED_EXTENSIONS",
    "MECH_ARM64_INSERT_MASKED_FIELDS",
    "MECH_ARM64_LOOP_LIVE_RANGES",
    "MECH_ARM64_PACK_NARROW_HALVES",
    "MECH_ARM64_PLACE_MASKED_FIELDS",
    "MECH_ARM64_REUSE_I32_ARITHMETIC",
    "MECH_ARM64_REUSE_I32_SHIFTS",
    "MECH_ARM64_REUSE_I8_BOOLEAN_DEFINITIONS",
    "MECH_ARM64_REUSE_I8_DEFINITIONS",
    "MECH_ARM64_REUSE_PREFETCH_BASES",
    "MECH_ARM64_SUBTRACT_BRANCH",
    "MECH_ARM64_SUBTRACT_IMMEDIATE_BRANCH",
    "MECH_BORROW_COMPACT_READ_COPIES",
    "MECH_BOUNDED_BYTE_HISTOGRAM",
    "MECH_CARRY_REDUCTION_BOUND",
    "MECH_CHECKED_APPEND_RUN",
    "MECH_CHECK_GROUPED_LITERAL_BYTES",
    "MECH_COALESCE_EQUAL_JOIN_ARGUMENTS",
    "MECH_COMPACT_ADMIT_CARRIED_HALFWORDS",
    "MECH_COMPACT_ADMIT_DECREASING_INDICES",
    "MECH_COMPACT_ALIGN_REGION_OUTPUTS",
    "MECH_COMPACT_BIND_REFUSAL_LITERALS",
    "MECH_COMPACT_BIND_REGION_INPUT_ROLES",
    "MECH_COMPACT_BIND_REGION_LITERALS",
    "MECH_COMPACT_BOUNDED_PRICE_BLEND",
    "MECH_COMPACT_BOUNDED_U32_TREE",
    "MECH_COMPACT_BRANCH_ON_ZERO",
    "MECH_COMPACT_CARRY_BRANCH_OUTCOMES",
    "MECH_COMPACT_CCMP_LITERAL_CONSTANTS",
    "MECH_COMPACT_CHECKED_BYTE_SCATTER",
    "MECH_COMPACT_CHECKED_PHASE_WINDOWS",
    "MECH_COMPACT_CHECKED_TRAVERSALS_COLD_LAYOUT",
    "MECH_COMPACT_COALESCE_IDENTICAL_ARGUMENTS",
    "MECH_COMPACT_COALESCE_PARALLEL_PHIS",
    "MECH_COMPACT_CONTINUATION_WINDOWS",
    "MECH_COMPACT_DEFINE_TERMINAL_ENTRY_FIRST",
    "MECH_COMPACT_DELAY_IMMUTABLE_WORDS",
    "MECH_COMPACT_DENSE_BRANCH_ON_ZERO",
    "MECH_COMPACT_DENSE_NO_GROWTH_ONLY",
    "MECH_COMPACT_DIRECT_CONTINUATION_WORDS",
    "MECH_COMPACT_DIRECT_CONTROLLER_WORDS",
    "MECH_COMPACT_DIRECT_RUNTIME_CALLS",
    "MECH_COMPACT_DIRECT_SCALAR_HOMES",
    "MECH_COMPACT_EARLY_SOURCE_REGION",
    "MECH_COMPACT_EMPTY_SOURCE_ROUTES",
    "MECH_COMPACT_EXPORTS_FIRST",
    "MECH_COMPACT_FIXED_PHASE_PACKET",
    "MECH_COMPACT_FIXED_TRANSFORMS",
    "MECH_COMPACT_HISTORY_WORKERS",
    "MECH_COMPACT_HISTORY_FEEDBACK",
    "MECH_COMPACT_FOLD_CHECKED_ADDS",
    "MECH_COMPACT_FOLD_FRESH_OWNER_COUNTS",
    "MECH_COMPACT_FOLD_INVERTED_CSET",
    "MECH_COMPACT_FOLD_PHASE_CHECKED_ARITHMETIC",
    "MECH_COMPACT_FOLD_REDUNDANT_ZERO",
    "MECH_COMPACT_FOLD_SINGLE_USE_CSET",
    "MECH_COMPACT_FOLD_UNIT_BRANCHES",
    "MECH_COMPACT_FORWARD_ARGUMENT_JUMPS",
    "MECH_COMPACT_FORWARD_PHASE_ROUTES",
    "MECH_COMPACT_FORWARD_PHASE_SPILLS",
    "MECH_COMPACT_FORWARD_SPILL_RELOADS",
    "MECH_COMPACT_FORWARD_VIEW_GEOMETRY",
    "MECH_COMPACT_FORWARD_WORD_ORDER_RESULT",
    "MECH_COMPACT_FP_SPILL_KEEP_PAIRS",
    "MECH_COMPACT_FP_SPILL_SLOTS",
    "MECH_COMPACT_FUSE_WRITABLE_GROWTH",
    "MECH_COMPACT_GROUP_CODE_PRICES",
    "MECH_COMPACT_GROUP_FOUR_LITERAL_APPENDS",
    "MECH_COMPACT_GROUP_RETIREMENTS",
    "MECH_COMPACT_GUARD_DENSE_BEFORE_PACKET",
    "MECH_COMPACT_HOIST_INDEXED_LOAD_BASES",
    "MECH_COMPACT_HOIST_PREFETCH_BASES",
    "MECH_COMPACT_IMMUTABLE_DEFAULTED_READS",
    "MECH_COMPACT_INDEX_LOOP_LIVE_OUTS",
    "MECH_COMPACT_INLINE_SHORT_BYTE_APPENDS",
    "MECH_COMPACT_INLINE_SINGLE_CALLS",
    "MECH_COMPACT_INLINE_SYMBOLS",
    "MECH_COMPACT_KEEP_REFUSED_PHASE_CODE",
    "MECH_COMPACT_KEEP_SHARED_TERMINAL_RETURNS",
    "MECH_COMPACT_LATE_PHASE_SELECTS",
    "MECH_COMPACT_LAYOUT_CONTROLLER_WINDOWS",
    "MECH_COMPACT_LAYOUT_REGIONS_LAST",
    "MECH_COMPACT_LITERAL_ALLOCATION_FROM_FRAME",
    "MECH_COMPACT_LITERAL_ALLOCATION_SETUP",
    "MECH_COMPACT_LITERAL_EDGE_ARGUMENTS",
    "MECH_COMPACT_NATIVE_GAP_SORT",
    "MECH_COMPACT_NONZERO_U32_PACK",
    "MECH_COMPACT_NORMALIZE_COMPOSED_ADDRESSES",
    "MECH_COMPACT_NORMALIZE_INDEXED_ADDRESSES",
    "MECH_COMPACT_ORDER_REGION_CAPTURES",
    "MECH_COMPACT_PACK_LARGE_REFUSALS",
    "MECH_COMPACT_PACK_LE_SCALAR_STORES",
    "MECH_COMPACT_PACK_PHASE_INPUTS",
    "MECH_COMPACT_PACK_WRITABLE_STORAGE",
    "MECH_COMPACT_PAD_REGION_OUTPUTS",
    "MECH_COMPACT_PAIR_REGISTER_SPILLS",
    "MECH_COMPACT_PAIR_STACK_WORDS",
    "MECH_COMPACT_PAIR_WORDS",
    "MECH_COMPACT_PHASE_BRANCH_ON_ZERO",
    "MECH_COMPACT_PHASE_SELECTS",
    "MECH_COMPACT_PHASE_SELECT_LIMITS",
    "MECH_COMPACT_PREFER_PRESERVED_REGS",
    "MECH_COMPACT_PREPARE_DENSE_FIRST",
    "MECH_COMPACT_PREPARE_LAYOUT_REGION_IR",
    "MECH_COMPACT_PREPARE_REFUSAL_IR",
    "MECH_COMPACT_PREPARE_REFUSED_VECTOR_ONLY",
    "MECH_COMPACT_PROVE_BACKING_OWNERS",
    "MECH_COMPACT_PROVE_NONOWNER_FIELDS",
    "MECH_COMPACT_PROVE_UNSIGNED_EXTREMA",
    "MECH_COMPACT_REBASE_BOUNDED_COMPOSED_INDICES",
    "MECH_COMPACT_REFINE_COALESCED_ARGUMENTS",
    "MECH_COMPACT_REFINE_IMMUTABLE_WORDS",
    "MECH_COMPACT_REFINE_PHASE_PREDICATES",
    "MECH_COMPACT_REFINE_SELECTED_VALUES",
    "MECH_COMPACT_REFUSE_GENERAL_VECTORS",
    "MECH_COMPACT_REFUSE_PHASE_GROWTH",
    "MECH_COMPACT_REGION_REGISTER_INPUTS",
    "MECH_COMPACT_REGION_REGISTER_OUTPUTS",
    "MECH_COMPACT_REGISTER_BACKING",
    "MECH_COMPACT_REMATERIALIZE_IMMUTABLE_READS",
    "MECH_COMPACT_RETURN_REGION_ERROR_ORIGIN",
    "MECH_COMPACT_REUSE_OVERWRITTEN_RESULT",
    "MECH_COMPACT_REUSE_POINTWISE_SOURCE",
    "MECH_COMPACT_REUSE_WORD_MISMATCH_ORDER",
    "MECH_COMPACT_ROOT_FLOW_PASSES",
    "MECH_COMPACT_ROOT_PROOFS",
    "MECH_COMPACT_ROOT_SELECTS",
    "MECH_COMPACT_SCHEDULE_IMMUTABLE_WORDS",
    "MECH_COMPACT_SEEDED_HISTOGRAM",
    "MECH_COMPACT_SELECT_DEFAULTED_LOADS",
    "MECH_COMPACT_SELECT_PHASE_DEFAULTED_LOADS",
    "MECH_COMPACT_SELECT_PHASE_OUTPUT_WORDS",
    "MECH_COMPACT_SHARE_BACKING_SETUP",
    "MECH_COMPACT_SHARE_CAPACITY_GROWTH",
    "MECH_COMPACT_SHARE_CHECKED_TRAVERSALS",
    "MECH_COMPACT_SHARE_COLD_EPILOGUES",
    "MECH_COMPACT_SHARE_COLD_TAILS",
    "MECH_COMPACT_SHARE_CONTROLLER_WINDOWS",
    "MECH_COMPACT_SHARE_FRAME_COPIES",
    "MECH_COMPACT_SHARE_INDEXED_STORES",
    "MECH_COMPACT_SHARE_MATRIX_WORDS",
    "MECH_COMPACT_SHARE_NUMERIC_ERROR_TAILS",
    "MECH_COMPACT_SHARE_OWNER_RETIREMENT",
    "MECH_COMPACT_SHARE_RELEASE_SETUP",
    "MECH_COMPACT_SHARE_SOURCE_CALL_PACKETS",
    "MECH_COMPACT_SHARE_STATIC_ERROR_STATUS",
    "MECH_COMPACT_SHORT_APPEND_SPARE_STORE",
    "MECH_COMPACT_SHORT_BYTE_APPENDS",
    "MECH_COMPACT_SHORT_EQUALITY_PHASE",
    "MECH_COMPACT_SKIP_EMPTY_JUMPS",
    "MECH_COMPACT_SKIP_REFUSED_GENERAL_SSA",
    "MECH_COMPACT_SORT_SNAPSHOT_SCRATCH",
    "MECH_COMPACT_SOURCE_CONTINUATION_WINDOWS",
    "MECH_COMPACT_SOURCE_CONTROLLER_WINDOWS",
    "MECH_COMPACT_SOURCE_OUTPUT_SCRATCH",
    "MECH_COMPACT_SOURCE_OWNER_HOMES",
    "MECH_COMPACT_SPECIALIZE_TAGGED_STORE_TAILS",
    "MECH_COMPACT_STRIPED_INDEX_HISTORY",
    "MECH_COMPACT_TRAVERSAL_SKIP_HEADERS",
    "MECH_COMPACT_TRIM_RETIREMENTS",
    "MECH_COMPACT_VECTOR_FACTS",
    "MECH_COMPACT_WORD_MISMATCH_EXTRACT",
    "MECH_COMPOSE_FOLD_ADMITTED_COST_MINIMUM",
    "MECH_COMPOSE_IMMUTABLE_COST_CODES",
    "MECH_COMPOSE_IMMUTABLE_COST_CODE_PAGE_SHIFT",
    "MECH_COMPOSE_READONLY_LOOKUPS",
    "MECH_COMPOSE_SPLIT_COST_LENGTH",
    "MECH_CURRENT_PREDICATES",
    "MECH_DEFER_EXIT_PACKET_WORDS",
    "MECH_DIRECT_ITEM_NO_GROWTH",
    "MECH_EMIT_REDUCTION_FALLTHROUGH",
    "MECH_EQUAL_COMPARE_STRATEGY",
    "MECH_FIRST_PACKED_REVERSE_READ",
    "MECH_FOLD_NARROW_PACKED_WORDS",
    "MECH_FORWARD_PREVIOUS_APPEND",
    "MECH_FORWARD_PREVIOUS_CLEANUP",
    "MECH_FORWARD_PREVIOUS_NARROW",
    "MECH_FORWARD_SELECTED_CONTINUATIONS",
    "MECH_FORWARD_ZERO_TRIP_REDUCTIONS",
    "MECH_FUSE_SCALAR_LITERAL_BYTE_GUARD",
    "MECH_GROUPED_LITERAL_PREFIX_SPAN",
    "MECH_GROUP_PACKED_HISTOGRAM",
    "MECH_GROUP_PACKED_HISTOGRAM_ADMITTED_PREFIX_READS",
    "MECH_GROUP_PACKED_HISTOGRAM_BYTE_KEYS",
    "MECH_GROUP_PACKED_HISTOGRAM_FOLD_FIELDS",
    "MECH_GROUP_PACKED_HISTOGRAM_MIXED_DISPATCH",
    "MECH_GROUP_PACKED_HISTOGRAM_MIXED_IF_EITHER",
    "MECH_GROUP_PACKED_HISTOGRAM_PAIR_VECTOR_CHUNKS",
    "MECH_GROUP_PACKED_HISTOGRAM_PROGRESSIVE",
    "MECH_GROUP_PACKED_HISTOGRAM_STREAM_CHUNKS",
    "MECH_GROUP_PACKED_HISTOGRAM_VECTOR_CHUNKS",
    "MECH_GROUP_PACKED_HISTOGRAM_VISITS",
    "MECH_GROUP_PACKED_HISTOGRAM_WAIT_FOR_RUN",
    "MECH_GROUP_PACKED_HISTOGRAM_WIDE_KEYS",
    "MECH_GUARD_SPARSE_ROUNDS",
    "MECH_HISTOGRAM_ENTRY_COUNTER_CAPACITY",
    "MECH_HISTOGRAM_GROUP_BYTE_VISITS",
    "MECH_HISTOGRAM_VECTOR_COUNTER_SCAN",
    "MECH_IDENTITY_ROUTE_FORWARDING",
    "MECH_MOVE_PHASE_INPUT_PACKET",
    "MECH_NARROW_MASKED_ARITHMETIC",
    "MECH_NARROW_ORDERED_ITEM",
    "MECH_NARROW_PRIVATE_ARITHMETIC",
    "MECH_NORMALIZE_DEFAULTED_READ_SETUP",
    "MECH_NORMALIZE_SELECTED_LOOP_TEST",
    "MECH_ORDERED_CAPTURE_SPANS",
    "MECH_ORDERED_ENCODE_WINNER_WITH_OFFSET",
    "MECH_ORDERED_FIRST_REVERSE_FROM_END",
    "MECH_ORDERED_HORIZONTAL_MINIMUM",
    "MECH_ORDERED_LAZY_REVERSE_CURSOR",
    "MECH_ORDERED_PACKED_ACCUMULATORS",
    "MECH_ORDERED_PACKED_COST_INDEX",
    "MECH_ORDERED_PACKED_EIGHT_ENTRY",
    "MECH_ORDERED_PACKED_HEAD_GROUP",
    "MECH_ORDERED_PACKED_WIDE_ITEM",
    "MECH_ORDERED_PACK_WINNER_AT_EXIT",
    "MECH_ORDERED_PAIRED_CONTINUATION",
    "MECH_ORDERED_PREFER_PRESERVED_REGS",
    "MECH_ORDERED_REUSE_FIRST_ORDINAL",
    "MECH_ORDERED_REVERSE_LOW_WORDS",
    "MECH_ORDERED_SHORT_NARROW_ORDINAL",
    "MECH_ORDERED_SKIP_UNCHANGED_VECTOR_WINNER",
    "MECH_ORDERED_VECTOR_CARRY_LANES",
    "MECH_ORDERED_VECTOR_CARRY_POINTERS",
    "MECH_ORDERED_VECTOR_HOIST_COST_WORDS",
    "MECH_ORDERED_VECTOR_LATCH_TEST",
    "MECH_PACK_PRIVATE_HALFWORD_READS",
    "MECH_PACK_PRIVATE_HALFWORD_STORES",
    "MECH_PAIR_BIASED_APPENDS",
    "MECH_PAIR_CHECKED_APPENDS",
    "MECH_PAIR_REBASE_LITERAL_COSTS",
    "MECH_PHASE_ASSERTION_FLOORS",
    "MECH_PHASE_INVARIANT_VIEWS",
    "MECH_PHASE_OWNER_TRANSFER",
    "MECH_PHASE_VECTOR_FAST",
    "MECH_PREFETCH_PRIVATE_WRITES",
    "MECH_PREFETCH_SECOND_PRIVATE_WRITE",
    "MECH_PRIVATE_INDEXED_CHAINS",
    "MECH_PRIVATE_NESTED_PHASES",
    "MECH_PRIVATE_READ_INTERVALS",
    "MECH_PRIVATE_VECTOR_PREDICATES",
    "MECH_PRIVATE_VECTOR_PROVE_UNSIGNED_EXTREMA",
    "MECH_PRIVATE_VECTOR_UNSIGNED_GUARDS",
    "MECH_PRIVATE_VECTOR_WIDTHS",
    "MECH_PROBE_WORD_BEFORE_VECTOR",
    "MECH_PROVE_BOUNDED_UNSIGNED_INCREMENTS",
    "MECH_PROVE_PACKED_BASE_SPANS",
    "MECH_PROVE_SCALAR_SPANS",
    "MECH_QUALIFY_PHASE_INPUT_PACKET",
    "MECH_REDUCTION_COUNTDOWN",
    "MECH_REUSE_ADMITTED_BITWISE_INDEX_RANGES",
    "MECH_REUSE_ADMITTED_INDEX_RANGES",
    "MECH_REUSE_ADMITTED_INPUT_SPANS",
    "MECH_REUSE_ADMITTED_INPUT_WINDOWS",
    "MECH_REUSE_ADMITTED_INPUT_WORD_LENGTHS",
    "MECH_REUSE_ADMITTED_VIEW_LENGTHS",
    "MECH_REUSE_COMPARED_BYTES",
    "MECH_REUSE_COMPLEMENTARY_PREDICATES",
    "MECH_REUSE_DOMINATING_WINDOW_FACTS",
    "MECH_REUSE_EQUALITY_PREFIX",
    "MECH_REUSE_SELECTED_READ_BOUND",
    "MECH_REUSE_SHIFTED_EQUALITY",
    "MECH_REUSE_VECTOR_MISMATCH",
    "MECH_REVERSE_REDUCTION_CURSOR",
    "MECH_SCHEDULE_INDEPENDENT_PRIVATE_READS",
    "MECH_SHARE_CLAMP_DECISIONS",
    "MECH_SHARE_REPEATED_BOUNDS",
    "MECH_SHORT_CIRCUIT_COMPARISON_BRANCHES",
    "MECH_SINGLETON_ORDERED_REDUCTION",
    "MECH_SPLIT_APPEND_DESCRIPTORS",
    "MECH_TERMINAL_BYTE_APPENDS",
    "MECH_THREAD_AFTER_GROWTH_ISOLATION",
    "MECH_TRAVERSAL_WRITE_BOUNDS",
    "MECH_WHOLE_PHASE_CAPACITY",
    "MECH_WIDENING_REDUCTION",
    "MECH_WIDE_ANY_BITS",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn lower_text(text: &str, parent: &Path) -> MResult<ConfigInputs> {
        let document = SourceDocument::parse_resolved(
            "compiler.mcfg",
            Revision(0),
            text,
            ParseConfig::default(),
        )
        .unwrap();
        lower(
            &evaluate_config_document("compiler.mcfg", &document, ConfigProfileOptions::default())?,
            parent,
        )
    }

    fn document(fields: &str) -> String {
        format!("config := {{\n  schema: \"{SCHEMA}\"\n  {fields}\n}}\n")
    }

    #[test]
    fn native_literals_lower_to_typed_requests_and_opaque_legacy_values() {
        let text = format!(
            "worker-count := 1 + 1\n{}",
            document(
                r#"
          policy: {
            "workers": worker-count
            "final_cleanup": :disabled
            "cleanup_verification": :separate
            "function_alignment": "backend_default"
            "phase_body_sharing": "identical_bodies"
            "reuse_equivalent_vector_ir": false
            "direct_entry_literals": true
          }
          legacy: [
            { name: "MECH_ADJACENT_ADDRESSES" value: "" }
            { name: "MECH_ARM64_INSERT_MASKED_FIELDS" value: "0" }
            { name: "MECH_COMPACT_SHORT_APPEND_SPARE_STORE" value: "false" }
          ]
        "#
            )
        );
        let parent = std::path::absolute("compiler").unwrap();
        let loaded = lower_text(&text, &parent).unwrap();
        assert_eq!(
            loaded.policy,
            CompactCompilationPolicy {
                workers: Some(CompileWorkers::Two),
                final_cleanup: Some(FinalCleanupSchedule::Disabled),
                cleanup_verification: Some(CleanupVerification::Separate),
                function_alignment: Some(FunctionAlignment::BackendDefault),
                phase_body_sharing: Some(PhaseBodySharing::IdenticalBodies),
                reuse_equivalent_vector_ir: Some(false),
                direct_entry_literals: Some(true),
            }
        );
        assert_eq!(loaded.legacy["MECH_ADJACENT_ADDRESSES"], "");
        assert_eq!(loaded.legacy["MECH_ARM64_INSERT_MASKED_FIELDS"], "0");
        assert_eq!(
            loaded.legacy["MECH_COMPACT_SHORT_APPEND_SPARE_STORE"],
            "false"
        );
        let defaults = lower_text(
            &document("policy: {\"workers\": _ \"direct_entry_literals\": _}\nlegacy: []\nprofiles: {:}"),
            &parent,
        )
        .unwrap();
        assert_eq!(defaults.policy, CompactCompilationPolicy::default());
        assert!(defaults.legacy.is_empty() && defaults.pins.is_empty());
        let serial = lower_text(
            &document("policy: {\"workers\": 0 \"function_alignment\": 64}"),
            &parent,
        )
        .unwrap();
        assert_eq!(serial.policy.workers, Some(CompileWorkers::Serial));
        assert_eq!(
            serial.policy.function_alignment,
            Some(FunctionAlignment::Bytes64)
        );
    }

    #[test]
    fn schema_rejects_invalid_types_unknown_fields_and_forbidden_settings() {
        let parent = std::path::absolute("compiler").unwrap();
        for text in [
            "config := []",
            r#"config := {schema: "wrong"}"#,
            "config := {schema: 1}",
        ] {
            assert!(lower_text(text, &parent).is_err(), "{text}");
        }
        for (fields, expected) in [
            ("unexpected: 1", "unknown field"),
            ("policy: _", "must be a map"),
            ("policy: {extra: false}", "unknown field"),
            (r#"policy: {workers: "two"}"#, "worker count"),
            ("policy: {workers: 5}", "worker count"),
            ("policy: {\"function_alignment\": 17}", "function_alignment"),
            (
                r#"policy: {"direct_entry_literals": "false"}"#,
                "expects true or false",
            ),
            ("legacy: {:}", "must be a list"),
            (
                r#"legacy: [{name: "MECH_ADJACENT_ADDRESSES" value: false}]"#,
                "requires a string",
            ),
            ("profiles: _", "must be a map"),
            ("profiles: {\"root_tail\": _}", "must be a map"),
            ("profiles: {\"phase_block_layout\": [_]}", "must be a map"),
        ] {
            let error = lower_text(&document(fields), &parent)
                .unwrap_err()
                .display_message();
            assert!(error.contains(expected), "{fields}: {error}");
        }
        for name in [
            "MECH_UNKNOWN",
            "MECH_COMPACT_ROUTE_DUMP",
            "MECH_COMPACT_COMPILE_THREADS",
            "MECH_COMPACT_FINISH_CFG_CLEANUP",
            "MECH_COMPACT_VERIFY_CLEANUP_ONCE",
            "MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2",
            "MECH_COMPACT_SHARE_PHASE_BODIES",
            "MECH_COMPACT_SHARE_PHASE_RELOCATIONS",
            "MECH_COMPACT_REUSE_EQUIVALENT_VECTOR_IR",
            "MECH_COMPACT_DIRECT_ENTRY_LITERALS",
            LAYOUT,
            WEIGHTS,
            ROOT_TAIL,
            "MECH_COMPILE_OVERLAP_SOURCE_CATALOG",
            "MECH_INLINE_OWNER_RECORDS",
        ] {
            let source = document(&format!(r#"legacy: [{{name: "{name}" value: "1"}}]"#));
            let error = lower_text(&source, &parent).unwrap_err().display_message();
            assert!(
                error.contains("unsupported legacy compiler setting"),
                "{name}: {error}"
            );
        }
        let duplicate = document(
            r#"legacy: [
          {name: "MECH_ADJACENT_ADDRESSES" value: ""}
          {name: "MECH_ADJACENT_ADDRESSES" value: "0"}
        ]"#,
        );
        assert!(
            lower_text(&duplicate, &parent)
                .unwrap_err()
                .display_message()
                .contains("duplicate legacy")
        );
    }

    fn profile_fields(path: &str, digest: &str) -> Fields {
        [
            ("path".into(), ConfigValue::String(path.into())),
            ("sha256".into(), ConfigValue::String(digest.into())),
        ]
        .into()
    }

    #[test]
    fn ordered_bindings_keep_exact_paths_and_consistent_pins_without_reading_them() {
        let parent = std::path::absolute("nonexistent-compiler-profile-parent").unwrap();
        let digest = "a".repeat(64);
        let text = document(&format!(
            r#"profiles: {{
            "phase_block_layout": [
              {{symbol: :first path: "profiles/first.json" sha256: "{digest}"}}
              {{symbol: :first path: "profiles/second.json" sha256: "{digest}"}}
            ]
            "root_tail": {{path: "profiles/first.json" sha256: "{digest}"}}
        }}"#
        ));
        let loaded = lower_text(&text, &parent).unwrap();
        let first = parent.join("profiles/first.json");
        let second = parent.join("profiles/second.json");
        assert_eq!(
            loaded.legacy[LAYOUT],
            format!(
                "first@{};first@{}",
                first.to_str().unwrap(),
                second.to_str().unwrap()
            )
        );
        assert_eq!(loaded.pins.len(), 2);
        for invalid in ["", "a@b", "a;b"] {
            let invalid = text.replacen(":first", &format!("\"{invalid}\""), 1);
            assert!(
                lower_text(&invalid, &parent)
                    .unwrap_err()
                    .display_message()
                    .contains("invalid symbol")
            );
        }

        let mut pins = ProfilePins::new();
        for invalid in [
            "/profiles/a",
            "C:/profiles/a",
            "profiles/",
            "profiles//a",
            "profiles/./a",
            "profiles/../a",
            "profiles/a/",
            "profiles/C:a",
            "profiles/a\\b",
            "profiles/a;b",
            "profiles/a\u{7f}",
        ] {
            assert!(
                pin_profile(
                    &profile_fields(invalid, &digest),
                    "test",
                    &parent,
                    true,
                    &mut pins
                )
                .unwrap_err()
                .display_message()
                .contains("invalid profile path"),
                "{invalid:?}"
            );
        }
        for invalid in ["a".repeat(63), "A".repeat(64), "g".repeat(64)] {
            assert!(
                pin_profile(
                    &profile_fields("profiles/a", &invalid),
                    "test",
                    &parent,
                    true,
                    &mut pins
                )
                .unwrap_err()
                .display_message()
                .contains("invalid SHA-256 pin")
            );
        }
        let semicolon = parent.join("semicolon;directory");
        assert!(
            pin_profile(
                &profile_fields("profiles/a", &digest),
                "test",
                &semicolon,
                true,
                &mut pins
            )
            .unwrap_err()
            .display_message()
            .contains("semicolon")
        );
        assert!(
            pin_profile(
                &profile_fields("profiles/a", &digest),
                "test",
                &semicolon,
                false,
                &mut pins
            )
            .is_ok()
        );
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let non_utf8 = parent.join(std::ffi::OsStr::from_bytes(b"\xff"));
            assert!(
                pin_profile(
                    &profile_fields("profiles/a", &digest),
                    "test",
                    &non_utf8,
                    false,
                    &mut pins
                )
                .unwrap_err()
                .display_message()
                .contains("UTF-8")
            );
        }
        pin_profile(
            &profile_fields("profiles/a", &digest),
            "test",
            &parent,
            true,
            &mut pins,
        )
        .unwrap();
        assert!(
            pin_profile(
                &profile_fields("profiles/a", &"b".repeat(64)),
                "test",
                &parent,
                false,
                &mut pins
            )
            .unwrap_err()
            .display_message()
            .contains("conflicting SHA-256")
        );
    }

    #[test]
    fn encoder_fixture_contains_the_frozen_legacy_values_and_five_pins() {
        use sha2::{Digest, Sha256};

        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("libraries/mechdeflate");
        let bytes = fs::read_to_string(path.join("compiler.mcfg")).unwrap();
        let config = lower_text(&bytes, &path).unwrap();
        assert_eq!(config.legacy.len() - 3, 228);
        for (name, value) in [
            ("MECH_ARM64_EXTRACT_MASKED_FIELDS", "1"),
            ("MECH_ARM64_FOLD_MULTIPLIED_INDICES", "1"),
            ("MECH_ARM64_PLACE_MASKED_FIELDS", "single-use"),
            ("MECH_FUSE_SCALAR_LITERAL_BYTE_GUARD", "1"),
        ] {
            assert_eq!(config.legacy.get(name).map(String::as_str), Some(value), "{name}");
        }
        assert_eq!(config.pins.len(), 5);
        assert_eq!(config.policy.workers, Some(CompileWorkers::Two));
        assert_eq!(
            config.policy.function_alignment,
            Some(FunctionAlignment::Bytes128)
        );
        for (expanded, pin) in config.pins {
            assert_eq!(
                format!("{:x}", Sha256::digest(fs::read(expanded).unwrap())),
                pin.sha256
            );
        }
    }
}
