"""Count reached memory instructions in the exact scored projection Objects."""
import re
from runpy import run_path
from common import *

probe = run_path(str(SCRATCH/'retained-projection-pair/count-native.py'))
roots = {'A': BASE.parent.parent/'entry', 'B': HERE/'candidate/entry'}
forms = ('original','decoded')
results = {role:{} for role in roots}
for role, root in roots.items():
    for form in forms:
        source = root/'gramschmidt'/form
        obj = source/'entry.o'
        phase, = read(source/'entry.metadata.json')['numeric_phases']
        assert phase['projection_seed']['validates_residual']
        assert ('destination_ordered_projection' in phase)==(role=='B')
        symbol = phase['symbol']
        start = probe['MACH']['symbol'](HERE,obj,symbol)
        end = start + phase['code_bytes']
        ops = probe['disassemble'](obj)
        selected = {}
        for pc, inst in ops.items():
            if not start <= pc < end:
                continue
            op,args = inst['op'], inst['args']
            if op in {'ldp','ldr','ldur','stp','str','stur'} and re.match('[dq]\\d+,',args) and '[' in args:
                location = 'sp' if '[sp' in args else 'address register'
                width = 'scalar' if args.startswith('d') else 'vector'
                action = 'loads' if op.startswith('l') else 'stores'
                selected[pc] = f'{location} {width} {action}'
            elif op in {'fmul','fmul.2d','fmul.d','fadd','fadd.2d','fdiv','fdiv.2d','fsub','fsub.2d','fsqrt'}:
                selected[pc] = op
        out = HERE/'reach'/role/form
        trace = probe['run_counts'](source,out,symbol,selected)
        asm = subprocess.check_output(['xcrun','llvm-objdump','-d','--disassemble-symbols=_'+symbol,obj])
        (out/'phase.asm').write_bytes(asm)
        counts, inner = {},{}
        for site in trace['sites']:
            op, group, hits = site['op'],site['group'],site['hits_per_call']
            count = hits * (2 if op in {'ldp','stp'} else 1)
            counts[group] = counts.get(group,0) + count
            # With 15 destination pairs, 0+2+...+28 prior pivots run the
            # resident body 210 times. The diagonal path runs once per pair.
            if role == 'B' and hits == 210:
                inner[group] = inner.get(group,0) + count
        result = {'object_sha256':sha(obj),'trace_sha256':sha(out/'counts.json'),
                  'liveout_sha256':trace['full_output_sha256'],'counts':counts,
                  'new_inner_loop_counts':inner,'code_bytes':phase['code_bytes'],'stack_bytes':phase['stack_bytes']}
        results[role][form] = result
        print(role,form,result,flush=True)
assert len({result['liveout_sha256'] for group in results.values() for result in group.values()})==1
for role in roots:
    assert results[role]['original']['counts']==results[role]['decoded']['counts']
for form in forms:
    assert results['B'][form]['new_inner_loop_counts'].get('fadd.2d') == 4200
write(HERE/'physical-work.json',results)
