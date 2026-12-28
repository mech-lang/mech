//! Production receiver boundaries from §11.3.2.
use super::*;
use mech_core::snapshot::F32Bits;

#[test]
fn quantities_inherit_units_only_at_literal_receivers() {
    cpu(receivers)
}

pub fn receivers(ex: &GraphNumericBackend, opt: Optimizations) {
    for (source, value) in [
        ("x := 1<m>\nx", 1.0),
        ("x<m> := 1\nx", 1.0),
        ("id(x<m>) => <m> := x.\nid(1<m>)", 1.0),
        ("x<m> := 6<ft>\nx", 1.8288),
        ("p<[m]:3,1> := [1; 2; 3]\np[3]", 3.0),
        ("p<{d<m>, t<s>}> := {d: 3, t: 1}\np.d", 3.0),
        ("height() => <m> := 100.\nheight()", 100.0),
        ("height() => (h<m>) :=\n  h := 100.\nheight()", 100.0),
        ("t := | d<m> t<s> | 100<ft> 10 |\nt[1].d", 30.48),
        ("t := | d<m> t<s> | 100 10 |\nt[1].t", 10.0),
    ] {
        on_routes(ex, opt, source, |rt| {
            assert_eq!(output(rt), bits(value), "{source}")
        });
    }
    for (level, expected) in [(0, 100.0), (1, 200.0)] {
        let source =
            format!("depth(level<u8>) => <m>\n  ├ 0u8 => 100\n  └ * => 200.\ndepth({level}u8)");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), bits(expected))
        });
    }
    for source in [
        "n := 6\nx<m> := n",
        "x<m> := 6<s>",
        "p<[m]:3,1> := [1; 2; 1 + 2]",
        "p<{d<m>, t<s>}> := {d: 1 + 2, t: 1}",
        "height() => <m> := 50 + 50.\nheight()",
        "depth(level<u8>) => <m>\n  ├ 0u8 => 100\n  └ * => (50 + 50).\ndepth(0u8)",
        "t := | d<m> t<s> | 100<s> 10 |",
        "t := | d<m> t<s> | 50 + 50 10 |",
    ] {
        rejects(opt, source, "incompatible dimensions");
    }
    for (statement, expected) in [
        ("d = 5<m>", 5.0),
        ("d = 5<ft>", 1.524),
        ("d = 0", 0.0),
        ("d += 2<m>", 7.0),
        ("d *= 2", 10.0),
    ] {
        let source = format!("~d<m> := 5\n{statement}\nd");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), bits(expected), "{source}")
        });
    }
    rejects(
        opt,
        "~d<m> := 5\nd = 5",
        "nonzero literal requires a unit suffix",
    );
    rejects(
        opt,
        "~d<m> := 5\nd += 2",
        "arithmetic requires matching dimensions",
    );
    let table = "~measurements := | d<m> t<s> | 100 10 |\nmeasurements[1].d";
    for (input, expected) in [("5<m>", 5.0), ("0", 0.0)] {
        let source = format!("{table} = {input}\nmeasurements[1].d");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), bits(expected))
        });
    }
    rejects(
        opt,
        &format!("{table} = 5"),
        "nonzero literal requires a unit suffix",
    );
    for unit in ["m", "ft"] {
        let source = format!(
            "travel(d<{unit}>, t<s>) => <m/s> := d / t.\nv<m/s> := travel(100<m>, 10<s>)\nv"
        );
        on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), bits(10.0)));
    }
    for (expr, expected) in [
        ("+ 2<m>", bits(12.)),
        ("> 10<m>", Data::Bool(false)),
        ("* 2", bits(20.)),
        ("/ 2", bits(5.)),
        ("> 0", Data::Bool(true)),
        ("+ 0.0", bits(10.)),
    ] {
        let source = format!("distance<m> := 10\nout := distance {expr}\nout");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), expected, "{source}")
        });
    }
    for (expr, why) in [
        (
            "out<m> := distance + 2",
            "arithmetic requires matching dimensions",
        ),
        (
            "out<bool> := distance > 10",
            "cannot compare different dimensions",
        ),
        (
            "out<(m ^ 2)_f64> := distance * 2",
            "incompatible dimensions",
        ),
        (
            "out<(m ^ 2)_f64> := distance / 2",
            "incompatible dimensions",
        ),
    ] {
        rejects(opt, &format!("distance<m> := 10\n{expr}"), why);
    }
    for offset in ["0<s>", "0<f64>", "z", "(1 - 1)"] {
        rejects(
            opt,
            &format!("distance<m> := 10\nz := 0\nout := distance + {offset}"),
            "arithmetic requires matching dimensions",
        );
    }
    on_routes(ex, opt, "zero() => <m_f32> := 0.\nzero()", |rt| {
        assert_eq!(output(rt), Data::F32(F32Bits::from_bits(0)))
    });
}

#[test]
fn independent_argument_diagnostics_before_entry() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let source = "travel(d<m>, t<s>) => <m/s> := d / t.\nv<m/s> := travel(100, 10)";
        for index in [1, 2] {
            rejects(
                opt,
                source,
                &format!("argument {index} of travel: nonzero literal requires a unit suffix"),
            );
        }
        let source = "use-three(a<m>, b<m>, c<s>) => <m> := a.\nuse-three(0, 1, 2)";
        for index in [2, 3] {
            rejects(
                opt,
                source,
                &format!("argument {index} of use-three: nonzero literal requires a unit suffix"),
            );
        }
    }
}
