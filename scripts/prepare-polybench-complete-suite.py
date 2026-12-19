#!/usr/bin/env python3
"""Generate and qualify the full strict-C ordinary-call cohort without timing any calls."""

import argparse
import hashlib
import importlib.util
import json
import math
import os
import re
import shutil
import struct
import subprocess
from dataclasses import dataclass
from pathlib import Path


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def sha(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def pin(path):
    return {"path": str(path.resolve()), "sha256": sha(path)}


def read(path):
    return json.loads(path.read_bytes())


def save(path, v):
    path.write_text(json.dumps(v, indent=2, allow_nan=False) + "\n")


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def run(cmd, cwd, log):
    env = {
        k: v
        for k, v in os.environ.items()
        if not k.startswith(("DYLD_", "LD_", "MECH_"))
    }
    result = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True)
    (cwd / (log + ".stderr")).write_bytes(result.stderr)
    if result.returncode:
        raise RuntimeError(f"{log} failed in {cwd}: {result.stderr.decode()[-2400:]}")
    return result.stdout


def layout(src, role, case):
    main = src[src.index("int main") :]
    prefix = main[main.index("{") + 1 : main.index("polybench_start_instruments;")]
    pat = r"POLYBENCH_(\d)D_ARRAY_DECL\(([^;]+?)\);"
    arrays = {}
    for match in re.finditer(pat, prefix, re.S):
        rank = int(match[1])
        name, ty, *dimensions = (v.strip() for v in match[2].split(","))
        require(len(dimensions) == 2 * rank and name not in arrays, name)
        arrays[name] = {
            "type": ty,
            "rank": rank,
            "dimensions": dimensions[rank:],
            "decl": match[0],
        }
    initializer = re.search(r"init_array\s*\(.*?\);", prefix, re.S).group()
    declarations = re.sub(
        pat, "", prefix[: prefix.index("init_array")], flags=re.S
    ).strip()
    kernel = re.search(r"kernel_\w+\s*\(.*?\);", main, re.S).group()
    outs = re.search(r"polybench_prevent_dce\((.*?)\);", main, re.S).group(1)

    def argnames(text):
        return re.findall(r"POLYBENCH_ARRAY\((\w+)\)", text)

    visible = argnames(outs)
    init = argnames(initializer)
    categories = [
        n for k in ("read_only", "mutable", "owned_returns", "scratch") for n in role[k]
    ]
    require(
        sorted(categories) == sorted(arrays),
        f"{case['name']} unclassified or duplicate storage",
    )
    require(
        set(arrays) == set(argnames(kernel))
        and visible
        and len(set(visible)) == len(visible),
        "unsupported formal or live-out",
    )
    require(
        set(role["owned_returns"]) == set(visible) - set(role["mutable"]),
        "output role disagreement",
    )
    external = set(role["read_only"] + role["mutable"])
    require(external <= set(init), "uninitialized external backing")
    shapes = [case["inputs"][n.strip("_").replace("_", "-")]["shape"] for n in visible]
    require(
        sum(math.prod(x) for x in shapes) == len(case["expected"]),
        "published output geometry",
    )
    return arrays, external, visible, init, shapes, declarations, initializer, kernel


