"""Compare hashes of rebuilt numerical objects and public apps with all archived sizes."""
import argparse
import gzip
import json
from pathlib import Path

from patch_report import PATCHES
from scale_build import h, root, mini
from scale_run import check, read, sha

BASE = root/h['FIXTURE']/'qualification'


def frozen():
    old = {}
    for size in ('mini','small'):
        tag = 'packet-'+size
        packet = json.loads(gzip.decompress((BASE/'symbolic-scale'/(tag+'.json.gz')).read_bytes()))
        for name, lanes in packet['observations'][tag].items():
            for lane in lanes.values():
                pair = [lane['objects']['after'],lane['bindings']['after'][1]]
                check(old.setdefault((size,name),pair)==pair,'different baseline between boundaries')
    survey = json.loads(gzip.decompress((BASE/'full-scale/observations.json.gz').read_bytes()))
    for row in survey['plan']['build']['cases']:
        old[row['size'],row['name']] = [row['object'],row['app']]
    check(len(old)==5*len(mini),'baseline coverage')
    return old


def capture(dirs):
    data = dict(revision=PATCHES,cases=[])
    for folder in dirs:
        index = read(folder/'index.json')
        check(data.setdefault('cli',index['cli'])==index['cli'],'different CLI')
        for r in index['cases']:
            d = folder/r['size']/r['name']
            check(sha(d/'app')==r['app'] and sha(d/'app.project/entry.o')==r['object'],'changed executable')
            data['cases'].append({k:r[k] for k in ('size','name','object','app')})
    return data


def verify(data):
    previous = frozen()
    current = {(r['size'],r['name']):[r['object'],r['app']] for r in data['cases']}
    check(data['revision']==PATCHES and set(previous)==set(current) and
          len(data['cases'])==len(current),'missing or duplicate case')
    measurements = json.loads(gzip.decompress((BASE/'literal-runs-scale/observations.json.gz').read_bytes()))
    timed = measurements['groups']['initial']['plan']['builds']['patches']
    check(timed['cli']==data['cli'],'not the measured compiler')
    for row in timed['cases']:
        check(current[row['size'],row['name']]==[row['object'],row['app']],'changed measured application')
    for size in ('mini','small','medium','large','extralarge'):
        changed = [n for n in mini if current[size,n]!=previous[size,n]]
        print(size,len(mini)-len(changed),'identical, changed',changed)


if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('build',type=Path,nargs='*')
    p.add_argument('--archive',required=True,type=Path)
    a=p.parse_args()
    if a.build:
        data = capture(a.build)
        verify(data)
        a.archive.write_bytes(gzip.compress(json.dumps(data,sort_keys=True).encode(),mtime=0))
    verify(json.loads(gzip.decompress(a.archive.read_bytes())))
