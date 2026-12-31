use super::*;

fn signature(kinds: &Kinds, text: &str) -> Signature {
    let Kind::Function(signature) = kinds.resolve(text).unwrap() else {
        panic!("expected a function")
    };
    signature
}

#[test]
fn dynamic_storage_requires_a_concrete_data_schema() {
    let kinds = Kinds::new("main");
    assert_ne!(Kind::Any, Kind::Dynamic);
    assert_eq!(
        Kind::Tuple(vec![Kind::Any, Kind::Option(Box::new(Kind::Any))]).pattern_storage(),
        Kind::Tuple(vec![Kind::Dynamic, Kind::Option(Box::new(Kind::Dynamic))])
    );
    assert!(!Kind::Dynamic.accepts(&Kind::Bool));
    assert!(!Kind::Bool.accepts(&Kind::Dynamic));
    assert!(Kind::Tuple(vec![Kind::Dynamic, Kind::Bool]).can_embed_dynamic());
    for kind in [
        Kind::Any,
        Kind::Parameter("A".to_owned()),
        Kind::Context(vec![]),
        kinds.resolve("<m_f64>").unwrap(),
        kinds.resolve("<u8:1..=10>").unwrap(),
        Kind::Nominal {
            origin: "main.Ticket".to_owned(),
            args: vec![],
            sizes: vec![],
            repr: Box::new(Kind::Bool),
            affine: true,
        },
    ] {
        assert!(!Kind::Option(Box::new(kind)).can_embed_dynamic());
    }
}

#[test]
fn kirbies_normalize_before_kind_comparison() {
    let k = Kinds::new("main");
    for (short, expanded) in [
        ("[u64]", "matrix(u64)"),
        ("[f64]:3,4", "matrix(f64,3,4)"),
        ("{u64}", "set(u64)"),
        ("{string:u64}", "map(string,u64)"),
        ("(f64,u64)", "tuple(f64,u64)"),
        ("{x<f64>, y<f64>}", "record(x<f64>, y<f64>)"),
        ("{x<f64>\ny<f64>}", "record(x<f64>, y<f64>)"),
        ("f64?", "option(f64)"),
        ("<u8>", "kind(u8)"),
        ("u8:1..=10", "interval(u8,1,10)"),
        ("u8:1..10", "interval-open-end(u8,1,10)"),
        ("c32", "complex(f32)"),
        ("c64", "complex(f64)"),
        ("cr64", "complex(r64)"),
        ("m_f64", "quantity(m,f64)"),
        ("(m / s)_f64", "quantity(quotient(m,s),f64)"),
        ("mm_u16:0..=30000", "interval(quantity(mm,u16),0,30000)"),
        ("[m_f64]:3,1", "matrix(quantity(m,f64),3,1)"),
        ("f64 => f64", "function(inputs(f64),f64)"),
        ("(f64,u64) => f64", "function(inputs(f64,u64),f64)"),
        ("((f64,u64)) => f64", "function(inputs(tuple(f64,u64)),f64)"),
        ("@{:write(line<string>)}", "context(:write(line<string>))"),
    ] {
        assert_eq!(
            k.resolve(&format!("⟨{short}⟩")).unwrap(),
            k.resolve(&format!("<{expanded}>")).unwrap(),
            "{short}"
        );
    }
    assert_ne!(
        k.resolve("<[m_f64]:1,60?>").unwrap(),
        k.resolve("<[m_f64?]:1,60>").unwrap()
    );
    assert!(k.resolve("<([f64]:1,n,u64) => f64>").is_err());
    assert_eq!(
        k.resolve("<i8:-5..0>").unwrap(),
        k.resolve("<i8:-5..=-1>").unwrap()
    );
}

#[test]
fn specific_context_clauses_keep_their_payload_in_either_order() {
    for view in [
        "<@{:write(*), :write(points<u64>), :read(points<bool>)}>",
        "<@{:read(points<bool>), :write(points<u64>), :write(*)}>",
    ] {
        let kinds = Kinds::new("views");
        let Kind::Context(clauses) = kinds.resolve(view).unwrap() else {
            panic!("expected a context");
        };
        let select = |op, path| Access::for_path(&clauses, op, path);
        assert_eq!(
            select(":write", "points").unwrap().payload,
            Some(kinds.resolve("<u64>").unwrap())
        );
        assert_eq!(select(":read", "points").unwrap().payload, Some(Kind::Bool));
        assert_eq!(select(":write", "other").unwrap().payload, None);
        assert!(select(":consume", "points").is_none());
        assert!(select(":write", "../points").is_none());
    }
}

#[test]
fn typed_extents_and_distinct_key_counts_are_independent() {
    let mut k = Kinds::new("app");
    k.declare("<count>", "<u8>", false).unwrap();
    let open = k.resolve("<{[u8]}>").unwrap();
    let exact = k.resolve("<{[u8]:2,3}:2<count>>").unwrap();
    assert!(matches!(k.resolve("<{[u8]:u64}>").unwrap(), Kind::Map(..)));
    assert!(open.accepts(&exact));
    assert!(!exact.accepts(&open));
    assert!(!exact.accepts(&k.resolve("<{[u8]:2,3}:3>").unwrap()));
    assert_eq!(k.resolve(&k.format(&exact).unwrap()).unwrap(), exact);
    assert_eq!(
        k.resolve("<[u8]:1<count>,255<count>>"),
        k.resolve("<[u8]:1,255>")
    );
    assert_eq!(k.resolve("<|a<u8>|:0<count>>"), k.resolve("<|a<u8>|:0>"));
    for text in [
        "<{u8}:256<count>>",
        "<[u8]:128<i8>>",
        "<|a<u8>|:1<f64>>",
        "<{u8}:1<m>>",
        "<{u8}:1<unknown>>",
        "<{u8}:-1>",
        "<{u8}:3.2>",
    ] {
        assert!(k.resolve(text).is_err(), "{text}");
    }
}

