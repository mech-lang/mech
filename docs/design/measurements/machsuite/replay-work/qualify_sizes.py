"""Scale the frozen MachSuite optimization cases through the original C kernels."""
from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
from dataclasses import replace
from hashlib import sha1, sha256
from itertools import chain, product
import json
import math
from pathlib import Path
import random
import re
import shutil
import sys
import tarfile

ROOT = Path(__file__).resolve().parent
EARLY = Path("./scratch/holdout")
LATE = Path("./scratch/rest")
MATH = Path("./scratch/libm")
FROZEN = Path("./scratch/partition") / "cases"
PINNED_BASE = Path("./scratch/loop-opt/candidate-driver")
ORIGINAL_ARCHIVE = Path("./frozen-results") / "machsuite-evidence.tar.gz"
sys.path[:0] = [str(MATH), str(LATE), str(EARLY)]
import remaining_c as c
import qualify_math_benchmarks as mech

CASES = ("stencil2d", "radix", "merge", "nw", "stencil3d", "ellpack", "md", "md-grid", "backprop", "spmv")
SIZES = ("small", "stock", "large")
GEOMETRY = {
    "small": {"sort": 512, "stencil2d": (63, 31), "stencil3d": (8, 16, 16),
              "nw": 65, "md": 3, "spmv": 247, "backprop": 41},
    "large": {"sort": 8192, "stencil2d": (257, 129), "stencil3d": (24, 40, 40),
              "nw": 257, "md": 6, "spmv": 988, "backprop": 326},
}
SEED = 1290559

def json_read(path):
    return json.loads(path.read_bytes())

