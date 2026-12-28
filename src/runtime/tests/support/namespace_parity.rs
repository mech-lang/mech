//! Independent producers, aliases and name collisions in the retained document.
use super::*;

const CALENDAR: &str = r#"<month> ::= <u8:1..=12>
<day> ::= <u8:1..=31>
six() => <month> := month(6).
take(m<month>) => (v<u8>) :=
  raw<u8:1..=12> := m
  v := raw.
<+ month
<+ day
<+ six
<+ take"#;

const PUBLIC: &str = "+> calendar/{<month>, six, take}\n<+ <month>\n<+ six\n<+ take";
const LIBRARIES: &[(&str, &str)] = &[("calendar", CALENDAR), ("opaque", PUBLIC)];
const LOCAL: &str = "month(x<u8>) => <u8> := x.";

fn check(ex: &GraphNumericBackend, opt: Optimizations, source: &str, expected: u8) {
    on_modules(ex, opt, source, Default::default(), LIBRARIES, |rt| {
        assert_eq!(output(rt), Data::U8(expected), "{source}");
    });
}

#[test]
fn selective_imports_keep_the_two_namespaces_distinct() {
    cpu(selections)
}

pub fn selections(ex: &GraphNumericBackend, opt: Optimizations) {
    for header in [
        "+> calendar/{<month>, day}\n+> calendar/{take, six}",
        "+> calendar/{⟨month⟩, day}\n+> calendar/{take, six}",
    ] {
        check(
            ex,
            opt,
            &format!("{header}\nx<month> := six()\ny<day> := day(6)\ntake(x)"),
            6,
        );
        for (expr, reason) in [
            ("month(6)", "inaccessible constructor month"),
            ("x<month> := 6", "private constructor calendar/month"),
            (
                "take(day(6))",
                "expected calendar/month, found calendar/day",
            ),
        ] {
            reject_module(opt, &format!("{header}\n{expr}"), LIBRARIES, reason);
        }
    }
    check(
        ex,
        opt,
        "+> calendar\nx<calendar/month> := calendar/month(5)\ncalendar/take(x)",
        5,
    );
    check(ex, opt, "+> calendar/*\nx<month> := month(7)\ntake(x)", 7);
    for alias in [
        "+> birth-month := calendar/month",
        "+> <period> := calendar/<month>",
    ] {
        let expression = if alias.contains("birth-month") {
            "x<birth-month> := birth-month(6)"
        } else {
            "x<period> := six()"
        };
        for header in [format!("{LOCAL}\n{alias}"), format!("{alias}\n{LOCAL}")] {
            check(
                ex,
                opt,
                &format!("{header}\n+> calendar/{{take, six}}\n{expression}\ntake(x) + month(1u8)"),
                7,
            );
        }
    }
}

#[test]
fn reexports_preserve_direct_rights_without_granting_new_ones() {
    cpu(reexports)
}

pub fn reexports(ex: &GraphNumericBackend, opt: Optimizations) {
    let import = "+> opaque/{<month>, six, take}";
    for base in [import, "+> opaque/*"] {
        check(
            ex,
            opt,
            &format!("{base}\n<alias> := <month>\nx<alias> := six()\ntake(x)"),
            6,
        );
        for (body, reason) in [
            ("x<month> := 0", "private constructor calendar/month"),
            ("x<month> := 6", "private constructor calendar/month"),
            (
                "<alias> := <month>\nx<alias> := 6",
                "private constructor calendar/month",
            ),
            ("month(6)", "inaccessible constructor month"),
            ("raw<u8:1..=12> := six()", "cannot unwrap calendar/month"),
            ("real(six())", "requires a numeric value"),
        ] {
            reject_module(opt, &format!("{base}\n{body}"), LIBRARIES, reason);
        }
        for again in ["+> calendar/month", "+> calendar/{<month>, month}"] {
            for source in [format!("{base}\n{again}"), format!("{again}\n{base}")] {
                check(
                    ex,
                    opt,
                    &format!("{source}\nx<month> := month(7)\ntake(x)"),
                    7,
                );
            }
        }
    }
    reject_module(
        opt,
        "+> opaque/month\nmonth(6)",
        LIBRARIES,
        "missing export month",
    );
}