#[test]
fn matrix_axes_end_before_the_next_tuple_member() {
    let kinds = Kinds::new("main");
    for (short, expanded) in [
        (
            "<([i64]:1,12, [i64]:1,12, u64)>",
            "<tuple(matrix(i64,1,12),matrix(i64,1,12),u64)>",
        ),
        ("⟨([u32]:1,_,u64)⟩", "<tuple(matrix(u32,1,_),u64)>"),
        (
            "<(([u32]:1,_,bool),u64)>",
            "<tuple(tuple(matrix(u32,1,_),bool),u64)>",
        ),
    ] {
        assert_eq!(
            kinds.resolve(short).unwrap(),
            kinds.resolve(expanded).unwrap()
        );
    }
    for malformed in ["<([u32]:1,,u64)>", "<([u32]:,_,u64)>"] {
        assert!(kinds.resolve(malformed).is_err(), "{malformed}");
    }
}

#[test]
fn matrix_axis_commas_are_local_to_their_value_position() {
    let mut kinds = Kinds::new("main");
    for name in ["a", "b"] {
        kinds
            .bind_event(
                name,
                Event::Named {
                    module: "input".into(),
                    name: name.into(),
                },
            )
            .unwrap();
    }
    let f = signature(
        &kinds,
        "<(v<([i64]:1,12, [i64]:1,12, u64) ~ :on(a,b)>, n<u64>) => ([i64]:1,_, u64)>",
    );
    assert_eq!(f.inputs.len(), 2);
    assert!(matches!(&f.inputs[0].kind, Kind::Tuple(fields) if fields.len() == 3));
    assert_eq!(
        *f.result,
        kinds.resolve("<tuple(matrix(i64,1,_),u64)>").unwrap()
    );
}

