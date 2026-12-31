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
fn local_conflicts_preserve_binding_ranges_across_unrelated_declarations() {
    cpu(|_, opt| {
        for body in [
            "rate<u8> := 2\nrate := 3u8",
            "rate := 2u8\n(total, rate) := (1u8, 3u8)",
            "```mech\n(rate, total) := (2u8, 1u8)\n```\n\n```mech:hidden\nrate<u8> := 3\n```",
        ] {
            let ranges = body
                .match_indices("rate")
                .map(|(start, stem)| format!("bytes {start}..{})", start + stem.len()))
                .collect::<Vec<_>>();
            assert_eq!(ranges.len(), 2);
            for suffix in ["", "tag<m> := 1\n"] {
                conflict(
                    opt,
                    &format!("{body}\n\n{suffix}1"),
                    &[],
                    &["value rate", &ranges[0], &ranges[1]],
                );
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

fn opaque_result(
    ex: &GraphNumericBackend,
    opt: Optimizations,
    modules: &[(&str, &str)],
    source: &str,
) -> [u8; 32] {
    use std::cell::Cell;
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
}

#[test]
fn a_refinement_is_not_a_nominal_declaration() {
    cpu(refinement_identity)
}

pub fn refinement_identity(ex: &GraphNumericBackend, opt: Optimizations) {
    let declarations = "<month-number> := <u8:1..=12>\n<month> ::= <month-number>\n<day> ::= <u8:1..=31>\n<+ month\n<+ day";
    let modules = &[("calendar", declarations), ("other", declarations)];
    let identity = |source: &str| opaque_result(ex, opt, modules, source);
    let month = identity("+> calendar/month\nmonth(6)");
    assert_eq!(
        month,
        identity("+> calendar/month\nj<u8:1..=12> := 6\nmonth(j)")
    );
    assert_eq!(
        month,
        identity("+> calendar/month\n<alias> := <month>\nx<alias> := month(6)\nx")
    );
    assert_ne!(month, identity("+> calendar/day\nday(6)"));
    assert_ne!(month, identity("+> other/month\nmonth(6)"));
    on_routes(
        ex,
        opt,
        &format!("{declarations}\nx<month-number> := 6\nx"),
        |rt| {
            assert!(
                rt.program_output_value()
                    .unwrap()
                    .unwrap()
                    .opaque_identity()
                    .is_none()
            );
            assert_eq!(output(rt), Data::U8(6));
        },
    );
    for (value, category) in [
        ("j", "explicit constructor calendar/month"),
        ("day(6)", "binding x: expected <month>, found <day>"),
        (
            "other/month(6)",
            "binding x: expected <month>, found <other/month>",
        ),
    ] {
        reject_module(
            opt,
            &format!(
                "+> calendar/{{month, day}}\n+> other\nj<u8:1..=12> := 6\nx<month> := {value}\nx"
            ),
            modules,
            category,
        );
    }
}

#[test]
fn opaque_outputs_keep_type_and_size_arguments_after_alias_expansion() {
    cpu(identities)
}

pub fn identities(ex: &GraphNumericBackend, opt: Optimizations) {
    let lib = "<tag(*A, *B, n<u64>)> ::= <u8>\n<+ tag";
    let relay = "+> geo/tag\n<alias(*X, *Y, k<u64>)> := <tag(X, Y, k)>\n<+ tag\n<+ <alias>";
    let modules = &[("geo", lib), ("bridge", relay), ("other", lib)];
    let identity = |source: &str| opaque_result(ex, opt, modules, source);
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

#[test]
fn enum_declarations_and_atoms_keep_their_nominal_schema() {
    cpu(enumerations)
}

#[test]
fn enum_payloads_and_linked_provenance() {
    cpu(constructors)
}

#[test]
fn enum_payloads_preserve_aliased_integer_intervals() {
    cpu(payload_limits)
}

pub fn payload_limits(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::EnumDraft;
    for (prefix, reason) in [
        ("", "integer-interval-violation"),
        ("d<m> := 1\n", "outside interval"),
    ] {
        for declaration in [
            "<limit> := <u8:1..=12>\n<message> := :data<limit> | :missing",
            "<message> := :data<u8:1..=12> | :missing",
        ] {
            let make = |n| format!("{prefix}{declaration}\nout<message> := :data({n})\nout");
            rejects(opt, &make(13), reason);
            on_declared(ex, opt, &make(12), |rt| {
                assert_eq!(
                    output(rt),
                    Data::Enum(EnumDraft {
                        ordinal: 0,
                        payload: Some(Box::new(Data::U8(12)))
                    })
                );
            });
        }
    }
}

#[test]
fn ordered_quantities_never_drop_a_live_dependency() {
    use mech_runtime::{InMemorySourceResolver, ModuleBuildOptions, SourceRequest};
    for body in [
        "~offset<m> := 0\noffset += 1<m>",
        "offset<m> := 1\npositive! := offset > 0<m>",
    ] {
        let resolver = InMemorySourceResolver::new()
            .with_string("first.mec", "distance<m> := 3")
            .with_string("second.mec", "+> steps/{next}\nanswer := next(distance)")
            .with_string("steps", format!("{body}\nnext(d<m>) => <m> := d.\n<+ next"));
        let mut compiler = builder()
            .source_resolver(resolver)
            .build_compiler()
            .unwrap();
        let error = compiler
            .compile_canonical_roots(
                &[
                    SourceRequest::new("first.mec"),
                    SourceRequest::new("second.mec"),
                ],
                ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            )
            .unwrap_err();
        assert!(
            format!("{error:?}").contains("requires live top-level evaluation"),
            "{error:?}"
        );
    }
}

fn signal_source(name: &str) -> mech_runtime::ResolvedSource {
    use mech_core::{CanonicalNominalPath, MechSourceCode};
    use mech_runtime::{ResolvedSource, SourceKind};
    let source =
        "<signal> := :idle | :busy\nchosen() => <signal> := :busy.\n<+ <signal>\n<+ chosen";
    ResolvedSource::new(
        format!("{name}.mec"),
        format!("memory:{name}.mec"),
        MechSourceCode::String(source.to_owned()),
    )
    .with_kind(SourceKind::Mech)
    .retain_source_document(mech_syntax::document::Revision(0), Default::default())
    .unwrap()
    .with_nominal_origin(
        CanonicalNominalPath::new(vec!["pkg".to_owned(), "codes".to_owned()]).unwrap(),
    )
    .with_nominal_package_id("pkg@1")
}

fn enum_key(path: &[&str]) -> mech_core::NominalKey {
    let path = mech_core::CanonicalNominalPath::new(
        path.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
    )
    .unwrap();
    mech_core::NominalKey::from_path(mech_core::NominalKind::Enum, &path)
}

#[test]
fn ordered_quantities_keep_the_imported_enum_owner_and_reject_a_second_one() {
    use mech_runtime::{InMemorySourceResolver, ModuleBuildOptions, SourceRequest};
    let resolver = InMemorySourceResolver::new()
        .with_string("distance.mec", "distance<m> := 1")
        .with_string(
            "event.mec",
            "+> codes/{<signal>, chosen}\nevent<signal> := chosen()",
        )
        .with_string("other.mec", "+> extra/{chosen}\nother := chosen()")
        .with_source("codes", signal_source("codes"))
        .with_source("extra", signal_source("extra"));
    let mut compiler = builder()
        .source_resolver(resolver)
        .build_compiler()
        .unwrap();
    let mut roots = vec![
        SourceRequest::new("distance.mec"),
        SourceRequest::new("event.mec"),
    ];
    let options = ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]);
    let product = compiler.compile_canonical_roots(&roots, options).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
    for artifact in [product.artifact(), &decoded] {
        let [decl] = artifact.source_nominal_declarations() else {
            panic!("expected only the defining enum")
        };
        assert_eq!(decl.relative_path.as_ref(), ["signal"]);
        let mech_core::SchemaBody::Enum { key, .. } =
            artifact.schemas().get(decl.schema).unwrap().body()
        else {
            panic!("expected a nominal enum")
        };
        assert_eq!(*key, enum_key(&["pkg", "codes", "signal"]));
        assert_eq!(artifact.outputs().len(), 2);
        assert_eq!(artifact.outputs()[1].name, "event");
        assert!(
            artifact
                .slot_unit_key(artifact.outputs()[0].source)
                .is_some()
        );
    }
    roots.push(SourceRequest::new("other.mec"));
    let error = compiler
        .compile_canonical_roots(&roots, options)
        .unwrap_err();
    assert!(
        format!("{error:?}").contains("ambiguous-nominal-declaration-v1"),
        "{error:?}"
    );
}

#[test]
fn ordered_quantities_share_values_only_in_source_order() {
    use mech_runtime::{InMemorySourceResolver, ModuleBuildOptions, SourceRequest};
    for (first, second, message) in [
        (
            "distance<m> := 3",
            "time<s> := distance",
            "incompatible dimensions",
        ),
        (
            "distance<m> := later",
            "later<m> := 3",
            "unknown name later",
        ),
        (
            "distance<m> := 3",
            "distance<m> := 4",
            "variable-already-defined",
        ),
        (
            "twice(d<m>) => <m> := d + d.\ndistance<m> := 3",
            "result := twice(distance)",
            "unknown function",
        ),
    ] {
        let resolver = InMemorySourceResolver::new()
            .with_string("first.mec", first)
            .with_string("second.mec", second);
        let mut compiler = builder()
            .source_resolver(resolver)
            .build_compiler()
            .unwrap();
        let error = compiler
            .compile_canonical_roots(
                &[
                    SourceRequest::new("first.mec"),
                    SourceRequest::new("second.mec"),
                ],
                ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            )
            .unwrap_err();
        assert!(
            format!("{error:?}").contains(message),
            "{first} | {second}: {error:?}"
        );
    }
}

#[test]
fn dynamic_enum_payloads_keep_live_numeric_storage() {
    cpu(dynamic_payloads)
}

pub fn dynamic_payloads(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "d<m> := 1\n"] {
        let source = format!(
            "{prefix}<event> := :data<*>\n\
             ~n<u64> := 0\n~> tick {{ n += 1u64 }}\n\
             current<event> := :data(n)\n\
             result := current?\n\
               | :data(flag<bool>) => 100u64\n\
               | :data(value<u64>) => value\n\
               | * => 99u64.\nresult"
        );
        on_declared_modules(ex, opt, &source, &[], |rt| {
            assert_eq!(output(rt), Data::U64(0), "{source}");
            for expected in 1..=3 {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::U64(expected), "{source}");
            }
        });
    }
}

#[test]
fn structural_match_keeps_live_payloads_across_routes() {
    cpu(structural_match)
}

pub fn structural_match(ex: &GraphNumericBackend, opt: Optimizations) {
    let deps = [
        ("length", "scale(x<m>) => <m> := x.\n<+ scale"),
        ("lib", "+> length/scale\n<+ scale"),
    ];
    for prefix in ["", "d<m> := 1\n", "+> lib/scale\n"] {
        for sibling in ["", "idle := 0u64\n~> idle { local := 3u64 }\n"] {
            let source = format!(
                "{prefix}<event> := :pair<(bool,bool)>\n\
                 ~n<u64> := 0\n~> tick {{ n += 1u64 }}\n{sibling}\
                 current<event> := :pair((n == 1u64, n == 2u64))\n\
                 result := current?\n\
                   | :pair((true,*)) => 10u64\n\
                   | :pair((false,second)), second => 20u64\n\
                   | :pair((false,*)) => 30u64.\nresult"
            );
            on_declared_modules(ex, opt, &source, &deps, |rt| {
                assert_eq!(output(rt), Data::U64(30), "{source}");
                for expected in [10, 20, 30] {
                    rt.step_active_program().unwrap();
                    assert_eq!(output(rt), Data::U64(expected), "{source}");
                }
            });
        }
    }
}

pub fn constructors(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::EnumDraft;
    let data = |n| {
        Data::Enum(EnumDraft {
            ordinal: 0,
            payload: Some(Box::new(Data::U64(n))),
        })
    };
    for prefix in ["", "d<m> := 1\n"] {
        for (body, expected) in [
            (
                "<message> := :data<count> | :missing\n<count> := <u64>\nout<message> := :data(3)",
                data(3),
            ),
            (
                "<count> := <u64>\n<message> := :data<count> | :missing\nout<message> := :data(3)",
                data(3),
            ),
            (
                "out := :sample(3u64)",
                Data::Tuple(vec![Data::Atom, Data::U64(3)].into()),
            ),
        ] {
            on_declared(ex, opt, &format!("{prefix}{body}\nout"), |rt| {
                assert_eq!(output(rt), expected)
            });
        }
        let live = "<message> := :data<u64> | :missing\n~n<u64> := 0\n~> tick { n += 1u64 }\nout<message> := :data(n)\nout";
        on_declared(ex, opt, &format!("{prefix}{live}"), |rt| {
            assert_eq!(output(rt), data(0));
            for n in [1, 2] {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), data(n));
            }
        });
    }
    let resolver =
        || mech_runtime::InMemorySourceResolver::new().with_source("codes", signal_source("codes"));
    for expr in ["chosen()", ":signal/busy", ":busy"] {
        let source =
            format!("d<m> := 1\n+> codes/{{<signal>, chosen}}\nout<signal> := {expr}\nout");
        on_resolver(
            ex,
            opt,
            &source,
            Default::default(),
            || builder().source_resolver(resolver()),
            None,
            |rt| {
                let snapshot = rt.program_output_value().unwrap().unwrap();
                let value = snapshot.value();
                let schemas = value.schemas().unwrap();
                let schema = schemas.get(value.schema()).unwrap();
                let mech_core::SchemaBody::Enum { key, .. } = schema.body() else {
                    panic!("expected signal")
                };
                assert_eq!(*key, enum_key(&["pkg", "codes", "signal"]));
                assert_eq!(
                    output(rt),
                    Data::Enum(EnumDraft {
                        ordinal: 1,
                        payload: None
                    })
                );
            },
        );
    }
    let product = builder()
        .source_resolver(resolver())
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(
            "d<m> := 1
+> codes/{<signal>, chosen}
out<signal> := chosen()
out",
        )
        .unwrap();
    let artifact = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let [signal] = decoded.source_nominal_declarations() else {
        panic!("lost defining declaration")
    };
    assert_eq!(signal.relative_path.as_ref(), ["signal"]);
    let mech_core::SchemaBody::Enum { key, .. } =
        decoded.schemas().get(signal.schema).unwrap().body()
    else {
        panic!("expected defining enum")
    };
    assert_eq!(*key, enum_key(&["pkg", "codes", "signal"]));
    let mut compiler = builder()
        .source_resolver(resolver().with_source("extra", signal_source("extra")))
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt);
    let error = compiler
        .compile_source_artifact(
            "d<m> := 1\n+> codes/{<signal>}\n+> extra/{chosen}\nout<signal> := chosen()\nout",
        )
        .err()
        .expect("two source files cannot own one nominal key");
    assert!(
        format!("{error:?}").contains("ambiguous-nominal-declaration-v1"),
        "{error:?}"
    );
}

