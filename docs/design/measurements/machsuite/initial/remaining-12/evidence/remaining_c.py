"""Build pristine MachSuite C kernels with checked prepared-entry and complete-call workers."""
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
import json
import math
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
PRIOR = Path("./scratch/holdout")
sys.path.insert(0,str(PRIOR))
from prepare_c import CLANG, C_FLAGS, C_HEADER
from qualify_mech import digest, ENV, record, save

@dataclass(frozen=True)
class Field:
    name: str
    shape: tuple[int,int] | None
    element: str
    cell: str

def vec(name,n,kind,value, row=False):
    return Field(name,(1,n) if row else (n,1),kind,value)

def matrix(name,rows,cols,value):
    return Field(name,(rows,cols),"f64",value)

@dataclass(frozen=True)
class Kernel:
    upstream: str
    stem: str
    inputs: tuple
    outputs: tuple
    call: str
    storage: str = ""
    sync: str = ""
    zero_workspace: bool = False
    oracle: str = "check_data(data, reference)"

FORCE_INPUT = tuple(vec(f"{dim}s",640,"f64",f"data->position[i / 160][i / 40 % 4][i / 10 % 4][i % 10].{dim}") for dim in "xyz")
FORCE_OUTPUT = tuple(vec(f"force-{dim}",640,"f64",f"data->force[i / 160][i / 40 % 4][i / 10 % 4][i % 10].{dim}") for dim in "xyz")
BFS_INPUT = (
    vec("begins",256,"u64","data->nodes[i].edge_begin"),
    vec("ends",256,"u64","data->nodes[i].edge_end"),
    vec("destinations",4096,"u64","data->edges[i].dst"),
    Field("starting-node",None,"u64","data->starting_node"),
    vec("initial-levels",256,"u64","data->level[i]"),
    vec("initial-counts",10,"u64","data->level_counts[i]"),
)
BFS_OUTPUT = (vec("counts",10,"u64","data->level_counts[i]"),vec("levels",256,"u64","data->level[i]"))
TRAINABLE = (
    matrix("first-weights",64,13,"data->weights1[i]"),
    matrix("second-weights",64,64,"data->weights2[i]"),
    matrix("output-weights",3,64,"data->weights3[i]"),
    vec("first-bias",64,"f64","data->biases1[i]"),
    vec("second-bias",64,"f64","data->biases2[i]"),
    vec("output-bias",3,"f64","data->biases3[i]"),
)
GEMM_INPUT=(matrix("lhs",64,64,"data->m1[i]"),matrix("rhs",64,64,"data->m2[i]"))
GEMM_OUTPUT=(matrix("product",64,64,"data->prod[i]"),)
BAD_RADIX_CHECK="memcmp(data->a, reference->a, sizeof data->a) == 0"

