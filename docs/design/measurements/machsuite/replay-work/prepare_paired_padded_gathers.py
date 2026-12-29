from difflib import unified_diff
from pathlib import Path
import sys

root = Path(sys.argv[1])
path = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
old = (root / path).read_text()
new = old


def replace(before, after):
    global new
    assert new.count(before) == 1, before[:120]
    new = new.replace(before, after)


replace(
    "//! leaving the caller's original cursor and all immutable inputs intact.\n",
    "//! leaving the caller's original cursor and all immutable inputs intact.\nmod padded_pairs;\n",
)
replace(
    "struct Streams {",
    """#[derive(Clone, Copy)]
struct Padding {
    product: Value,
    masks: Option<[Value; 2]>,
}

struct Streams {""",
)
replace("    fn vector_padding(", "    fn vector_padding_bits(")
replace("        b.ins().vany_true(bits)\n    }\n\n    fn zero_tail(", "        bits\n    }\n\n    fn zero_tail(")
replace(
    """        prefetch: bool,
    ) {
        let row = b.create_block();""",
    """        prefetch: bool,
        padding: Option<Padding>,
    ) {
        let row = b.create_block();""",
)
replace(
    "            .then(|| self.zero_product(b));",
    """            .then(|| padding.map_or_else(|| self.zero_product(b), |saved| saved.product));""",
)
replace(
    """                    let any = if cfg!(target_os = "macos")
""",
    """                    let any = if let Some([left, right]) = padding.and_then(|saved| saved.masks) {
                        debug_assert_eq!(count, 2);
                        let first = b.ins().icmp(IntCC::Equal, out, output);
                        let bits = b.ins().select(first, left, right);
                        b.ins().vany_true(bits)
                    } else if cfg!(target_os = "macos")
""",
)
replace(
    "                        Self::vector_padding(b, streams, lane..width)",
    """                        let bits = Self::vector_padding_bits(b, streams, lane..width);
                        b.ins().vany_true(bits)""",
)
replace(
    "            streams.fixed(b, out, seed, width, self.count, prefetch);",
    """            // Pair the vector padding path. Large working sets retain
            // the streamed integer-key schedule and its reusable keys.
            if prefetch && width >= 8 && self.count >= 2
                && !streamed_keys(width, self.count, streams.length)
            {
                streams.padded_pairs(b, out, seed, width, self.count);
            } else {
                streams.fixed(b, out, seed, width, self.count, prefetch, None);
            }""",
)
source = Path("paired-padded-gathers.rs").read_text()
module = path.parent / "kernel/padded_pairs.rs"
assert not (root / module).exists()
for before, after, filename in ((old, new, path), ("", source, module)):
    sys.stdout.writelines(
        unified_diff(
            before.splitlines(True),
            after.splitlines(True),
            fromfile="a/" + str(filename) if before else "/dev/null",
            tofile="b/" + str(filename),
        )
    )