pub fn enumerations(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::{
        SchemaBody,
        snapshot::{EnumDraft, OptionDraft},
    };
    let signal = "<signal> := :idle | :busy\n";
    let tag = |ordinal, payload: Option<Data>| {
        Data::Enum(EnumDraft {
            ordinal,
            payload: payload.map(Box::new),
        })
    };
    for prefix in ["", "d<m> := 1\n"] {
        for (body, ordinal) in [
            ("out<signal> := :idle", 0),
            ("out := :busy", 1),
            ("out := :signal/busy", 1),
            ("<state> := <signal>\nout<state> := :busy", 1),
            ("s<signal> := :busy\nout<signal> := s", 1),
            (
                "identity(x<signal>) => <signal> := x.\nout := identity(:busy)",
                1,
            ),
            ("<other> := :busy | :idle\nout<signal> := :busy", 1),
            ("~out<signal> := :idle\n~> tick { out = :busy }", 0),
        ] {
            let source = format!("{prefix}{signal}{body}\nout");
            on_declared(ex, opt, &source, |rt| {
                let snapshot = rt.program_output_value().unwrap().unwrap();
                let value = snapshot.value();
                let schemas = value.schemas().unwrap();
                let SchemaBody::Enum { key, variants } =
                    schemas.get(value.schema()).unwrap().body()
                else {
                    panic!("expected nominal enum for {source}")
                };
                assert_eq!(*key, enum_key(&["signals", "signal"]));
                assert_eq!(
                    variants.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(),
                    ["idle", "busy"]
                );
                assert_eq!(output(rt), tag(ordinal, None), "{source}");
                if body.contains("~>") {
                    rt.step_active_program().unwrap();
                    assert_eq!(output(rt), tag(1, None), "{source}");
                }
            });
        }
        for (source, expected) in [
            (
                format!("{signal}out<signal?> := :idle"),
                Data::Option(OptionDraft {
                    present: true,
                    value: Some(Box::new(tag(0, None))),
                }),
            ),
            ("out := :alone".into(), Data::Atom),
            (
                "<message> := :data<u64> | :missing\nout<message> := :data(9007199254740993)"
                    .into(),
                tag(0, Some(Data::U64(9007199254740993))),
            ),
            (
                "<message> := :data<f64> | :missing\nout<message> := :data(3.5)".into(),
                tag(0, Some(Data::F64(F64Bits::from_f64(3.5)))),
            ),
        ] {
            on_declared(ex, opt, &format!("{prefix}{source}\nout"), |rt| {
                assert_eq!(output(rt), expected, "{source}")
            });
        }
        for (bad, reason) in [
            ("out<signal> := :wrong", "unknown-enum-variant"),
            (
                "<other> := :idle | :busy\nout<signal> := :other/idle",
                "unknown-enum-variant",
            ),
            (
                "<other> := :on | :idle\nout := :idle",
                "ambiguous-enum-variant",
            ),
            ("<other> := :on | :on\nout := 1", "duplicate-enum-variant"),
            (
                "<other> := :data<f64> | :end\nout<other> := :data",
                "missing-enum-payload",
            ),
            ("out<signal> := :idle(1)", "unexpected-enum-payload"),
        ] {
            rejects(opt, &format!("{prefix}{signal}{bad}\nout"), reason);
        }
    }
}

