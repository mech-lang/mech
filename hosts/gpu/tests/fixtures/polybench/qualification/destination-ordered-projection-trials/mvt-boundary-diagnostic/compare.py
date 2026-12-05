"""Measure the ceiling for removing binding or cleanup work from the accepted MVT call."""
from itertools import permutations
from pathlib import Path
from random import Random
from statistics import median
from runpy import run_path
import hashlib
import json
import os
import shutil
import subprocess

here=Path(__file__).resolve().parent
scratch=here.parent
plan_file=scratch/'inline-projection-output-group-suite/assembled/plan.json'
plan=json.loads(plan_file.read_bytes())
actors=plan['actors']['whole']['mvt']
assert actors['A']['sha256']==actors['B']['sha256']


def sha(path):
    with Path(path).open('rb') as file:
        return hashlib.file_digest(file,'sha256').hexdigest()


def write(name, data):
    (here/name).write_text(json.dumps(data,indent=2,allow_nan=False)+'\n')


baseline=Path(actors['B']['argv'][0])
control=Path(actors['C']['argv'][0])
assert sha(baseline)==actors['B']['sha256'] and sha(control)==actors['C']['sha256']
receipt=json.loads((baseline.parent/'qualification.json').read_bytes())
assert sha(baseline.parent/'entry.o')==receipt['object_sha256']
assert sha(baseline)==receipt['worker_sha256']
mach=run_path(str(scratch/'inline-projection-output-group/verify-baseline-relink.py'))
image=mach['image']
arm=json.loads(Path(plan['arms']['B']['path']).read_bytes())
meta_path=Path(arm['inventory']['cases']['mvt']['original']['metadata']['path'])


def replace(text, old, new):
    assert text.count(old)==1,old
    return text.replace(old,new)


def diagnostic(name):
    folder=here/name
    if (folder/'diagnostic').is_file():
        assert sha(folder/'entry.o')==receipt['object_sha256']
        return folder/'diagnostic'
    shutil.copytree(baseline.parent,folder)
    source=folder/'automatic.rs'
    text=source.read_text()
    if name=='bound':
        text=replace(text,'''    let start = timed.then(Instant::now);
    let (input, mut output, mut storage) = allocations.track(|| {
        (
            current_packet(bindings),
            [u64::MAX; OUTPUT_WORDS],
            OwnerStorage::default(),
        )
    });''','''    let input = black_box(current_packet(bindings));
    let start = timed.then(Instant::now);
    let (mut output, mut storage) = allocations.track(|| {
        ([u64::MAX; OUTPUT_WORDS], OwnerStorage::default())
    });''')
    elif name=='no-release-clock':
        text=replace(text,'''    let cleanup_start = timed.then(Instant::now);''','''    let cleanup_start = None;''') if text.count('    let cleanup_start = timed.then(Instant::now);')==1 else text
        start=text.index('fn whole(')
        stop=text.index('#[cfg(direct_output)]\nfn raw',start)
        fragment=text[start:stop]
        if 'let cleanup_start = None;' not in fragment:
            fragment=replace(fragment,'let cleanup_start = timed.then(Instant::now);','let cleanup_start = None;')
        text=text[:start]+fragment+text[stop:]
    else:
        assert name=='unmodified-relink'
    source.write_text(text)
    assert sha(folder/'entry.o')==receipt['object_sha256']
    link=receipt['link']
    assert link[-2:]==['-o','worker']
    out=folder/'diagnostic'
    subprocess.run([*link[:-1],out.name],cwd=folder,check=True)
    return out


workers={'A':baseline,'U':diagnostic('unmodified-relink'),'P':diagnostic('bound'),
         'R':diagnostic('no-release-clock'),'C':control}
relink=mach['compare'](baseline,workers['U'])
assert not relink['changed'], relink['changed']
write('relink.json',relink)


def symbol(path):
    return next(int(line.split()[0],16) for line in subprocess.check_output(['nm','-n',path],text=True).splitlines()
                if line.endswith(' _mech_compact_closed_v2'))


