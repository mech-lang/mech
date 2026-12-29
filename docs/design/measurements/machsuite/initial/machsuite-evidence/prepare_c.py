"""Qualify the pinned C kernels and export identical inputs for Mech."""
from concurrent.futures import ThreadPoolExecutor
import json
import math
from pathlib import Path
import subprocess

HOME = Path(__file__).resolve().parent
CLANG = "/opt/homebrew/opt/llvm/bin/clang"
SDK = subprocess.check_output(["xcrun", "--sdk", "macosx", "--show-sdk-path"], text=True).strip()
C_FLAGS = ["-std=gnu11", "-isysroot", SDK, "-mmacosx-version-min=14.0",
           "-O3", "-mcpu=native", "-fno-fast-math", "-ffp-contract=off"]
# Each row lists a public input/output name, its lvalue in bench_args_t,
# the logical matrix shape, and the C array subscript.
CASES = {
    "spmv": ("spmv/crs", "spmv", [
        ("weights", "val", 1666, 1, "[i]"),
        ("columns", "cols", 1666, 1, "[i]"),
        ("offsets", "rowDelimiters", 495, 1, "[i]"),
        ("vector", "vec", 494, 1, "[i]"),
    ], [("out", 494, 1)]),
    "fft": ("fft/strided", "fft", [
        ("real-input", "real", 1024, 1, "[i]"),
        ("imag-input", "img", 1024, 1, "[i]"),
        ("real-roots", "real_twid", 512, 1, "[i]"),
        ("imag-roots", "img_twid", 512, 1, "[i]"),
    ], [("real", 1024, 1), ("img", 1024, 1)]),
    "md": ("md/knn", "md", [
        ("xs", "position_x", 256, 1, "[i]"),
        ("ys", "position_y", 256, 1, "[i]"),
        ("zs", "position_z", 256, 1, "[i]"),
        ("neighbors", "NL", 4096, 1, "[i]"),
    ], [("force_x", 256, 1), ("force_y", 256, 1), ("force_z", 256, 1)]),
    "viterbi": ("viterbi/viterbi", "viterbi", [
        ("observations", "obs", 140, 1, "[i]"),
        ("initial", "init", 64, 1, "[i]"),
        ("transitions", "transition", 64, 64, "[i]"),
        ("emissions", "emission", 64, 64, "[i]"),
    ], [("path", 140, 1)]),
    "nw": ("nw/nw", "nw", [
        ("sequence-a", "seqA", 128, 1, "[i]"),
        ("sequence-b", "seqB", 128, 1, "[i]"),
    ], [("alignedA", 256, 1), ("alignedB", 256, 1)]),
    "bfs": ("bfs/queue", "bfs", [
        ("begins", "nodes", 256, 1, "[i].edge_begin"),
        ("ends", "nodes", 256, 1, "[i].edge_end"),
        ("destinations", "edges", 4096, 1, "[i].dst"),
        ("starting-node", "starting_node", None, None, ""),
        ("initial-levels", "level", 256, 1, "[i]"),
        ("initial-counts", "level_counts", 10, 1, "[i]"),
    ], [("level_counts", 10, 1), ("level", 256, 1)]),
    "merge": ("sort/merge", "sort", [
        ("items", "a", 2048, 1, "[i]"),
    ], [("a", 2048, 1)]),
}

C_HEADER = r'''
#include <fcntl.h>
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

extern void run_benchmark(void *);
extern void input_to_data(int, void *);
extern void output_to_data(int, void *);
extern int check_data(void *, void *);

static uint64_t now(void) {
    struct timespec time;
    if (clock_gettime(CLOCK_UPTIME_RAW, &time) != 0) abort();
    return (uint64_t)time.tv_sec * 1000000000 + time.tv_nsec;
}

static void wash_cache(void) {
    const size_t count = 32770 * 1024 / sizeof(double);
    double *bytes = calloc(count, sizeof(*bytes));
    if (!bytes) abort();
    volatile double *memory = bytes;
    double total = 0;
    for (size_t i = 0; i < count; ++i) total += memory[i];
    if (total != 0) abort();
    free(bytes);
}

static void load(int argc, const char *path, struct bench_args_t *value) {
    if (argc != 4) abort();
    const int fd = open(path, O_RDONLY);
    if (fd < 0) abort();
    input_to_data(fd, value);
    close(fd);
}
'''

C_MAIN = r'''
int main(int argc, char **argv) {
    if (argc != 4) return 2;
    struct bench_args_t *initial = calloc(1, sizeof(*initial));
    struct bench_args_t *data = malloc(sizeof(*data));
    if (!initial || !data) abort();
    load(argc, argv[2], initial);
    if (strcmp(argv[1], "inputs") == 0) {
        show_inputs(initial);
    } else {
        memcpy(data, initial, sizeof(*data));
        run_benchmark(data);

        // Match an untimed warm-up followed by the same prepared data.
        memcpy(data, initial, sizeof(*data));
        const int timed = strcmp(argv[1], "sample") == 0;
        if (timed) wash_cache();
        const uint64_t start = timed ? now() : 0;
        __asm__ volatile("" ::: "memory");
        run_benchmark(data);
        __asm__ volatile("" ::: "memory");
        const uint64_t elapsed = timed ? now() - start : 0;

        if (!timed) {
            struct bench_args_t *ref = calloc(1, sizeof(*ref));
            if (!ref) abort();
            int fd = open(argv[3], O_RDONLY);
            if (fd < 0) abort();
            output_to_data(fd, ref);
            close(fd);
#ifdef MERGE_EXACT_CHECK
            const int correct = memcmp(data->a, ref->a, sizeof(data->a)) == 0;
#else
            const int correct = check_data(data, ref);
#endif
            if (!correct) {
                fprintf(stderr, "Upstream validation disagrees with strict C on this input\n");
                return 3;
            }
            free(ref);
        }
        show_output(data, elapsed);
    }
    free(initial);
    free(data);
    return 0;
}
'''