#[test]
fn an_open_matrix_axis_keeps_the_other_extents_and_element_kind() {
    let mut producer = Kinds::new("kinds");
    producer.declare("<word>", "<u64>", false).unwrap();
    producer.declare("<row>", "<[word]:1, _>", false).unwrap();
    let mut client = Kinds::new("client");
    client
        .import("row", producer.export("row").unwrap())
        .unwrap();
    let row = client.resolve("<row>").unwrap();
    assert_eq!(row, client.resolve("<matrix(u64,1,*)>").unwrap());
    for actual in ["<[u64]:1,0>", "<[u64]:1,3>"] {
        assert!(row.accepts(&client.resolve(actual).unwrap()), "{actual}");
    }
    for actual in ["<[u64]:2,3>", "<[u64]:3>", "<[u32]:1,3>"] {
        assert!(!row.accepts(&client.resolve(actual).unwrap()), "{actual}");
    }
    for invalid in ["<[u64]:1,_ + 1>", "<[u64]:1,*_>", "<u64:0..=_>"] {
        assert!(client.resolve(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn a_pending_declaration_masks_the_prelude_only_in_its_own_scope() {
    let mut k = Kinds::new("measure");
    let foot = k.resolve("<ft>").unwrap();
    assert!(
        k.declare("<ft>", "2<ft>", true)
            .unwrap_err()
            .contains("unresolved local kind")
    );
    assert_eq!(k.resolve("<ft>").unwrap(), foot);

    k.reserve_declaration("⟨ft⟩").unwrap();
    for dependent in ["<ft>", "<[ft_f64]:1,2>", "<ft / s>", "<quantity(ft,r64)>"] {
        assert!(
            k.resolve(dependent)
                .unwrap_err()
                .contains("unresolved local kind"),
            "{dependent}"
        );
    }
    k.declare("<row(*ft)>", "<[ft]:1,2>", false).unwrap();
    assert_eq!(
        k.resolve("<row(u32)>").unwrap(),
        k.resolve("<[u32]:1,2>").unwrap()
    );
    assert!(k.resolve("<ft>").is_err());
    k.declare("<ft>", "2<m>", true).unwrap();
    assert_ne!(k.resolve("<ft>").unwrap(), foot);
    assert_eq!(Kinds::new("client").resolve("<ft>").unwrap(), foot);
}

#[test]
fn unit_name_lookup_and_formatting_keep_the_slash_boundary() {
    let mut kinds = Kinds::new("motion");
    // Mask the standard velocity alias while only the components are
    // available to resolution. The parsed quotient needs no such alias.
    kinds.reserve_declaration("<m/s>").unwrap();
    let quotient = kinds.resolve("<(m / s)_f64>").unwrap();
    let spelling = kinds.format(&quotient).unwrap();
    assert_eq!(kinds.resolve(&spelling).unwrap(), quotient);
    for name in ["m/s", "geo/point"] {
        let error = kinds.resolve(&format!("<{name}>")).unwrap_err();
        assert!(error.contains(&format!("'{name}'")), "{error}");
    }
    assert!(kinds.declare("<mps>", "<m/s>", false).is_err());
    kinds.declare("<m/s>", "<m / s>", false).unwrap();
    kinds.declare("<mps>", "<m/s>", false).unwrap();
    for alias in ["<m/s>", "<mps>", "<m/s_f64>"] {
        assert_eq!(kinds.resolve(alias).unwrap(), quotient);
    }
    for broken in ["<m /s>", "<m/ s>"] {
        assert!(kinds.format_annotation(broken).is_err(), "{broken}");
    }
    for (left, right) in [
        ("<m/s ^ 2>", "<m / s ^ 2>"),
        ("<(m/s ^ 2)_f64>", "<(m / s ^ 2)_f64>"),
    ] {
        let square = kinds.format_annotation(left).unwrap();
        let acceleration = kinds.format_annotation(right).unwrap();
        assert_ne!(square, acceleration);
        for (source, formatted) in [(left, square), (right, acceleration)] {
            let own = kinds.suffix(source).unwrap();
            assert_eq!(kinds.suffix(&formatted).unwrap(), own);
            assert_eq!(kinds.format_annotation(&formatted).unwrap(), formatted);
        }
    }
    for (compact, named) in [
        ("<m * s>", "<product(m, s)>"),
        ("<m / s>", "<quotient(m, s)>"),
        ("<m/s ^ 2>", "<power-of(m/s, 2)>"),
        ("<length * time>", "<product(length, time)>"),
        ("<length / time>", "<quotient(length, time)>"),
        ("<length ^ 2>", "<power-of(length, 2)>"),
    ] {
        assert_eq!(kinds.suffix(compact).unwrap(), kinds.suffix(named).unwrap());
    }

    // A local speed unit can differ in scale from its two components.
    // Check open suffixes, concrete annotations and expanded declarations.
    let mut scoped = Kinds::new("survey");
    scoped.declare("<m/s>", "<ft / s>", false).unwrap();
    scoped.declare("<named>", "<m/s>", false).unwrap();
    scoped.declare("<computed>", "<m / s>", false).unwrap();
    for (named, computed) in [
        ("<m/s>", "<m / s>"),
        ("<m/s_f64>", "<(m / s)_f64>"),
        ("<named>", "<computed>"),
    ] {
        let a = scoped.format_annotation(named).unwrap();
        let b = scoped.format_annotation(computed).unwrap();
        assert_ne!(a, b);
        assert_eq!(scoped.suffix(&a).unwrap(), scoped.suffix(named).unwrap());
        assert_eq!(scoped.suffix(&b).unwrap(), scoped.suffix(computed).unwrap());
    }
}

#[test]
fn compact_units_are_names_not_arithmetic() {
    let mut k = Kinds::new("lab");
    k.declare("<length>", "<dimension>", true).unwrap();
    k.declare("<m>", "<unit(length)>", true).unwrap();
    assert!(k.declare("<second-m>", "<unit(length)>", true).is_err());
    k.declare("<in>", "0.0254<m>", true).unwrap();
    k.declare("<ft>", "12<in>", true).unwrap();
    k.declare("<foot>", "<ft>", false).unwrap();
    assert_eq!(
        k.suffix("<foot>").unwrap(),
        Kind::Unit(Unit::builtin("ft").unwrap())
    );
    assert_eq!(k.resolve("<foot>").unwrap(), k.resolve("<ft_f64>").unwrap());
    k.declare("<m/s>", "<m / s>", false).unwrap();
    assert_eq!(
        k.resolve("<m/s_f64>").unwrap(),
        k.resolve("<(m / s)_f64>").unwrap()
    );
    assert_ne!(
        k.resolve("<(m/s ^ 2)_f64>").unwrap(),
        k.resolve("<(m / s ^ 2)_f64>").unwrap()
    );
    assert!(k.resolve("<unknown/s>").unwrap_err().contains("unknown/s"));
    for invalid in [
        "<m /s>",
        "<m/ s>",
        "<m / s_f64>",
        "<m_f32_f64>",
        "<(m / ft)_u32>",
        "<length * s>",
    ] {
        assert!(k.resolve(invalid).is_err(), "{invalid}");
    }
    assert_eq!(
        k.resolve("<(m / m)_u32>").unwrap(),
        k.resolve("<u32>").unwrap()
    );
}

#[test]
fn nominal_templates_survive_substitution_and_import() {
    let mut k = Kinds::new("geo");
    k.declare("<vector3(*T)>", "<matrix(T, 3, 1)>", false)
        .unwrap();
    k.declare("<square(*T,n<u64>)>", "<[T]:n,n>", false)
        .unwrap();
    k.declare("<point(*T)>", "<vector3(T)>", true).unwrap();
    k.declare("<direction(*T)>", "<vector3(T)>", true).unwrap();
    k.declare("<location(*T)>", "<point(T)>", false).unwrap();
    let point = k.resolve("<point(f64)>").unwrap();
    assert_eq!(k.resolve("<location(f64)>").unwrap(), point);
    assert_ne!(k.resolve("<direction(f64)>").unwrap(), point);
    assert_eq!(
        k.resolve("<square(f64,3)>").unwrap(),
        k.resolve("<[f64]:3,3>").unwrap()
    );
    assert_eq!(
        k.resolve("<square(3,f64)>").unwrap_err(),
        "expected a kind, found size '3'"
    );
    assert_eq!(
        k.resolve("<square(f64,u8)>").unwrap_err(),
        "expected a size, found kind 'u8'"
    );
    assert_eq!(
        k.resolve("<square(missing,2)>").unwrap_err(),
        "unknown kind 'missing'"
    );
    let mut c = Kinds::new("client");
    c.declare("<vector3(*T)>", "<matrix(T, 1, 3)>", false)
        .unwrap();
    c.import("place", k.export("location").unwrap()).unwrap();
    assert_eq!(c.resolve("<place(f64)>").unwrap(), point);
    c.declare("<encoder!>", "<{position<u64> dictionary<[u8]>}>", true)
        .unwrap();
    c.declare("<compressor>", "<encoder>", false).unwrap();
    assert!(
        c.resolve("<tuple(string, option(compressor))>")
            .unwrap()
            .affine()
    );
    assert!(c.parameter("e", "<compressor!>").unwrap().consume);
    assert!(c.resolve("<compressor!>").is_err());
}

#[test]
fn a_type_reference_neither_contains_nor_consumes_an_owner() {
    let mut kinds = Kinds::new("source");
    kinds.declare("<token!>", "<u64>", true).unwrap();
    let token = kinds.resolve("<token>").unwrap();
    let named = Kind::Meta(Box::new(token.clone()));
    assert!(token.affine() && token.has_nominal_payload());
    assert!(!named.affine() && !named.has_nominal_payload());
    assert!(Kind::Tuple(vec![named, token]).has_nominal_payload());
    assert!(Kind::Meta(Box::new(Kind::Parameter("T".into()))).has_parameters());
}

#[test]
fn callable_bounds_and_variance() {
    let mut k = Kinds::new("relay");
    k.declare("<logger>", "<@{:write(line<string>)}>", false)
        .unwrap();
    k.declare("<writer>", "<(logger, string) => string>", false)
        .unwrap();
    let writer = k.resolve("<writer>").unwrap();
    let limited = k.resolve("<writes-at-most(writer, 1)>").unwrap();
    let quiet = k.resolve("<no-writes(writer)>").unwrap();
    assert_eq!(
        quiet,
        k.resolve("<writes-at-most(writes-at-most(writer,0),1)>")
            .unwrap()
    );
    assert!(limited.accepts(&quiet));
    assert!(!limited.accepts(&writer));
    assert!(!quiet.accepts(&limited));
    assert!(writer.accepts(&limited));
    for invalid in [
        "<writes-at-most(writer, -1)>",
        "<writes-at-most(writer, 18446744073709551616)>",
        "<writes-at-most(writer, n)>",
        "<no-writes(string)>",
    ] {
        assert!(k.resolve(invalid).is_err(), "{invalid}");
    }
    let slot = k.resolve("<u8:1..10 => u8>").unwrap();
    assert!(slot.accepts(&k.resolve("<u8 => u8:1..5>").unwrap()));
    assert!(!slot.accepts(&k.resolve("<u8:1..5 => u8>").unwrap()));
    assert!(!slot.accepts(&k.resolve("<u8! => u8>").unwrap()));
    let a = k.resolve("<(n<u64>) => [f64]:1,n>").unwrap();
    let b = k.resolve("<(width<u64>) => [f64]:1,width>").unwrap();
    assert!(a.accepts(&b));
}

#[test]
fn exact_direct_and_repeated_witnesses() {
    let k = Kinds::new("main");
    let row = |n| k.resolve(&format!("<[f64]:1,{n}>")).unwrap();
    let dot = signature(&k, "<(x<[f64]:1,*n>,y<[f64]:1,n>) => f64>");
    assert!(dot.specialize(&[row(3), row(4)], &BTreeMap::new()).is_err());
    assert!(dot.specialize(&[row(3), row(3)], &BTreeMap::new()).is_ok());
    let affine = signature(&k, "<(x<[f64]:1,2 * *n + 3>) => [f64]:1,n>");
    assert_eq!(
        *affine
            .specialize(&[row(11)], &BTreeMap::new())
            .unwrap()
            .result,
        row(4)
    );
    assert!(affine.specialize(&[row(12)], &BTreeMap::new()).is_err());
    let dependent = signature(&k, "<(x<[f64]:1,*n + *m>,y<[f64]:1,m>) => [f64]:1,n>");
    assert_eq!(
        *dependent
            .specialize(&[row(10), row(4)], &BTreeMap::new())
            .unwrap()
            .result,
        row(6)
    );
    let live = k.resolve("<[f64]:1,width>").unwrap();
    assert!(affine.specialize(&[live], &BTreeMap::new()).is_err());
    for expr in ["*n * *m", "min(*n, 4)", "max(2, *n)"] {
        let sig = signature(&k, &format!("<(x<[f64]:1,{expr}>) => [f64]:1,n>"));
        assert!(sig.specialize(&[row(4)], &BTreeMap::new()).is_err());
    }
    assert_eq!(Size::parse("n+1").unwrap(), Size::Name("n+1".into()));
    assert!(Size::parse("18446744073709551615 + 1").is_err());
    assert!(Size::parse("-1").is_err());
}

#[test]
fn result_equations_retain_live_input_operands() {
    let k = Kinds::new("main");
    let join = signature(&k, "<(a<[f64]:1,*n>, b<[f64]:1,*m>) => [f64]:1,n + m>");
    let pair = signature(&k, "<(n<u64>, x<[f64]:1,2 * n>) => [f64]:1,2 * n>");
    let closed = k.resolve("<[f64]:1,6>").unwrap();
    for sig in [&join, &pair] {
        assert_eq!(sig.result_for(&closed).unwrap(), *sig.result);
    }
    let known = pair
        .specialize(
            &[k.resolve("<u64>").unwrap(), closed.clone()],
            &BTreeMap::from([("n".to_owned(), 3)]),
        )
        .unwrap();
    assert_eq!(known.result_for(&closed).unwrap(), closed);
    assert!(
        known
            .result_for(&k.resolve("<[f64]:1,5>").unwrap())
            .is_err()
    );
}

#[test]
fn result_axes_are_bound_only_on_return() {
    let k = Kinds::new("main");
    let filter = signature(
        &k,
        "<(x<[f64]:1,*n>) => tuple(matrix(f64,1,*k), matrix(bool,1,k))>",
    );
    let result = |n, m| {
        k.resolve(&format!("<tuple(matrix(f64,1,{n}),matrix(bool,1,{m}))>"))
            .unwrap()
    };
    assert_eq!(filter.result_for(&result(0, 0)).unwrap(), result(0, 0));
    assert_eq!(filter.result_for(&result(5, 5)).unwrap(), result(5, 5));
    assert!(filter.result_for(&result(2, 5)).is_err());
    let live = k
        .resolve("<tuple(matrix(f64,1,*),matrix(bool,1,*))>")
        .unwrap();
    assert_eq!(filter.result_for(&live).unwrap(), live);
    let optional = signature(&k, "<(x<f64>) => option(matrix(f64,1,*k))>");
    let unknown = k.resolve("<option(matrix(f64,1,*))>").unwrap();
    assert!(optional.result_for(&unknown).is_err());
    let get = signature(&k, "<(x<[f64]:1,*n>, i<u64:1..=n>) => f64>");
    let specialized = get
        .specialize(
            &[
                k.resolve("<[f64]:1,7>").unwrap(),
                k.resolve("<u64>").unwrap(),
            ],
            &BTreeMap::new(),
        )
        .unwrap();
    assert_eq!(
        specialized.inputs[1].kind,
        k.resolve("<u64:1..=7>").unwrap()
    );
}

#[test]
fn resolved_destinations_only_substitute_sizes() {
    let kinds = Kinds::new("main");
    let option = |payload| kinds.resolve(&format!("<option({payload})>")).unwrap();
    let declared = option("matrix(m,1,*k)");
    let fixed = option("matrix(m,1,2)");
    assert!(declared.matches_size_specialization(&fixed));
    assert!(declared.matches_size_specialization(&option("matrix(m,1,*)")));
    assert!(!fixed.matches_size_specialization(&option("matrix(m,1,3)")));
    for other in ["matrix(m,2,2)", "matrix(cm,1,2)", "matrix(bool,1,2)", "m"] {
        assert!(
            !declared.matches_size_specialization(&option(other)),
            "{other}"
        );
    }
    let square = option("matrix(m,*k,k)");
    assert!(square.matches_size_specialization(&option("matrix(m,2,2)")));
    assert!(!square.matches_size_specialization(&fixed));
}

#[test]
fn specialized_units_and_callbacks() {
    let k = Kinds::new("main");
    let rate = signature(
        &k,
        "<(distance<quantity(*L<unit(length)>,r64)>) => (L / s)_r64>",
    );
    let specialization = rate
        .specialize(&[k.resolve("<ft_r64>").unwrap()], &BTreeMap::new())
        .unwrap();
    assert_eq!(*specialization.result, k.resolve("<(ft / s)_r64>").unwrap());
    assert!(
        rate.specialize(&[k.resolve("<s_r64>").unwrap()], &BTreeMap::new())
            .is_err()
    );
    let row = k.resolve("<[f64]:1,3>").unwrap();
    let map = signature(&k, "<(f<*A => *B>, x<[A]:1,*n>) => [B]:1,n>");
    let same = k.resolve("<*T => T>").unwrap();
    assert_eq!(
        *map.specialize(&[same, row.clone()], &BTreeMap::new())
            .unwrap()
            .result,
        row
    );
}

#[test]
fn nested_slots_preserve_limits_and_callback_contravariance() {
    let mut k = Kinds::new("main");
    k.declare(
        "<writer>",
        "<(@{:write(line<string>)},string) => string>",
        false,
    )
    .unwrap();
    k.declare("<quiet>", "<no-writes(writer)>", false).unwrap();
    k.declare("<limited>", "<writes-at-most(writer, 1)>", false)
        .unwrap();
    let quiet_input = signature(&k, "<quiet => string>");
    let limited_input = signature(&k, "<limited => string>");
    let open_input = signature(&k, "<writer => string>");
    assert_eq!(quiet_input.open_write_bound(), Some(0));
    assert_eq!(limited_input.open_write_bound(), None);
    assert_eq!(open_input.open_write_bound(), None);
    assert!(!open_input.accepts(&limited_input));
    assert!(!limited_input.accepts(&quiet_input));
    assert!(limited_input.accepts(&open_input));
    assert!(signature(&k, "<no-writes(quiet => string)>").accepts(&quiet_input));
    assert!(!signature(&k, "<no-writes(limited => string)>").accepts(&limited_input));
    let read = signature(&k, "<@{:read(line<string>)} => string>");
    assert_eq!(read.open_write_bound(), Some(0));
}

#[test]
fn nominal_sizes_and_decoded_templates_keep_their_identity() {
    let mut k = Kinds::new("geo");
    k.declare("<strip(*T,n<u64>)>", "<[T]:1,n>", true).unwrap();
    let declaration = k.export("strip").unwrap();
    #[cfg(feature = "serde")]
    let declaration = serde_json::from_slice(&serde_json::to_vec(&declaration).unwrap()).unwrap();
    let mut c = Kinds::new("client");
    c.import("band", declaration).unwrap();
    let sig = signature(&c, "<(x<band(f64,*n)>,y<band(f64,n)>) => [f64]:1,n>");
    let one = k.resolve("<strip(f64,1)>").unwrap();
    let two = c.resolve("<band(f64,2)>").unwrap();
    assert!(
        sig.specialize(&[one.clone(), two], &BTreeMap::new())
            .is_err()
    );
    let specialized = sig
        .specialize(&[one.clone(), one], &BTreeMap::new())
        .unwrap();
    assert_eq!(*specialized.result, k.resolve("<[f64]:1,1>").unwrap());
}

#[test]
fn only_public_physical_sizes_witness_live_nominal_equality() {
    let mut k = Kinds::new("warehouse");
    k.declare("<panel(*T,r<u64>,c<u64>)>", "<[T]:r,c>", true)
        .unwrap();
    k.declare("<copy(*T,r<u64>,c<u64>)>", "<[T]:r,c>", true)
        .unwrap();
    k.declare("<tag(n<u64>)>", "<[f64]:1,5>", true).unwrap();
    let a = k.resolve("<panel(f64,*m,*n)>").unwrap();
    let b = k.resolve("<panel(f64,2,3)>").unwrap();
    let mut axes = vec![];
    a.visit_extent_pairs(&b, |path, i, _, v| {
        assert!(path.is_empty());
        axes.push((i, v.clone()));
    });
    assert_eq!(axes, vec![(0, Size::Fixed(2)), (1, Size::Fixed(3))]);
    assert!(a.can_check_nominal_sizes(&b));
    assert!(!a.accepts(&b));
    for other in ["copy(f64,2,3)", "panel(f32,2,3)", "panel(f64,3,2)"] {
        let wrong = k.resolve(&format!("<{other}>")).unwrap();
        assert!(!b.can_check_nominal_sizes(&wrong));
    }
    let tag = k.resolve("<tag(*n)>").unwrap();
    assert!(!tag.can_check_nominal_sizes(&k.resolve("<tag(5)>").unwrap()));
}

#[test]
fn size_bounds_reject_impossible_values_without_solving_a_live_expression() {
    let domain = |_: &str| Some(crate::type_system::quantity::Bounds::new(2, 4));
    for (term, lo, hi) in [
        ("n", 2, 4),
        ("2 * n + 1", 5, 9),
        ("min(n + 1,4)", 3, 4),
        ("max(3,n)", 3, 4),
        ("n * 0 + 2", 2, 2),
    ] {
        let expr = Size::parse(term).unwrap();
        for n in 0..=10 {
            assert_eq!(
                expr.require_possible_width(n, domain).is_ok(),
                (lo..=hi).contains(&n),
                "{term} at {n}"
            );
        }
    }
}

#[test]
fn reject_wrong_roles_and_duplicate_binders() {
    let k = Kinds::new("main");
    for invalid in [
        "<(x<*T>,y<*T>) => T>",
        "<(x<[f64]:1,*n>,y<[f64]:1,*n>) => [f64]:n,1>",
        "<(n<string>) => [f64]:1,n>",
        "<(n<u64>,x<[f64]:1,*n>) => [f64]:n,1>",
        "<(x<[f64]:1,n>) => [f64]:1,*n>",
    ] {
        assert!(k.resolve(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn canonical_kirbies_retain_context_nominal_and_dependency_information() {
    let mut k = Kinds::new("relay");
    k.declare("<logger>", "<@{:write(line<string>)}>", false)
        .unwrap();
    k.declare("<writer>", "<(logger,string) => string>", false)
        .unwrap();
    k.declare("<strip(*T,n<u64>)>", "<[T]:1,n>", true).unwrap();
    k.declare("<furlong>", "201.168<m>", true).unwrap();
    for input in [
        "<writes-at-most(writer, 1)>",
        "<no-writes(writer)>",
        "<@{:read(a/*<u8>), :write(b<string>)}>",
        "<(x<[f64]:1,*n>, i<u64:1..=n>) => [f64]:1,n + 1>",
        "<(x<[f64]:1,2 * *n + 1>) => [f64]:1,max(n,3)>",
        "<((u8, u8)) => f64 => f64>",
        "<((u8 => u8)) => string>",
        "<tuple(matrix(f64,1,2),map(u8,record(a<string>,b<u64>)))>",
        "<| d<m> t<s> |:2>",
        "<strip(u8,3)>",
        "<strip(string,5)?>",
        "<<u8>>",
        "<(x<strip(u8,*n)!>) => [u8]:1,n>",
        "<(*T,string) => T>",
        "<(<*T>,string) => T>",
        "<(x<quantity(*L<unit(length)>,r64)>) => (L / s)_r64>",
        "<(ft / s)_r64>",
        "<(m ^ 3)_f32>",
        "<furlong>",
        "<furlong_f64>",
        "<length / time>",
        "<u8:1..10>",
        "<[mm_u16:0..=30000]:1,1080?>",
        "<i128:-9999999999999999999999999..=0>",
    ] {
        let canonical = k
            .format_annotation(input)
            .unwrap_or_else(|e| panic!("{input}: {e}"));
        assert_eq!(k.suffix(&canonical), k.suffix(input), "{input}");
        assert_eq!(
            k.format_annotation(&canonical).unwrap(),
            canonical,
            "{input}"
        );
    }
    assert_eq!(
        k.format_annotation("<no-writes(writer)>").unwrap(),
        "<no-writes((@{:write(line<string>)}, string) => string)>"
    );
    assert_eq!(
        k.format_annotation("⟨matrix(quantity(mm,u16),1,2)⟩")
            .unwrap(),
        "<[mm_u16]:1,2>"
    );
    assert_eq!(k.format_annotation("<u8:1..10>").unwrap(), "<u8:1..=9>");
    let opaque = k.resolve("<strip(f64,3)>").unwrap();
    assert!(Kinds::new("external").format(&opaque).is_err());
    let unknown = Kind::Unit(Unit::base("private/distance").scaled("7/5").unwrap());
    assert!(k.format(&unknown).is_err());
}

#[test]
fn size_witnesses_keep_their_role_and_defining_scope() {
    let mut k = Kinds::new("main");
    for (lhs, rhs) in [
        ("<bad>", "<[u8]:1,n>"),
        ("<bad(*T)>", "<[u8]:1,T>"),
        ("<bad(*T,T<u64>)>", "<[T]:1,T>"),
        ("<bad>", "<u8:1..=missing>"),
        ("<bad(n<u64>)>", "<[u8]:1,*n>"),
    ] {
        assert!(k.declare(lhs, rhs, false).is_err(), "{lhs} := {rhs}");
        assert!(k.declare(lhs, rhs, true).is_err(), "{lhs} ::= {rhs}");
    }
    k.declare("<square(*T,n<u64>)>", "<[T]:n,n>", false)
        .unwrap();
    for source in [
        "<square(u8,string)>",
        "<square(u8,bool)>",
        "<(x<*T>,y<[T]:1,*T>) => T>",
        "<(n<u64>,x<*n>) => n>",
        "<(x<quantity(*L<unit(length)>,r64)>,y<*L>) => L>",
        "<[u8]:1,2.5>",
        "<[u8]:1,+2>",
        "<[u8]:1,min(*, 3)>",
        "<[u8]:1,2__3>",
    ] {
        assert!(k.resolve(source).is_err(), "{source}");
    }
    k.declare("<width>", "<(n<u64>) => [u8]:1,n>", false)
        .unwrap();
    k.declare("<consumer>", "<(f<width>, g<width>) => string>", false)
        .unwrap();
}

#[test]
fn nested_callback_witnesses_are_lexical_and_do_not_escape() {
    let mut kinds = Kinds::new("outer");
    // An alias parameter may occur in either callback input or result.
    kinds
        .declare(
            "<row-fn(n<u64>)>",
            "<(x<[f64]:1,n>, y<u64>) => [f64]:1,n>",
            false,
        )
        .unwrap();
    for n in [0, 3, 7] {
        let actual = signature(&kinds, &format!("<row-fn({n})>"));
        let row = kinds.resolve(&format!("<[f64]:1,{n}>")).unwrap();
        assert_eq!(actual.inputs[0].kind, row);
        assert_eq!(*actual.result, row);
    }
    // All input witnesses are in scope, even those declared after the callback.
    for declaration in [
        "<(f<row-fn(n)>, x<[f64]:1,*n>) => f64>",
        "<(f<(v<[f64]:1,n>) => f64>, n<u64>) => f64>",
        "<(x<[f64]:1,*n>) => row-fn(n)>",
    ] {
        let k = kinds.resolve(declaration).unwrap();
        let text = kinds.format(&k).unwrap();
        assert_eq!(kinds.resolve(&text).unwrap(), k);
    }
    // Substitution cannot rewrite a local scalar parameter or a fresh binder.
    for callback in [
        "(n<u64>) => [u8]:1,n",
        "(x<[u8]:1,*n>) => [u8]:1,n",
        "(u8) => [u8]:1,*n",
    ] {
        let mut local = kinds.clone();
        local
            .declare("<local(n<u64>)>", &format!("<{callback}>"), false)
            .unwrap();
        assert_eq!(
            local.resolve("<local(5)>").unwrap(),
            kinds.resolve(&format!("<{callback}>")).unwrap()
        );
    }
    for invalid in [
        "<(f<row-fn(n)>) => f64>",
        "<(f<row-fn(n)>, n<string>) => f64>",
        "<(f<row-fn(n)>) => [f64]:1,*n>",
        "<(f<(n<u64>) => u8>, g<row-fn(n)>) => f64>",
        "<(f<(x<[f64]:1,*n>) => u8>) => [f64]:1,n>",
    ] {
        let msg = kinds.resolve(invalid).unwrap_err();
        assert!(msg.contains("wrong-role size 'n'"), "{invalid}: {msg}");
    }
}

#[test]
fn temporal_clauses_are_scoped_contracts_on_value_positions() {
    let mut kinds = Kinds::new("controller");
    let gps = Event::Named {
        module: "sensor".into(),
        name: "gps".into(),
    };
    assert!(kinds.position("<m ~ :fresh(gps)>").is_err());
    kinds.bind_event("gps", gps.clone()).unwrap();
    kinds.bind_event("alias", gps.clone()).unwrap();
    assert!(kinds.position("<u64 ~ :on(gps,alias)>").is_err());
    let (rate, t) = kinds.position("⟨u64:1..=120~:constant⟩").unwrap();
    assert_eq!(t, Contract::Constant);
    assert_eq!(rate, kinds.resolve("<u64:1..=120>").unwrap());
    assert_eq!(
        kinds.format_annotation("⟨u64:1..=120~:constant⟩").unwrap(),
        "<u64:1..=120 ~ :constant>"
    );
    assert_eq!(
        kinds.format_annotation("<[u8]:1,1024~:fixed>").unwrap(),
        "<[u8]:1,1024 ~ :fixed>"
    );
    let sig = signature(&kinds, "<(x<u64! ~ :on(gps, tick)>) => u64 ~ :fresh(gps)>");
    assert!(sig.inputs[0].consume);
    assert_eq!(sig.guarantees, [Contract::Fresh(gps.clone())]);
    assert_eq!(
        sig.inputs[0].temporal,
        Contract::On([gps, Event::Tick].into())
    );
    let printed = kinds.format(&Kind::Function(sig.clone())).unwrap();
    assert_eq!(signature(&kinds, &printed), sig);
    let named = kinds
        .resolve_signature_outputs(&[], &["<u64 ~ :fixed>", "<u64>"])
        .unwrap();
    assert_eq!(named.guarantees, [Contract::Fixed, Contract::Any]);
    kinds.declare("<rate>", "<u64 ~ :fixed>", false).unwrap();
    assert_eq!(kinds.position("<rate>").unwrap().1, Contract::Fixed);
    assert!(kinds.position("<rate ~ :constant>").is_err());
    assert!(kinds.suffix("<rate>").is_err());
    assert_eq!(
        kinds.format_annotation("<u64~:on(gps,tick)>").unwrap(),
        "<u64 ~ :on(gps, tick)>"
    );
    assert_eq!(
        kinds.position("<u64 ~ :on(tick,gps)>"),
        kinds.position("<u64 ~ :on(gps,tick)>")
    );
    assert!(kinds.suffix("<u64 ~ :fixed>").is_err());
}

#[test]
fn temporal_slot_inputs_are_contravariant_and_results_covariant() {
    let kinds = Kinds::new("consumer");
    let accepts = signature(&kinds, "<u64 => u64 ~ :fixed>");
    let tick = signature(&kinds, "<(x<u64 ~ :on(tick)>) => u64 ~ :on(tick)>");
    let fixed = signature(&kinds, "<(x<u64 ~ :fixed>) => u64 ~ :fixed>");
    let open = signature(&kinds, "<u64 => u64>");
    assert!(tick.accepts(&accepts));
    assert!(!tick.accepts(&fixed));
    assert!(!open.accepts(&tick));
    assert!(!tick.accepts(&open));
    assert!(open.accepts(&accepts));
}

#[test]
fn independent_change_and_sample_evidence_survives_substitution_and_joins() {
    use crate::type_system::turn::temporal::Facts;
    let gps = Event::Named {
        module: "sensor".into(),
        name: "gps".into(),
    };
    let fresh = Contract::Fresh(gps.clone());
    let now = Facts::from_contract(&fresh);
    let mut held = now.clone();
    held.retain(Some([Event::Tick].into()));
    let tick = Contract::On([Event::Tick].into());
    assert!(held.satisfies(&tick));
    assert!(!held.satisfies(&fresh));
    let mut transformed = now.clone();
    transformed.combine(&Facts::from_contract(&Contract::Constant));
    assert!(transformed.satisfies(&fresh));
    for old in [&held, &Facts::from_contract(&Contract::Fixed)] {
        let mut sum = transformed.clone();
        sum.combine(old);
        assert!(sum.satisfies(&fresh));
        assert!(sum.may_have_history(&gps));
        let mut choice = transformed.clone();
        choice.join(old);
        assert!(!choice.satisfies(&fresh));
    }
    let mut literal = Facts::from_contract(&Contract::Constant);
    literal.select(&now);
    assert!(!literal.satisfies(&fresh));
    assert!(!literal.satisfies(&Contract::Fixed));
    assert!(Contract::Constant.implies(&Contract::Fixed));
    assert!(!Contract::Fixed.implies(&Contract::Constant));
    assert!(Contract::Fixed.implies(&tick));
    assert!(!Contract::Any.implies(&tick));
    let both = Contract::On([gps, Event::Tick].into());
    assert!(tick.implies(&both));
    assert!(!both.implies(&tick));
}

#[test]
fn temporal_clause_sets_normalize_after_resolving_aliases() {
    let mut kinds = Kinds::new("flight");
    for (alias, name) in [("gps", "gps"), ("fix", "gps"), ("imu", "imu")] {
        kinds
            .bind_event(
                alias,
                Event::Named {
                    module: "flight".into(),
                    name: name.into(),
                },
            )
            .unwrap();
    }
    let mut client = Kinds::new("flight");
    client
        .bind_event("relay/fix", kinds.event("gps").unwrap())
        .unwrap();
    client
        .bind_event(
            "gps",
            Event::Named {
                module: "other".into(),
                name: "gps".into(),
            },
        )
        .unwrap();
    let aliased = "<u64 ~ {:on(relay/fix), :fresh(relay/fix)}>";
    assert_eq!(client.format_annotation(aliased).unwrap(), aliased);
    let at = |text: &str| kinds.position(&format!("<u64 ~ {text}>")).unwrap().1;
    for clause in [":on(gps, imu)", ":constant", ":fixed", ":fresh(gps)"] {
        assert_eq!(at(clause), at(&format!("{{{clause}}}")));
    }
    let all = at("{:fresh(imu), :on(imu,gps), :fresh(fix)}");
    assert_eq!(all, at("{:on(gps,imu),:fresh(gps),:fresh(imu)}"));
    assert!(all.implies(&at("{:fresh(imu),:fresh(gps)}")));
    assert!(!at(":fresh(imu)").implies(&all));
    assert!(!all.implies(&at(":on(gps)")));
    let printed = kinds
        .format_annotation("⟨u64 ~ {:fresh(gps), :on(gps)}⟩")
        .unwrap();
    assert_eq!(printed, "<u64 ~ {:on(gps), :fresh(gps)}>");
    let both = signature(
        &kinds,
        "<(x<u64 ~ {:fresh(imu), :fresh(gps)}>) => u64 ~ :fresh(gps)>",
    );
    let single = signature(
        &kinds,
        "<(x<u64 ~ :fresh(gps)>) => u64 ~ {:fresh(gps),:fresh(imu)}>",
    );
    assert!(both.accepts(&single));
    assert!(!single.accepts(&both));
    for bad in [
        "{:fresh(gps), :fresh(fix)}",
        "{:constant, :fixed}",
        "{:fixed,:on(imu)}",
        "{:fixed,:fresh(imu)}",
        "{:constant, :fresh(imu)}",
        "{:on(gps),:on(fix)}",
        "{:on(gps),:on(imu)}",
        "{:fresh(imu),:fresh(missing)}",
    ] {
        assert!(kinds.position(&format!("<u64 ~ {bad}>")).is_err(), "{bad}");
    }
}
