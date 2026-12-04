"""Count the reached bound checks and ordered arithmetic in the exact phase."""
from collections import Counter
import runpy
from common import *

api=runpy.run_path(str(HERE/'count-native.py'))
arms=dict(zip("AB",map(read,(BASE,HERE/'qualified/arm/arm.json'))))
case="cholesky"

def signature(arm, name, form):
    item=arm["inventory"]["cases"][name][form]
    whole=arm["boundary_workers"]["cases"][name][form]["whole"]
    assert sha(whole["argv"][0])==whole["sha256"]
    return [sha(valid(item["object"])),sha(valid(item["worker"])),whole["sha256"]]

protected={}
for name in ('bicg','mvt','durbin'):
    protected[name]={}
    for form in ('original','decoded'):
        a,b=(signature(arm,name,form) for arm in arms.values())
        assert a==b,(name,form,a,b)
        protected[name][form]=a
report={}
for role,arm in arms.items():
    report[role]={}
    for form, item in arm['inventory']['cases'][case].items():
        obj=valid(item['object'])
        phase,=read(valid(item['metadata']))['numeric_phases']
        symbol=phase['symbol']
        start=api['MACH']['symbol'](obj.parent,str(obj),symbol)
        code=api['disassemble'](obj)
        groups={}
        for addr,x in code.items():
            if not start<=addr<start+phase['code_bytes']:
                continue
            op=x['op']
            if op in ("cmp","cmn","ccmp","tst","subs","cset","fmul","fmul.2d","fadd","fadd.2d","fdiv","fsqrt"):
                groups[addr]=op
        probe=HERE/'census'/role/form
        receipt=api['run_counts'](obj.parent,probe,symbol,groups)
        totals=Counter()
        for s in receipt['sites']:
            totals[s['group']]+=s['hits_per_call']
        report[role][form]={
            "object_sha256":sha(obj),"code_bytes":phase['code_bytes'],"stack_bytes":phase['stack_bytes'],
            "reached_ops":totals,"probe_sha256":sha(probe/'counts.json'),
        }
        print(role,form,totals,flush=True)
for form in ('original','decoded'):
    a,b=(report[r][form]['reached_ops'] for r in "AB")
    for op in ("fmul","fmul.2d","fadd","fadd.2d","fdiv","fsqrt"):
        assert a[op]==b[op],(form,op,a[op],b[op])
    classes=("cmp","cmn","ccmp","tst","subs","cset")
    assert sum(b[op] for op in classes)<sum(a[op] for op in classes), (form,a,b)
write(HERE/'cholesky-inherited-row-limit-physical.json',{
    "eligible_for_timing":True,"original_and_decoded_counts":report,
    "protected":protected,"edge_qualification_sha256":sha(HERE/'edge/qualification.json'),
    "source_patch_sha256":sha(HERE/'source.patch'),
})
