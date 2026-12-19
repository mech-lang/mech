use std::{env, fs, path::PathBuf};

fn main() {
    if env::var_os("CARGO_FEATURE_CANONICAL_NATIVE_PROGRAM_HOST").is_none() {
        return;
    }

    for name in [
        "mech_thin_prebuilt",
        "mech_thin_scoped",
        "mech_thin_jit",
        "mech_thin_byte_entry",
        "mech_thin_byte_fallback",
        "mech_thin_direct_line",
        "mech_thin_inline_input",
        "mech_thin_direct_allocator",
        "mech_thin_macos_release",
    ] {
        println!("cargo:rustc-check-cfg=cfg({name})");
    }
    println!("cargo:rustc-cfg=mech_thin_jit");
    let destination = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("thin_host");
    fs::create_dir_all(&destination).unwrap();

    // Compile the same host helpers as the standalone template. Resolve
    // these private compiler imports by Rust address, independent of whether
    // the executable exports dynamic symbols.
    let templates = "../../src/cli/commands/templates";
    let mut tables =
        String::from("\nconst JIT_SYMBOL_TABLES: &[&[(&str, *const u8)]] = &[\n    JIT_SYMBOLS,\n");
    let mut lookup = String::from(
        "\npub(super) fn interpreted_symbol(name: &str) -> Option<InterpretedSymbol> {\n",
    );
    for (module, file) in [
        ("flow", "thin_flow.rs.in"),
        ("line_prefix", "thin_line_prefix.rs.in"),
        ("matrix", "thin_matrix.rs.in"),
        ("sparse_matrix", "thin_sparse_matrix.rs.in"),
        ("string_map", "thin_string_map.rs.in"),
        ("text", "thin_text.rs.in"),
        ("text_row", "thin_text_row.rs.in"),
    ] {
        let source = read(&format!("{templates}/{file}"));
        let exports = exported_symbols(&source);
        let mut symbols = symbol_table(&exports);
        symbols.push_str(&interpreted_symbols(&exports, "super::InterpretedSymbol"));
        let source = source.replace("#[unsafe(no_mangle)]\n", "");
        fs::write(destination.join(format!("{module}.rs")), source + &symbols).unwrap();
        tables.push_str(&format!("    {module}::JIT_SYMBOLS,\n"));
        lookup.push_str(&format!(
            "    if let Some(symbol) = {module}::lookup_interpreted_symbol(name) {{ return Some(symbol); }}\n"
        ));
    }
    for (module, source) in [
        ("process", format!("{templates}/thin_process.rs.in")),
        ("storage", format!("{templates}/thin_storage.rs.in")),
        ("decimal_lines", format!("{templates}/thin_decimal_lines.rs.in")),
        ("small_table", format!("{templates}/thin_small_table.rs.in")),
        (
            "dense_solve",
            "../../src/engine/src/resident/numeric/dense_solve.rs".into(),
        ),
        (
            "positional",
            "../../src/core/src/selector/positional.rs".into(),
        ),
        (
            "text_number",
            "../../src/core/src/type_system/text_number.rs".into(),
        ),
        (
            "text_radix",
            "../../src/engine/src/intrinsics/text_radix.rs".into(),
        ),
    ] {
        fs::write(destination.join(format!("{module}.rs")), read(&source)).unwrap();
    }

    let main = read(&format!("{templates}/thin_main.rs.in"));
    let exports = exported_symbols(&main);
    tables.push_str("];\n");
    let mut register = symbol_table(&exports) + &tables;
    register.push_str(
        r#"
pub(super) fn register_symbols(builder: &mut cranelift_jit::JITBuilder) {
    // Cranelift caches the imports it resolves. A source program typically
    // uses only a few helpers, so register the lookup rather than every entry.
    builder.symbol_lookup_fn(Box::new(jit_symbol));
}

fn jit_symbol(name: &str) -> Option<*const u8> {
    // Retain the last definition if multiple tables provide the same name.
    JIT_SYMBOL_TABLES.iter().flat_map(|table| table.iter()).rev()
        .find_map(|&(symbol, address)| (symbol == name).then_some(address))
}

pub(super) fn has_jit_symbol(name: &str) -> bool {
    jit_symbol(name).is_some()
}
"#,
    );
    register.push_str(
        "\npub(super) type WordCall = unsafe fn(&[u64]) -> u64;\n\
         type InterpretedSymbol = (usize, u8, WordCall);\n",
    );
    register.push_str(&interpreted_symbols(&exports, "InterpretedSymbol"));
    lookup.push_str("    lookup_interpreted_symbol(name)\n}\n");
    register.push_str(&lookup);
    let constants = "\nconst VALUE_SLOTS: usize = 0;\nconst OUTPUT_LINES: usize = 0;\n\
        const INLINE_TEXT_BYTES: usize = super::super::ThinProgramObject::INLINE_TEXT_BYTES;\n\
        const ASCII_SPAN_OWNER: u64 = super::super::ThinProgramObject::ASCII_SPAN_OWNER;\n";
    let module = destination.join("host.rs");
    fs::write(
        &module,
        main.replace("#[unsafe(no_mangle)]\n", "") + constants + &register,
    )
    .unwrap();
    fs::write(
        destination.join("mod.rs"),
        format!("#[allow(dead_code)]\n#[path = {module:?}]\nmod host;\n"),
    )
    .unwrap();
}