def generated_source(case, role, parts):
    arr, external, visible, init, shapes, declarations, initializer, kernel = parts
    lines = [
        "#define main polybench_published_main",
        f'#include "{Path(case["upstream_c_path"]).name}"',
        "#undef main",
        '#include "complete-control.h"',
        "",
        "int main(int argc, char **argv) {",
        '    if (argc != 2 || (strcmp(argv[1],"check") && strcmp(argv[1],"whole"))) return 2;',
        '    const int measured = strcmp(argv[1],"whole") == 0;',
        declarations,
    ]

    def arg(n):
        return f"POLYBENCH_ARRAY({n})"

    def size(n):
        return f"sizeof({arr[n]['type']}) * (" + " * ".join(arr[n]["dimensions"]) + ")"

    for n in arr:
        if n in external or n in init:
            lines.extend([arr[n]["decl"], f"memset({arg(n)}, 0, {size(n)});"])
    lines.append(initializer)
    for n in reversed(arr):
        if n not in external and n in init:
            lines.append(f"POLYBENCH_FREE_ARRAY({n});")
    for n in role["mutable"]:
        lines.extend(
            [
                f"void *saved_{n} = malloc({size(n)});",
                f"if (!saved_{n}) return 3;",
                f"memcpy(saved_{n}, {arg(n)}, {size(n)});",
            ]
        )
    lines += [
        "for (int pass=0; pass<2; ++pass) {",
        "    const int timed = measured && pass;",
    ]
    for n in role["mutable"]:
        lines.append(f"    if (pass) memcpy({arg(n)}, saved_{n}, {size(n)});")
    lines += [
        "    if (timed) polybench_flush_cache();",
        "    uint64_t start = timed ? clock_ns() : 0;",
        "    barrier();",
    ]
    local = [n for n in arr if n not in external]
    for n in local:
        lines.append("    " + arr[n]["decl"])
    if local:
        lines.append("#ifdef PB_POISON_PRIVATE")
        for n in local:
            ty = arr[n]["type"]
            size_expr = " * ".join(arr[n]["dimensions"])
            lines.extend(
                [
                    f"    for (size_t j=0; j<(size_t)({size_expr}); ++j)",
                    f"        (({ty} *){arg(n)})[j] = ({ty})(pass ? 37 : -19);",
                ]
            )
        lines.append("#endif")
    lines += [
        "    " + kernel,
        "    barrier();",
        "    uint64_t computed = timed ? clock_ns() : 0;",
        "    size_t index = 0;",
        "    double worst = 0;",
        "    int failed = 0;",
        '    printf("call %s 0 0\\n", pass ? "actual" : "warm");',
    ]
    for n in visible:
        dims = arr[n]["dimensions"]
        rows = " * ".join(dims[:-1]) if len(dims) > 1 else dims[0]
        cols = dims[-1] if len(dims) > 1 else "1"
        lines.append(f'    printf("shape %d %d\\n", (int)({rows}), (int)({cols}));')
        for i, d in enumerate(dims):
            lines.append("    " * (i + 1) + f"for (int i{i}=0; i{i}<{d}; ++i{i})")
        cell = "(" + arg(n) + ")" + "".join(f"[i{i}]" for i in range(len(dims)))
        lines.append(
            "    " * (len(dims) + 1)
            + f"failed |= check_cell((double){cell},index++,&worst);"
        )
    lines += ['    printf("verified %zu %.17g\\n",index,worst);']
    if local:
        lines += ["    uint64_t cleanup = timed ? clock_ns() : 0;", "    barrier();"]
        for n in reversed(local):
            lines.append("    " + f"POLYBENCH_FREE_ARRAY({n});")
        lines += [
            "    barrier();",
            "    uint64_t done = timed ? clock_ns() : 0;",
            "    if (timed) report_sample(start, computed, cleanup, done);",
        ]
    else:
        lines.append(
            '    if (timed) printf("sample %.17g\\n",(double)(computed-start)*1.e-9);'
        )
    lines += ["    if (failed) return 1;", "}"]
    for n in role["mutable"]:
        lines.append(f"free(saved_{n});")
    for n in reversed(arr):
        if n in external:
            lines.append(f"POLYBENCH_FREE_ARRAY({n});")
    lines += ["return 0;", "}"]
    return "\n".join(lines) + "\n"


def check_outputs(stdout, validator, case, shapes, canonical=None):
    calls = validator.validation(stdout.decode(), len(case["expected"]), False)
    require(set(calls) == {"warm", "actual"}, "unscored call records missing")
    require("sample " not in stdout.decode(), "unexpected timing sample")
    for v in calls.values():
        require(
            v["status"] == v["origin"] == 0
            and v["shapes"] == shapes
            and v["cells"] == len(case["expected"]),
            "shape/status mismatch",
        )
    require(calls["warm"] == calls["actual"], "warm/actual output differs")
    bits = []
    for block in stdout.decode().split("call ")[1:]:
        words = [
            bytes.fromhex(row[5:])
            for row in block.splitlines()
            if row.startswith("word ")
        ]
        require(len(words) == len(case["expected"]), "truncated reference")
        for raw, want in zip(words, case["expected"]):
            (x,) = struct.unpack(">d", raw)
            require(
                math.isfinite(x) and math.isclose(x, want, rel_tol=1e-10, abs_tol=1e-9),
                "nonfinite or incorrect output",
            )
        require(canonical is None or words == canonical, "strict C bitwise mismatch")
        bits.append(words)
    require(len(bits) == 2 and bits[0] == bits[1], "unstable bits")
    return calls