CASES = {
    "aes": Kernel("aes/aes","aes",
        (vec("key",32,"u64","data->k[i]",True),vec("plaintext",16,"u64","data->buf[i]",True)),
        (vec("ciphertext",16,"u64","data->buf[i]",True),
         vec("decryption-key",32,"u64","data->ctx.deckey[i]",True),
         vec("encryption-key",32,"u64","data->ctx.key[i]",True)),
        "aes256_encrypt_ecb(&work->context, data->k, data->buf);",
        "aes256_context context;", "data->ctx = work->context;"),
    "backprop": Kernel("backprop/backprop","backprop",
        TRAINABLE+(matrix("examples",163,13,"data->training_data[i]"),matrix("targets",163,3,"data->training_targets[i]")),
        TRAINABLE,
        "backprop(data->weights1, data->weights2, data->weights3, data->biases1, data->biases2, data->biases3, data->training_data, data->training_targets);"),
    "bfs-bulk": Kernel("bfs/bulk","bfs",BFS_INPUT,BFS_OUTPUT,
        "bfs(data->nodes,data->edges,data->starting_node,data->level,data->level_counts);"),
    "fft-transpose": Kernel("fft/transpose","fft",
        (vec("real-input",512,"f64","data->work_x[i]",True),vec("imag-input",512,"f64","data->work_y[i]",True)),
        (vec("real",512,"f64","data->work_x[i]",True),vec("imag",512,"f64","data->work_y[i]",True)),
        "fft1D_512(data->work_x,data->work_y);"),
    "gemm-blocked": Kernel("gemm/blocked","gemm",GEMM_INPUT,GEMM_OUTPUT,
        "bbgemm(data->m1,data->m2,work->prod);",
        "TYPE prod[N];", "memcpy(data->prod,work->prod,sizeof data->prod);",True),
    "gemm-ncubed": Kernel("gemm/ncubed","gemm",GEMM_INPUT,GEMM_OUTPUT,
        "gemm(data->m1,data->m2,work->prod);",
        "TYPE prod[N];", "memcpy(data->prod,work->prod,sizeof data->prod);"),
    "kmp": Kernel("kmp/kmp","kmp",
        (vec("pattern",4,"u64","(unsigned char)data->pattern[i]",True),
         vec("text",32411,"u64","(unsigned char)data->input[i]",True)),
        (vec("matches",1,"u64","data->n_matches[i]",True),),
        "kmp(data->pattern,data->input,work->failure,work->matches);",
        "int32_t failure[PATTERN_SIZE]; int32_t matches[1];",
        "data->n_matches[0] = work->matches[0];",True),
    "md-grid": Kernel("md/grid","md",
        (vec("counts",64,"u64","data->n_points[i / 16][i / 4 % 4][i % 4]"),)+FORCE_INPUT,
        FORCE_OUTPUT,"md(data->n_points,data->force,data->position);"),
    "radix": Kernel("sort/radix","sort",
        (vec("items",2048,"i64","data->a[i]",True),),
        (vec("sorted",2048,"i64","data->a[i]",True),),
        "ss_sort(data->a,work->other,work->bucket,work->sums);",
        "int other[SIZE]; int bucket[BUCKETSIZE + 1]; int sums[SCAN_RADIX];","",True,BAD_RADIX_CHECK),
    "ellpack": Kernel("spmv/ellpack","spmv",
        (vec("weights",4940,"f64","data->nzval[i]"),vec("columns",4940,"u64","data->cols[i]"),
         vec("vector",494,"f64","data->vec[i]")),
        (vec("product",494,"f64","data->out[i]"),),
        "ellpack(data->nzval,data->cols,data->vec,work->product);","TYPE product[N];",
        "memcpy(data->out,work->product,sizeof data->out);",True),
    "stencil2d": Kernel("stencil/stencil2d","stencil",
        (vec("source-grid",8192,"i64","data->orig[i]",True),vec("filter",9,"i64","data->filter[i]",True)),
        (vec("grid",8192,"i64","data->sol[i]",True),),
        "stencil(data->orig,work->grid,data->filter);","TYPE grid[row_size*col_size];",
        "memcpy(data->sol,work->grid,sizeof data->sol);",True),
    "stencil3d": Kernel("stencil/stencil3d","stencil",
        (vec("source-grid",16384,"i64","data->orig[i]",True),vec("coefficients",2,"i64","data->C[i]",True)),
        (vec("grid",16384,"i64","data->sol[i]",True),),
        "stencil3d(data->C,data->orig,work->grid);","TYPE grid[SIZE];",
        "memcpy(data->sol,work->grid,sizeof data->sol);"),
}

