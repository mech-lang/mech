from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
source = path.read_text()
old = """    check_scan(Lane::I32, i32::MAX);
    check_scan(Lane::I16, i16::MAX);
}"""
new = """    // A nonnegative first group exercises the deferred signed check
    // when a later group contains the outlier.
    for signed_background in [true, false] {
        check_scan(Lane::I32, i32::MAX, signed_background);
        check_scan(Lane::I16, i16::MAX, signed_background);
    }
}"""
assert source.count(old) == 1
source = source.replace(old, new)
old = "fn check_scan<T: Copy + Into<i64> + std::fmt::Debug + Eq>(lane: Lane, sentinel: T) {"
new = """fn check_scan<T: Copy + Into<i64> + std::fmt::Debug + Eq>(
    lane: Lane,
    sentinel: T,
    signed_background: bool,
) {"""
assert source.count(old) == 1
source = source.replace(old, new)
old = """                let mut buffer: Vec<i64> = (0..count + 2).map(|i| (i % 3) as i64 - 1).collect();"""
new = """                let mut buffer: Vec<i64> = (0..count + 2)
                    .map(|i| {
                        let value = (i % 3) as i64 - 1;
                        if signed_background { value } else { value.abs() }
                    })
                    .collect();"""
assert source.count(old) == 1
path.write_text(source.replace(old, new))