fn conflict(opt: Optimizations, source: &str, modules: &[(&str, &str)], details: &[&str]) {
    let result = module_builder(modules)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(source);
    let diagnostic = format!(
        "{:?}",
        result
            .err()
            .unwrap_or_else(|| panic!("unexpected acceptance of {source}"))
    );
    assert!(
        diagnostic.contains("CanonicalProgramCompilationError")
            && !diagnostic.contains("unsupported")
            && details.iter().all(|s| diagnostic.contains(s)),
        "{source}\nexpected {details:?} in {diagnostic}"
    );
}

#[test]
fn constructor_collisions_name_both_sites_in_either_order() {
    cpu(|_, opt| {
        for selected in ["+> calendar/month", "+> calendar/*"] {
            for source in [
                format!("{LOCAL}\n{selected}"),
                format!("{selected}\n{LOCAL}"),
            ] {
                conflict(
                    opt,
                    &source,
                    LIBRARIES,
                    &[
                        "constructor",
                        "calendar/month",
                        "function",
                        "line 1",
                        "line 2",
                        "rename",
                        "Use +> imported-month := calendar/month",
                    ],
                );
            }
        }
        for source in ["+> calendar/*\n+> other/*", "+> other/*\n+> calendar/*"] {
            conflict(
                opt,
                source,
                &[
                    ("calendar", CALENDAR),
                    ("other", "<month> ::= <u8>\n<+ month"),
                ],
                &["calendar/month", "other/month", "line 1", "line 2"],
            );
        }
    });
}

#[test]
fn conflicting_kind_imports_identify_the_prior_declaration() {
    cpu(|_, opt| {
        for source in [
            "+> calendar/month\n<month> := <u8>",
            "<month> := <u8>\n+> calendar/month",
        ] {
            conflict(
                opt,
                source,
                LIBRARIES,
                &["month", "calendar/month", "line 1", "line 2"],
            );
        }
    });
}

#[test]
fn ordinary_declarations_share_the_same_conflict_check() {
    cpu(|_, opt| {
        for prefix in ["", "d<m> := 1\n"] {
            let lines = if prefix.is_empty() {
                ["line 1", "line 2"]
            } else {
                ["line 2", "line 3"]
            };
            for (lhs, rhs) in [
                (LOCAL, "month(i<u64>) => <u64> := i."),
                (LOCAL, "month := 7u8"),
                (LOCAL, "+> month := math/sqrt"),
                ("+> month := math/sqrt", "+> month := math/sin"),
                ("<month> := <u8>", "<month> := <u16>"),
            ] {
                for (a, b) in [(lhs, rhs), (rhs, lhs)] {
                    conflict(
                        opt,
                        &format!("{prefix}{a}\n{b}\n1"),
                        &[],
                        &["month", lines[0], lines[1]],
                    );
                }
            }
        }
    });
}

#[test]
fn root_code_fences_keep_declarations_and_ignore_inactive_scopes() {
    cpu(fences)
}

pub fn fences(ex: &GraphNumericBackend, opt: Optimizations) {
    for prelude in ["", "unit<m> := 1\n"] {
        let body = format!(
            "{prelude}```mech\nfirst := 7u8\n```\n\n```mech:disabled\nfirst<m> := 9\n```\n\n```mech:hidden\nsecond := first + 1u8\n```\n\nsecond"
        );
        check(ex, opt, &body, 8);
    }
    let source =
        "```mech\n+> calendar/{month, take}\n```\n\n```mech\nv<month> := month(7)\n```\n\ntake(v)";
    check(ex, opt, source, 7);
}

#[test]
fn imported_modules_resolve_exact_names_without_file_aliases() {
    cpu(source_names)
}

pub fn source_names(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = "+> calendar/six\n+> calendar/take\ntake(six())";
    for prefix in ["", "unit<m> := 1\n"] {
        let source = format!("{prefix}{source}");
        for name in ["calendar", "./calendar.mec"] {
            // Each host exposes exactly one spelling. No fallback resolver
            // or source files are installed when loading the artifact.
            let sources = || {
                builder().source_resolver(
                    mech_runtime::InMemorySourceResolver::new().with_string(name, CALENDAR),
                )
            };
            on_resolver(ex, opt, &source, Default::default(), sources, None, |rt| {
                assert_eq!(output(rt), Data::U8(6))
            });
        }
    }
}

#[test]
fn child_declarations_do_not_shadow_the_active_unit() {
    cpu(scopes)
}