def inputs_code(fields):
    src=['static void dump_inputs(const struct bench_args_t *data) {','    putchar(\'{\');']
    for i,f in enumerate(fields):
        if i:
            src.append("    putchar(',');")
        src.append(f"    printf({json.dumps(json.dumps(f.name)+':')});")
        if f.shape is None:
            src.append(f'    printf("{{\\"u64\\":%" PRIu64 "}}",(uint64_t){f.cell});')
        else:
            rows,cols=f.shape
            prefix=json.dumps({"shape":[rows,cols],"element":f.element},separators=(",",":"))[:-1]+',"values":['
            src.append(f"    printf({json.dumps(prefix)});")
            if f.element=="f64":
                val=f'printf("%s%.17g",i ? "," : "",(double)({f.cell}));'
            elif f.element=="i64":
                val=f'printf("%s%" PRId64,i ? "," : "",(int64_t)({f.cell}));'
            else:
                val=f'printf("%s%" PRIu64,i ? "," : "",(uint64_t)({f.cell}));'
            src.append(f"    for (size_t i=0; i<{rows*cols}; ++i) {val}")
            src.append('    fputs("]}",stdout);')
    return "\n".join(src+['    puts("}");','}'])

def output_code(fields):
    src=['static void dump_outputs(const struct bench_args_t *data, uint64_t elapsed) {',
         '    printf("{\\"elapsed_ns\\":%" PRIu64 ",\\"values\\":[",elapsed);']
    for i,f in enumerate(fields):
        if i:
            src.append("    putchar(',');")
        rows,cols=f.shape
        src.append(f'    for (size_t i=0; i<{rows*cols}; ++i) printf("%s%.17g",i ? "," : "",(double)({f.cell}));')
    return "\n".join(src+['    puts("]}");','}'])

MAIN = r"""
int main(int argc, char **argv) {
    if (argc != 4) return 2;
    struct bench_args_t *initial = calloc(1,sizeof *initial);
    struct bench_args_t *data = malloc(sizeof *data);
    if (!initial || !data) abort();
    load(argc,argv[2],initial);
    if (!strcmp(argv[1],"inputs")) {
        dump_inputs(initial);
    } else {
        const int whole = !strcmp(argv[1],"whole") || !strcmp(argv[1],"check-whole");
        const int measured = !strcmp(argv[1],"entry") || !strcmp(argv[1],"whole");
        struct bench_args_t *reference = NULL;
        if (!measured) {
            reference = calloc(1,sizeof *reference);
            if (!reference) abort();
            int fd = open(argv[3], O_RDONLY);
            if (fd < 0) abort();
            output_to_data(fd,reference);
            close(fd);
        }
        for (int pass = 0; pass < 2; ++pass) {
            memcpy(data,initial,sizeof *data);
            if (invoke(data,reference,whole,measured && pass) != 0) return 3;
        }
        free(reference);
    }
    free(initial);
    free(data);
    return 0;
}
"""

def source(case):
    definitions = [f'#include "{case.stem}.h"',C_HEADER,inputs_code(case.inputs),output_code(case.outputs)]
    lines=[]
    if case.storage:
        lines += [
            f"struct private_storage {{ {case.storage} }};",
            "static struct private_storage *make_workspace(void) {",
            f"    struct private_storage *work = {'calloc(1,sizeof *work)' if case.zero_workspace else 'malloc(sizeof *work)'};",
            "    if (!work) abort();",
            "    return work;",
            "}",
        ]
    lines.extend(["static int invoke(struct bench_args_t *data, struct bench_args_t *reference, int whole, int timed) {"])
    if case.storage:
        lines.append("    struct private_storage *work = whole ? NULL : make_workspace();")
    lines += [
        "    if (timed) wash_cache();",
        "    const uint64_t start = timed ? now() : 0;",
        '    __asm__ volatile("" ::: "memory");',
    ]
    if case.storage:
        lines.append("    if (whole) work = make_workspace();")
    lines.extend(["    "+case.call,'    __asm__ volatile("" ::: "memory");',"    uint64_t elapsed = timed ? now() - start : 0;"])
    if case.sync:
        lines.append("    "+case.sync)
    lines.append(f"    if (reference && !({case.oracle})) return 1;")
    if case.storage:
        lines += [
            "    const uint64_t start_release = timed && whole ? now() : 0;",
            '    __asm__ volatile("" ::: "memory");',
            "    free(work);",
            '    __asm__ volatile("" ::: "memory");',
            "    if (timed && whole) elapsed += now() - start_release;",
        ]
    lines.extend(["    dump_outputs(data,elapsed);","    return 0;","}"])
    return "\n".join(definitions+lines+[MAIN])

