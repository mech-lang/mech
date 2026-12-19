use std::{env, error::Error, path::Path};
extern crate winres;

#[cfg(all(feature = "cranelift_build", target_os = "macos", target_arch = "aarch64"))]
#[path = "src/cli/commands/prebuild_thin.rs"]
mod prebuild_thin;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rustc-check-cfg=cfg(mech_prebuilt_thin)");
    println!("cargo::rustc-check-cfg=cfg(mech_thin_scoped)");
    #[cfg(all(feature = "cranelift_build", target_os = "macos", target_arch = "aarch64"))]
    if env::var("HOST") == env::var("TARGET") && env::var("PROFILE").as_deref() == Ok("release") {
        println!("cargo::rerun-if-changed=Cargo.lock");
        prebuild_thin::build()?;
        println!("cargo::rustc-cfg=mech_prebuilt_thin");
    }

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64")
    {
        // Apple Silicon targets macOS 11 or later. Chained fixups let dyld
        // relocate the compiler's static pointers directly from its pages.
        println!("cargo::rustc-link-arg=-Wl,-fixup_chains");
    }

    if cfg!(target_os = "windows") {
        let mut res = winres::WindowsResource::new();
        res.set_icon("mech.ico");
        res.compile().unwrap();
    }

    if Path::new("src/wasm/pkg/mech_wasm_bg.wasm").exists() {
        println!("cargo:rustc-cfg=has_file_wasm");
    }

    if Path::new("src/wasm/pkg/mech_wasm.js").exists() {
        println!("cargo:rustc-cfg=has_file_js");
    }

    println!("cargo::rustc-check-cfg=cfg(has_file_project_js)");
    println!("cargo::rustc-check-cfg=cfg(has_file_document_js)");
    println!("cargo::rustc-check-cfg=cfg(has_file_shim)");
    println!("cargo::rustc-check-cfg=cfg(has_file_stylesheet)");
    println!("cargo::rustc-check-cfg=cfg(has_file_wasm)");
    println!("cargo::rustc-check-cfg=cfg(has_file_js)");
    println!("cargo::rerun-if-changed=include/project.js");
    println!("cargo::rerun-if-changed=include/document.js");
    println!("cargo::rerun-if-changed=include/presentation.js");
    println!("cargo::rerun-if-changed=include/browser-compute.js");
    println!("cargo::rerun-if-changed=include/index.html");
    println!("cargo::rerun-if-changed=include/style.css");
    println!("cargo::rerun-if-changed=include/mech-source.css");
    println!("cargo::rerun-if-changed=include/mechdown.css");
    println!("cargo::rerun-if-changed=include/mech-repl.css");
    println!("cargo::rerun-if-changed=src/wasm/pkg/mech_wasm.js");
    println!("cargo::rerun-if-changed=src/wasm/pkg/mech_wasm_bg.wasm");

    if Path::new("include/project.js").exists() {
        println!("cargo:rustc-cfg=has_file_project_js");
    }

    if Path::new("include/document.js").exists() {
        println!("cargo:rustc-cfg=has_file_document_js");
    }

    if Path::new("include/index.html").exists() {
        println!("cargo:rustc-cfg=has_file_shim");
    }

    if Path::new("include/style.css").exists() {
        println!("cargo:rustc-cfg=has_file_stylesheet");
    }

    Ok(())
}
