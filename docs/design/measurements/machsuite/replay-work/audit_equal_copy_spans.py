"""Check the paired copy lanes and reconcile loop steps with exact measured workers."""
from pathlib import Path
import sys
from attribute_window import decode,loops
from audit_shared_right_lane_products import disassemble,machine_words
from audit_typed_fold_literals import verify
from recover_workers import digest,read,write

def inspect(stem,previous):
    out=Path(stem+"-proof")
    probes=read(Path(stem+"-probe-objects/results.json"))
    cases={case for case,v in probes.items() if v['changed']}
    assert len(probes)==30 and cases=={'merge/'+s for s in ('small','stock','large')},cases
    report={}
    for case in sorted(cases):
        files={'A':Path(previous+'-qualified',case,'original/entry.o'),'B':Path(stem+'-probe-objects',case,'entry.o')}
        row=dict(objects={r:digest(f) for r,f in files.items()},arithmetic={})
        assert row['objects']['B']==probes[case]['sha256']
        prior=read(Path('consecutive-origins-merge-profile/copy-schedule.json'))[case]
        assert prior['objects']==row['objects']['A']
        for role,file in files.items():
            asm=disassemble(file)
            (out/(case.replace('/','-')+'-'+role+'.asm')).write_text(asm)
            code=decode(asm); spans=loops(code)
            choices=[]
            for n in (1,2,4):
                [(a,b,h)]=[(lo,hi,h) for lo,hi,h in spans if h['str']==n and h['csel']==2*n and h['ldr']+h['ldur']==2*n and h['cbnz']==1]
                assert sum(h.values())==7*n+2 and h['cmp']==n
                choices.append((a,b))
            if role=='A':
                copies=prior['body']
            else:
                found=sorted([(a,b,h) for a,b,h in spans if h['ldp']==h['stp']==1 and h['ldr']==h['str']==1 and not h['csel'] and sum(h.values())<=20])
                assert len(found)==4,[(hex(a),h) for a,b,h in found]
                reached=0
                for (a,b,h),slot in zip(found,prior['sites'],strict=True):
                    body=[code[i] for i in range(a,b+4,4)]
                    assert all('[sp' not in args for op,args in body)
                    [load]=[args for op,args in body if op=='ldp']
                    [store]=[args for op,args in body if op=='stp']
                    assert load.split(', ')[:2]==store.split(', ')[1::-1]
                    [ld]=[args.split(', ')[0] for op,args in body if op=='ldr']
                    assert ld.startswith('q') and any(op=='str' and args.startswith(ld+',') for op,args in body)
                    assert body[-1][0] in ('b.lo','b.ne','cbnz'),body
                    reached+=len(body)*slot['turns']
                copies=[(a,b) for a,b,h in found]
            _,words=machine_words(asm)
            regions=copies+choices
            a,b=choices[-1]
            row['arithmetic'][role]=dict(first=a,last=b,instructions=(b-a)//4+1)
            row[role]=dict(object_sha256=digest(file),regions=regions,words={pc:words[pc] for a,b in regions for pc in range(a,b+4,4)})
        t=prior['turns'];assert reached<prior['instructions']
        row['traffic']=dict(cells=t*4,old_instructions=prior['instructions'],new_instructions=reached,before_pairs=2*t,after_pairs=t)
        print(case,row['traffic'],flush=True)
        report[case]=row
    write(out/'emitted.json',report)

stem,previous,*options=sys.argv[1:]
if options:verify(stem)
else:inspect(stem,previous)
