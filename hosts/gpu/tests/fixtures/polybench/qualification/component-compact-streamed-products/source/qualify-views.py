"""Compare compact calls bit for bit across transpose admission and refusal."""
import argparse
import os
import shutil
import struct

from common import *

ENV = {key: value for key, value in os.environ.items()
       if not key.startswith(("MECH_", "DYLD_", "LD_"))}
SOURCES = {
    "composed": "a := A<[f64]>\nx := X<[f64]>\na' ** (a ** x)\n",
    "independent": "d := D<[f64]>\nd' ** (A<[f64]> ** X<[f64]>)\n",
    "epilogue": "a := A<[f64]>\nt := a'\nv := a ** X<[f64]>\nscale<f64> * (t ** v)\n",
    "internal": "p := A<[f64]> ** B<[f64]>\nt := p'\nt ** X<[f64]>\n",
    "escapes": "a := A<[f64]>\nt := a'\n(t, t ** (a ** X<[f64]>))\n",
    "gram": "a := A<[f64]>\na' ** a\n",
}
RUNS = {
    "system": [],
    "bounded": ["32768", "16"],
    "record-denied": ["8192", "1"],
    "bytes-denied": ["32", "8"],
    "empty-workspace": ["0", "0"],
}
CASES = [
    ("odd", 3, 5, 1), ("even", 6, 4, 1), ("tall", 7, 2, 1),
    ("many-output-columns", 3, 4, 3), ("single-row", 1, 5, 1),
    ("single-axis", 9, 1, 1), ("zero-rows", 0, 5, 1),
    ("zero-columns", 5, 0, 1), ("zero-result-width", 3, 4, 0),
    ("scalar-case", 1, 1, 1), ("zero-signs", 3, 5, 1),
    ("nan-infinity", 3, 5, 1), ("reduction-order", 4, 7, 1),
    ("owned-input", 3, 5, 1), ("same-span", 1, 5, 1),
    ("incompatible-shape", 3, 5, 1), ("over-stack", 1031, 1, 1),
]


def bits(value):
    return struct.unpack(">Q", struct.pack(">d", value))[0]


def shapes(recipe, m, n, p):
    if recipe == "internal":
        return {"A": [m, 3], "B": [3, n], "X": [m, p]}
    if recipe == "gram":
        return {"A": [m, n]}
    if recipe == "independent":
        return {"A": [m,n], "D": [m,4], "X": [n,p]}
    return {"A": [m, n], "X": [n, p], "scale": None}


def inputs(recipe, m, n, p):
    return {k: -1.25 if shape is None else
            {"shape": shape, "values": [float(i % 7 - 3) for i in range(shape[0]*shape[1])]}
            for k, shape in shapes(recipe, m, n, p).items() if k != "scale" or recipe == "epilogue"}


def rows(recipe, ports, system):
    work = CASES + [(f"bad-packet-{at}", 3, 5, 1)
                    for at, (_, _, scalar) in enumerate(ports) if not scalar]
    for label,m,n,p in work:
        if label == "owned-input" and (not system or recipe == "escapes"):
            continue
        if label == "same-span" and recipe not in ("composed", "epilogue"):
            continue
        if label == "incompatible-shape" and recipe == "gram":
            continue
        sizes = shapes(recipe, m, n, p)
        words = [label]
        seen = []
        for port, (name, _, scalar) in enumerate(ports):
            if scalar:
                words.append(f"{bits(-1.25):x}")
                continue
            r,c = sizes[name]
            if label == "incompatible-shape" and name == "X":
                r += 1
            donor = "new"
            if label == "owned-input" and name == "A":
                donor = "owned"
            elif label == "same-span" and seen:
                donor = str(seen[0])
            words.extend([str(r),str(c),donor])
            seen.append(port)
            if donor not in ("new", "owned"):
                continue
            values = [bits(((i*5)%17 - 8)*0.25) for i in range(r*c)]
            if label == "zero-signs":
                values = [bits(-0.0) if i%3 else bits(0.0) for i in range(r*c)]
            elif label == "nan-infinity":
                special = [0x7ff8000000009876, 0xfff800000000d10e,
                           bits(float("inf")), bits(-float("inf")), bits(-0.0), bits(4.0)]
                values = [special[(i + len(seen))%len(special)] for i in range(r*c)]
            elif label == "reduction-order":
                signs = (1e16, 1.0, -1e16, 1.0, -0.0, 1e-16, -1.0)
                values = [bits(signs[i % len(signs)] if name == "A" else 1.0) for i in range(r*c)]
            words.extend(f"{v:x}" for v in values)
        yield label, " ".join(words)