pub fn scopes(ex: &GraphNumericBackend, opt: Optimizations) {
    for scope in ["disabled", "child"] {
        for src in [
            format!("```mech:{scope}\n<m> := <u8>\n```\n\nout<m> := 1.5\nout"),
            format!("out<m> := 1.5\n\n```mech:{scope}\n<m> := <u8>\n```\n\nout"),
        ] {
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1.5)));
            });
        }
    }
    check(ex, opt, "<m> := <u8>\nout<m> := 7\nout", 7);
}

#[test]
fn private_results_can_be_forwarded_without_naming_the_hidden_kind() {
    cpu(private_results)
}

pub fn private_results(ex: &GraphNumericBackend, opt: Optimizations) {
    let private = CALENDAR.replace("<+ month\n<+ day\n", "");
    let modules = &[("calendar", private.as_str())];
    let import = "+> calendar/{six, take}";
    on_modules(
        ex,
        opt,
        &format!("{import}\nx := six()\ntake(x)"),
        Default::default(),
        modules,
        |rt| {
            assert_eq!(output(rt), Data::U8(6));
        },
    );
    for (body, reason) in [
        ("x<month> := six()", "unknown kind 'month'"),
        ("month(6)", "inaccessible constructor month"),
        ("+> calendar/month\nmonth(6)", "missing export month"),
        (
            "+> calendar/<month>\nx<month> := six()",
            "missing export <month>",
        ),
        ("x<u8:1..=12> := six()", "cannot unwrap calendar/month"),
    ] {
        reject_module(opt, &format!("{import}\n{body}"), modules, reason);
    }
}

#[test]
fn navigation_requires_exact_unwrapping_in_the_defining_module() {
    cpu(navigation)
}

pub fn navigation(ex: &GraphNumericBackend, opt: Optimizations) {
    let nav = r#"<heading> ::= <u64:0..360>
from-degrees(x<u64>) => (h<heading>) :=
  wrapped<u64:0..360> := x % 360
  h := heading(wrapped).
degrees(h<heading>) => (d<u64>) :=
  raw<u64:0..360> := h
  d := raw.
<+ <heading>
<+ from-degrees
<+ degrees"#;
    let client = "+> navigation/*\ndegrees(from-degrees(450))";
    let modules = &[("navigation", nav)];
    on_modules(ex, opt, client, Default::default(), modules, |rt| {
        assert_eq!(output(rt), Data::U64(90));
    });
    for (expr, reason) in [
        ("heading(90)", "inaccessible constructor heading"),
        ("90<heading>", "private constructor navigation/heading"),
        ("h<heading> := 90", "private constructor navigation/heading"),
        (
            "r<u64:0..360> := from-degrees(90)",
            "cannot unwrap navigation/heading",
        ),
    ] {
        reject_module(opt, &format!("+> navigation/*\n{expr}"), modules, reason);
    }
    let wrong = nav.replace("raw<u64:0..360>", "raw<u64>");
    reject_module(
        opt,
        client,
        &[("navigation", &wrong)],
        "cannot unwrap navigation/heading",
    );
}

#[test]
fn parameterized_families_preserve_their_origin_and_arguments() {
    cpu(families)
}

pub fn families(ex: &GraphNumericBackend, opt: Optimizations) {
    let geo = r#"<vector3(*T)> := <matrix(T, 3, 1)>
<point(*T)> ::= <vector3(T)>
<direction(*T)> ::= <vector3(T)>
<location(*T)> := <point(T)>
first(p<point(f64)>) => <f64> := p[1].
<+ point
<+ direction
<+ <location>
<+ first"#;
    let bridge = "+> geo/*\n<+ point\n<+ direction\n<+ <location>\n<+ first";
    let modules = &[("geo", geo), ("bridge", bridge), ("other", geo)];
    for module in ["geo", "bridge"] {
        let head = format!("+> {module}/{{point,direction,<location>,first}}");
        let source = format!("{head}\np<location(f64)> := point([1; 2; 3])\nfirst(p)");
        on_modules(ex, opt, &source, Default::default(), modules, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1.)));
        });
        for (expr, reason) in [
            (
                "first(direction([1; 2; 3]))",
                "expected geo/point, found geo/direction",
            ),
            (
                "+> foreign := other/point\nfirst(foreign([1; 2; 3]))",
                "expected geo/point, found other/point",
            ),
            (
                "first(point([1u8; 2u8; 3u8]))",
                "expected <point(f64)>, found <point(u8)>",
            ),
            ("first([1; 2; 3])", "explicit constructor geo/point"),
            ("location([1; 2; 3])", "inaccessible constructor location"),
        ] {
            reject_module(opt, &format!("{head}\n{expr}"), modules, reason);
        }
    }
}

