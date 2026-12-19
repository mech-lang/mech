// Compare unmodified compact application stdout to binary, native F64 C live-outs.
// Runs as a separate process after both clocks have stopped.
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};

fn main() {
    let mut args = env::args().skip(1);
    let mut control = BufReader::new(File::open(args.next().unwrap()).unwrap());
    let mut application = BufReader::new(File::open(args.next().unwrap()).unwrap());
    let mut line = String::new();
    let mut cells = 0;
    let mut different = 0;
    let mut worst = 0.0_f64;
    for shape in args {
        let (r, c) = shape.split_once('x').unwrap();
        let (rows, cols) = (r.parse::<usize>().unwrap(), c.parse::<usize>().unwrap());
        line.clear();
        application.read_line(&mut line).unwrap();
        let mut tokens = line.split_ascii_whitespace();
        for n in [rows, cols] {
            assert_eq!(tokens.next().unwrap().parse::<usize>().unwrap(), n);
        }
        for _ in 0..rows.checked_mul(cols).unwrap() {
            let actual: f64 = tokens.next().unwrap().parse().unwrap();
            let mut value = [0; 8];
            control.read_exact(&mut value).unwrap();
            let expected = f64::from_ne_bytes(value);
            let error = (expected - actual).abs();
            assert!(
                actual.is_finite()
                    && expected.is_finite()
                    && error <= 1.0e-9_f64.max(1.0e-10 * actual.abs().max(expected.abs())),
                "cell {cells} Mech {actual:?}, C {expected:?}"
            );
            different += usize::from(actual.to_bits() != expected.to_bits());
            worst = worst.max(error);
            cells += 1;
        }
        assert!(tokens.next().is_none());
    }
    assert!(cells > 0);
    assert!(application.fill_buf().unwrap().is_empty());
    assert!(control.fill_buf().unwrap().is_empty());
    println!("{cells} {different} {worst:e}");
}
