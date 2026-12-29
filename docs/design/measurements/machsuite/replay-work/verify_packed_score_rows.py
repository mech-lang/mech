"""Check the native packed score row against the scalar compiler and checked reference."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from itertools import permutations
from pathlib import Path
import json
import re
import shutil

from profile_radix_hot_paths import OBJDUMP
from recover_workers import REPOSITORY, read, run, write
from verify_range_replay import INJECT
from verify_score_order import SOURCE, HARNESS


SCENARIOS = """    let mut seq_a = std::array::from_fn::<u8, COLUMN_INPUTS, _>(|i| [23, 255, 3, 8, 183][i % 5]);
    let mut seq_b = [23u8, 183, 3, 255];
    let mut seed = std::array::from_fn::<i64, CELLS, _>(|i| (i as i64 % 14) - 7);
    let mut directions = [99u8; CELLS];
    let (mut al, mut bl, mut sl, mut dl) = (COLUMN_INPUTS, 4, CELLS, CELLS);
    match scenario {
        1 => seed[0] = i64::MAX,
        2 => { seed[0] = i64::MIN; seq_b[0] ^= 1; }
        3 => seed[4] = i64::MIN,
        4 => seed[8] = i64::MIN,
        5 => seed[12] = i64::MIN,
        6 => seed[COLUMN_INPUTS] = i64::MIN,
        7 => al = 2,
        8 => bl = 2,
        9 => sl = 4 * STRIDE + 3,
        10 => dl = 4 * STRIDE + 4,
        11 => { seq_b[0] ^= 1; seed.fill(3); }
        12 => seed.fill(0),
        13..=44 => {
            let pos = [0, 1, 4, 5, 8, 12, STRIDE, STRIDE + 1][(scenario - 13) / 4];
            let cut = 1i64 << 30;
            seed[pos] = [-cut - 1, -cut, cut - 1, cut][(scenario - 13) % 4];
        }
        45..=60 => {
            let pos = [1, 4, 5, 8][(scenario - 45) / 4];
            let cut = 1i64 << 31;
            seed[pos] = [-cut - 1, -cut, cut - 1, cut][(scenario - 45) % 4];
        }
        61..=87 => {
            let n = (scenario - 61) as i64;
            seed[0] = n / 9 - 1 - MATCH_GAIN;
            seed[1] = n / 3 % 3 - 1 + 5;
            seed[STRIDE] = n % 3 - 1 - LEFT_STEP;
        }
        _ => (),
    }
    if owner == 2 || owner == 3 { directions[..COLUMN_INPUTS].copy_from_slice(&seq_a); }
    if owner == 4 { seq_b.copy_from_slice(&seq_a[..4]); }