#[test]
fn opaque_outputs_keep_type_and_size_arguments_after_alias_expansion() {
    cpu(identities)
}

pub fn identities(ex: &GraphNumericBackend, opt: Optimizations) {
    use std::cell::Cell;
    let lib = "<tag(*A, *B, n<u64>)> ::= <u8>\n<+ tag";
    let relay = "+> geo/tag\n<alias(*X, *Y, k<u64>)> := <tag(X, Y, k)>\n<+ tag\n<+ <alias>";
    let modules = &[("geo", lib), ("bridge", relay), ("other", lib)];
    let identity = |source: &str| {
        let saved = Cell::new(None);
        on_modules(ex, opt, source, Default::default(), modules, |rt| {
            let result = rt.program_output_value().unwrap().unwrap();
            let id = result.opaque_identity().expect("nominal result");
            assert_eq!(result.format_repl_kind(), "opaque");
            if let Some(previous) = saved.replace(Some(id)) {
                assert_eq!(id, previous, "{source}");
            }
        });
        saved.get().unwrap()
    };
    let direct = identity("+> geo/tag\nx<tag(f64, u8, 3)> := 5\nx");
    for client in [
        "+> bridge/*\nx<alias(f64, u8, 3)> := 5\nx",
        "+> stamp := geo/tag\nx<stamp(f64, u8, 3)> := 5\nx",
        "+> geo/tag\n<scalar> := <f64>\nx<tag(scalar, u8, 3)> := 5\nx",
    ] {
        assert_eq!(direct, identity(client), "{client}");
    }
    for client in [
        "+> other/tag\nx<tag(f64, u8, 3)> := 5\nx",
        "+> geo/tag\nx<tag(f32, u8, 3)> := 5\nx",
        "+> geo/tag\nx<tag(f64, u16, 3)> := 5\nx",
        "+> geo/tag\nx<tag(f64, u8, 4)> := 5\nx",
    ] {
        assert_ne!(direct, identity(client), "{client}");
    }
    let take = "+> bridge/*\nread(x<tag(f64, u8, 3)>) => <u8> := 5.";
    let source = format!("{take}\np<alias(f64, u8, 3)> := 6\nread(p)");
    on_modules(ex, opt, &source, Default::default(), modules, |rt| {
        assert_eq!(output(rt), Data::U8(5))
    });
    reject_module(
        opt,
        &source.replace("p<alias(f64, u8", "p<alias(f64, u16"),
        modules,
        "expected <tag(f64, u8, 3)>, found <tag(f64, u16, 3)>",
    );
    reject_module(
        opt,
        &source.replace("p<alias(f64, u8, 3", "p<alias(f64, u8, 4"),
        modules,
        "shape mismatch: expected 3, found 4",
    );
}

#[test]
fn type_and_size_arguments_are_checked_in_the_defining_scope() {
    cpu(arguments);
}

pub fn arguments(ex: &GraphNumericBackend, opt: Optimizations) {
    let lib = "<base> := <f64>\n<square(*T, n<u64>)> := <[T]:n,n>\n<patch(n<u64>)> := <square(base, n)>\n<+ <square>\n<+ <patch>";
    let modules = &[("grid", lib)];
    for annotation in ["patch(3)", "square(f64, 3)"] {
        let source =
            format!("+> grid/*\n<base> := <u8>\na<{annotation}> := [1 2 3; 4 5 6; 7 8 9]\na[2]");
        on_modules(ex, opt, &source, Default::default(), modules, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(4.)));
        });
    }
    for (bad, reason) in [
        ("square(3, f64)", "expected a kind, found size '3'"),
        ("square(f64, u8)", "expected a size, found kind 'u8'"),
        ("square(f64)", "expects 2 kind or size arguments"),
        ("square(f64, 2)", "shape mismatch"),
    ] {
        let source = format!("+> grid/*\na<{bad}> := [1 2 3; 4 5 6; 7 8 9]\na[2]");
        reject_module(opt, &source, modules, reason);
    }
}
