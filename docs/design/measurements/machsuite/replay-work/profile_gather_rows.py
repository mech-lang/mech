"""Check the exact reached numerical leaf against the matched workers and the frozen C instructions."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import median
import json,re,subprocess,sys
from profile_backprop_regression import link,profile
from profile_radix_hot_paths import OBJDUMP
from attribute_score_row import instructions
from recover_workers import read,digest,write,run

stem=sys.argv[1]
matched=Path(stem+'-matched')
target=Path(stem+'-profile')
plan=read(matched/'plan.json')
data=read(matched/'results.json')
assert data['observation_sha256']==digest(matched/'observations.jsonl')
observations=[json.loads(line) for line in (matched/'observations.jsonl').read_text().splitlines()]
old=read(Path('fold-coverage-sparse-summary.json'))
baseline=read(Path('pack-lanes-profile/results.json'))
cases=sorted(k for k in old if k.startswith('ellpack/'))

def segment(text):
    return re.findall(r'(?m)^[ \t]*[0-9a-f]+:[ \t]+([0-9a-f]{8})[ \t]+',text)

def function(binary,symbol):
    return subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_'+symbol,str(binary)],text=True)

def binary_origin(code):
    return int(re.search(r'(?m)^([0-9a-f]+) <',code).group(1),16)

def evidence(case):
    name,size=case.split('/')
    where=target/case
    actors=plan['actors']['entry'][case]
    assert actors['A']['object_sha256']==baseline[case]['sha256']
    assert actors['A']['entry_address']==actors['B']['entry_address']
    row=actors['B']
    root,_=link(row,where)
    metadata=read(Path(stem+'-qualified')/case/'original'/'entry.metadata.json')
    proof,=metadata['ordered_gather_folds']
    assert digest(where/'entry.o')==metadata['object_sha256']==row['object_sha256']
    symbols=subprocess.check_output([str(Path(OBJDUMP).with_name('llvm-nm')),'-n',where/'entry.o'],text=True)
    [symbol]=re.findall(r'(?m)^[a-f0-9]+ [tT] _(\.Lfn\d+)$',symbols)
    raw=function(where/'entry.o',symbol)
    raw_bytes=segment(raw)
    assert len(raw_bytes)>10
    (where/'object.asm').write_text(raw)
    addrs={}
    for lane in ('entry','whole','profile'):
        actual=plan['actors'][lane][case]['B'] if lane!='profile' else None
        path=(Path(actual['path'])/actual['binary']) if actual else where/'mech-entry'
        if actual:assert digest(path)==actual['binary_sha256']
        code=function(path,symbol)
        assert segment(code)[:len(raw_bytes)]==raw_bytes,(case,lane)
        addrs[lane]=binary_origin(code)
        (where/(lane+'-leaf.asm')).write_text(code)
    prior=segment((Path('pack-lanes-profile')/case/'object.asm').read_text())
    for lane in ('entry','whole'):
        rec=plan['actors'][lane][case]['A']
        exe=Path(rec['path'])/rec['binary']
        assert digest(exe)==rec['binary_sha256']
        code=function(exe,symbol)
        assert segment(code)[:len(prior)]==prior
        (where/(lane+'-parent-leaf.asm')).write_text(code)
        addrs[lane+'-parent']=binary_origin(code)
        assert addrs[lane]==addrs[lane+'-parent'],addrs
    c=actors['C']
    c_path=Path(c['path'])/c['binary']
    assert digest(c_path)==c['binary_sha256']
    assert segment(function(c_path,name))==segment((Path('fold-coverage-sparse-profile')/case/'frozen-c.asm').read_text())
    base=addrs['profile']-row['entry_address']
    assert base>max(root)
    origin,entry=instructions(where/'object.asm')
    assert origin==0
    body={base+k:v for k,v in entry.items()}
    backedges=[]
    for at,(op,args) in entry.items():
        if op in ('b','b.lo','b.ne'):
            to=int(args.split()[0],16)
            if to<at:
                ops=[entry[i] for i in range(to,at+4,4)]
                kinds=[v[0] for v in ops]
                if 2*kinds.count('fmul.2d')+kinds.count('fmul')==2*kinds.count('fadd.2d')==2*proof['fixed_width']:
                    backedges.append((to,at,ops))
    lo,hi,hot=min(backedges,key=lambda p:len(p[2]))
    assert all('[sp' not in args and op not in ('fmadd','fmla','fmla.2d') for op,args in hot)
    assert sum(op=='b.hs' for op,args in hot)==6 and sum(op=='ccmp' for op,args in hot)==14 and sum(op=='ldp' for op,args in hot)==14 and sum(op=='fmul.2d' for op,args in hot)==10
    assert sum(op=='zip1.2d' for op,args in hot)==10
    assert sum(op.startswith('uzp') for op,args in hot)==10
    assert len(hot)==read(Path(stem+'-proof')/'results.json')[case]['after']['instructions']
    samples=[v['time_ns']['B'] for v in observations if v['case']==case and v['lane']=='entry']
    assert len(samples)==48
    report=dict(fold=proof,sha256=row['object_sha256'],leaf_bytes=len(raw_bytes)*4,
             leaf_addresses=addrs,profile_same_leaf_address=addrs['profile']==addrs['entry'],
             original_root_bytes=read(Path('local-halfwords-qualified')/case/'original'/'entry.metadata.json')['code_bytes'],
             candidate_root_bytes=metadata['code_bytes'],terms_per_body=2*proof['fixed_width'],rows_per_body=2,
             instructions=len(hot),stack_accesses=0,original_pair_instructions=2*baseline[case]['instructions'],
             original_term_stack_accesses=baseline[case]['stack_accesses'],
             strict_clang_pair_instructions=2*old[case]['clang']['instructions'],
             checked_body=[lo,hi],samples={})
    return (case,row,where,root,body,base,lo,hi,max(256,int(1.7e9/median(samples))),report)

with ThreadPoolExecutor(max_workers=3) as pool:
    tasks=list(pool.map(evidence,cases))
rows={}
for case,row,where,root,body,base,lo,hi,repeats,report in tasks:
    for period in (173,277):
        result=profile(row,where,(root,body),repeats,period)
        hits=Counter()
        for line in (where/f'samples-{period}.txt').read_text().splitlines():
            if line.startswith('1 '):
                _,count,offset,_,symbol=line.split(' ',4)
                hits[int(offset)]+=int(count)
        routine=sum(v for k,v in hits.items() if k in body)
        active=sum(v for k,v in hits.items() if lo<=k-base<=hi)
        root_count=sum(v for k,v in hits.items() if k in root)
        total=sum(hits.values())
        assert active>0 and routine==result['symbols']['ordered fold']
        report['samples'][period]=dict(n=total,helper=routine,body=active,root=root_count,repeats=repeats)
    rows[case]=report
    print(case,report['instructions'],report['terms_per_body'],report['profile_same_leaf_address'],
          [[round(100*x[key]/x['n'],1) for key in ('helper','body','root')] for x in report['samples'].values()],flush=True)
    write(target/'results.json',rows)
