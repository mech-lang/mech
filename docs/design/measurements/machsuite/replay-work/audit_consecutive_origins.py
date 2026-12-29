"""Bind both ordered reduction paths to the measured binary and verify their operations."""
from pathlib import Path
import sys
from attribute_window import decode,loops
from audit_shared_right_lane_products import disassemble,machine_words
from audit_typed_fold_literals import verify
from recover_workers import digest,read,write

def inspect(stem,previous):
    proof=Path(stem+'-proof')
    proof.mkdir(exist_ok=True)
    changes=read(Path(stem+'-probe-objects/results.json'))
    cases={k for k,v in changes.items() if v['changed']}
    assert cases=={'md-grid/'+size for size in ('small','stock','large')}
    census=read(Path('register-spans-origin-width-census.json'))
    facts={}
    for case in sorted(cases):
        files={'A': Path(previous+'-qualified',case,'original/entry.o'), 'B':Path(stem+'-probe-objects',case,'entry.o')}
        item=dict(objects={role:digest(f) for role,f in files.items()}, arithmetic={}, schedule=census[case])
        assert changes[case]['sha256']==item['objects']['B']
        assert census[case]['object_sha256']==item['objects']['A']
        for role,f in files.items():
            asm=disassemble(f)
            (proof/(case.replace('/','-')+'-'+role+'.asm')).write_text(asm)
            code=decode(asm)
            _,words=machine_words(asm)
            regions=[]
            for width in range(1,2+(role=='B')):
                lo,hi,ops=min(((l,h,hist) for l,h,hist in loops(code) if hist['fdiv.2d']==width and hist['fcmeq.2d']==width
                        and hist['fadd.2d']==5*width),key=lambda x:x[1]-x[0])
                assert all(ops[op]==n*width for op,n in [('fsub.2d',4),('fmul.2d',11),('fadd.2d',5),('fdiv.2d',1)])
                assert ops['mov.d']==ops['umaxp.4s']==1
                # The first inspection identified additional q-register loads.
                # Keep exact byte and instruction checks, separating them from
                # the indexed d-register reads of the neighbor stream.
                touched=[(op,args) for i in range(lo,hi+4,4) for op,args in [code[i]] if op.startswith(('ld','st')) or '[sp' in args]
                stream=[args for op,args in touched if op=='ldr' and args.startswith('d') and '[sp' not in args]
                extra=[args for op,args in touched if op=='ldr' and args.startswith('q') and '[sp' in args]
                assert len(stream)==3 and len(extra)==(0 if width==1 else 6+int(case.endswith('/large')))
                assert len(stream)+len(extra)==len(touched)==ops['ldr']
                assert sum(ops.values())==(34 if width==1 else 65)
                assert ops['dup.2d']==3 and not ops['cset'] and not ops['uxtb']
                regions.append([lo,hi])
                if width==1:
                    item[role]=dict(object_sha256=digest(f),single=ops,regions=regions)
                if width==2:
                    assert ops['orr.16b']==1
                    assert sum(ops.values()) < 2*sum(item['A']['single'].values())
                    item[role]['double']=ops
                    item[role]['reloads']=extra
                    item[role]['stack_bytes_for_unmixed_groups']=16*len(extra)*census[case]['after']['unmixed_4']
            first=next(i for i in range(lo,hi+4,4) if code[i][0]=='fdiv.2d')
            item['arithmetic'][role]=dict(first=first,last=hi,instructions=sum(ops.values()))
            item[role]['words']={pc:words[pc] for start,end in regions for pc in range(start,end+4,4)}
        print(case,'per two origin pairs',2*sum(item['A']['single'].values()),sum(item['B']['double'].values()),'retained single',sum(item['B']['single'].values()))
        facts[case]=item
    write(proof/'emitted.json',facts)

stem,previous,*options=sys.argv[1:]
if options: verify(stem)
else: inspect(stem,previous)