object_start=symbol(baseline.parent/'entry.o')
relocations={}
for line in subprocess.check_output(['xcrun','llvm-objdump','--macho','-r',baseline.parent/'entry.o'],text=True).splitlines():
    fields=line.split()
    if not fields or len(fields[0])!=8 or any(c not in '0123456789abcdef' for c in fields[0]):
        continue
    instruction=int(fields[0],16)-object_start
    if instruction>=0:
        relocations[instruction]={'GOTLDPOF':0xffc003ff,'GOTLDP':0x9f00001f,'BR26':0xfc000000}[
            next(kind for kind in ('GOTLDPOF','GOTLDP','BR26') if kind in line)]


def entry_code(path):
    text=Path(path).read_bytes()
    start=symbol(path)
    va,size,offset,*_=image(path)['loaded_sections']['__TEXT/__text']
    mvt_meta=json.loads(meta_path.read_bytes())
    count=mvt_meta['code_bytes']
    assert va<=start and start+count<=va+size
    body=text[offset+start-va:offset+start-va+count]
    return [int.from_bytes(body[i:i+4],'little') & relocations.get(i,0xffffffff) for i in range(0,len(body),4)]


entry={role:hashlib.sha256(bytes().join(word.to_bytes(4,'little') for word in entry_code(path))).hexdigest()
       for role,path in workers.items() if role!='C'}
assert len(set(entry.values()))==1,entry
write('actors.json',{'plan_sha256':sha(plan_file),'object':receipt['object_sha256'],'entry_relocation_masks':relocations,
                    'worker':{role:{'path':str(path),'sha256':sha(path),'entry_bytes_with_object_relocations_masked_sha256':entry.get(role)}
                              for role,path in workers.items()}})
env={key:value for key,value in os.environ.items() if not key.startswith(('MECH_','DYLD_','LD_'))}


def execute(role,timed):
    actor=workers[role]
    args=(actors['C']['argv'][1:] if timed else ['check']) if role=='C' else ['whole','sample' if timed else 'check']
    output=subprocess.check_output([actor,*args],env=env,text=True)
    live=[line for line in output.splitlines() if not line.startswith('sample ')]
    assert 'call actual 0 0' in live and 'call warm 0 0' in live
    assert sum(line.startswith('word ') for line in live)==160
    if not timed:
        return live
    assert live==expected[role]
    seconds,=[float(line.split()[1]) for line in output.splitlines() if line.startswith('sample ')]
    assert seconds>0
    return seconds


expected={role:execute(role,False) for role in workers}
assert expected['A']==expected['U']==expected['P']==expected['R']
rng=Random('matched-mvt-clock-ceiling')
# Balance the four measured actors in every epoch. The unmodified relink
# verifies the mapped sections and cold qualification of the reference executable.
orders=[]
for _ in range(3):
    epoch=list(permutations('APRC'))
    rng.shuffle(epoch)
    orders.extend(epoch)
write('schedule.json',orders)
rows=[]
with (here/'observations.jsonl').open('x') as log:
    for number,order in enumerate(orders):
        record={role:execute(role,True) for role in order}
        rows.append(record)
        print(json.dumps({'block':number,'roles':order,'seconds':record}),file=log,flush=True)


def estimate(records):
    a,p,r,c=(median(row[role] for row in records) for role in 'APRC')
    return {'complete':a/c,'binding_outside_clock':p/c,'cleanup_outside_clock':r/c,
            'binding_ratio_reduction':(a-p)/c,'cleanup_ratio_reduction':(a-r)/c}


point=estimate(rows)
trials=[estimate([rows[i] for start in (0,24,48) for i in rng.choices(range(start,start+24),k=24)])
        for _ in range(6000)]
report={name:{'ratio':value,'paired95':[sorted(trial[name] for trial in trials)[at] for at in (149,5849)]}
        for name,value in point.items()}
write('attribution.json',report)
print(json.dumps(report,indent=2))
