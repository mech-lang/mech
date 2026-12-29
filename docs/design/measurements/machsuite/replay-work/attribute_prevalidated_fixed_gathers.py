"""Audit the admitted fixed-key scan and the linked ordered row leaves."""
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

parent, stem = sys.argv[1:3]
timed = '--timed' in sys.argv
changes = read(Path(stem+'-probe-objects/results.json'))
cases = {'ellpack/'+size for size in ('small','stock','large')}
assert len(changes)==30 and {k for k,r in changes.items() if r['changed']}==cases


def capture(path, symbol):
    listing = subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_'+symbol,path],text=True)
    raw = re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+',listing)
    return listing, int(raw[0][0],16), [v for _,v in raw]


def target(args, base):
    return int(args.split('<')[0].strip().rsplit(' ',1)[-1],16)-base


def inspect(case, folder, evidence, role):
    obj = folder/'entry.o'
    meta = read(folder/'entry.metadata.json')
    [fold] = meta['ordered_gather_folds']
    sym = subprocess.check_output([Path(OBJDUMP).with_name('llvm-nm'),'-n',obj],text=True)
    [symbol] = re.findall(r'(?m)^[a-f0-9]+ [tT] _(\.Lfn\d+)$',sym)
    listing, base, words = capture(obj, symbol)
    (evidence/(role+'-object.asm')).write_text(listing)
    parsed = decode(listing)
    [error] = [pc for pc,(op,args) in parsed.items()
               if op=='mov' and bool(re.match(r'[xw]0, #0x1\s',args))]
    assert any(op.startswith('ret') for pc,(op,_) in parsed.items() if error<pc<error+80)

    def declines(pc):
        for _ in range(3):
            if pc==error:
                return True
            op,args = parsed.get(pc,('', ''))
            if op!='b':
                return False
            pc = target(args,base)
        raise AssertionError('Too many trampolines')

    branches = [pc for pc,(op,args) in parsed.items()
                if op.startswith(('b.','cb','tb')) and declines(target(args,base))]
    scan = None
    if role=='B':
        [(head,back,ops)] = [(a,b,c) for a,b,c in loops(parsed) if c['cmhs.2d']==8]
        assert ops['ldp']==4 and ops['orr.16b']==8 and ops['cmhs.2d']==8
        assert all(args.startswith('q') and '[sp' not in args for pc,(op,args) in parsed.items()
                   if head<=pc<=back and op=='ldp')
        [gate] = branches
        assert gate > back
        assert parsed[gate][0]=='cbnz'
        assert parsed[gate-4][0]=='mov.d' and parsed[gate-8][0]=='umaxp.4s'
        first_product = min(pc for pc,(op,_) in parsed.items() if op.startswith('fmul'))
        assert gate<first_product
        scan = dict(start=head, backedge=back, decline_gate=gate,
                    terms=16, iterations=fold['term_capacity']//16, tail_terms=fold['term_capacity']%16,
                    loop_instructions=(back-head)//4+1)
        assert fold['term_capacity']==fold['rows']*fold['fixed_width']
    else:
        assert len(branches)>=4 and all(parsed[i][0]=='b.hs' for i in branches)

    assert all(not op.startswith(('fmadd','fmla','fmsub')) for op,_ in parsed.values())
    result=dict(object_sha256=digest(obj), full_leaf_bytes=len(words)*4,
                row_bounds_branches=len(branches)-(scan is not None), scan=scan, contract=fold, match={})
    assert result['object_sha256']==meta['object_sha256']
    if timed:
        ordinary = read(Path(stem+'-matched/plan.json'))
        _,size=case.split('/')
        control=read(Path(stem+'-placement-'+size,'plan.json'))
        actors=[(lane+'/primary', ordinary['actors'][lane][case][role]) for lane in ('entry','whole')]
        actors.extend((lane,plan[role]) for lane,plan in control['actors'].items())
        for label, actor in actors:
            binary = Path(actor['path'],actor['binary'])
            assert digest(binary)==actor['binary_sha256'] and digest(binary.parent/'entry.o')==result['object_sha256']
            linked,loc,body = capture(binary,symbol)
            assert body[:len(words)]==words, (case,label,role)
            (evidence/(role+'-'+label.replace('/','-')+'.asm')).write_text(linked)
            result['match'][label]=dict(entry=actor['entry_address'],leaf=loc)
    return result


reports = {}
for case in sorted(cases):
    evidence = Path(stem+'-proof',case)
    evidence.mkdir(parents=True,exist_ok=True)
    a=inspect(case,Path(parent+'-qualified',case,'original'),evidence,'A')
    b=inspect(case,Path(stem+'-probe-objects',case),evidence,'B')
    assert a['contract']==b['contract'] and a['match']==b['match']
    reports[case]=dict(before=a,after=b)
    print(case,'row decline branches',a['row_bounds_branches'],b['row_bounds_branches'],
          'key scan groups',b['scan']['iterations'],'leaf bytes',a['full_leaf_bytes'],b['full_leaf_bytes'],flush=True)
write(Path(stem+'-proof/results.json'),reports)