#[test]
fn record_field_stores_preserve_the_selected_version_and_sibling() {
    cpu(|ex, opt| {
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!(
                "{prefix}~record := {{value: 1u32, other: 7u32}}\n~> tick {{ record.value += 2u32 }}\nrecord.value + record.other"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U32(8));
                for expected in [10, 12] {
                    rt.step_active_program().unwrap();
                    assert_eq!(output(rt), Data::U32(expected));
                }
            });
            let source = format!(
                "{prefix}~record := {{value: 1u32, other: 7u32}}\nrecord.value = record.other\nrecord.value"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U32(7));
            });
        }
        let source = "~record := {value: 1<m_f64>, other: 5<s_f64>}\nrecord.value += 25<cm_f64>\nrecord.value";
        on_routes(ex, opt, source, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1.25)));
        });
        rejects(
            opt,
            "tag<m> := 1\nrecord := {value: 1u32}\nrecord.value = 2u32",
            "record is immutable",
        );
        rejects(
            opt,
            "tag<m> := 1\n~record := {value: 1u32}\nrecord.missing = 2u32",
            "missing field missing",
        );
    });
}

#[test]
fn record_field_reads_preserve_concrete_axes_under_open_declarations() {
    cpu(|ex, opt| {
        for kind in ["[u32]:1,*", "[u32]"] {
            let source = format!("tag<m> := 1\nr<{{xs<{kind}>}}> := {{xs: [2u32 3u32]}}\nr.xs[2]");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U32(3));
            });
        }
    });
}
