"""Profile the XL spatial grid with a shorter runtime step input. Never use its clocks."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
import tempfile

from scale_run import check, read, sha, h


def capture(folder, suite, verifier, dest):
    with tempfile.TemporaryDirectory() as work:
        tmp = Path(work)
        lib = tmp/'numerical.dylib'
        subprocess.run(['clang','-O2','-dynamiclib',Path(__file__).with_suffix('.c'),'-o',lib],check=True)
        app = folder/'app'
        rec = read(folder/'receipt.json')
        check(sha(app)==rec['app'],'different app')
        nm = subprocess.check_output(['nm','-n',app],text=True)
        address = re.search(r'^([0-9a-f]+) T _mech_compact_closed_v2$',nm,re.M)[1]
        steps = 16
        # The strict control passes tsteps as a parameter. Keep grid size,
        # initial arrays, numerical code and floating-point flags fixed.
        source = (folder/'entry.c').read_text()
        source = source.replace('int tsteps = TSTEPS;',f'int tsteps = {steps};')
        source,n = re.subn(r'if \(tsteps != \d+\)',f'if (tsteps != {steps})',source)
        check(n==1,'unexpected parameter guard')
        (tmp/'short.c').write_text(source)
        subprocess.run(['clang',*rec['flags'],'-I',suite/'utilities','-I',suite/'stencils/adi',
                        tmp/'short.c','-lm','-o',tmp/'entry'],check=True)
        files = {k:tmp/k for k in ('input','C','Mech')}
        for key,mode in [('input','inputs'),('C','1')]:
            with files[key].open('wb') as f:
                subprocess.run([tmp/'entry',mode],stdout=f,stderr=subprocess.PIPE,check=True)
        with files['input'].open() as f:
            check(f.readline().strip()=='n 2000' and f.readline().strip()==f'tsteps {steps}','bad grid')
        env = dict(h['ENV'],DYLD_INSERT_LIBRARIES=str(lib),ENTRY_START=address,ENTRY_BYTES=str(rec['code']))
        with files['Mech'].open('wb') as f:
            cp = subprocess.run([app,files['input']],stdout=f,stderr=subprocess.PIPE,env=env,check=True,text=True)
        validation = subprocess.check_output([verifier,files['C'],files['Mech'],'2000x2000'],text=True)
        check(validation.split()[:2]==['4000000','0'],'short diagnostic changed output')
        hist = Counter()
        helpers = Counter()
        for line in cp.stderr.splitlines():
            stage,count,pc,lr,fn = line.split()
            if int(pc)>=0:
                hist[int(pc)] += int(count)
            elif int(lr)>=0:
                helpers[(int(lr),fn)] += int(count)
        check(hist,'missing samples')
        data = dict(app=sha(app),steps=steps,interval_us=500,control=sha(tmp/'entry'),
                    hashes={k:sha(f) for k,f in files.items()},validation=validation.strip(),
                    pc=sorted(hist.items()),helpers=[[*k,v] for k,v in helpers.most_common()])
        h['write'](dest,data)
        print(sum(hist.values()),hist.most_common(20),helpers.most_common(8))


if __name__=='__main__':
    p=argparse.ArgumentParser()
    for k in ('folder','suite','verifier','out'):
        p.add_argument('--'+k,type=Path,required=True)
    a=p.parse_args()
    capture(a.folder,a.suite,a.verifier,a.out)