def canonical_raw_wrapper(text, case):
    # The original emitter wrote two absolute includes. Normalize only those paths so
    # a moved vendor tree can be checked against a retained build from another checkout.
    lines = text.splitlines(keepends=True)
    require(
        len(lines) > 4
        and lines[0] == "#define main polybench_original_main\n"
        and lines[2] == "#undef main\n",
        "unexpected raw wrapper preamble",
    )
    paths = []
    for i, suffix in (
        (1, Path(case["upstream_c_path"])),
        (3, Path("utilities/polybench.c")),
    ):
        include = re.fullmatch(r'#include "([^"]+)"\n', lines[i])
        require(include is not None, "missing original include")
        path = Path(include[1])
        require(
            path.is_absolute() and path.parts[-len(suffix.parts) :] == suffix.parts,
            "raw wrapper includes an unexpected source",
        )
        paths.append(path.parents[len(suffix.parts) - 1])
        lines[i] = f'#include "{suffix.as_posix()}"\n'
    require(
        paths[0] == paths[1],
        "raw upstream source and utilities came from different vendor trees",
    )
    return "".join(lines)


def reference(case, dirs, rawgen, retained, out, flags, cc):
    path = dirs["suite"] / case["upstream_c_path"]
    raw, meta = rawgen.wrapper(path)
    name = case["name"]
    require(
        canonical_raw_wrapper(raw, case)
        == canonical_raw_wrapper((retained / (name + ".c")).read_text(), case),
        "retained raw generator drift",
    )
    # Replace only the raw wrapper instrumentation and number serialization. The pinned initializer,
    # original declarations, warm-up, array restoration, kernel statement and ordered live-outs remain.
    original = raw.split("static void number(double x) {")[1].split(
        "\nstatic double now"
    )[0]
    raw = raw.replace(
        "static void number(double x) {" + original,
        'static void number(double x) { uint64_t bits; memcpy(&bits,&x,8); printf("\\"%016llx\\"",(unsigned long long)bits); }',
    )
    for before, after in [
        ("polybench_flush_cache();double start=now();", "double start=0;"),
        ("times[run]=now()-start;", "times[run]=0;"),
    ]:
        require(raw.count(before) == 1, "unexpected pinned raw instrumentation")
        raw = raw.replace(before, after)
    raw = raw.replace(
        "#define main polybench_original_main",
        "#include <stdint.h>\n#define main polybench_original_main",
        1,
    )
    (out / "untimed-reference.c").write_text(raw)
    cmd = [
        cc,
        *flags,
        "-I",
        str(dirs["suite"] / "utilities"),
        "-I",
        str(path.parent),
        "untimed-reference.c",
        "-lm",
        "-o",
        "untimed-reference",
    ]
    run(cmd, out, "reference-compile")
    values = json.loads(
        run([str(out / "untimed-reference"), "1"], out, "reference-execute")
    )["values"]
    words = [bytes.fromhex(v) for v in values]
    require(
        len(words) == len(case["expected"]), "independent source output cardinality"
    )
    return words


@dataclass(frozen=True)
class Locations:
    repo: Path
    suite: Path
    retained: Path
    strict_root: Path
    dest: Path


