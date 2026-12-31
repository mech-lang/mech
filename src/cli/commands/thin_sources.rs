//! One set of library inputs for distributed objects and retained Cargo projects.
pub(super) const SMALL_SLOTS: usize = 16;
// Apple Silicon prebuilt storage classes. The generated crate checks that
// its actual Value layout meets these capacities before shipping the CLI.
#[allow(
    dead_code,
    reason = "host prebuild and project emission consume different portions of this shared layout"
)]
pub(super) const STACK_SLOTS: usize = 2048 / 40;
#[allow(
    dead_code,
    reason = "host prebuild and project emission consume different portions of this shared layout"
)]
pub(super) const INLINE_LINES: usize = 4;
pub(super) const MAIN: &str = include_str!("templates/thin_main.rs.in");
const FLOW: &str = include_str!("templates/thin_flow.rs.in");
const MATRIX: &str = include_str!("templates/thin_matrix.rs.in");
const SPARSE_MATRIX: &str = include_str!("templates/thin_sparse_matrix.rs.in");
const DENSE_SOLVE: &str = include_str!("../../engine/src/resident/numeric/dense_solve.rs");
const STRING_MAP: &str = include_str!("templates/thin_string_map.rs.in");
const SMALL_TABLE: &str = include_str!("templates/thin_small_table.rs.in");
const LINE_PREFIX: &str = include_str!("templates/thin_line_prefix.rs.in");
const TEXT: &str = include_str!("templates/thin_text.rs.in");
const DECIMAL_LINES: &str = include_str!("templates/thin_decimal_lines.rs.in");
const TEXT_ROW: &str = include_str!("templates/thin_text_row.rs.in");
const TEXT_NUMBER: &str = include_str!("../../core/src/type_system/text_number.rs");
const PROCESS: &str = include_str!("templates/thin_process.rs.in");
const JOINED_ASCII_NEON: &str = include_str!("../../engine/src/intrinsics/joined_ascii_neon.rs");
const POSITIONAL: &str = include_str!("../../core/src/selector/positional.rs");
const TEXT_RADIX: &str = include_str!("../../engine/src/intrinsics/text_radix.rs");

pub(super) const FILES: &[(&str, &[u8])] = &[
    ("src/decimal_lines.rs", DECIMAL_LINES.as_bytes()),
    ("src/text.rs", TEXT.as_bytes()),
    ("src/text_row.rs", TEXT_ROW.as_bytes()),
    ("src/text_number.rs", TEXT_NUMBER.as_bytes()),
    ("src/flow.rs", FLOW.as_bytes()),
    ("src/matrix.rs", MATRIX.as_bytes()),
    ("src/sparse_matrix.rs", SPARSE_MATRIX.as_bytes()),
    ("src/dense_solve.rs", DENSE_SOLVE.as_bytes()),
    ("src/string_map.rs", STRING_MAP.as_bytes()),
    ("src/small_table.rs", SMALL_TABLE.as_bytes()),
    ("src/line_prefix.rs", LINE_PREFIX.as_bytes()),
    ("src/process.rs", PROCESS.as_bytes()),
    ("src/positional.rs", POSITIONAL.as_bytes()),
    ("src/text_radix.rs", TEXT_RADIX.as_bytes()),
    ("src/joined_ascii_neon.rs", JOINED_ASCII_NEON.as_bytes()),
];

fn dependencies() -> String {
    // The Darwin host enters through libc and links core and alloc. Aborting
    // on a panic avoids an unwinder in that standalone process.
    let platform = if cfg!(target_os = "macos") {
        r#"[target.'cfg(target_os = "macos")'.dependencies]
libc = { version = "=0.2.189", default-features = false }

"#
    } else {
        ""
    };
    format!(
        r#"[dependencies]
unicode-segmentation = "=1.13.3"
hashbrown = "=0.15.5"
memchr = {{ version = "=2.8.3", default-features = false }}

[build-dependencies]
sha2 = "0.10"

{platform}"#
    )
}

pub(super) fn profile() -> String {
    let panic = if cfg!(target_os = "macos") {
        "panic = \"abort\"\n"
    } else {
        ""
    };
    // Apple Silicon release hosts fit their support code in fewer executable
    // pages at opt-level 2. The linked Cranelift program is already compiled.
    let host_optimization = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "opt-level = 2\n"
    } else {
        ""
    };
    format!(
        r#"[profile.release]
{panic}strip = "symbols"
lto = "fat"
codegen-units = 1
{host_optimization}"#
    )
}

#[allow(
    dead_code,
    reason = "host prebuild and project emission consume different portions of this shared layout"
)]
pub(super) fn manifest(name: &str) -> String {
    format!(
        r#"[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

{}{}"#,
        dependencies(),
        profile()
    )
}

#[allow(
    dead_code,
    reason = "host prebuild and project emission consume different portions of this shared layout"
)]
pub(super) fn library(name: &str) -> String {
    format!(
        r#"[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[lib]
path = "../src/{name}.rs"
crate-type = ["staticlib"]

[lints.rust]
unexpected_cfgs = "allow"

{}"#,
        dependencies()
    )
}
