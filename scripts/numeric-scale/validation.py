"""Generate larger cases in isolated directories using the same strict wrappers."""
from pathlib import Path
import argparse,runpy
from qualify import h,read,write,check,digest,root,mini
sizes=runpy.run_path(str(root/'scripts/numeric-transfer/sizes.py'))
sets={'medium':['lu','ludcmp','heat-3d','fdtd-2d','jacobi-2d','jacobi-1d'],
      'large':['jacobi-1d','durbin']}


def prepare(a):
    a.out.mkdir(parents=True,exist_ok=False)
    for rel,sha in h['module'](root/'scripts/prepare-polybench-complete-control.py').SUPPORT.items():
        check(digest(a.suite/rel)==sha,rel)
    sizes['controls'].__globals__['flags']=[f'-D{a.dataset.upper()}_DATASET' if f=='-DSMALL_DATASET' else f for f in sizes['flags']]
    records={}
    for n in sets[a.dataset]:
        try:
            records[n]=sizes['controls'](a.out/n,a.suite,mini[n])
            print(n,'pass',flush=True)
        except Exception as err:
            msg=str(err).replace(str(a.out),'OUT').replace(str(a.suite),'SUITE').replace(str(root),'ROOT')
            records[n]={'error':msg[-550:]}
            print(n,'failed',msg[-180:],flush=True)
        write(a.out/'c.json',records)
    # The legacy filename is the worker index, not the size selector.
    sizes['qualify'](a)


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    for key in ('driver','out','suite'): ap.add_argument('--'+key,type=Path,required=True)
    ap.add_argument('--dataset',choices=sets,required=True)
    prepare(ap.parse_args())
