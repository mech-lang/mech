from count_miss_intervals import trace
"""Bind both ordered reduction paths to the measured binary and verify their operations."""
from pathlib import Path
from census_origin_transitions import fixture, path
import sys
from attribute_window import decode,loops
from audit_shared_right_lane_products import disassemble,machine_words
from audit_typed_fold_literals import verify
from recover_workers import digest,read,write

from census_mixed_origins import count
from count_schedule_admission import inspect as admission
import re
from collections import Counter
def target(args):
 q = re.search(r'\+0x([0-9a-f]+)>',args)
 return int(q[1],16) if q else None
def reach(code,start,blocked):
 seen=set(); work=[start]
 while work:
  p=work.pop()
  if p in seen or p in blocked or p not in code:continue
  seen.add(p)
  op,operands=code[p]
  if op in ('b','cbnz','cbz','tbnz','tbz') or op.startswith('b.'):
   dst=target(operands)
   if dst is not None:work.append(dst)
  if not (op.startswith('ret') or op in ('b','br','brk')):work.append(p+4)
 return seen

def cold_only(code,lo,hi):
 [(q,dst)]=[(p,target(code[p][1])) for p in range(lo,hi,4) if code[p][0] in ('cbz','cbnz','tbz','tbnz')]
 assert code[q][0]=='cbnz'
 return reach(code,dst,{lo})-reach(code,q+4,{lo})
