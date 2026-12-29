"""Run the exact Objects in an owned worker with an in-process PC sampler."""

from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import sys

from audit_work import ROOT, QUALIFIED, SAMPLED, run


def build(runner):
    output = ROOT / runner
    base = QUALIFIED / runner / "original"
    source = (output / "replay.rs").read_text()
    code_size = json.loads((base / "entry.metadata.json").read_bytes())["code_bytes"]
    source = source.replace('    println!("profile-ready");',
                            '    assert_eq!(unsafe { diagnostic_profile_begin() }, 0);')
    source = source.replace('std::time::Duration::from_secs(4)', 'std::time::Duration::from_millis(2400)')
    before, end = source.rsplit("\n}", 1)
    source = before + f"\n    unsafe {{ diagnostic_profile_report(active_entry as usize, {code_size}) }};\n}}" + end
    source += """
unsafe extern "C" {
    fn diagnostic_profile_begin() -> i32;
    fn diagnostic_profile_report(entry: usize, size: usize);
}
"""
    (output / "local-profile.rs").write_text(source)
    original = json.loads((base / "entry-link.json").read_bytes())
    args = ["local-profile.rs" if arg == "entry.rs" else "local-profile" if arg == "mech-entry" else arg
            for arg in original]
    run([*args, "-C", "link-arg=../local_pc_sampler.o"], output, "local-profile-link")


def profile(runner):
    output = ROOT / runner
    text = run(["./local-profile", "profile"], output, "local-profile")
    matches = re.findall(r"^pc (\S+) (0x[0-9a-f]+)$", text, re.M)
    [total], [errors] = (re.findall(r"^profile-meta (\d+) \d+", text, re.M),
                         re.findall(r"^profile-meta \d+ (\d+)", text, re.M))
    assert int(total) == len(matches) and int(total) >= 400 and int(errors) == 0
    symbols = Counter(symbol for symbol, _ in matches)
    entry = Counter(offset for symbol, offset in matches if symbol == "entry")
    print(runner, int(total), symbols.most_common(5), entry.most_common(5), flush=True)
    return runner, {"sample_count": int(total), "symbol_counts": symbols, "entry_offsets": entry}


if __name__ == "__main__":
    cases = sys.argv[1:] or sorted(SAMPLED)
    run(["xcrun", "clang", "-O2", "-c", "local_pc_sampler.c", "-o", "local_pc_sampler.o"],
        ROOT, "local-sampler-build")
    with ThreadPoolExecutor(max_workers=3) as pool:
        list(pool.map(build, cases))
    results = dict(profile(runner) for runner in cases)
    (ROOT / "samples.json").write_text(json.dumps(results, indent=2) + "\n")