def check_invariants(name,values):
    scalar=lambda s:s["u64"]
    if name=="bfs-bulk":
        fields=values["inputs"]
        begin,end,dst=(fields[v]["values"] for v in ["begins","ends","destinations"])
        levels=fields["initial-levels"]["values"].copy()
        counts=fields["initial-counts"]["values"].copy()
        levels[scalar(fields["starting-node"])]=0
        counts[0]=1
        for horizon in range(len(counts)-1):
            count=0
            for node,level in enumerate(levels):
                if level==horizon:
                    for index in range(begin[node],end[node]):
                        target=dst[index]
                        if levels[target]==127:
                            levels[target]=horizon+1
                            count+=1
            counts[horizon+1]=count
            if not count:
                break
        else:
            raise ValueError("BFS could write beyond its declared horizon array")
        assert values["expected"]==counts+levels
    if name=="radix":
        assert values["expected"]==sorted(values["inputs"]["items"]["values"])

def start(name,case):
    folder=ROOT/"cases"/name
    folder.mkdir(parents=True,exist_ok=True)
    directory=ROOT/"upstream"/case.upstream
    common=ROOT/"upstream/common"
    (folder/"adapter.c").write_text(source(case))
    command=[CLANG,*C_FLAGS,"-I",str(directory),"-I",str(common),str(directory/(case.stem+".c")),
             str(directory/"local_support.c"),str(common/"support.c"),"adapter.c","-lm"]
    args=[str(directory/"input.data"),str(directory/"check.data")]
    def result(status,detail="",**more):
        print(name,status,detail[:200],flush=True)
        return name,dict(status=status,detail=detail,arguments=args,**more)
    code,out,err=record(command+["-o","c-worker"],folder,"c-build")
    if code:
        return result("C compile failed",err[-2100:])
    code,out,err=record(["./c-worker","inputs",*args],folder,"c-inputs")
    if code:
        return result("C input failed",err[-2100:])
    inputs=json.loads(out)
    assert all(math.isfinite(x) for v in inputs.values() for x in v.get("values",[]))
    save(folder/"typed-inputs.json",inputs)
    code,out,err=record(["./c-worker","check",*args],folder,"c-check-entry")
    if code:
        return result("C output check failed",err[-2100:] or f"upstream check rejected with exit {code}")
    warm,actual=(json.loads(l) for l in out.splitlines())
    assert warm==actual and actual["elapsed_ns"]==0
    expected=actual["values"]
    assert len(expected)==sum(r*c for r,c in (f.shape for f in case.outputs))
    if not all(math.isfinite(x) for x in expected):
        return result("C output nonfinite")
    fixture=dict(name=name,inputs=inputs,expected=expected,shapes=[list(f.shape) for f in case.outputs])
    check_invariants(name,fixture)
    save(folder/"typed-fixture.json",fixture)
    code,out,err=record(command+["-fsanitize=address,undefined","-fno-sanitize-recover=all","-o","c-audit"],folder,"c-audit-build")
    if code:
        return result("C sanitizer build failed",err[-2100:])
    for binary,lane in [("c-worker","check-whole"),("c-audit","check"),("c-audit","check-whole")]:
        code,out,err=record(["./"+binary,lane,*args],folder,binary+"-"+lane)
        if code:
            return result("C qualification failed",err[:2300] or f"{binary} {lane} exited {code}")
        checked=[json.loads(line) for line in out.splitlines()]
        if checked != [actual,actual]:
            return result("C qualification differed",binary+" "+lane)
    return result("C qualified",cells=len(expected),binary_sha256=digest(folder/"c-worker"),sanitizers="passed")

if __name__=="__main__":
    with ThreadPoolExecutor(max_workers=4) as workers:
        results=dict(workers.map(lambda pair:start(*pair),CASES.items()))
    save(ROOT/"c-qualification.json",results)
