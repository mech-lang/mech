from pathlib import Path
from recover_workers import read,write,run
import json,sys
base=Path(sys.argv[1]).resolve()
source="#RowSums(xs<[f64]:1,7>, keys<[u64]:1,42>) => <[f64]:1,7>\n  | :Start\n  | :Row(out<[f64]:1,7>, i<u64>)\n  | :Term(out<[f64]:1,7>, i<u64>, q<u64>, total<f64>)\n  | :Done(out<[f64]:1,7>).\n#RowSums(xs, keys) -> :Start\n  :Start -> {\n    empty := [0.0 | j <- 1u64..=7u64]\n  } -> :Row(empty, 1u64)\n  :Row(out, i)\n    | i <= 7u64 -> :Term(out, i, 1u64, 1.5)\n    | * -> :Done(out)\n  :Term(out, i, q, total)\n    | q <= 6u64 -> {\n        k := keys[(i - 1u64) * 6u64 + q]\n        term := xs[i] * xs[k + 1u64]\n      } -> :Term(out, i, q + 1u64, total - term)\n    | * -> {\n        ~next := out\n        next[i] = total\n      } -> :Row(next, i + 1u64)\n  :Done(out) => out.\n#RowSums(xs<[f64]:1,7>, keys<[u64]:1,42>)\n"
def variants(s):
    return {
        'signed_seed':s, 'four':s.replace('q <= 6u64','q <= 4u64'),
        'shifted_store':s.replace('next[i]','next[q]'),
        'changed_step':s.replace(':Row(next, i + 1u64)',':Row(next, i + 2u64)'),
        'odd':s.replace('q <= 6u64','q <= 5u64'),
        'short_keys':s.replace('1,42','1,41'), 'long_rows':s.replace('i <= 7u64','i <= 8u64'),
    }
for name,s in variants(source).items():
    dst=Path(sys.argv[2],name);dst.mkdir(parents=True,exist_ok=True)
    inp={"xs":{"shape":[1,7],"element":"f64","values":[1.0]*7},"keys":{"shape":[1,42],"element":"u64","values":[1]*42}}
    if name=='short_keys': inp["keys"]["shape"]=[1,41];inp["keys"]["values"].pop()
    write(dst/'typed-inputs.json',inp)
    (dst/'main.mec').write_text(s)
    out=json.loads(run([base,'main.mec','typed-inputs.json','0','emit-compact=entry.o'],dst,'compile'))
    assert out['status']=='ok',out
    m=read(dst/'entry.metadata.json')
    print(name,m.get('ordered_float_range_folds'),flush=True)
