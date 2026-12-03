"""Count the actual four-row numerical work and left loads in both dense product tiles."""
from collections import Counter
import re
import runpy
from common import *

api=runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))
arms={'A':read(BASE),'B':read(HERE/'qualified/arm/arm.json')}
report={}
for role,arm in arms.items():
    report[role]={}
    for case, expected in (('2mm',1656),('3mm',2568)):
        records=arm['inventory']['cases'][case]
        assert records['original']['object']['sha256']==records['decoded']['object']['sha256']
        obj=valid(records['original']['object'])
        asm=subprocess.check_output(['xcrun','llvm-objdump','-d',obj],text=True)
        (HERE/f'{role}-{case}.asm').write_text(asm)
        code=api['disassemble'](obj)
        probes={}
        matches=[]
        for tail,inst in code.items():
            if inst['op'] != 'b':
                continue
            if not (to:=re.search(r'0x([0-9a-f]+) <_mech_compact_f64_products(?:\+[^>]*)?>',inst['args'])):
                continue
            header=int(to[1],16)
            if code[header]['op']!='cmp' or code[header+4]['op'] not in ('b.lo','b.hs'):
                continue
            guard=code[header+4]
            start=(int(re.search(r'0x([0-9a-f]+)',guard['args'])[1],16)
                   if guard['op']=='b.lo' else header+8)
            if not 0 < tail-start < 400:
                continue
            body=[code[header],guard,*[code[pc] for pc in range(start,tail+1,4)]]
            ops=Counter(v['op'] for v in body)
            if ops['fmul.2d'] != ops['fadd.2d'] or ops['fmul.2d'] not in (4,8):
                continue
            columns = ops['fmul.2d']//2
            if sum(n for op,n in ops.items() if op.startswith(('b','cb','tb'))) != 2:
                continue
            loads=Counter()
            for operation in body:
                op,args=operation['op'],operation['args']
                if op in ('ldr','ldur','ldp'):
                    for reg in args.split('[')[0].split(','):
                        if (kind:=re.fullmatch(r'(q|d|x)\d+',reg.strip())):
                            loads[kind[1]]+=1
                elif op=='ld1r.2d':
                    loads['broadcast']+=1
            if loads['q']!=columns//2 or loads['broadcast']+loads['d'] != 4:
                raise AssertionError((role,case,body,loads))
            probe=next(pc for pc in range(start,tail+1,4) if code[pc]['op']=='fmul.2d')
            probes[probe]='four-row-term'
            matches.append({'start':start,'end':tail,'probe':probe,'instructions':len(body),
                            'branches':2,'columns':columns,'operations':dict(ops),'loaded_registers':dict(loads)})
        wide=(role=='B' and case=='3mm')
        assert len(matches)==(6 if wide else 2 if case=='2mm' else 3),(role,case,matches)
        assert sum(body['columns']==4 for body in matches)==(3 if wide else 0)
        counts=api['run_counts'](obj.parent,HERE/'counted'/role/case,'mech_compact_f64_products',probes)
        reached={p['object_offset']:p['hits_per_call'] for p in counts['sites']}
        total=branches=matrix_loads=weighted_terms=0
        for body in matches:
            iterations=reached[body['probe']]
            body['iterations']=iterations
            weighted_terms+=iterations*(body['columns']//2)
            total+=body['instructions']*iterations
            branches+=body['branches']*iterations
            matrix_loads+=4*iterations
        assert weighted_terms==expected,(role,case,reached,weighted_terms,expected)
        report[role][case]={'object_sha256':sha(obj),'same_original_and_decoded':True,
            'equivalent_four_row_two_column_terms':weighted_terms,'body_instructions':total,
            'body_branches':branches,'left_8_byte_loads':matrix_loads,'loops':matches}
        print(role,case,total,branches,reached,flush=True)
write(HERE/'physical.json',report)
