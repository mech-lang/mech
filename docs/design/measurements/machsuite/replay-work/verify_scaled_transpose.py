"""Cross-check clipped grids with scalar execution on clipped, empty, failing and partial ranges."""
from pathlib import Path
from verify_scaled_edges import source,form_inputs,stem,parent
from verify_nested_fold import HARNESS
from recover_workers import run,write,read,REPOSITORY
from concurrent.futures import ThreadPoolExecutor
import sys,shutil,json
from itertools import product
root=Path.cwd()
out=root/(stem+'-transpose')
source=source.replace('row > 0u64 && col > 0u64 && row <= 2u64 && col < 3u64','row > 1u64 && col > 1u64 && row <= 3u64 && col < 4u64')
source=source.replace('(row - 1u64) * 2u64 + col','(col - 2u64) * 2u64 + (row - 1u64)')
source=source.replace('(slot - 1u64) * 2u64 + 1u64','(slot - 1u64) * 1u64 + 1u64')
hstart=HARNESS.index('        for g in start..4 {')
hend=HARNESS.index('            for q in low..high {',hstart)
harness=HARNESS[:hstart]+'''
        for g in start..6 {
            let row = end.checked_add(g / 3)?;
            let col = point.checked_add(g % 3)?;
            if row <= 1 || col <= 1 || row > 3 || col >= 4 { continue; }
            let index = (col - 2)*2 + (row-2);
            if index >= kl { return None; }
            let low = index + 1;
            let high = low.checked_add(lengths[index as usize])?;
'''+HARNESS[hend:]
harness=harness.replace('start.max(4)','start.max(6)')
harness=harness[:harness.index('fn main() {')]+'''
fn main() {
    for (point, start, end) in [
        (2,0,2), (2,0,1), (2,0,3), (1,0,2), (0,0,0), (4,0,1),
        (0,0,4), (3,0,3), (1,1,0), (1,2,1), (1,3,1), (1,5,1),
        (1,6,1), (1,7,0), (1,u64::MAX,0), (1,0,u64::MAX), (u64::MAX,0,1),
        (1,0,u64::MAX-1), (u64::MAX-2,0,0), (u64::MAX-1,0,0)
    ] {
        for (xl,yl) in [(8,8),(7,8),(8,7),(0,0)] {
            for kind in 0..=12 {
                for backing in 0..=3 {
                    for seed in 0..=3 { check([point,start,end,xl,yl,kind],backing,seed); }
                }
            }
        }
    }
}
'''
def build(form,who):
    folder=out/form/who
    folder.mkdir(parents=True)
    driver=root/(parent+'-compiler' if who=='before' else stem+'-probe-compiler')/'candidate-driver'
    (folder/'main.mec').write_text(source)
    write(folder/'inputs.json',form_inputs())
    cmd='emit-compact' if form=='original' else 'emit-compact-decoded'
    result=json.loads(run([driver,'main.mec','inputs.json','0',cmd+'=entry.o'],folder,'compile'))
    assert result['status']=='ok'
    metadata=read(folder/'entry.metadata.json')
    fold,=metadata['ordered_float_range_folds']
    assert fold.get('clipped_rank')==2
    code=harness.replace('SYMBOL',metadata['symbol']).replace('INPUT_WORDS',str(metadata['input_words']))
    for port in sorted(metadata['inputs'],key=lambda p:-len(p['name'])):
        name=bytes.fromhex(port['name'].removeprefix('mech-source-input-')).decode().upper()
        code=code.replace(name,str(port['input_offset']))
    (folder/'probe.rs').write_text(code)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    result=run(['./probe'],folder,'execute')
    (folder/'probe.stdout').write_text(result)
    assert len(result.splitlines())==16640
    return result
with ThreadPoolExecutor(max_workers=2) as pool:
    observed=list(pool.map(lambda pair:build(*pair),product(('original','decoded'),('before','after'))))
assert observed[0]==observed[1]==observed[2]==observed[3]
for form in ['original','decoded']:
    assert (out/form/'before/entry.o').read_bytes()!=(out/form/'after/entry.o').read_bytes()
write(out/'results.json',dict(original=16640,decoded=16640))
print('33280 exact checks on independently evaluated fixed and dynamic inputs, with origin and accounting')