def parse(transcript):
    result = {}
    for line in transcript.splitlines():
        field, label, *data = line.split()
        row = result.setdefault(label, {"out": []})
        if field == "out":
            row[field].append(data)
        else:
            assert field in ("status", "storage")
            row[field] = [int(v) for v in data]
    return result


def main(args):
    results = {}
    for recipe, source in SOURCES.items():
        folder = args.out/recipe
        folder.mkdir(parents=True)
        src = folder/"graph.mec"
        src.write_text(source)
        inp = folder/"inputs.json"
        write(inp, inputs(recipe, 3, 5, 1))
        results[recipe] = {}
        for form in ("original", "decoded"):
            target = folder/form
            target.mkdir()
            obj = target/"entry.o"
            mode = "emit-compact" if form == "original" else "emit-compact-decoded"
            with (target/"emit.log").open("wb") as log:
                subprocess.run([args.driver,src,inp,"0",f"{mode}={obj}"],cwd=REPO,env=ENV,
                               stdout=log,stderr=log,check=True)
            metadata = read(obj.with_suffix(".metadata.json"))
            plan = metadata.get("automatic_matrix_storage", {})
            selected = plan.get("selected", False)
            streamed = bool(plan.get("streamed_column_product"))
            ports = [(bytes.fromhex(port["name"].rsplit("-",1)[1]).decode(),
                      port["input_offset"], port["type"]["words"]==1)
                     for port in metadata["inputs"]]
            spec = ", ".join(f"({at}, {str(scalar).lower()})" for _,at,scalar in ports)
            (target/"layout.rs").write_text(
                f"const INPUT_WORDS: usize = {metadata['input_words']};\n"
                f"const OUTPUT_WORDS: usize = {metadata['output_words']};\n"
                f"const INPUTS: [(usize, bool); {len(ports)}] = [{spec}];\n")
            shutil.copyfile(HERE/"inputs-host.rs",target/"main.rs")
            shutil.copytree(RUNTIME,target/"compact_runtime")
            with (target/"link.log").open("wb") as log:
                subprocess.run(["rustc","--edition=2024","-C","opt-level=2","-C","panic=abort",
                                "-C","link-arg=entry.o","main.rs","-o","worker"],
                               cwd=target,env=ENV,stdout=log,stderr=log,check=True)
            if args.previous:
                if recipe in ("composed", "epilogue", "internal", "independent"):
                    assert selected, (recipe,form,metadata["transpose_product_views"],plan)
                else:
                    assert not selected, (recipe,form,plan)
                assert streamed==(recipe in ("composed","independent")), (recipe,form,plan)
            runs = {}
            for route, limits in RUNS.items():
                workload = dict(rows(recipe, ports, not limits))
                work = "\n".join(workload.values())+"\n"
                rc = subprocess.run([target/"worker",*limits],input=work,env=ENV,
                                    text=True,capture_output=True)
                stdout = target/f"{route}.stdout"
                stdout.write_text(rc.stdout)
                (target/f"{route}.stderr").write_text(rc.stderr)
                rc.check_returncode()
                got = parse(rc.stdout)
                assert sorted(got)==sorted(workload), (recipe,form,route)
                baseline = None
                if args.previous:
                    baseline = parse((args.previous/recipe/form/stdout.name).read_text())
                for label, value in got.items():
                    status, _ = value["status"]
                    if label.startswith("bad-packet") or label == "incompatible-shape":
                        assert status, (recipe,form,route,label,value)
                    elif not limits:
                        assert status==0, (recipe,form,route,label,value)
                    if baseline is not None:
                        prior = baseline[label]
                        assert (prior["status"],prior["out"])==(value["status"],value["out"]), (
                            recipe,form,route,label,prior,value)
                        if limits or not selected:
                            assert prior["storage"]==value["storage"], (
                                recipe,form,route,label,prior,value)
                if baseline and streamed and not limits:
                    assert got["odd"]["storage"]==baseline["odd"]["storage"]
                    assert got["many-output-columns"]["storage"]==baseline["many-output-columns"]["storage"]
                    assert baseline["over-stack"]["storage"][0]==2
                    assert got["over-stack"]["storage"][0]==1
                runs[route] = {"calls":len(got), "successes":sum(v["status"][0]==0 for v in got.values()),
                               "result_sha256":sha(stdout)}
            results[recipe][form] = {"selected":selected, "streamed":streamed, "object_sha256":sha(obj),
                                     "plan":plan.get("plan"), "runs":runs}
            print(recipe,form,selected,runs["system"],flush=True)
    write(args.out/"qualification.json", results)


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("driver",type=Path)
    parser.add_argument("out",type=Path)
    parser.add_argument("--previous",type=Path)
    args = parser.parse_args()
    main(args)
