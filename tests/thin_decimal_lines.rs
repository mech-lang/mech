//! Differential tests of the exact module shipped in the thin host.
extern crate alloc;

// Standalone parser tests use the standard LF/CRLF iterator as the
// fallback dependency. Thin-host tests exercise the linked text iterator.
mod text {
    pub(super) fn lines(text: &str) -> core::str::Lines<'_> {
        text.lines()
    }
}

#[allow(dead_code, unused_imports)]
#[path = "../src/cli/commands/templates/thin_storage.rs.in"]
mod storage;
#[path = "../src/cli/commands/templates/thin_decimal_lines.rs.in"]
mod decimal_lines;
fn decimal_words(text: &str) -> Vec<u64> {
    decimal_lines::decimal_words(text, storage::Local::default())
}

fn reference(text: &str) -> Vec<u64> {
    // The unsigned conversion accepts only ASCII digits. Rust's parser also
    // accepts leading '+', so filter the alphabet separately.
    text.lines()
        .filter(|line| !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|line| line.parse::<u64>().ok())
        .collect()
}

fn check(text: &str) {
    assert_eq!(decimal_words(text), reference(text), "{text:?}");
}

#[test]
fn complete_blocks_and_every_tail() {
    let mut cases = 0;
    for width in 1..=9 {
        let mut text = String::new();
        for n in 0..=96 {
            check(&text);
            let value = (n * 37 + 7) % 10u64.pow(width as u32);
            text.push_str(&format!("{value:0width$}"));
            check(&text);
            text.push('\n');
            cases += 2;
        }
    }
    assert_eq!(cases, 1746);
}

#[test]
fn every_ascii_replacement_in_a_middle_block() {
    let mut cases = 0;
    for width in 1..=3 {
        let mut rows: Vec<u8> = (0..48)
            .flat_map(|x| format!("{:0width$}\n", (97 * x) % 10u64.pow(width as u32)).into_bytes())
            .collect();
        let size = 16 * (width + 1);
        for i in size..2 * size {
            let original = rows[i];
            for substitute in 0..=127 {
                rows[i] = substitute;
                check(std::str::from_utf8(&rows).unwrap());
                cases += 1;
            }
            rows[i] = original;
        }
    }
    assert_eq!(cases, 18432);
}

#[test]
fn unicode_overflow_and_line_boundaries() {
    for prefix in ["0\n", "56\n", "914\n", "1005\n"] {
        for length in [0, 1, 15, 16, 17, 31, 32, 33, 255, 8192, 8193] {
            let mut text = prefix.repeat(length);
            text.push_str("0\n\n42\r\n18\r7\n-0\n+1\n9.2\n\0\n12 3\n 3\n4 \n");
            text.push_str("18446744073709551615\n18446744073709551616\n99999999999999999999\n");
            text.push_str(&"0".repeat(100));
            text.push_str("18446744073709551615\n🙂\n٤\n４\n");
            text.push_str(&prefix.repeat(17));
            text.push_str("42\r");
            check(&text);
        }
    }
}

#[test]
fn mixed_lines() {
    let mut state = 346242664323u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..4096 {
        let width = (next() % 3 + 1) as usize;
        let mut text = "9".repeat(width);
        text.push('\n');
        text = text.repeat(16 + next() as usize % 64);
        for _ in 0..next() % 128 {
            let n = next();
            match n % 12 {
                0 => text.push_str("bad\r\n"),
                1 => text.push_str("é9\n"),
                2 => text.push_str(" \n"),
                3 => text.push_str("00000000000000000000000004\n"),
                4 => text.push_str("18446744073709551616\n"),
                _ => text.push_str(&format!("{n}\n")),
            }
        }
        check(text.trim_end_matches('\n'));
    }
}