fn read(path: &str) -> String {
    println!("cargo:rerun-if-changed={path}");
    fs::read_to_string(path).unwrap()
}

struct Export<'a> {
    attributes: Vec<&'a str>,
    name: &'a str,
    signature: &'a str,
}

fn exported_symbols(mut source: &str) -> Vec<Export<'_>> {
    let mut attributes = Vec::new();
    let mut exported = false;
    let mut result = Vec::new();
    let mut export_macro = None;
    let mut macros = Vec::<Export<'_>>::new();
    while !source.is_empty() {
        let (raw, rest) = source.split_once('\n').unwrap_or((source, ""));
        let line = raw.trim();
        if let Some(definition) = line.strip_prefix("macro_rules! ") {
            export_macro = definition.split_whitespace().next();
        } else if raw == "}" {
            export_macro = None;
        }
        if line.starts_with("#[cfg(") {
            attributes.push(line);
        } else if line == "#[unsafe(no_mangle)]" {
            exported = true;
        } else {
            if exported
                && let Some((symbol, _)) = line
                    .trim_start_matches("unsafe ")
                    .strip_prefix("extern \"C\" fn ")
                    .and_then(|rest| rest.split_once('('))
            {
                let signature = source.split_once('(').unwrap().1;
                if symbol.starts_with("mech_thin_") {
                    result.push(Export {
                        attributes: std::mem::take(&mut attributes),
                        name: symbol,
                        signature,
                    });
                } else if symbol == "$name"
                    && let Some(name) = export_macro
                {
                    // The template's helper wrappers take the exported name
                    // as their first argument and share this C ABI signature.
                    macros.push(Export {
                        attributes: std::mem::take(&mut attributes),
                        name,
                        signature,
                    });
                }
            } else if let Some((name, args)) = line.split_once("!(")
                && let Some(template) = macros.iter().find(|template| template.name == name)
                && let Some((symbol, _)) = args.split_once(',')
                && symbol.trim().starts_with("mech_thin_")
            {
                attributes.extend_from_slice(&template.attributes);
                result.push(Export {
                    attributes: std::mem::take(&mut attributes),
                    name: symbol.trim(),
                    signature: template.signature,
                });
            }
            attributes.clear();
            exported = false;
        }
        source = rest;
    }
    result
}

fn symbol_table(exports: &[Export<'_>]) -> String {
    let mut result = String::from("\npub(super) const JIT_SYMBOLS: &[(&str, *const u8)] = &[\n");
    for Export {
        attributes, name, ..
    } in exports
    {
        for attribute in attributes {
            result.push_str(&format!("    {attribute}\n"));
        }
        result.push_str(&format!("    ({name:?}, {name} as *const u8),\n"));
    }
    result.push_str("];\n");
    result
}

fn interpreted_symbols(exports: &[Export<'_>], result_type: &str) -> String {
    // Preserve the Rust signatures of the C ABI helpers. Each thunk reconstructs
    // the typed arguments instead of calling through a differently typed pointer.
    let mut output = format!(
        "\n#[allow(unused_unsafe)]\npub(super) fn lookup_interpreted_symbol(name: &str) -> Option<{result_type}> {{\n    match name {{\n"
    );
    for Export {
        attributes,
        name,
        signature,
    } in exports
    {
        let Some((params, result)) = signature.split_once(')') else {
            continue;
        };
        let Some((result, _)) = result
            .trim_start()
            .strip_prefix("->")
            .and_then(|rest| rest.split_once('{'))
        else {
            continue;
        };
        let width = match result.trim() {
            "i32" | "u32" => 4,
            "u64" | "i64" | "Handle" => 8,
            pointer if pointer.starts_with("*const ") || pointer.starts_with("*mut ") => 8,
            _ => continue,
        };
        let arguments = params
            .split(',')
            .filter(|p| !p.trim().is_empty())
            .enumerate()
            .map(|(index, param)| {
                let (_, ty) = param.split_once(':')?;
                Some(match ty.trim() {
                    "&mut Context" => format!("&mut *(words[{index}] as *mut Context)"),
                    "&Context" => format!("&*(words[{index}] as *const Context)"),
                    ty @ ("u64" | "i64" | "usize" | "Handle") => format!("words[{index}] as {ty}"),
                    ty if ty.starts_with("*const ") || ty.starts_with("*mut ") => {
                        format!("words[{index}] as _")
                    }
                    _ => return None,
                })
            })
            .collect::<Option<Vec<_>>>();
        let Some(arguments) = arguments else { continue };
        for attribute in attributes {
            output.push_str(&format!("        {attribute}\n"));
        }
        let arity = arguments.len();
        let arguments = arguments.join(", ");
        let words = if arity == 0 { "_words" } else { "words" };
        output.push_str(&format!(
            "        {name:?} => Some(({arity}, {width}, |{words}| unsafe {{ {name}({arguments}) as u64 }})),\n"
        ));
    }
    output.push_str("        _ => None,\n    }\n}\n");
    output
}
