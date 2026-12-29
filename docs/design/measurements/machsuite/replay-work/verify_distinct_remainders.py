from pathlib import Path
import sys,os,json,subprocess
from recover_workers import read,write
root=Path.cwd()
target=Path(sys.argv[1])
d=(root/sys.argv[2]/'candidate-driver')
program="""ignored(counts<[u64]:2,1>, slot<u64>, value<u64>) => (result<u64>) :=
  entry := counts[slot / 6u64 + 1u64]
  result := value.

#Counter(counts<[u64]:2,1>) => <u64>
  | :Loop(i<u64>, n<u64>)
  | :Done(n<u64>).
#Counter(counts) -> :Loop(1u64, 0u64)
  :Loop(i, n)
    | i > 12u64 -> :Done(n)
    | * -> {
        slot := i - 1u64
        result := (slot % 3u64? | 0u64 => n + 1u64 | * => ignored(counts, slot, n))
      } -> :Loop(i + 1u64, result)
  :Done(n) => n.

#Counter(counts<[u64]:2,1>)
"""
for name,src in [('return',program)]:
 for mode in ('emit-compact','emit-compact-decoded'):
    out=target/name/mode
    out.mkdir(parents=True,exist_ok=True)
    (out/'main.mec').write_text(src)
    write(out/'inputs.json',{'counts':{'shape':[2,1],'element':'u64','values':[0,0]}})
    action=subprocess.run([d,'main.mec','inputs.json','0',mode+'=entry.o'],text=True,capture_output=True,cwd=out,env={**os.environ,'MECH_COMPACT_ROUTE_DUMP':str(out.resolve())})
    (out/'emit.log').write_text(action.stdout+'\n'+action.stderr)
    if action.returncode or not (out/'entry.metadata.json').is_file():
        print(name,mode,'failed',action.stdout[:270],action.stderr[-155:]);continue
    meta=read(out/'entry.metadata.json')
    cfg=read(out/'source-cfg.json')['sites']
    print(name, mode, meta.get('inactive_suffix_runs'),[x['site'] for x in cfg if x['recipe'].startswith('Read')],[x['site'] for x in cfg if 'LiteralBranch' in x['terminator']])
