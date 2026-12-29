"""Check the dependency from flags to the next source pointer on every reached range width."""
from pathlib import Path
import sys
from attribute_window import decode,loops
from audit_shared_right_lane_products import disassemble,machine_words
from audit_typed_fold_literals import verify
from recover_workers import digest,read,write

def cursor_steps(code,start,end,h,role,n):
    body=[code[i] for i in range(start,end+4,4)]
    assert all('[sp' not in arg for _,arg in body)
    assert h['cmp']==h['sub']==h['ldr']==h['ldur']==h['str']==n
    assert h['add']==h['cbnz']==1 and h['csel']==2*n
    assert len(body)==7*n+2
    reads={args.split('[')[1].split(',')[0] for op,args in body if op=='ldur'}
    assert len(reads)==n
    writes=[]
    for ix,(op,arg) in enumerate(body):
        if op!='sub': continue
        out,hi,step=arg.split(', ')
        assert hi in reads
        if role=='A':
            assert out==hi and step.startswith('x')
            choices=[a for op,a in body[:ix] if op=='csel' and a.startswith(step+', ')]
            assert choices and 'xzr' in choices[-1]
        else:
            assert step=='#0x8'
            choices=[a.split(', ') for op,a in body[ix+1:] if op=='csel']
            assert any(c[0]==hi and set(c[1:3])=={hi,out} for c in choices), (out,hi,choices)
        writes.append(hi)
    assert set(writes)==reads
    return dict(first=start,last=end,ops=h,instructions=sum(h.values()),cursor_inputs=sorted(reads),
                dependent_subtractions=n if role=='A' else 0)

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
        prior=read(Path('four-complete-ranges-proof/emitted.json'))[case]
        assert prior['objects']['B']==row['objects']['A']
        for role,file in files.items():
            asm=disassemble(file)
            (out/(case.replace('/','-')+'-'+role+'.asm')).write_text(asm)
            code=decode(asm);spans=loops(code); groups={}
            for n in (1,2,4):
                [(a,b,h)]=[(lo,hi,h) for lo,hi,h in spans if h['str']==n and h['csel']==2*n and h['ldr']+h['ldur']==2*n and h['cbnz']==1]
                groups[n]=cursor_steps(code,a,b,h,role,n)
            _,words=machine_words(asm)
            ranges=[(g['first'],g['last']) for g in groups.values()]
            row['arithmetic'][role]=groups[4]
            row[role]=dict(object_sha256=digest(file),regions=ranges,groups=groups,
                        words={pc:words[pc] for a,b in ranges for pc in range(a,b+4,4)})
        n=prior['traffic']['n']
        places={1:0,2:0,4:0}
        for r in prior['traffic']['details']:
            for lanes,k in [(1,'single'),(2,'pairs'),(4,'four')]:places[lanes]+=r[k]*r['width']*2
        total=sum(k*m for k,m in places.items())
        assert total==n*len(prior['traffic']['details'])
        row['traffic']=dict(n=n,iterations=places,cells=total,old_dependent_subtractions=total,new_dependent_subtractions=0)
        print(case,places,total,flush=True)
        report[case]=row
    write(out/'emitted.json',report)

stem,previous,*options=sys.argv[1:]
if options:verify(stem)
else:inspect(stem,previous)
