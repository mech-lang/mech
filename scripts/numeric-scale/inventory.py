"""Collect decisions from ordinary unobserved objects and independently verify their bytes."""
from pathlib import Path
import argparse, json, os, runpy, subprocess, re
root = Path(__file__).resolve().parents[2]
h = runpy.run_path(str(root/'scripts/qualify-polybench-proofs.py'))
read, write, digest, check = (h[k] for k in ('read','write','digest','check'))
fixtures = root/h['FIXTURE']


def inspect(driver, folder, source, case):
    folder.mkdir(parents=True,exist_ok=True)
    inputs = folder/'inputs.json'
    write(inputs,case['inputs'])
    env = dict(h['ENV'], MECH_NUMERIC_DECISIONS='1')
    cmd = [driver,source,inputs,'0',f'emit-compact={folder}/explain.o']
    cp = subprocess.run(['/usr/bin/time','-l',*cmd], cwd=root,env=env,capture_output=True,text=True)
    if cp.returncode:
        raise ValueError((cp.stdout + cp.stderr.split(' real')[0])[-800:])
    meta = read(folder/'explain.metadata.json')
    check(not meta['phase_observer'] and 'source_work' not in meta, 'observer selected')
    plain = h['emit'](root,driver,folder,source,case,'original')
    check(plain['object_sha256']==meta['object_sha256']==digest(folder/'explain.o'),'object changed')
    check({k:v for k,v in meta.items() if k not in ('matrix_map_candidates','compact_phase_admission')}==plain,
          'emission decisions changed')
    return dict(object=meta['object_sha256'],source=digest(source),
                seconds=float(re.search(r'([0-9.]+) real',cp.stderr)[1]),
                peak_bytes=int(re.search(r'(\d+)\s+maximum resident set size',cp.stderr)[1]),
                code=meta['code_bytes'],stack=meta['stack_bytes'],
                maps=meta.get('matrix_map_candidates'), phases=meta.get('compact_phase_admission'),
                schedules=meta.get('selected_gram_epilogues',[]),
                selected=[{k:v for k,v in p.items() if k in (
                    'code_bytes','stack_bytes','header','private_map_phase','direct_private_maps',
                    'paired_row_updates','paired_row_solves','cell_windows','ordered_folds','stencil_seeds',
                    'row_runs','rectangular_finite_budget','window_domains','row_prefix_domains')}
                          for p in meta['numeric_phases']])


def main():
    ap=argparse.ArgumentParser()
    for key in ('driver','small','out'):
        ap.add_argument('--'+key,type=Path,required=True)
    ap.add_argument('names',nargs='*')
    args=ap.parse_args()
    cases=read(fixtures/'cases.json')['cases']
    rows={}
    for case in cases:
        name=case['name']
        if args.names and name not in args.names:
            continue
        for size in ['mini','small']:
            source, data = ((fixtures/(name+'.mec'),case) if size=='mini' else
                            (args.small/name/'input.mec',read(args.small/name/'case.json')))
            rec=inspect(args.driver,args.out/size/name,source,data)
            rows.setdefault(name,{})[size]=rec
            print(size,name,len(rec['selected']),[i.get('decision',{}).get('class') for i in rec['phases']],
                  [(i.get('payload_bytes'),i['class']) for i in rec['maps']],flush=True)
            write(args.out/'inventory.json',rows)

if __name__=='__main__':
    main()
