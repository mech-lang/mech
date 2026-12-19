"""Recover sampled numerical callers and count their copies in a separate untimed launch."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

from scale_run import check, read, sha, h

HERE = Path(__file__).resolve().parent


def library(folder):
    out = folder/'trace.dylib'
    subprocess.run(['clang','-O2','-Wall','-Werror','-fno-builtin-memmove','-dynamiclib',
                    HERE/'row_moves.c','-o',out],check=True)
    return out


def trace(app, values, lib):
    listing = subprocess.check_output(['nm','-n',app],text=True)
    addresses = re.findall(r'^([0-9a-f]+) [tT] (\S+)$',listing,re.M)
    index = next(i for i,(_,name) in enumerate(addresses) if name=='_mech_compact_closed_v2')
    start,end = [int(a,16) for a,_ in addresses[index:index+2]]
    env = dict(h['ENV'],DYLD_INSERT_LIBRARIES=str(lib),ENTRY_START=f'{start:x}',ENTRY_END=f'{end:x}')
    cp = subprocess.run([app,values],env=env,capture_output=True,check=True)
    moves = []
    for line in cp.stderr.decode().splitlines():
        if line.startswith('move '):
            offset,size,calls = map(int,line.split()[1:])
            check(0 < offset < end-start and calls>0,'invalid copy')
            moves.append(dict(offset=offset,bytes=size,calls=calls))
    check(f'traced {len(moves)} sites' in cp.stderr.decode(),'missing trace')
    return cp.stdout,sorted(moves,key=lambda m:m['offset'])


def samples(mech,c):
    # Retain only relevant frames, counts and relative offsets. Exclude
    # process addresses, filesystem paths and unrelated system stacks.
    text = mech.read_text().split('Total number in stack')[0].splitlines()
    groups = []
    for i,line in enumerate(text):
        invoke = re.search(r'(\d+) \S+6invoke  \(in app\) \+ \d+ ',line)
        if invoke and 'mech_compact_closed_v2' in text[i+1]:
            groups.append(dict(samples=int(invoke[1]),moves=[]))
        caller = re.search(r'(\d+) mech_compact_closed_v2  \(in app\) \+ (\d+) ',line)
        if caller and '_platform_memmove ' in text[i+1]:
            hit = re.search(r'(\d+) _platform_memmove ',text[i+1])
            check(int(caller[1])>=int(hit[1]),'bad stack')
            groups[-1]['moves'].append(dict(offset=int(caller[2]),samples=int(hit[1])))
    c_hits = re.findall(r'(\d+) kernel_adi  \(in entry\) \+',c.read_text())
    check(groups and c_hits,'missing numerical samples')
    return dict(mech=groups,c_kernel=sum(map(int,c_hits)),interval_ms=1)


def main(a):
    stats = samples(a.mech_profile,a.c_profile)
    events = [json.loads(line) for line in (a.comparison/'events.jsonl').read_text().splitlines()]
    with tempfile.TemporaryDirectory() as d:
        tmp = Path(d)
        lib = library(tmp)
        for size in ('small','medium'):
            event = next(e for e in events if e.get('size')==size and e['status']=='ok')
            folder = a.before/size/'adi'
            values = tmp/'input'
            values.write_bytes(subprocess.check_output([folder/'entry','inputs']))
            check(sha(values)==event['input'],'changed input')
            stats[size] = {}
            for key,root in [('before',a.before),('after',a.after)]:
                app = root/size/'adi/app'
                check(sha(app)==read(app.parent/'receipt.json')['app'],'changed application')
                output,moves = trace(app,values,lib)
                digest = hashlib.sha256(output).hexdigest()
                check(digest==event['outputs'][key],'changed live-out')
                stats[size][key] = dict(app=sha(app),output=digest,moves=moves,
                                        bytes=sum(m['calls']*m['bytes'] for m in moves))
    offsets = {m['offset'] for m in stats['medium']['before']['moves']}
    check(all(m['offset'] in offsets for g in stats['mech'] for m in g['moves']), 'unmatched PC')
    h['write'](a.out,stats)


if __name__=='__main__':
    p = argparse.ArgumentParser()
    for arg in ('before','after','mech-profile','c-profile','comparison','out'):
        p.add_argument('--'+arg,type=Path,required=True)
    main(p.parse_args())
