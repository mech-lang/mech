"""Sample an unchanged public executable separately from all ratio measurements."""
import argparse
from collections import Counter
from pathlib import Path
import re
import subprocess
import tempfile

from scale_run import check, read, sha, h


def capture(folder, name, expected, dest, launches=1, interval=500):
    check(launches > 0 and 0 < interval < 1_000_000, 'invalid diagnostic sampling schedule')
    rec = read(folder/'receipt.json')
    app = folder/'app'
    check(sha(app)==rec['app'] and sha(folder/'entry')==rec['entry'], 'app or control digest')
    nm = subprocess.check_output(['nm','-n',app],text=True)
    symbols = [(int(pc,16),label) for pc,label in
               re.findall(r'^([0-9a-f]+) [tT] (\S+)$',nm,re.M)]
    i, = [i for i,(_,symbol) in enumerate(symbols) if symbol=='_'+name]
    start,end = symbols[i][0],symbols[i+1][0]
    check(start<end, 'empty symbol interval')
    with tempfile.TemporaryDirectory() as work:
        tmp = Path(work)
        lib = tmp/'numerical.dylib'
        # Keep the historical row sampler byte-identical. Only change the
        # alarm period in a temporary diagnostic translation unit.
        sampler = Path(__file__).resolve().with_name('row_pc.c')
        source = sampler.read_text()
        period = 'bytes, 500);'
        check(source.count(period)==1, 'unexpected sampler version')
        subprocess.run(['clang','-O2','-dynamiclib','-I',sampler.parent,'-x','c','-','-o',lib],
                       input=source.replace(period,f'bytes, {interval});'),text=True,check=True)
        with (tmp/'input').open('wb') as f:
            subprocess.run([folder/'entry','inputs'],stdout=f,stderr=subprocess.PIPE,check=True)
        env = dict(h['ENV'],DYLD_INSERT_LIBRARIES=str(lib),ENTRY_START=f'{start:x}',
                   ENTRY_BYTES=str(end-start))
        samples = Counter()
        # Short functions can finish between two alarms. Use a fixed
        # diagnostic launch count and keep every hit. No timings are taken.
        for _ in range(launches):
            with (tmp/'result').open('wb') as f:
                cp = subprocess.run([app,tmp/'input'],stdout=f,stderr=subprocess.PIPE,
                                    env=env,check=True,text=True)
            check(sha(tmp/'result')==expected, 'different numerical output')
            for row in cp.stderr.splitlines():
                stage,count,pc,lr,fn = row.split()
                if int(pc)>=0:
                    samples[int(pc)] += int(count)
        check(sha(app)==rec['app'], 'executable changed')
        check(samples and all(0<=pc<end-start for pc in samples),'no reached code')
        text = subprocess.check_output(['otool','-tv',app],text=True)
        assembly = {int(pc,16)-start:op.strip() for pc,op in
                    re.findall(r'^([0-9a-f]{16})\s+([^\n]+)$',text,re.M)
                    if start <= int(pc,16) < end}
        check(set(samples)<=assembly.keys(),'instruction not found')
        data = dict(symbol=name,app=sha(app),input=sha(tmp/'input'),output=sha(tmp/'result'),
                    interval_us=interval, launches=launches, address=start,limit=end,pc=sorted(samples.items()),
                    assembly=sorted(assembly.items()))
        h['write'](dest,data)
        print(name,sum(samples.values()),[(pc,n,assembly[pc]) for pc,n in samples.most_common(8)])


if __name__=='__main__':
    p = argparse.ArgumentParser()
    p.add_argument('folder',type=Path)
    p.add_argument('symbol')
    p.add_argument('expected')
    p.add_argument('out',type=Path)
    p.add_argument('--launches',type=int,default=1)
    p.add_argument('--interval-us',type=int,default=500)
    args = p.parse_args()
    capture(args.folder,args.symbol,args.expected,args.out,args.launches,args.interval_us)