def json_write(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")

def digest(path):
    return sha256(path.read_bytes()).hexdigest()

def blob(path):
    raw = path.read_bytes()
    return sha1(f"blob {len(raw)}\0".encode() + raw).hexdigest()

def inputs(case):
    return json_read(FROZEN / case / "typed-inputs.json")

def vals(case, field):
    return inputs(case)[field]["values"]

def sections(*fields):
    def line(values):
        if isinstance(values, bytes):
            return values.decode("ascii") + "\n"
        return "".join(f"{v:.17g}\n" if isinstance(v, float) else f"{v}\n" for v in values)
    return "".join("%%\n" + line(field) for field in fields)

def render_mech(source, constants):
    # Only shape literals and explicitly typed unsigned literals vary by size.
    seen = set()
    def resized(match):
        n = int(match[0])
        if n in constants:
            seen.add(n)
        return str(constants.get(n, n))
    result = re.sub(r"(?<![\w.])\d+(?=u64\b|\s*[,)>])", resized, source)
    assert seen == set(constants), set(constants) - seen
    return result

def render_header(source, overrides):
    for name, value in overrides.items():
        source, count = re.subn(rf"^(#define[ \t]+{name}[ \t]+)[^\r\n]+",
                                lambda m: m[1] + str(value), source, flags=re.M)
        assert count == 1, name
    return source

def grid_fields(side):
    capacity = side**3 * 10
    def coord(field, axis):
        return f"data->{field}[i / {side*side*10}][i / {side*10} % {side}][i / 10 % {side}][i % 10].{axis}"
    return replace(c.CASES["md-grid"], inputs=(
        c.vec("counts", side**3, "u64", f"data->n_points[i / {side*side}][i / {side} % {side}][i % {side}]"),
        *(c.vec(f"{axis}s", capacity, "f64", coord("position", axis)) for axis in "xyz"),
    ), outputs=tuple(c.vec(f"force-{axis}", capacity, "f64", coord("force", axis)) for axis in "xyz"))

def md_fields(n):
    return c.Kernel("md/knn", "md",
        (*(c.vec(f"{axis}s", n, "f64", f"data->position_{axis}[i]") for axis in "xyz"),
         c.vec("neighbors", 16*n, "u64", "data->NL[i]")),
        tuple(c.vec(f"force_{axis}", n, "f64", f"data->force_{axis}[i]") for axis in "xyz"),
        "md_kernel(work->fx,work->fy,work->fz,data->position_x,data->position_y,data->position_z,data->NL);",
        "TYPE fx[nAtoms], fy[nAtoms], fz[nAtoms];",
        "memcpy(data->force_x,work->fx,sizeof work->fx); memcpy(data->force_y,work->fy,sizeof work->fy); memcpy(data->force_z,work->fz,sizeof work->fz);",
    )

def align_fields(n):
    return c.Kernel("nw/nw", "nw",
        (c.vec("sequence-a", n, "u8", "(unsigned char)data->seqA[i]"),
         c.vec("sequence-b", n, "u8", "(unsigned char)data->seqB[i]")),
        (c.vec("alignedA", 2*n, "u8", "(unsigned char)data->alignedA[i]", True),
         c.vec("alignedB", 2*n, "u8", "(unsigned char)data->alignedB[i]", True)),
        "needwun(data->seqA,data->seqB,work->a,work->b,work->table,work->ptr);",
        "char a[ALEN+BLEN], b[ALEN+BLEN]; int table[(ALEN+1)*(BLEN+1)]; char ptr[(ALEN+1)*(BLEN+1)];",
        "memcpy(data->alignedA,work->a,sizeof work->a); memcpy(data->alignedB,work->b,sizeof work->b);",
        True,
    )

def merge_fields(n):
    return c.Kernel("sort/merge", "sort",
        (c.vec("items", n, "i64", "data->a[i]"),),
        (c.vec("sorted", n, "i64", "data->a[i]"),),
        "ms_mergesort(data->a);",
    )

def compressed_fields(n, nnz):
    return c.Kernel("spmv/crs", "spmv",
        (c.vec("weights", nnz, "f64", "data->val[i]"), c.vec("columns", nnz, "u64", "data->cols[i]"),
         c.vec("offsets", n+1, "u64", "data->rowDelimiters[i]"), c.vec("vector", n, "f64", "data->vec[i]")),
        (c.vec("product", n, "f64", "data->out[i]"),),
        "spmv(data->val,data->cols,data->rowDelimiters,data->vec,work->product);",
        "TYPE product[N];", "memcpy(data->out,work->product,sizeof work->product);",
    )

def stock_kernel(case):
    if case == "md":
        return md_fields(256)
    if case == "nw":
        return align_fields(128)
    if case == "merge":
        return merge_fields(2048)
    if case == "spmv":
        return compressed_fields(494, 1666)
    return c.CASES[case]

def particles(side, rng):
    """Share the same positions between the spatial grid and neighbor list."""
    stock_counts = vals("md-grid", "counts")
    counts = [rng.choice(stock_counts) for _ in range(side**3)]
    padded = []
    active = []
    for cell, pop in zip(product(range(side), repeat=3), counts, strict=True):
        offsets = rng.sample(list(product((0.8, 2.5, 4.2), repeat=3)), pop)
        points = [tuple(5*b + x + rng.uniform(-0.1, 0.1) for b,x in zip(cell, offset))
                  for offset in offsets]
        active.extend(points)
        padded.extend(points + [(0.0,0.0,0.0)] * (10-pop))
    assert len(active) > 16 and len(active) == len(set(active))
    return counts, padded, active

def sparse_matrix(n):
    """Induce the smaller graph. Combine two copies for the larger graph."""
    weights, columns, offsets, vector = (vals("spmv", key) for key in ("weights", "columns", "offsets", "vector"))
    prior = len(vector)
    val = []
    col = []
    ptr = [0]
    for i in range(n):
        origin = i % prior
        block = i // prior * prior
        for idx in range(offsets[origin], offsets[origin+1]):
            target = columns[idx] + block
            if target < n:
                val.append(weights[idx])
                col.append(target)
        ptr.append(len(col))
    return val, col, ptr, (vector * math.ceil(n / prior))[:n]

def shape_changes(case, size):
    g = GEOMETRY[size]
    k = stock_kernel(case)
    if case in ("stencil2d", "stencil3d"):
        lo, hi = min(vals("stencil2d", "source-grid")), max(vals("stencil2d", "source-grid"))
        rng = random.Random(SEED + (size == "large"))
        count = math.prod(g[case])
        grid = [rng.randint(lo, hi) for _ in range(count)]
        if case == "stencil2d":
            height, width = g[case]
            const = {8192: count, 64: width, 126: height-2, 62: width-2}
            macros = {"row_size": height, "col_size": width}
            taps = vals(case, "filter")
            expected = [sum(taps[i*3+j] * grid[(r+i)*width+c+j] for i in range(3) for j in range(3))
                        if r < height-2 and c < width-2 else 0
                        for r in range(height) for c in range(width)]
            data = sections(grid, taps)
            fields = (replace(k.inputs[0], shape=(1,count)), k.inputs[1])
        else:
            x,y,z = g[case]
            const = {16384: count, 512: x*y, 16:x, 32:y, 15:x-1, 31:y-1}
            macros = {"row_size": x, "col_size": y, "height_size": z}
            center, neighbor = vals(case, "coefficients")
            expected = []
            for q, value in enumerate(grid):
                if 0 < q%x < x-1 and 0 < q//x%y < y-1 and 0 < q//(x*y) < z-1:
                    value = value*center + neighbor*sum(grid[q+delta] for delta in (1,-1,x,-x,x*y,-x*y))
                expected.append(value)
            data = sections([center,neighbor], grid)
            fields = (replace(k.inputs[0], shape=(1,count)), k.inputs[1])
        return replace(k, inputs=fields, outputs=(replace(k.outputs[0], shape=(1,count)),)), const, macros, data, expected
    if case in ("radix", "merge"):
        n = g["sort"]
        rng = random.Random(SEED + n)
        data = [rng.randrange(1 << 31) for _ in range(n)]
        const = {2048: n}
        macros = {"SIZE": n}
        if case == "radix":
            const.update({512:n//4,2049:n+1,128:n//16})
            macros["NUMOFBLOCKS"] = n//4
            k = replace(k, inputs=(replace(k.inputs[0], shape=(1,n)),),
                        outputs=(replace(k.outputs[0], shape=(1,n)),))
        else:
            k = merge_fields(n)
        return k, const, macros, sections(data), sorted(data)
    if case == "nw":
        n = g[case]
        a0, b0 = (vals(case, f"sequence-{axis}") for axis in "ab")
        rng = random.Random(SEED + n)
        prefix = bytes(rng.choice(b"acgt") for _ in range(12))
        a = prefix + bytes((a0 * math.ceil(n/len(a0)))[:n-len(prefix)])
        b = prefix + bytes((b0 * math.ceil(n/len(b0)))[:n-len(prefix)])
        return align_fields(n), {128:n,129:n+1,16641:(n+1)**2,256:2*n}, {"ALEN":n,"BLEN":n}, sections(a,b), None
    if case in ("md","md-grid"):
        side = g["md"]
        counts, padded, active = particles(side, random.Random(SEED))
        n = len(active)
        if case == "md-grid":
            return (grid_fields(side), {64:side**3,640:10*side**3,16:side**2,4:side,5:side+1},
                    {"nAtoms":n,"blockSide":side,"domainEdge":f"{side*5}.0"},
                    sections(counts, chain.from_iterable(padded)), None)
        neighbors = []
        for i, point in enumerate(active):
            best = sorted((math.dist(point, other), j) for j, other in enumerate(active) if i != j)
            neighbors.extend(j for _,j in best[:16])
        return md_fields(n), {256:n,4096:16*n}, {"nAtoms":n}, sections(*zip(*active), neighbors), None
    if case in ("spmv", "ellpack"):
        n = g["spmv"]
        weights, col, ptr, vec = sparse_matrix(n)
        expected = [sum(weights[j]*vec[col[j]] for j in range(ptr[i], ptr[i+1])) for i in range(n)]
        if case == "spmv":
            return (compressed_fields(n,len(col)), {494:n,495:n+1,1666:len(col)}, {"N":n,"NNZ":len(col)},
                    sections(weights,col,ptr,vec), expected)
        val = []
        indices = []
        for i in range(n):
            active = ptr[i+1]-ptr[i]
            assert 0 <= active <= 10
            val.extend(weights[ptr[i]:ptr[i+1]]+[0.0]*(10-active))
            indices.extend(col[ptr[i]:ptr[i+1]]+[0]*(10-active))
        return (replace(k,inputs=tuple(replace(f,shape=(n if f.name=="vector" else 10*n,1)) for f in k.inputs),
                        outputs=(replace(k.outputs[0],shape=(n,1)),)), {494:n,4940:10*n}, {"N":n,"NNZ":len(col)},
                sections(val,indices,vec), expected)
    assert case == "backprop"
    n = g[case]
    frozen = inputs(case)
    source_rows = list(range(0, 163, 4)) if size == "small" else list(range(163)) * 2
    assert len(source_rows) == n
    data = []
    for f in k.inputs:
        field = frozen[f.name]["values"]
        if f.name in ("examples", "targets"):
            width = f.shape[1]
            field = [x for row in source_rows for x in field[row*width:(row+1)*width]]
        data.append(field)
    fields = tuple(replace(f,shape=(n,f.shape[1])) if f.name in ("examples","targets") else f for f in k.inputs)
    return replace(k,inputs=fields), {163:n}, {"training_sets":n}, sections(*data), None

def upstream(k):
    for base in (LATE, EARLY):
        directory = base / "upstream" / k.upstream
        if (directory/(k.stem+".c")).is_file():
            if base == LATE:
                pins = json_read(base / "upstream-blobs.json")
            else:
                with tarfile.open(ORIGINAL_ARCHIVE) as archive:
                    reference=json.load(archive.extractfile("machsuite-holdout.json"))
                    files = {}
                    for name in (k.stem+".c", k.stem+".h", "local_support.c", "input.data"):
                        file = f"{k.upstream}/{name}"
                        data = archive.extractfile("upstream/"+file).read()
                        files[file] = sha1(f"blob {len(data)}\0".encode() + data).hexdigest()
                    kernel = next(row for row in reference["cases"] if row["directory"] == k.upstream)
                    for kind in ("c_source","input"):
                        assert files[kernel[kind]["path"]] == kernel[kind]["blob_sha"]
                pins = {"ref":reference["reference"]["commit"],"files":files}
            return base, directory, pins
    raise FileNotFoundError(k.upstream)

def checked(argv, path, label):
    return mech.checked(argv, path, label)

def qualify_c(case, size, path):
    stock = size == "stock"
    mech_source = (FROZEN / case / "main.mec").read_text()
    k, constants, macros, data, expected = ((stock_kernel(case),{},{},None,None)
                                                if stock else shape_changes(case, size))
    base, upstream_dir, pins = upstream(k)
    for leaf in (k.stem+".c", k.stem+".h", "local_support.c", "input.data"):
        f=upstream_dir/leaf
        path_key = str(f.relative_to(base/"upstream"))
        expected_blob = pins["files"].get(path_key)
        assert expected_blob is not None and blob(f) == expected_blob, (path_key,expected_blob)
        if leaf.endswith(".c"):
            shutil.copyfile(f, path/leaf)
    (path/(k.stem+".h")).write_text(render_header((upstream_dir/(k.stem+".h")).read_text(),macros))
    (path/"main.mec").write_text(render_mech(mech_source, constants))
    if stock:
        shutil.copyfile(upstream_dir/"input.data",path/"input.data")
        expected=json_read(FROZEN/case/"typed-fixture.json")["expected"]
    else:
        (path/"input.data").write_text(data)
    adapter=c.source(k).replace("if (!measured) {", 'if (!measured && strcmp(argv[3], "-") != 0) {')
    assert adapter.count('strcmp(argv[3], "-")') == 1
    (path/"adapter.c").write_text(adapter)
    common=base/"upstream/common"
    args=[str(path/"input.data"),"-"]
    build=[c.CLANG,*c.C_FLAGS,"-I",str(path),"-I",str(common),k.stem+".c","local_support.c",
           str(common/"support.c"),"adapter.c","-lm"]
    checked([*build,"-o","c-worker"],path,"c-build")
    checked([*build,"-fsanitize=address,undefined","-fno-sanitize-recover=all","-o","c-audit"],path,"audit-build")
    raw=json.loads(checked(["./c-worker","inputs",*args],path,"c-inputs"))
    if stock:
        assert {n:(v["shape"],v["values"]) for n,v in raw.items()} == {
            n:(v["shape"],v["values"]) for n,v in inputs(case).items()
        }, case
    actual = None
    for exe in ("c-worker","c-audit"):
        for mode in ("check","check-whole"):
            match=[json.loads(line) for line in checked(["./"+exe,mode,*args],path,exe+"-"+mode).splitlines()]
            assert len(match)==2 and match[0]==match[1] and match[0]["elapsed_ns"]==0
            if actual is None:
                actual=match[0]["values"]
            else:
                assert actual==match[0]["values"]
    assert actual is not None and all(math.isfinite(v) for v in actual)
    if expected is not None:
        assert len(actual)==len(expected)
        exact=case not in ("spmv","ellpack","backprop","md","md-grid")
        assert actual==expected if exact else all(math.isclose(a,b,rel_tol=1e-12,abs_tol=1e-12) for a,b in zip(actual,expected))
    expected_shapes = [list(f.shape) for f in k.outputs]
    assert len(actual) == sum(rows*cols for rows,cols in expected_shapes)
    fixture = {"name":case,"size":size,"inputs":raw,"expected":actual,"shapes":expected_shapes}
    json_write(path/"typed-inputs.json",raw)
    json_write(path/"typed-fixture.json",fixture)
    receipt = {
        "source_ref":pins["ref"],"source_case":k.upstream,
        "macros":macros,"mech_shape_literals":constants,
        "kernel_sha256":digest(path/(k.stem+".c")),"binary_sha256":digest(path/"c-worker"),
        "input_data_sha256":digest(path/"input.data"),"mech_sha256":digest(path/"main.mec"),
        "header_sha256":digest(path/(k.stem+".h")),"arguments":args,
        "sanitizers":"ASan and UBSan passed","independent_output_check":expected is not None,
    }
    json_write(path/"c-proof.json",receipt)
    return fixture, receipt

def qualify(size_case):
    size,case = size_case
    path=ROOT/"cases"/case/size
    path.mkdir(parents=True,exist_ok=False)
    try:
        fixture, receipt = qualify_c(case,size,path)
        result = mech.validate_compact(case,path,fixture,receipt)
        print(size,case,"qualified",len(fixture["expected"]),flush=True)
        return f"{case}/{size}", result
    except (AssertionError, RuntimeError, ValueError, OSError) as error:
        print(size,case,"FAILED",repr(error),flush=True)
        return f"{case}/{size}", {"failure":repr(error)}

if __name__=="__main__":
    mech.EXAMPLE=PINNED_BASE
    compat_common=ROOT/"cases"/"common"
    compat_common.parent.mkdir(exist_ok=True)
    if not compat_common.exists():
        compat_common.symlink_to(LATE/"upstream/common", target_is_directory=True)
    jobs=[(size,case) for size in SIZES for case in CASES]
    report=ROOT/"qualification.json"
    result=json_read(report) if report.is_file() else {}
    if len(sys.argv)>1:
        scope=set(sys.argv[1:])
        jobs=[job for job in jobs if f"{job[1]}/{job[0]}" in scope]
    if result:
        count=len(list(ROOT.glob("qualification-attempt-*.json")))
        shutil.copyfile(report,ROOT/f"qualification-attempt-{count}.json")
        for size,case in jobs:
            path=ROOT/"cases"/case/size
            if path.is_dir():
                assert "failure" in result[f"{case}/{size}"], f"{case}/{size} is already qualified"
                path.rename(path.with_name(f"{size}-failed-{count}"))
    with ThreadPoolExecutor(max_workers=4) as pool:
        result.update(pool.map(qualify,jobs))
    json_write(report,result)
    assert all("failure" not in q for q in result.values())
