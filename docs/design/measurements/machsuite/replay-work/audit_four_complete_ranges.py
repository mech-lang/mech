"""Bind the reached range groups, load/store counts and progress to exact machine code."""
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
        for role,file in files.items():
            asm=disassemble(file)
            (out/(case.replace('/','-')+'-'+role+'.asm')).write_text(asm)
            code=decode(asm)
            spans=loops(code)
            def select(n):
                return [(lo,hi,h) for lo,hi,h in spans if h['str']==n and h['csel']==2*n and h['ldr']+h['ldur']==2*n and h['cbnz']==1]
            [single]=select(1)
            [paired]=select(2)
            wide=select(4)
            assert len(wide)==int(role=='B'),wide
            short=[(lo,hi,h) for lo,hi,h in spans if h['ldp'] in (1,2) and h['stp']==h['ldp']*2 and h['csel']>=2]
            assert len(short)==2,short
            regions=[(a,b) for a,b,_ in [single,paired,*wide,*short]]
            start,stop,hist=wide[0] if wide else paired
            arith=dict(first=start,last=stop,instructions=sum(hist.values()),ops=hist,
                       stack=sum('[sp' in code[i][1] for i in range(start,stop+1,4)))
            assert arith['stack']==0 and sum(paired[2].values())==16,arith
            assert not wide or not any('[sp' in code[i][1] for i in range(start,stop+1,4))
            _,words=machine_words(asm)
            row['arithmetic'][role]=arith
            row[role]=dict(object_sha256=digest(file),regions=regions,ops=paired[2],single=single[2],short=[h for _,_,h in short],
                      words={pc:words[pc] for a,b in regions for pc in range(a,b+4,4)})
        census=read(Path('register-spans-merge-profile/four-range-census.json'))[case]
        assert census['worker']==row['objects']['A']
        assert row['A']['ops']==row['B']['ops'] and row['A']['single']==row['B']['single']
        assert row['arithmetic']['B']['instructions']<2*row['arithmetic']['A']['instructions']
        row['traffic']={**census,'old_loop_instructions':census['old_backedges']*row['arithmetic']['A']['instructions'],
                           'new_loop_instructions':census['new_backedges']*row['arithmetic']['B']['instructions']}
        print(case,row['arithmetic'],census['old_backedges'],census['new_backedges'],flush=True)
        report[case]=row
    write(out/'emitted.json',report)

stem,previous,*options=sys.argv[1:]
if options:verify(stem)
else:inspect(stem,previous)
