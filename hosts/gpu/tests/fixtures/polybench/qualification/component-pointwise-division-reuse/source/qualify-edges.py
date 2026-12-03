"""Check original and decoded division output bits, fallbacks, and held owners."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess

from common import HERE, REPO, read, sha, write

SOURCES = {
    "last-use": (
        "centered := A<[f64]> - B<[f64]>\n"
        "normalized := centered / D<[f64]>\nnormalized\n"
    ),
    "escaping": (
        "centered := A<[f64]> - B<[f64]>\n"
        "normalized := centered / D<[f64]>\n(centered, normalized)\n"
    ),
    "alias": (
        "centered := A<[f64]> - B<[f64]>\n"
        "peer := centered'\nnormalized := centered / peer\nnormalized\n"
    ),
    "external": "A<[f64]> / D<[f64]>\n",
}
RUNS = {
    "system": [],
    "bounded": ["8192", "16"],
    "record-denied": ["8192", "1"],
    "byte-denied": ["120", "8"],
    "empty-heap": ["0", "0"],
}
ENV = {key: value for key, value in os.environ.items() if not key.startswith(("MECH_", "DYLD_", "LD_"))}


def bits(value):
    return int.from_bytes(struct.pack(">d", value), "big")


def operand(port, rows, cols, flags):
    if flags == "signed-zero":
        vals = {"A": -0.0, "B": 0.0, "D": -2.0}
        return [bits(vals[port])] * (rows * cols)
    if flags == "nonfinite":
        specials = {
            "A": [0x7ff8000000012345, 0x7ff0000000000000, bits(-0.0), bits(1.0)],
            "B": [bits(-0.0), 0x7ff0000000000000, bits(0.0), bits(1.0)],
            "D": [0xfff800000006789a, bits(0.0), bits(-0.0), 0xfff0000000000000],
        }
        return [specials[port][i % 4] for i in range(rows * cols)]
    return [bits((i % 7) + {"A": 5.0, "B": -1.0, "D": 2.0}[port]) for i in range(rows * cols)]


def cases(name, ports):
    tests = [
        ("row-repeat", (3, 5), (1, 5), ""),
        ("column-repeat", (5, 3), (5, 1), ""),
        ("exact-odd", (3, 5), (3, 5), ""),
        ("one-cell", (1, 1), (1, 1), ""),
        ("expand-left-rows", (1, 5), (5, 5), ""),
        ("expand-left-columns", (5, 1), (5, 5), ""),
        ("zero-rows", (0, 5), (0, 5), ""),
        ("zero-columns", (3, 0), (3, 0), ""),
        ("signed-zero", (3, 5), (1, 5), "signed-zero"),
        ("nonfinite", (3, 5), (3, 5), "nonfinite"),
        ("shared-input", (3, 5), (3, 5), "shared"),
        ("owned-input", (3, 5), (1, 5), "owned"),
        ("incompatible", (3, 5), (3, 3), ""),
        ("late-retry", (1, 1), (1, 1), ""),
    ]
    if name == "alias":
        tests = [case for case in tests if case[1][0] == case[1][1]]
        tests.extend([
            ("square", (3, 3), (3, 3), ""),
            ("vector-overlap", (3, 1), (3, 1), ""),
            ("row-overlap", (1, 5), (1, 5), ""),
        ])
    tests.extend((f"bad-packet-{i}", (3, 3), (3, 3), "") for i in range(len(ports)))
    for label, a, d, flags in tests:
        parts = [label]
        for index, key in enumerate(ports):
            rows, cols = d if key == "D" else a
            parts.extend([str(rows), str(cols)])
            if flags == "shared" and index:
                parts.append("0")
            else:
                parts.append("owned" if flags == "owned" and key == "A" else "new")
                parts.extend(f"{x:x}" for x in operand(key, rows, cols, flags))
        yield label, a, d, flags, " ".join(parts)


def parse_output(text):
    result = {}
    for line in text.splitlines():
        key, label, *data = line.split()
        entry = result.setdefault(label, {"out": []})
        if key == "out":
            entry[key].append([int(data[0]), int(data[1]), [int(x,16) for x in data[2:]]])
        else:
            assert key in ("storage", "status"), key
            entry[key] = list(map(int,data))
    return result


def run(args):
    args.driver = args.driver.resolve()
    args.out = args.out.resolve()
    if args.previous:
        args.previous = args.previous.resolve()
    results = {}
    for name, source in SOURCES.items():
        case = args.out / name
        case.mkdir(parents=True, exist_ok=False)
        script = case / (name+".mec")
        script.write_text(source)
        inputs = {"A", "D"} if name == "external" else ({"A", "B"} if name == "alias" else {"A", "B", "D"})
        example = case / "inputs.json"
        write(example, {key: {"shape": [2, 2], "values": [1., 2., 3., 4.]} for key in sorted(inputs)})
        results[name] = {}
        for form in ("original", "decoded"):
            folder = case / form
            folder.mkdir()
            entry = folder / "entry.o"
            mode = "emit-compact" if form == "original" else "emit-compact-decoded"
            with (folder / "emit.log").open("wb") as receipt:
                subprocess.run([args.driver, script, example, "0", f"{mode}={entry}"], env=ENV,
                               cwd=REPO, stdout=receipt, stderr=receipt, check=True)
            meta = read(entry.with_suffix(".metadata.json"))
            selected = bool(meta.get("pointwise_division_reuse"))
            if args.previous:
                assert selected == (name in ("last-use", "alias")), (name, form, meta)
            ports = [bytes.fromhex(port["name"].rsplit("-",1)[1]).decode() for port in meta["inputs"]]
            assert set(ports) == inputs, ports
            offsets = [port["input_offset"] for port in meta["inputs"]]
            (folder / "layout.rs").write_text(
                f"const INPUT_WORDS: usize = {meta['input_words']};\n"
                f"const OUTPUT_WORDS: usize = {meta['output_words']};\n"
                f"const INPUTS: [usize; {len(offsets)}] = {offsets};\n"
            )
            shutil.copyfile(HERE/"inputs-host.rs",folder/"main.rs")
            shutil.copytree(REPO/"hosts/gpu/src/native_artifact/compact_runtime",folder/"compact_runtime")
            with (folder/"link.log").open("wb") as receipt:
                subprocess.run(["rustc","--edition=2024","-C","opt-level=2","-C","panic=abort",
                                "-C","link-arg=entry.o","main.rs","-o","worker"],
                               env=ENV,cwd=folder,stdout=receipt,stderr=receipt,check=True)
            rec = {}
            for mode, caps in RUNS.items():
                packets = [case for case in cases(name, ports) if not caps or case[3] != "owned"]
                payload = "\n".join(case[4] for case in packets) + "\n"
                process = subprocess.run([folder/"worker", *caps], env=ENV, text=True,
                                         capture_output=True, input=payload)
                (folder/f"{mode}.stdin").write_text(payload)
                (folder/f"{mode}.stdout").write_text(process.stdout)
                (folder/f"{mode}.stderr").write_text(process.stderr)
                process.check_returncode()
                parsed = parse_output(process.stdout)
                assert len(parsed) == len(packets)
                allocations_removed = []
                earlier = parse_output((args.previous/name/form/f"{mode}.stdout").read_text()) if args.previous else None
                for label, a, d, _, _ in packets:
                    item = parsed[label]
                    if label.startswith("bad-packet-") or label == "incompatible":
                        assert item["status"][0], (name, mode, label, item)
                    if not caps and not label.startswith("bad-packet-") and label != "incompatible":
                        assert item["status"][0] == 0, (name, mode, label, item)
                    if earlier is None:
                        continue
                    base = earlier[label]
                    assert (base["status"], base["out"]) == (item["status"], item["out"]), (name, mode, label)
                    if selected and name == "last-use" and not caps and a != (0,5) and a != (3,0) and a[0]*a[1] > 0 and (
                        label not in ("expand-left-rows","expand-left-columns","incompatible") and not label.startswith("bad-packet-")
                    ):
                        assert base["storage"][0] - item["storage"][0] == 1, (name, mode, label, base, item)
                        assert base["storage"][1] - item["storage"][1] == 8 * a[0] * a[1]
                        assert base["storage"][2] == item["storage"][2]
                        allocations_removed.append(label)
                    elif name == "alias" and not caps and label == "square":
                        assert base["storage"][0] - item["storage"][0] == 1, (name, mode, label, base, item)
                        allocations_removed.append(label)
                    elif name == "last-use" and not caps and not a[0]*a[1]:
                        assert item["storage"][1] == base["storage"][1] == 0
                    else:
                        assert base["storage"] == item["storage"], (name, mode, label, base, item)
                rec[mode] = {
                    "cases": len(packets),
                    "declined": sum(x["status"][0] != 0 for x in parsed.values()),
                    "reused": allocations_removed,
                    "output_sha256": sha(folder/f"{mode}.stdout"),
                }
            results[name][form] = {"reuse_selected": selected, "object": sha(entry), "checks": rec}
            print(name, form, rec["system"], flush=True)
    write(args.out/"qualification.json", {"driver": sha(args.driver), "sources": results})


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("driver", type=Path)
    p.add_argument("out", type=Path)
    p.add_argument("--previous", type=Path)
    run(p.parse_args())
