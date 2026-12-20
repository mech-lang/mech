"""Test publication checks on independently generated coupled arrays."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
import tempfile

from scale_build import ports
from scale_run import check, h, read, sha
from test_staged_reductions import build


def coupled(rows, columns, count, mode):
    names = ['stock', 'reserve', 'returns', 'transit'][:count]
    kinds = f'[f64]:{rows},{columns}'
    signature = ', '.join(f'{name}<{kinds}>' for name in names)
    args = ', '.join(names)
    states = ['First', 'Second', 'Third', 'Fourth'][:count]
    result = ', '.join([kinds]*count)
    lines = [f'#Inventory({signature}, cycles<u64>) => <({result})>']
    lines += [f'  | :{phase}({signature}, left<u64>)' for phase in states]
    lines += [f'  | :Finish({signature}).',
              f'#Inventory({args}, cycles) -> :First({args}, cycles)']
    for i, (bank, phase) in enumerate(zip(names,states)):
        lines.append(f'  :{phase}({args}, left)')
        prefix = '    | left > 0u64' if i == 0 else '  '
        # Different directional transfers, with the old local balance
        # retained in every update. Each map has a different border.
        peer = names[i-1]
        edge, other = (('r == 1u64',f'{peer}[r - 1u64,c]') if i%2 == 0
                       else ('c == 1u64',f'{peer}[r,c - 1u64]'))
        if mode == 'future' and i == 1:
            edge, other = f'r >= {rows-1}u64', f'{peer}[r + 2u64,c]'
        if mode == 'aligned':
            edge, other = 'c == 1u64', f'{peer}[r,c - 1u64]'
        center = f'{bank}[r,c]'
        term = f'0.5 * {center} + 0.25 * {other}'
        if i == 0:
            if mode == 'erased':
                term = f'0.125 * {peer}[r,c] + 0.25 * {other}'
            elif mode == 'amplify':
                term = f'256.0 * {center} + 0.25 * {other}'
            elif mode == 'quotient':
                term = f'{other} / (1.0 + {center} * {center})'
        boundary = center
        if i == 0 and mode in ('ordinal','fixed','varying','corner'):
            boundary = dict(ordinal=f'{peer}[left]', fixed=f'{peer}[2u64,3u64]',
                            varying=f'{peer}[2u64,c]', corner=f'{peer}[r,{columns}u64]')[mode]
        selector = names.copy()
        selector[i] = 'updated'
        advance = 'left' if i+1<count else 'left - 1u64'
        lines += [prefix+' -> {',
                  f"      updated := [[(({edge})? | true => {boundary} | false => {term}) | r <- 1u64..={rows}u64]' | c <- 1u64..={columns}u64]",
                  f'    }} -> :{states[(i+1)%count]}({", ".join(selector)}, {advance})']
        if i == 0:
            lines.append(f'    | * -> :Finish({args})')
    result = ', '.join(names[::-1]) if mode == 'reverse' else args
    lines += [f'  :Finish({args}) => ({result}).',
              f'#Inventory({signature}, cycles<u64>)']
    return '\n'.join(lines)+'\n', names


def advance(states, rows, cols, times, mode):
    for left in range(times, 0, -1):
        for i, data in enumerate(states):
            peer = states[i-1]
            if i == 0 and mode in ('ordinal','fixed','varying','corner'):
                for c in range(cols):
                    index = dict(ordinal=((left-1)%rows)*cols+(left-1)//rows,
                                 fixed=cols+2, varying=cols+c, corner=cols-1)[mode]
                    data[c] = peer[index]
            vertical = mode != 'aligned' and i%2 == 0
            future = mode == 'future' and i == 1
            offset = 2*cols if future else -cols if vertical else -1
            for r in range(vertical, rows - 2*future):
                for c in range(not (vertical or future), cols):
                    at = r*cols+c
                    old, there = data[at], peer[at + offset]
                    if i == 0 and mode == 'erased':
                        data[at] = 0.125*peer[at]+0.25*there
                    elif i == 0 and mode == 'quotient':
                        data[at] = there/(1.0+old*old)
                    else:
                        scale = 256.0 if i == 0 and mode == 'amplify' else 0.5
                        data[at] = scale*old+0.25*there


def trial(args, folder, rows, cols, count, mode, admitted):
    folder.mkdir()
    source, names = coupled(rows,cols,count,mode)
    shapes = [f'{name}: [{rows} {cols}]' for name in names]
    apps = [build(cli,folder/tag,source,shapes)
            for tag,cli in [('before',args.before),('after',args.after)]]
    meta = read(apps[1].parent/'app.project/entry.metadata.json')
    phases = meta.get('numeric_phases',[])
    checked = [p['finite_banks_checked_at_publication'] for p in phases
               if 'finite_banks_checked_at_publication' in p]
    placements = [w['placement'] for p in phases for w in p.get('direct_private_maps',[])]
    print(rows,cols,count,mode,admitted,checked,placements,flush=True)
    if args.broadcast:
        check('fixed-windows' in placements, 'missing fixed window')
    elif args.caller:
        direct = meta.get('shadow_entry',{}).get('ordinary_entry',{}).get('direct_results')
        check(bool(direct)==admitted, ('caller placement',source))
        if direct:
            check(direct['shapes']==[[rows,cols]]*count and direct['cells']==rows*cols*count,
                  ('caller layout',direct))
    elif args.bands:
        selected = (placements.count('banded-fixed-windows'),
                    placements.count('deferred-fixed-windows'))
        check(selected == ((1,count-1) if admitted else (0,0)), ('band selection', source))
        if mode in ('transport', 'aligned', 'future', 'amplify'):
            check(checked == [count], ('missing persistent group', source))
    else:
        check(checked == ([count] if admitted else []), ('proof selection', source))
    apps_sha = list(map(sha,apps))
    check((apps_sha[0] != apps_sha[1]) == admitted,'unexpected executable change')
    record = dict(shape=[rows,cols], count=count, mode=mode, checked=checked,
                  apps=apps_sha, source=sha(folder/'after/experiment.mec'), checks=[])
    if args.bands:
        record['placements'] = placements
    if args.caller:
        record['direct'] = direct
    budget = next((p['rectangular_finite_budget'] for p in phases
                   if 'rectangular_finite_budget' in p), 0)
    record['budget'] = budget
    path = folder/'data'
    scenarios = [('empty',0), ('regular',3), ('signed',2), ('malformed',1), ('large',3)]
    if admitted and not (args.bands or args.caller or args.broadcast):
        scenarios += [('before',max(0,(budget-1)//count)), ('after',budget//count+2)]
    if admitted and mode == 'amplify':
        scenarios.append(('late-overflow',145))
    for variant, times in scenarios:
        states = [[((13*k+29*i)%101-50)/16 for k in range(rows*cols)] for i in range(count)]
        if variant == 'signed':
            states = [[-0.0 if (k+i)%2 else 0.0 for k in range(rows*cols)] for i in range(count)]
        if variant == 'large':
            states[0][cols+2] = 2.0**600
        def encode(name):
            if name == 'cycles':
                return f'{name} {times}\n'
            hgt = rows-int(variant == 'malformed' and name == names[0])
            values = states[names.index(name)][:hgt*cols]
            return f'{name} {hgt} {cols} '+' '.join(map(str,values))+'\n'
        path.write_text(''.join(map(encode,ports(meta))))
        def run(app, lane):
            return subprocess.run([app,path,lane,'0'],env=h['ENV'],capture_output=True)
        old = run(apps[0],'entry')
        for lane in ('entry','whole'):
            new = run(apps[1],lane)
            check((old.returncode,old.stdout)==(new.returncode,new.stdout),
                  (variant,lane,old.stderr[-200:],new.stderr[-200:]))
            if old.returncode:
                check(old.stderr == new.stderr,('failure origin',variant))
        if variant == 'malformed':
            check(old.returncode != 0,'accepted malformed bank')
        elif variant == 'late-overflow' and args.bands and old.returncode == 0:
            # A checked replay can return IEEE infinities. Require that the
            # input crossed the finite envelope as intended.
            check(b'inf' in old.stdout.lower(), 'overflow was not reached')
        elif variant != 'late-overflow':
            check(old.returncode==0,(variant,old.stderr[-250:]))
            advance(states,rows,cols,times,mode)
            words = iter(old.stdout.split())
            for values in (states[::-1] if mode == 'reverse' else states):
                check([int(next(words)),int(next(words))]==[rows,cols],'shape')
                check(all(struct.pack('d',v)==struct.pack('d',float(next(words)))
                          for v in values),(variant,'result bits'))
            check(next(words,None) is None,'trailing values')
        record['checks'].append(dict(variant=variant,steps=times,input=sha(path),
            status=old.returncode,output=hashlib.sha256(old.stdout).hexdigest()))
    return record


if __name__=='__main__':
    parser = argparse.ArgumentParser()
    for field in ('before','after','out'):
        parser.add_argument('--'+field,type=Path,required=True)
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument('--bands', action='store_true')
    selection.add_argument('--caller', action='store_true')
    selection.add_argument('--broadcast', action='store_true')
    args = parser.parse_args()
    cases = [(61,47,2,'transport',True),(49,53,3,'transport',True),
             (54,41,4,'transport',True),(59,50,2,'amplify',True),
             (51,59,2,'erased',False),(55,45,3,'quotient',False),
             (8,11,2,'transport',False)]
    if args.bands:
        # With an odd cycle the first transfer needs an old row that
        # the previous band already overwrote. A forward reference in
        # 'future' requires a new row that the next band has yet to write.
        cases = [(343,401,2,'transport',True),(407,217,3,'aligned',True),
                 (379,181,4,'transport',True),(381,233,3,'transport',False),
                 (409,331,2,'future',False),(59,50,2,'transport',False),
                 (433,311,2,'erased',False),(377,359,2,'amplify',True)]
    if args.caller:
        cases = [(17,23,3,'transport',True),(15,28,3,'reverse',True),
                 (24,31,3,'aligned',True),(19,27,3,'amplify',True),
                 (49,59,3,'aligned',False),(21,33,2,'aligned',False),
                 (17,31,4,'transport',False)]
    if args.broadcast:
        cases = [(r,c,n,mode,mode!='varying') for r,c,n in
                 ((13,17,2),(25,42,3),(18,67,4),(27,32,3))
                 for mode in ('ordinal','fixed','corner','varying')]
        cases += [(16,177,2,'ordinal',False),(14,59,3,'transport',False)]
    with tempfile.TemporaryDirectory() as d:
        h['write'](args.out,[trial(args,Path(d)/str(i),*case) for i,case in enumerate(cases)])