def inspect(stem,previous):
    proof=Path(stem+'-proof')
    proof.mkdir(exist_ok=True)
    changes=read(Path(stem+'-probe-objects/results.json'))
    cases={k for k,v in changes.items() if v['changed']}
    assert cases=={'md-grid/'+size for size in ('small','stock','large')}
    census=read(Path('consecutive-origins-overlap-census.json'))
    prior=read(Path(previous+"-probe-objects/results.json"))
    for k, item in census.items():
        old=digest(Path(previous+'-qualified',k,'original/entry.o'))
        assert old==prior[k]["sha256"]
        item["before"]=item["after"]
        item['object']=old
    facts={}
    for case in sorted(cases):
        files={'A': Path(previous+'-qualified',case,'original/entry.o'), 'B':Path(stem+'-probe-objects',case,'entry.o')}
        item=dict(objects={role:digest(f) for role,f in files.items()}, arithmetic={}, schedule=census[case])
        assert changes[case]['sha256']==item['objects']['B']
        assert census[case]['object']==item['objects']['A']
        previous_trace=trace(decode(disassemble(files["A"])),case)
        item["costs"]=dict(scratch=0)
        item["mixed"]=count(case)
        c=item["mixed"];n=c["first_decides_both"]
        assert n==c["pairs_with_2"]>0 and c["pairs_with_0"]==0
        assert c["old_scalar_updates"]-2*n==c["pairs_with_1"]>0
        for role,f in files.items():
            asm=disassemble(f)
            (proof/(case.replace('/','-')+'-'+role+'.asm')).write_text(asm)
            code=decode(asm)
            _,words=machine_words(asm)
            regions=[]
            for width in (1,2):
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
                assert len(stream)==3
                pointers=[a for op,a in touched if op=='ldr' and a.startswith('x') and '[sp' in a]
                assert len(pointers)<=(3 if width==1 else 1)
                assert len(stream)+len(extra)+len(pointers)==len(touched)==ops['ldr']
                for load in pointers:
                    reg=load.split(',')[0]
                    assert any('['+reg+', ' in a for a in stream),load
                assert all('lsl #3' in a for a in stream)
                if width==1: assert not extra
                assert ops['dup.2d']==3 and not ops['cset'] and not ops['uxtb']
                regions.append([lo,hi])
                if width==1:
                    item[role]=dict(object_sha256=digest(f),single=ops,regions=regions,short_pointer_reloads=pointers)
                if width==2:
                    assert ops['orr.16b']==1
                    item[role]["continuation"]=path(code)
                    item[role]["visits"]=fixture(case)["common_continuations"]
                    assert sum(ops.values())<=2*sum(item["A"]["single"].values())+4
                    item[role]['double']=ops
                    item[role]['reloads']=extra
                    item[role]['stack_bytes_for_unmixed_groups']=16*len(extra)*census[case]['before' if role=='A' else 'after']['unmixed_4']
            cold=cold_only(code,lo,hi)
            ops_cold=Counter(code[p][0] for p in cold)
            assert ops_cold["fdiv"]==4
            assert ops_cold["fdiv.2d"]==2,ops_cold
            if role=='B':
                assert ops_cold["fmul.2d"]==22 and ops_cold["fadd.2d"]==10
                assert ops_cold["umaxp.4s"]==2
            item[role]['mixed_ops']=ops_cold
            item[role]['scalar_mixed_updates']=c['old_scalar_updates']-2*n
            item[role]['vector_mixed_updates']=n
            print(case,role,'scalar updates',item[role]['scalar_mixed_updates'],'packed updates',item[role]['vector_mixed_updates'])
            first=next(i for i in range(lo,hi+4,4) if code[i][0]=='fdiv.2d')
            item['arithmetic'][role]=dict(first=first,last=hi,instructions=sum(ops.values()))
            item[role]['words']={pc:words[pc] for start,end in regions for pc in range(start,end+4,4)}
            item[role]["words"].update({pc:words[pc] for pc in cold})
            region=admission(code,case)
            item[role]['descriptor_checks']=region
            assert not region['proof_in_origin_loop'] and region['end'] < region['origin_loop'][0]
            assert all(pc<region['origin_loop'][0] or pc>region['origin_loop'][1] for pc in region['limit_sites'])
            data=read(f.parent/"entry.metadata.json")
            [p]=[t for t in data['ordered_float_range_folds'] if t['clipped_rank']==3]
            assert p['ordered_range_schedule_capacity']==27 and p['streams']==3
            item[role].update(scratch=p['packed_neighbor_span_bytes'] or 0,stack=data['stack_bytes'],code=data['code_bytes'])
            t=trace(code,case)
            assert t['on_miss']==previous_trace['on_miss'] and t['starts']==previous_trace['starts'] and t['builds']==previous_trace['builds']
            item[role]['clipping']=t
            start=region['origin_loop'][0]
            checks=[i for i in range(start,t['hit_test'],4) if code[i][0]=='b.lo']
            item[role]['fixed_branches']=len(checks)
            print(case,role,'fixed index guards',len(checks),[hex(pc)for pc in checks],flush=True)
            assert len(checks)==(3 if role=='A' else 0)
            item[role]['words'].update({pc:words[pc] for pc in range(start,t['hit_test']+4,4)})
            visits=census[case]['after']['unmixed_2']+2*census[case]['after']['groups_2']
            assert c['mixed']*4-c['guard_lanes']==4*census[case]['after']['groups_2']
            item[role]['short_visits']=visits
            item[role]['pointer_reads']=len(item[role]['short_pointer_reloads'])*visits
            assert item[role]['scratch']==(item['costs']['scratch'] if role=='A' else 0)
            if role=='B' and item['costs']['scratch']:
                assert item['A']['stack']-item['B']['stack']>6000 and item['B']['code']<item['A']['code']
            print(case,role,'clipping',t['evaluations'],hex(t['hit_test']),hex(t['miss']),[hex(q)for q in t['picks']])
            item[role]['words'].update({pc:words[pc] for pc in range(min(*t['picks'],t['hit_test'])-4,t['ready'],4)})
            item[role]['words'].update({pc:words[pc] for pc in range(region['start'],region['end']+4,4)})
            print(case,role,"descriptor checks",region['proof_visits'],hex(region['start']),hex(region['end']),"origin loop",hex(region['origin_loop'][0]))
            edge=item[role]["continuation"]
            item[role]["words"].update({pc:words[pc] for pc in edge["steps"]})
            print(case,role,"range transitions",item[role]["visits"],"instructions",edge["instructions"],"stack bytes",edge["vector_stack_bytes"],"body stack loads",len(extra))
        print(case,'per two origin pairs' ,sum(item['A']['double'].values()),sum(item['B']['double'].values()),'retained single',sum(item['B']['single'].values()))
        facts[case]=item
    assert all(row["B"]["scalar_mixed_updates"]+2*row["B"]["vector_mixed_updates"]==row["mixed"]["old_scalar_updates"] for row in facts.values())
    write(proof/'emitted.json',facts)

stem,previous,*options=sys.argv[1:]
if options: verify(stem)
else: inspect(stem,previous)