def qualify_case(
    case,
    role,
    locations,
    *,
    flags,
    cc,
    ccver,
    fixture_sha256,
    strict_pins,
    raw_manifest,
    old,
    rawgen,
    validator,
):
    repo, suite, retained, strict_root, dest = (
        locations.repo,
        locations.suite,
        locations.retained,
        locations.strict_root,
        locations.dest,
    )
    name = case["name"]
    out = dest / name
    path = suite / case["upstream_c_path"]
    strict = strict_root / name
    require(sha(path) == case["upstream_c_sha256"], "source differs")
    require(sha(path.with_suffix(".h")) == role["header_sha256"], "header differs")
    require(
        sha(strict)
        == sha(retained / name)
        == strict_pins[name + "-mini"]["c_binary_sha256"],
        "strict kernel differs",
    )
    require(
        raw_manifest[name]["status"] == "ok"
        and raw_manifest[name]["source_sha256"] == sha(path),
        "retained build mismatch",
    )
    for rel, h in old.SUPPORT.items():
        require(sha(suite / rel) == h, "upstream support differs")
    parts = layout(rawgen.clean(path.read_text()), role, case)
    arrays, external, visible, init, shapes, *_ = parts
    out.mkdir()
    for rel in [
        case["upstream_c_path"],
        str(Path(case["upstream_c_path"]).with_suffix(".h")),
        *old.SUPPORT,
    ]:
        target = out / "upstream" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(suite / rel, target)
    templates = repo / "scripts/polybench_compact"
    shutil.copyfile(templates / "complete-control.h", out / "complete-control.h")
    (out / "expected.inc").write_text(
        "static const double expected_values[] = {\n"
        + ",\n".join(float(v).hex() for v in case["expected"])
        + "\n};\n"
    )
    if name in old.SCOPE:
        # Preserve the exact reviewed ordinary actor and its extra oracle modes.
        shutil.copyfile(templates / f"{name}-complete.c", out / "control.c")
        boundary = {
            "compute": old.SCOPE[name]["included"],
            "outside": [
                old.SCOPE[name]["prepared"],
                "warm-up and cache preparation",
                "validation between computation and any final reclamation",
            ],
        }
        source_kind = "existing reviewed per-case control"
    else:
        (out / "control.c").write_text(generated_source(case, role, parts))
        boundary = {
            "compute": [
                "allocate original declarations for "
                + ", ".join(n for n in arrays if n not in external)
                if set(arrays) - external
                else "all array backing is caller-owned",
                "call the unmodified upstream kernel including local variables and stack arrays",
            ],
            "cleanup": [f"free {n}" for n in reversed(arrays) if n not in external],
            "outside": [
                "prepare initialized caller backing and restore mutated inputs before cache preparation",
                "validate live outputs between compute and reclamation",
                "release snapshots and caller-owned backing after both calls",
            ],
        }
        source_kind = "generated from pinned main declarations, formal call and explicit audited array roles"
    build = [
        cc,
        *flags,
        "-I",
        "upstream/utilities",
        "-I",
        str(Path("upstream") / Path(case["upstream_c_path"]).parent),
        "control.c",
        "-lm",
        "-o",
        "strict-complete",
    ]
    run(build, out, "compile")
    stdout = run([str(out / "strict-complete"), "check"], out, "check")
    (out / "check.stdout").write_bytes(stdout)
    words = reference(case, {"suite": suite}, rawgen, retained, out, flags, cc)
    (out / "reference.bits").write_bytes(b"".join(words))
    calls = check_outputs(
        (out / "check.stdout").read_bytes(), validator, case, shapes, words
    )
    probes = {}
    if name not in old.SCOPE and (role["owned_returns"] or role["scratch"]):
        probebuild = [*build[:-2], "-DPB_POISON_PRIVATE", "-o", "poison-check"]
        run(probebuild, out, "poison-compile")
        std = run([str(out / "poison-check"), "check"], out, "poison")
        (out / "poison.stdout").write_bytes(std)
        probe = check_outputs(std, validator, case, shapes, words)
        require(probe == calls, "distinct ignored values changed output")
        probes = {
            "private_allocations_initialized_for_diagnostic_only": [-19, 37],
            "stdout_sha256": sha(out / "poison.stdout"),
        }
    contract = {
        "published_source": {"path": case["upstream_c_path"], "sha256": sha(path)},
        "published_header_sha256": role["header_sha256"],
        "upstream_support_sha256": old.SUPPORT,
        "source_kind": source_kind,
        "roles": role,
        "return_order": visible,
        "visible_shapes": shapes,
        "original_declarations": {n: v["decl"] for n, v in arrays.items()},
        "private_array_allocation_order": [n for n in arrays if n not in external],
        "liveout_initialization": {
            "initializer_writes_unused_before_call": [
                n for n in init if n not in external
            ],
            "restored_caller_backing": role["mutable"],
        },
        "timer_boundary": boundary,
    }
    comparison = {
        "strict_C_words": "bitwise equality with the original strict main adapter under identical flags and unclipped full output order; timing disabled and bits emitted in hexadecimal",
        "reference_sha256": sha(out / "reference.bits"),
        "fixture_tolerance": {"relative": 1.0e-10, "absolute": 1.0e-9},
        "finite_all": True,
        "case_fixture_sha256": fixture_sha256,
        "corpus_output_raw_words": len(words),
    }
    dossier = {
        "schema": "mech.polybench.strict-c-complete-qualification.v1",
        "complete": True,
        "calls_timed": 0,
        "case": name,
        "cc": ccver,
        "flags": flags,
        "contract": contract,
        "source_sha256": sha(out / "control.c"),
        "common_header_sha256": sha(out / "complete-control.h"),
        "expected_header_sha256": sha(out / "expected.inc"),
        "untimed_reference_source_sha256": sha(out / "untimed-reference.c"),
        "reference_executable_sha256": sha(out / "untimed-reference"),
        "control_sha256": sha(out / "strict-complete"),
        "strict_kernel_sha256": sha(strict),
        "calls": calls,
        "comparison": comparison,
        "private_poison_qualification": probes,
    }
    save(out / "suite-qualification.json", dossier)
    record = {
        "control": pin(out / "strict-complete"),
        "strict_kernel": pin(strict),
        "qualification": pin(out / "suite-qualification.json"),
        "calls": calls,
        "roles": role,
        "return_order": visible,
        "visible_shapes": shapes,
        "comparison": comparison,
        "timing_boundary": boundary,
    }
    print(name, len(words), calls["actual"]["liveout_sha256"], flush=True)
    return record


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for k in ("repo", "suite", "raw-build", "strict-dir", "out"):
        p.add_argument("--" + k, type=Path, required=True)
    p.add_argument("--cc", default="clang")
    p.add_argument(
        "--case", action="append", help="restrict an independent diagnostic run"
    )
    p.add_argument(
        "--roles",
        type=Path,
        default=Path(__file__).resolve().parent
        / "polybench_compact/complete-c-roles.json",
        help="audited ownership table (defaults to the table next to this script)",
    )
    args = p.parse_args()
    repo, suite, retained, strict_root, dest = (
        x.resolve()
        for x in (args.repo, args.suite, args.raw_build, args.strict_dir, args.out)
    )
    roles_file = args.roles.resolve()
    roles = read(roles_file)
    fixture = repo / "hosts/gpu/tests/fixtures/polybench"
    manifest = read(fixture / "cases.json")
    strict_pins = read(fixture / "baseline-m3-mini.json")["runs"]
    raw_manifest = read(retained / "manifest.json")
    # prepare-polybench-c.py wraps the per-case records with toolchain provenance.
    raw_manifest = raw_manifest.get("cases", raw_manifest)
    old = module("complete_one", repo / "scripts/prepare-polybench-complete-control.py")
    validator = module(
        "qualified_outputs", repo / "scripts/qualify-polybench-compact-call.py"
    )
    rawgen = module("upstream_adapter", repo / "scripts/prepare-polybench-c.py")
    rawgen.SUITE = suite
    allnames = {c["name"] for c in manifest["cases"]}
    require(
        len(allnames) == 30 and set(roles) == allnames,
        "role table differs from pinned suite",
    )
    requested = set(args.case or allnames)
    require(requested <= allnames, "unsupported case requested")
    dest.mkdir(parents=True, exist_ok=False)
    index = {}
    fixture_sha256 = sha(fixture / "cases.json")
    ccver = subprocess.check_output([args.cc, "--version"], text=True).strip()
    locations = Locations(repo, suite, retained, strict_root, dest)
    for case in manifest["cases"]:
        name = case["name"]
        if name not in requested:
            continue
        index[name] = qualify_case(
            case,
            roles[name],
            locations,
            flags=manifest["c_flags"],
            cc=args.cc,
            ccver=ccver,
            fixture_sha256=fixture_sha256,
            strict_pins=strict_pins,
            raw_manifest=raw_manifest,
            old=old,
            rawgen=rawgen,
            validator=validator,
        )
    save(
        dest / "index.json",
        {
            "schema": "mech.polybench.strict-c-complete-suite.v1",
            "complete": set(index) == allnames,
            "calls_timed": 0,
            "roles": pin(roles_file),
            "generator": pin(Path(__file__)),
            "cases": index,
        },
    )


if __name__ == "__main__":
    main()
