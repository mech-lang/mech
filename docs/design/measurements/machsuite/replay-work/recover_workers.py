"""Relink the frozen MachSuite workers after losing the temporary directory."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
import json
import shutil
import subprocess

ROOT = Path(__file__).resolve().parent
CLANG = "/opt/homebrew/opt/llvm/bin/clang"
REPOSITORY = Path("./mech")
FROZEN = json.loads((ROOT / "fixtures.json").read_text())
TRIALS = ROOT / "previous-trials"
LANES = ("entry", "whole")
ACCEPTED_OBJECTS = TRIALS / "integer-window-local-pack-all"


def read(path):
    return json.loads(path.read_bytes())


def write(path, record):
    path.write_text(json.dumps(record, indent=2) + "\n")


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def run(command, folder, label):
    result = subprocess.run(command, cwd=folder, capture_output=True, timeout=180)
    (folder / (label + ".stderr")).write_bytes(result.stderr)
    if result.returncode:
        (folder / (label + ".stdout")).write_bytes(result.stdout)
        raise RuntimeError((label, folder, result.returncode, result.stderr.decode(errors="replace")[-2500:]))
    return result.stdout.decode()


def expected(case):
    return read(ROOT / "cases" / case / "typed-fixture.json")


def rebuild_c(case):
    folder = ROOT / "cases" / case
    fixture = expected(case)
    frozen = FROZEN["fixtures"][case]["c_proof"]
    [kernel] = [path for path in folder.glob("*.c") if path.name not in ("adapter.c", "local_support.c")]
    for path, key in [
        (kernel, "kernel_sha256"), (kernel.with_suffix(".h"), "header_sha256"),
        (folder / "input.data", "input_data_sha256"), (folder / "main.mec", "mech_sha256"),
    ]:
        assert digest(path) == frozen[key], (case, path)
    common = ROOT / "upstream/common"
    build = [CLANG, *FROZEN["clang_flags"], "-I", str(folder), "-I", str(common),
             kernel.name, "local_support.c", str(common / "support.c"), "adapter.c", "-lm"]
    arguments = [str(folder / "input.data"), "-"]
    for program, flags in [
        ("c-worker", []),
        ("c-audit", ["-fsanitize=address,undefined", "-fno-sanitize-recover=all"]),
    ]:
        command = [*build, *flags, "-o", program]
        write(folder / (program + "-command.json"), command)
        run(command, folder, program + "-build")
        for mode in ("check", "check-whole"):
            lines = run(["./" + program, mode, *arguments], folder, program + "-" + mode)
            warm, actual = map(json.loads, lines.splitlines())
            assert warm == actual and actual["elapsed_ns"] == 0 and actual["values"] == fixture["expected"], (case, mode)
    values = json.loads(run(["./c-worker", "inputs", *arguments], folder, "c-inputs"))
    assert values == fixture["inputs"] == read(folder / "typed-inputs.json"), case
    result = dict(
        path=str(folder), binary="c-worker", arguments=arguments,
        binary_sha256=digest(folder / "c-worker"),
        input_data_sha256=digest(folder / "input.data"),
        identical_binary=digest(folder / "c-worker") == frozen["binary_sha256"],
        sanitized_output=True,
    )
    print(case, "C verified", "byte-identical worker" if result["identical_binary"] else "rebuilt worker", flush=True)
    return case, result


def outputs(lines, fixture, timed=False):
    calls = [line for line in lines if line.startswith("call ")]
    assert calls == ["call warm 0 0", "call actual 0 0"], calls
    total = len(fixture["expected"])
    words = [line.split()[1] for line in lines if line.startswith("word ")]
    assert len(words) == 2 * total
    shapes = [list(map(int, line.split()[1:])) for line in lines if line.startswith("shape ")]
    assert shapes == fixture["shapes"] * 2, shapes
    warm = sha256(bytes.fromhex("".join(words[:total]))).hexdigest()
    final = sha256(bytes.fromhex("".join(words[total:]))).hexdigest()
    assert warm == final
    if timed:
        sample, = [line.split()[1] for line in lines if line.startswith("sample ")]
        return final, float(sample) * 1e9
    return final


def rebuild_mech(case, driver, out, reference=None, comparator=ACCEPTED_OBJECTS):
    source = ROOT / "cases" / case
    fixture = expected(case)
    case_receipt = read(source / "qualification.json")
    accepted = read(comparator / case / "qualification.json")
    broad = read(TRIALS / "literal-tail-safe-all" / case / "qualification.json")
    data = {}
    for form in ("original", "decoded"):
        folder = out / case / form
        folder.mkdir(parents=True)
        shutil.copytree(
            REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", folder / "compact_runtime"
        )
        for file in ("entry.rs", "whole.rs", "packets.rs"):
            shutil.copyfile(source / "original" / file, folder / file)
        selector = "emit-compact" if form == "original" else "emit-compact-decoded"
        response = json.loads(run([driver, str(source / "main.mec"), str(source / "typed-inputs.json"),
                                   "0", selector + "=entry.o"], folder, "emit"))
        assert response["status"] == "ok", (case, form, response)
        object_hash = digest(folder / "entry.o")
        metadata = read(folder / "entry.metadata.json")
        assert object_hash == metadata["object_sha256"], (case, form)
        if reference == "accepted":
            assert object_hash == accepted[form]["object_sha256"], (case, form, object_hash, accepted[form]["object_sha256"])
        checks = {}
        for lane in LANES:
            command = read(source / "original" / (lane + "-link.json"))
            write(folder / (lane + "-link.json"), command)
            run(command, folder, lane + "-link")
            checked = run(["./mech-" + lane, "check"], folder, lane + "-check")
            output_hash = outputs(checked.splitlines(), fixture)
            assert output_hash == case_receipt[form]["qualified"][lane]["output_sha256"], (case, form, lane, output_hash)
            checks[lane] = dict(
                path=str(folder), binary="mech-" + lane, binary_sha256=digest(folder / ("mech-" + lane)),
                output_sha256=output_hash,
                storage=[line for line in checked.splitlines() if line.startswith("storage ")],
            )
        data[form] = dict(
            object_sha256=object_hash, matches_accepted=object_hash == accepted[form]["object_sha256"],
            matches_broad_trial=object_hash == broad[form]["object_sha256"],
            code_bytes=metadata["code_bytes"], stack_bytes=metadata["stack_bytes"], qualified=checks,
        )
    write(out / case / "qualification.json", data)
    print(case, "exact output digests verified", data["original"]["code_bytes"], data["original"]["stack_bytes"], flush=True)
    return case, data


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--driver", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--accepted", action="store_true")
    parser.add_argument("--compare", type=Path, default=ACCEPTED_OBJECTS)
    parser.add_argument("--case", action="append")
    args = parser.parse_args()
    args.out.mkdir(parents=True)
    cases = args.case or list(FROZEN["fixtures"])
    with ThreadPoolExecutor(max_workers=3) as pool:
        if args.driver:
            jobs = pool.map(lambda case: rebuild_mech(case, str(args.driver.resolve()), args.out,
                            "accepted" if args.accepted else None, args.compare), cases)
        else:
            jobs = pool.map(rebuild_c, cases)
        write(args.out / "qualification.json", dict(jobs))
