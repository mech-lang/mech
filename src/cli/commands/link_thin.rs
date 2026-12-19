//! Native release linking on Apple Silicon. All objects and linker inputs
//! come from this compiler. Program text and input never become link flags.
use super::*;
use mech_gpu::native_artifact::ThinProgramObject;
use std::process::{Command, Stdio};

const LOCK: &str = include_str!(concat!(env!("OUT_DIR"), "/thin-project/Cargo.lock"));
const _: () = assert!(ThinProgramObject::INLINE_TEXT_BYTES == 8192);
const _: () = assert!(ThinProgramObject::ASCII_SPAN_OWNER == u64::MAX - 1);

macro_rules! host {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/thin-", $name, ".o"))
    };
}

fn library(program: &ThinProgramObject, inline: bool) -> &'static [u8] {
    match program.byte_entry {
        Some(ThinByteEntry::Complete) => return host!("byte"),
        Some(ThinByteEntry::CanMiss) => return host!("retry"),
        None => {}
    }
    let direct = program.direct_line;
    if program.output_lines > sources::INLINE_LINES {
        return host!("many");
    }
    if inline {
        return if direct {
            host!("line_small")
        } else if program.needs_word_pool {
            host!("small")
        } else {
            // Same slots and input prefix, without an unused scratch frame.
            host!("stream")
        };
    }
    if program.value_slots <= sources::STACK_SLOTS {
        return if direct {
            host!("line_stack")
        } else {
            host!("stack")
        };
    }
    if direct {
        host!("line_heap")
    } else if program.output_lines == 2 && program.inline_text_slots == 0 {
        host!("pair")
    } else {
        host!("heap")
    }
}

// A private frame pays for itself at launch only if the dead-stripped
// image can dispense with writable global storage. Inspect the linker's
// actual permissions, including segments that dyld seals after fixups.
fn read_only_image(bytes: &[u8]) -> bool {
    use object::macho::{SG_READ_ONLY, VM_PROT_WRITE};
    use object::{Object, ObjectKind, ObjectSegment, SegmentFlags, read::macho::MachOFile64};

    let Ok(file) = MachOFile64::<object::LittleEndian>::parse(bytes) else {
        return false;
    };
    file.kind() == ObjectKind::Executable
        && file.segments().next().is_some()
        && file.segments().all(|s| {
            matches!(s.flags(), SegmentFlags::MachO { flags, initprot, .. }
                if initprot & VM_PROT_WRITE == 0 || flags & SG_READ_ONLY != 0)
        })
}

pub(super) fn link(
    project: &Path,
    object: &ThinProgramObject,
    inline_input: bool,
    try_frame: bool,
    export: impl FnOnce(&[u8]) -> MResult<()>,
) -> MResult<PathBuf> {
    // Staging files stay outside the optional retained Cargo project.
    let dir = project
        .parent()
        .ok_or_else(|| native_error("missing staging directory"))?;
    let host = library(object, inline_input);
    // Matched by templates/thin_layout.rs.in. Pass the exact inferred counts,
    // including the bound on short text buffers, independently of the ABI.
    let layout = [
        object.value_slots,
        object.output_lines,
        object.inline_text_slots,
    ]
    .map(usize::to_ne_bytes)
    .concat();
    fs::write(dir.join("layout"), layout)?;
    // The host and application are linked into one standalone executable.
    // Resolve internal references, then discard locals and debug symbols in
    // the same pass. The only dynamic symbols needed are system imports.
    let mut linker = Command::new("/usr/bin/cc");
    linker
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .args([
            "-arch",
            "arm64",
            "-mmacosx-version-min=11.0.0",
            "-Wl,-dead_strip,-dead_strip_dylibs,-bind_at_load",
            "-Wl,-x,-S,-no_exported_symbols",
            "-Wl,-sectcreate,__TEXT,__mech_layout,layout",
        ]);
    if inline_input && object.direct_line {
        // Cluster the two entry points before cold support code. Only
        // compiler-owned ABI symbols appear in the linker's ordering file.
        fs::write(dir.join("order"), b"_main\n_mech_standalone_line_entry\n")?;
        linker.args(["-Wl,-order_file,order", "app/program.o", "host.o"]);
    } else {
        linker.args(["host.o", "app/program.o"]);
    }
    linker
        .args(["-o", "linked"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    // Both queued stack hosts have identical capacities. Prefer the larger
    // process arena for programs that require writable globals either way.
    if try_frame
        && !object.direct_line
        && object.output_lines <= sources::INLINE_LINES
        && object.value_slots <= sources::STACK_SLOTS
    {
        fs::write(dir.join("host.o"), host!("frame"))?;
        let probe = linker.output()?;
        if !probe.status.success() {
            return build_error(format!(
                "thin frame link failed ({}): {}",
                probe.status,
                String::from_utf8_lossy(&probe.stderr).trim()
            ));
        }
        let image = dir.join("linked");
        if read_only_image(&fs::read(&image)?) {
            export(host!("frame"))?;
            return Ok(image);
        }
    }
    fs::write(dir.join("host.o"), host)?;
    let child = linker.spawn()?;

    // Do the optional export while the linker runs. Always reap it, even
    // when validation rejects the lockfile. Neither output is published
    // until both operations have succeeded.
    let exported = export(host);
    let result = child.wait_with_output();
    exported?;
    let result = result?;
    if !result.status.success() {
        return build_error(format!(
            "thin host: /usr/bin/cc exited with {}: {}",
            result.status,
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    Ok(dir.join("linked"))
}

pub(super) fn retain_lock(
    paths: &CargoProjectPaths<'_>,
    workspace: Option<&Path>,
    name: &str,
) -> MResult<()> {
    let seed = workspace
        .map(|w| fs::read(w.join("Cargo.lock")))
        .transpose()?;
    // The public entry point has validated the package name.
    let lock = LOCK.replace(
        "name = \"mech-prebuilt-runtime\"",
        &format!("name = \"{name}\""),
    );
    mech_build::install_frozen_project_lockfile(
        paths,
        seed.as_deref().unwrap_or(LOCK.as_bytes()),
        lock.as_bytes(),
    )
}

#[cfg(test)]
#[test]
fn frame_choice_checks_final_permissions() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    assert!(!read_only_image(&[]));
    for (source, expected) in [
        ("int main(void) { return 0; }", true),
        ("volatile int x; int main(void) { return x; }", false),
        ("volatile int x = 3; int main(void) { return x; }", false),
    ] {
        fs::write(dir.join("test.c"), source).unwrap();
        let status = Command::new("/usr/bin/cc")
            .current_dir(dir)
            .args([
                "-arch",
                "arm64",
                "-Wl,-bind_at_load",
                "test.c",
                "-o",
                "linked",
            ])
            .status()
            .unwrap();
        assert!(status.success());
        let image = fs::read(dir.join("linked")).unwrap();
        assert_eq!(read_only_image(&image), expected);
        assert!(!read_only_image(&image[..16]));
    }
}
