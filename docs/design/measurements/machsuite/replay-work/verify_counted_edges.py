from pathlib import Path
from verify_nested_fold import SOURCE
from recover_workers import read,write,run
import json,sys
parent="adjacent-spans"
stem="counted-intervals"
source=SOURCE.replace('g >= 4u64','g >= 6u64').replace("        active := g < end\n        low := g * 2u64 + 1u64\n        high := (active? | true => low + lengths[g + 1u64] | false => low)","        row := end + g / 3u64\n        col := point + g % 3u64\n        active := row > 0u64 && col > 0u64 && row <= 2u64 && col < 3u64\n        slot := (active? | true => (row - 1u64) * 2u64 + col | false => 1u64)\n        low := (slot - 1u64) * 2u64 + 1u64\n        high := (active? | true => low + lengths[slot] | false => low)")
mods=[["g >= 6u64","g >= 5u64"],["g % 3u64","g % 2u64"],["lengths[slot]","lengths[g + 1u64]"],["false => low)","false => low + 1u64)"],["false => 1u64)","false => 0u64)"],["false => low)","false => lengths[1u64])"],["row > 0u64 && col","row > 0u64 || col"]]
def form_inputs():
    inputs = {name: {"u64": value} for name, value in dict(point=1, start=0, end=0).items()}
    for name in ("sx", "sy", "scale"): inputs[name] = 1.0
    for name in ("xs", "ys"): inputs[name] = dict(shape=[1,8], element="f64", values=[0.0]*8)
    inputs["lengths"] = dict(shape=[1,4],element="u64",values=[2]*4)
    return inputs
if __name__=='__main__':
    folder=Path.cwd()/(stem+'-edge-probes')
    driver=Path.cwd()/(stem+'-probe-compiler')/'candidate-driver'
    for i,program in enumerate([source]+[source.replace(*mod) for mod in mods]):
        for form in ['original','decoded']:
            target=folder/str(i)/form
            target.mkdir(parents=True)
            (target/'main.mec').write_text(program)
            write(target/'inputs.json',form_inputs())
            command='emit-compact' if form=='original' else 'emit-compact-decoded'
            result=json.loads(run([driver,'main.mec','inputs.json','0',command+'=entry.o'],target,'compile'))
            assert result['status']=='ok',result
            folds=read(target/'entry.metadata.json').get('ordered_float_range_folds',[])
            print(i,form,[(v.get('outer_trip_limit'),v.get('clipped_rank')) for v in folds],flush=True)
