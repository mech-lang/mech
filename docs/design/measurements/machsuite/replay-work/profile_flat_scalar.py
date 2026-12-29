"""Sample the equal-placement stock and large workers and check the selected fold object."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from profile_backprop_regression import link, profile
from recover_workers import read,write
import sys

stem = sys.argv[1]
out = Path(stem+'-profile')
before = read(Path(stem+'-matched/plan.json'))['actors']['entry']
repeats={'stock':1000, 'large':500}
jobs = {(size,side):before['backprop/'+size][side] for size in repeats for side in 'AB'}
with ThreadPoolExecutor(max_workers=3) as pool:
    asm = dict(zip(jobs,pool.map(lambda key:link(jobs[key],out.joinpath(*key)),jobs)))
from profile_radix_hot_paths import instructions
from check_sparse_placement import entry_address
from attribute_score_row import instructions as parse
for key,(main,helper) in asm.items():
    if key[1]!='B':continue
    target=out.joinpath(*key)
    leaf=instructions(target,'mech-entry','mech_compact_divide_by_scalar')
    (target/'mech-entry.asm').replace(target/'division.asm')
    base,_=parse(target/'division.asm')
    shift=base-entry_address(target/'mech-entry')
    assert shift>max(main)
    main.update({pc+shift:value for pc,value in leaf.items()})
results={}
for size,count in repeats.items():
    for side,period in (('A',173), ('B',173), ('B',277), ('A',277)):
        key=(size,side)
        result=profile(jobs[key],out.joinpath(*key),asm[key],count,period)
        total=sum(result['symbols'].values())
        helper=result['symbols']['ordered fold']
        assert helper>0
        print(size,side,period,'fold samples',helper,total,round(100*helper/total,2),flush=True)
        results[f'{size}/{side}/{period}']=result
write(out/'results.json',results)
