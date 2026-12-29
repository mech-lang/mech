"""Locate executed sparse-row instructions at primary and alternate matched addresses."""
from pathlib import Path
from statistics import median
from collections import Counter
import json
import re
import subprocess
import sys

from profile_backprop_regression import link, profile
from recover_workers import CLANG, digest, read, run, write
from check_sparse_placement import entry_address
from profile_radix_hot_paths import OBJDUMP

stem = sys.argv[1]
size = 'large'
case = 'ellpack/' + size
placement = sys.argv[2]
assert placement in ('main', '2e80')
folder = Path(stem + '-matched') if placement == 'main' else Path(stem + '-placement-' + size)
plan = read(folder / 'plan.json')
outcome = read(folder / 'results.json')
raw = folder / 'observations.jsonl'
if placement == 'main':
    assert digest(raw) == outcome['observation_sha256']
    actors = plan['actors']['entry'][case]
    choose = lambda x: x['case'] == case and x['lane'] == 'entry'
else:
    assert digest(raw) == outcome['observations_sha256']
    actors = plan['actors']['entry/' + placement]
    choose = lambda x: x['boundary'] == 'entry' and x['placement'] == int(placement, 16)
census = read(Path(stem + '-placement-census.json'))[size + '/entry/' + placement]
out = Path(stem + '-large-entry-profile', placement)
timer = [x['time_ns'] for line in raw.read_text().splitlines() if choose(x:=json.loads(line))]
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
    if sampled[0][0] != orig[0][0]:
        # The sampler changes the size of executable text ahead of the
        # numerical helper. Relink its private probe with padding at the
        # same entry and helper addresses as the actual timed executable.
        gap = orig[0][0] - sampled[0][0]
        assert 0 < gap <= 4096 and gap % 4 == 0, (placement,role,gap)
        label = '_machsuite_profile_gap'
        source = Path(w['path'])
        assembly = (source/'placement.s').read_text() + (
            f".text\n.p2align 2\n.globl {label}\n{label}:\n.fill {gap//4}, 4, 0xd4200000\n"
        )
        (path/'placement.s').write_text(assembly)
        (path/'order.txt').write_text((source/'order.txt').read_text()+label+'\n')
        run([CLANG,'-arch','arm64','-c','placement.s','-o','placement.o'],path,'profile-pad-build')
        run([*read(source/'link.json'),'-C','link-arg=sampler.o','-C',f'link-arg=-Wl,-u,{label}'],
            path,'profile-pad-link')
        assert entry_address(path/'mech-entry') == w['entry_address']
        dump,sampled = instructions(path/'mech-entry',symbol)
    assert sampled[:len(object_code)]==orig[:len(object_code)], (
        placement,role,hex(sampled[0][0]),hex(orig[0][0])
    )
    assert [x[1] for x in sampled[:len(object_code)]]==[x[1] for x in object_code]
    assert sampled[0][0] == census['leaf'][role]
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
