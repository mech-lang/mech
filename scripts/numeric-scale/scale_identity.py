"""Compare code hashes across the original campaigns and the new streaming harness."""
import argparse
import gzip
import json
from pathlib import Path
from scale_build import read, check, h, root, mini
from scale_run import sha


def compare(current, original):
    evidence = root/h['FIXTURE']/'qualification/symbolic-scale'
    checks = []
    for tag, folder in [('packet-mini', original/'mini'), ('medium', current/'medium'), ('large', current/'large')]:
        previous = json.loads(gzip.decompress((evidence/(tag+'.json.gz')).read_bytes()))
        for name, lanes in previous['observations'][tag].items():
            case = folder/name
            record = read(case/'receipt.json')
            obj = sha(case/'app.project/entry.o')
            exe = sha(case/'app')
            for lane in lanes.values():
                check(obj==record['object']==lane['objects']['after'], (tag,name,'object'))
                if tag=='packet-mini':
                    check(exe==record['app']==lane['bindings']['after'][1], (name,'app'))
                else:
                    check(sha(case/'input.mec')==record['source']==lane['source'], (name,'source'))
            checks.append(dict(cohort=tag,name=name,source=record['source'],object=obj,executable=exe))
    check(len(checks)==len(mini)+8, 'incomplete identity receipts')
    return checks


if __name__=='__main__':
    p = argparse.ArgumentParser()
    p.add_argument('build',type=Path)
    p.add_argument('control',type=Path)
    p.add_argument('out',type=Path)
    args = p.parse_args()
    h['write'](args.out,compare(args.build, args.control))