def c_string(text):
    return json.dumps(text, ensure_ascii=True)

def wrapper(header, inputs, outputs):
    code = ['#include "' + header + '"', C_HEADER,
            "static void show_inputs(const struct bench_args_t *d) {", '    printf("{");']
    for n, (name, field, rows, cols, access) in enumerate(inputs):
        prefix = ("," if n else "") + '"' + name + '":{'
        code.append(f"    printf({c_string(prefix)});")
        if rows is None:
            code.append(f'    printf("\\"u64\\":%" PRIu64 "}}", (uint64_t)d->{field});')
            continue
        code.append(f"    printf({c_string(f'\"shape\":[{rows},{cols}],\"values\":[')});")
        code.append(f'    for (size_t i = 0; i < {rows * cols}; ++i) '
                    f'printf("%s%.17g", i ? "," : "", (double)d->{field}{access});')
        code.append('    printf("]}");')
    code += ['    puts("}");', "}",
             "static void show_output(const struct bench_args_t *d, uint64_t ns) {",
             '    printf("{\\"elapsed_ns\\":%" PRIu64 ",\\"values\\":[", ns);']
    for n, (field, rows, cols) in enumerate(outputs):
        if n: code.append('    printf(",");')
        code.append(f'    for (size_t i = 0; i < {rows * cols}; ++i) '
                    f'printf("%s%.17g", i ? "," : "", (double)d->{field}[i]);')
    return "\n".join(code + ['    puts("]}");', "}", C_MAIN])

def one(command, cwd, logfile):
    result = subprocess.run(command, cwd=cwd, text=True, capture_output=True, timeout=90)
    (cwd / logfile).write_text(result.stdout + result.stderr)
    return result

def prepare(item):
    name, (relative, stem, fields, outputs) = item
    upstream = HOME / "upstream" / relative
    common = HOME / "upstream" / "common"
    case = HOME / "cases" / name
    case.mkdir(parents=True, exist_ok=True)
    (case / "c_entry.c").write_text(wrapper(stem + ".h", fields, outputs))
    source = [str(upstream / (stem+".c")), str(upstream / "local_support.c"),
              str(common / "support.c"), "c_entry.c"]
    flags = ["-DMERGE_EXACT_CHECK"] if name == "merge" else []
    build = [CLANG, *C_FLAGS, *flags, "-I", upstream, "-I", common, *source, "-lm", "-o", "c-entry"]
    (case / "c-build.json").write_text(json.dumps([str(v) for v in build], indent=2)+"\n")
    compile_result = one(build, case, "c-build.log")
    if compile_result.returncode:
        print(name, "C build failed", compile_result.stderr.splitlines()[-1], flush=True)
        return name, {"status": "C compile failed", "directory": relative}
    arguments = [str(upstream / "input.data"), str(upstream / "check.data")]
    prepared = json.loads(one(["./c-entry", "inputs", *arguments], case, "c-inputs.log").stdout)
    for field in prepared.values():
        assert field.get("u64") is not None or all(math.isfinite(v) for v in field["values"])
    (case / "inputs.json").write_text(json.dumps(prepared, separators=(",", ":"))+"\n")
    checked = one(["./c-entry", "check", *arguments], case, "c-check.log")
    if checked.returncode:
        print(name, "C validation failed", checked.returncode, checked.stderr[-180:], flush=True)
        return name, {"status": "C validation failed", "directory": relative}
    expected = json.loads(checked.stdout)["values"]
    assert len(expected) == sum(r * c for _,r,c in outputs) and all(math.isfinite(v) for v in expected)
    if name == "merge":
        assert expected == sorted(prepared["items"]["values"])
    guard_command = [*build[:-2], "-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-o", "c-audit"]
    audit_build = one(guard_command, case, "c-sanitize-build.log")
    if audit_build.returncode == 0:
        audit = one(["./c-audit", "check", *arguments], case, "c-sanitize.log")
        assert audit.returncode != 0 or json.loads(audit.stdout)["values"] == expected
        audit_status = "passed" if audit.returncode == 0 else "failed"
    else:
        audit_status = "unavailable"
    fixture = dict(name=name, inputs=prepared, expected=expected,
                   shapes=[[r,c] for _,r,c in outputs])
    (case / "fixture.json").write_text(json.dumps(fixture, separators=(",", ":"))+"\n")
    print(name, "C fixture qualified", len(expected), "cells, sanitizers", audit_status, flush=True)
    return name, {"status": "C qualified" if audit_status != "failed" else "C sanitizer diagnosis",
                  "sanitizers": audit_status, "directory": relative, "arguments": arguments,
                  "cells": len(expected), "shapes": fixture["shapes"]}

if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=4) as workers:
        results = dict(workers.map(prepare, CASES.items()))
    (HOME / "c-qualification.json").write_text(json.dumps(results, indent=2)+"\n")
