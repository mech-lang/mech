"""Locate executed stock sparse-row instructions in both matched Mech links."""
from pathlib import Path
from statistics import median
from collections import Counter
import json
import re
import subprocess
import sys

from profile_backprop_regression import link, profile
from recover_workers import digest, read, write
from profile_radix_hot_paths import OBJDUMP

stem = sys.argv[1]
case = 'ellpack/stock'
root = Path(stem + '-matched')
plan = read(root / 'plan.json')
outcome = read(root / 'results.json')
raw = root / 'observations.jsonl'
assert digest(raw) == outcome['observation_sha256']
actors = plan['actors']['entry'][case]
out = Path(stem + '-stock-entry-profile')
proof = read(Path(stem + '-proof/results.json'))[case]
timer = [x['time_ns'] for line in raw.read_text().splitlines()
         if (x:=json.loads(line))['case']==case and x['lane']=='entry']
assert len(timer)==48
repeats = int(1.4e9/median(t['A'] for t in timer))

def instructions(exe, symbol):
    dump = subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_'+symbol,exe], text=True)
    matches = re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+(\S+)[ \t]*([^\n]*)',dump)
    assert matches
    return dump, [(int(a,16), word, op, args) for a,word,op,args in matches]

mapping={}
for role in ('A','B'):
    w = actors[role]
    path = out/role
    obj = Path(w['path'])/'entry.o'
    assert digest(obj)==w['object_sha256']
    a,_ = link(w,path)
    symbols = subprocess.check_output([Path(OBJDUMP).with_name('llvm-nm'),'-n',obj],text=True)
    symbol, = re.findall(r'(?m)^[a-f0-9]+ [tT] _(\.Lfn\d+)$',symbols)
    dump,sampled = instructions(path/'mech-entry',symbol)
    _,orig = instructions(Path(w['path'],w['binary']),symbol)
    _,object_code = instructions(obj,symbol)
    assert sampled[:len(object_code)]==orig[:len(object_code)]
    assert [x[1] for x in sampled[:len(object_code)]]==[x[1] for x in object_code]
    assert sampled[0][0]==proof['before' if role=='A' else 'after']['addresses']['entry']
    leaf = {pc-w['entry_address']:(op,args) for pc,_,op,args in sampled[:len(object_code)]}
    assert min(leaf)>max(a)
    (path/'sampled-leaf.asm').write_text(dump)
    mapping[role]=a,leaf

result={}
for role,period in (('A',173),('B',173),('B',277),('A',277)):
    d = profile(actors[role],out/role,mapping[role],repeats,period)
    total = sum(d['symbols'].values())
    assert d['symbols']['ordered fold']>100
    print(role,period,d['symbols']['ordered fold'],total,
          [(row['op'],row['operands'].split('<')[0],row['count']) for row in d['hot'][:6]],flush=True)
    result[f'{role}/{period}']=dict(total=total,**d)
write(out/'results.json',result)