"""
DRIVE = """fn main() {
    for scenario in 0..=87 {
        for (owner, mode, deny) in [(0, 0, 0), (0, 0, 1), (0, 0, 2), (1, 3, 0), (0, 3, 1)] {
            check(2, 2, scenario, owner, mode, deny);
        }
    }
    for (row, column) in [
        (2, 0), (1, 2), (6, 2), (2, 3), (2, 5), (3, 8), (4, 2),
        (5, (LAST_COLUMN - 3) as u64), (5, (LAST_COLUMN - 2) as u64),
        (5, (LAST_COLUMN - 1) as u64), (5, LAST_COLUMN as u64),
        (3, (LAST_COLUMN + 1) as u64),
    ] {
        for owner in 0..=4 {
            for mode in 0..=3 {
                for deny in [0, 1, 2] { check(row, column, 0, owner, mode, deny); }
            }
        }
    }
}
"""


def paired_source(width, gain, step, order, varied_code):
    stride = width + 1
    cells = 5 * stride
    text = SOURCE.replace(" * 6u64", f" * {stride}u64")
    text = text.replace("column > 5u64", f"column > {width}u64")
    text = text.replace("seq-a<[u8]:4,1>", f"seq-a<[u8]:{width - 1},1>")
    text = text.replace(":1,30", f":1,{cells}").replace("..=30u64", f"..={cells}u64")
    text = text.replace("true => 4i64", f"true => {gain}i64")
    left = f"- {-step}i64" if step < 0 else f"+ {step}i64"
    text = text.replace("column - 1u64)] + 2i64", f"column - 1u64)] {left}")
    names = dict(d="diagonal", u="up", l="left")
    codes = dict(d="225u8", u="182u8", l="255u8")
    if varied_code:
        codes["u"] = "(equal? | true => 182u8 | false => 99u8)"
    first, second, third = order
    start = text.index("        direction :=")
    end = text.index("        ~next-scores", start)
    return (text[:start] +
            f"        direction := (score == {names[first]}? | true => {codes[first]} | false => "
            f"(score == {names[second]}? | true => {codes[second]} | false => {codes[third]}))\n" +
            text[end:])


def driver_source(meta, width, gain, step, order, varied_code):
    start = HARNESS.index("    let mut seq_a =")
    end = HARNESS.index("    let mut heap", start)
    text = HARNESS[:start] + SCENARIOS + HARNESS[end:HARNESS.index("fn main()")]
    consts = (f"const LAST_COLUMN: usize = {width};\n"
              "const STRIDE: usize = LAST_COLUMN + 1;\n"
              "const CELLS: usize = 5 * STRIDE;\n"
              "const COLUMN_INPUTS: usize = LAST_COLUMN - 1;\n"
              f"const MATCH_GAIN: i64 = {gain};\nconst LEFT_STEP: i64 = {step};\n")
    text = text.replace("fn index(", consts + "\nfn index(").replace("(r-1)*6", "(r-1)*STRIDE")
    text = text.replace("sl != 30", "sl != CELLS").replace("dl != 30", "dl != CELLS")
    text = text.replace("    let mut heap = Heap::new();",
                        "    let original_seed = seed;\n    let original_directions = directions;\n    let mut heap = Heap::new();")
    text = text.replace("    let valid = (|| {",
                        "    let mut seed = original_seed;\n    let mut directions = original_directions;\n    let valid = (|| {")
    text = text.replace("if column > 5", "if column > LAST_COLUMN")
    text = text.replace("if eq { 4 }", "if eq { MATCH_GAIN }").replace(".checked_add(2)?", ".checked_add(LEFT_STEP)?")
    first, second, third = order
    names = dict(d="diag", u="up", l="left")
    codes = dict(d="225", u="182", l="255")
    if varied_code:
        codes["u"] = "if eq { 182 } else { 99 }"
    start = text.index("            directions[target] =")
    end = text.index("            column +=", start)
    text = (text[:start] +
            f"            directions[target] = if score == {names[first]} {{ {codes[first]} }} "
            f"else if score == {names[second]} {{ {codes[second]} }} else {{ {codes[third]} }};\n" +
            text[end:])
    text = text.replace('format!("{scores:?} {trace:?}")', 'String::from("reference matched")')
    text = text.replace("SYMBOL", meta["symbol"]).replace("INPUT_WORDS", str(meta["input_words"]))
    labels = {"seq-a": "SEQA", "seq-b": "SEQB", "seed": "SCORES", "trace-table": "DIRECTIONS",
              "start-row": "ROW_START", "start-column": "COLUMN_START", "mode": "MODE"}
    for port in meta["inputs"]:
        label = bytes.fromhex(port["name"].removeprefix("mech-source-input-")).decode()
        text = text.replace(labels[label], str(port["input_offset"]))
    return text + DRIVE


def run_probe(driver, folder, form, width, gain, step, order, varied_code, side):
    folder.mkdir(parents=True)
    (folder / "main.mec").write_text(paired_source(width, gain, step, order, varied_code))
    inputs = {"start-row": dict(u64=2), "start-column": dict(u64=2), "mode": dict(u64=0)}
    for label, shape, kind in (
        ("seq-a", [width - 1, 1], "u8"), ("seq-b", [4, 1], "u8"),
        ("seed", [1, 5 * (width + 1)], "i64"), ("trace-table", [1, 5 * (width + 1)], "u8"),
    ):
        inputs[label] = dict(shape=shape, element=kind, values=[0] * (shape[0] * shape[1]))
    write(folder / "inputs.json", inputs)
    command = "emit-compact" if form == "original" else "emit-compact-decoded"
    result = json.loads(run([driver, "main.mec", "inputs.json", "0", command + "=entry.o"], folder, "compile"))
    assert result["status"] == "ok", result
    meta = read(folder / "entry.metadata.json")
    runs = meta.get("score_row_runs", [])
    if varied_code:
        assert not runs, runs
    else:
        assert len(runs) == 1 and (runs[0]["rows"], runs[0]["columns"], runs[0]["stride"]) == (5, width, width + 1), runs
    asm = run([OBJDUMP, "-d", "entry.o"], folder, "objdump")
    packed = "sqxtn" in asm and re.search(r"\bsmax(?:\.4s)?\s+v", asm) is not None
    expected_packed = side == "after" and not varied_code and width > 16 and (width + 4) * max(gain, 5, abs(step)) <= 2**30
    assert packed == expected_packed, (folder, expected_packed, packed)
    (folder / "probe.rs").write_text(driver_source(meta, width, gain, step, order, varied_code))
    shutil.copytree(REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", folder / "compact_runtime")
    runtime = folder / "compact_runtime/mod.rs"
    code = runtime.read_text()
    site = code.index("        if stride == 0 || alignment == 0", code.index("fn allocate_numeric_scratch<"))
    runtime.write_text(code[:site] + INJECT + code[site:])
    run(["rustc", "--edition=2024", "-O", "-C", "link-arg=entry.o", "probe.rs", "-o", "probe"], folder, "link")
    outcomes = run(["./probe"], folder, "execute").splitlines()
    assert len(outcomes) == 1160, (folder, len(outcomes))
    return outcomes


def verify(before, after, out, packed_baseline):
    def compare(case):
        form, width, gain, step, order, varied_code = case
        name = f"{width}-{gain}-{step}-{order}-varied-{int(varied_code)}/{form}"
        args = (form, width, gain, step, order, varied_code)
        old = run_probe(before, out / name / "before", *args, "after" if packed_baseline else "before")
        new = run_probe(after, out / name / "after", *args, "after")
        mismatch = next(((i, a, b) for i, (a, b) in enumerate(zip(old, new)) if a != b), None)
        assert mismatch is None, (name, mismatch)
        print(name, len(old), "identical checked outcomes", flush=True)
        return name, len(old)

    cases = [(form, width, 4, step, "".join(order), False)
             for width, step in [(17, -3), (20, 2)]
             for order in permutations("dul") for form in ("original", "decoded")]
    cases.extend((f, w, g, step, "dlu", v)
                 for w, g, step, v in [(16, 4, 2, False), (18, 4, -3, False), (19, 4, 2, False),
                                       (20, 4, 2, True), (17, 2**30 // 21, -3, False),
                                       (17, 2**30 // 21 + 1, -3, False)]
                 for f in ("original", "decoded"))
    with ThreadPoolExecutor(max_workers=2) as pool:
        results = dict(pool.map(compare, cases))
    write(out / "summary.json", {"cases": results, "comparisons": sum(results.values())})
    print(len(results), sum(results.values()), "matched", flush=True)


if __name__ == "__main__":
    cli = ArgumentParser()
    cli.add_argument("--before", type=Path, required=True)
    cli.add_argument("--after", type=Path, required=True)
    cli.add_argument("--output", type=Path, required=True)
    cli.add_argument("--packed-baseline", action="store_true")
    args = cli.parse_args()
    verify(args.before.resolve(), args.after.resolve(), args.output.resolve(), args.packed_baseline)
