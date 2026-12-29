"""Check full and partial producer-fed folds with actual compiled object code."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import sys,json,shutil
from recover_workers import REPOSITORY, run,read,write,digest
import verify_ordered_square_fold as driver

cpp=driver.WORKER.split('fn main() {')[0].replace(
    'if result.status != 0 {',
    '''if len==ROWS*COLUMNS && shape==[ROWS,COLUMNS] && start!=0 {
        assert_eq!(result.status,0);
        let mut sum = seed;
        for i in start..=END {
            let v = std::hint::black_box(contents[(i-1) as usize]-0.375);
            sum+=std::hint::black_box(v*v);
        }
        assert!(output[0]==sum.to_bits() || (sum.is_nan()&&f64::from_bits(output[0]).is_nan()));
    }
    if result.status != 0 {''') + r"""
fn main(){
    let actual=[ROWS,COLUMNS];
    let len=ROWS*COLUMNS;
    for var in 0..9usize {
        let mut cells=vec![0.0;len+1];
        for (i,c) in cells.iter_mut().enumerate(){
            *c=match (i+var)%9 {
                0=>0.375,1=>-0.0,2=>1.5,3=>f64::from_bits(1),4=>3.125,
                5=>134217728.375,6=>-3e-22,7=>1.375,_=>-0.625
            };
        }
        match var {3=>cells[len]=f64::INFINITY,4=>cells[len]=f64::MAX,
            5=>cells[1]=f64::from_bits(0xfff8_0000_0000_0042),
            6=>cells[2]=f64::from_bits(0x7ff0_0000_0000_00cd),7=>cells[1]=f64::NEG_INFINITY,_=>{}}
        let data=&cells[1..];
        for cursor in [0,1,2,3,END,END+1,u64::MAX] {
            for s in [0.0,-0.0,1.25,-1e16,f64::INFINITY,f64::from_bits(0x7ff8_0000_0001_2345)] {
                one("ordered",data,actual,len as u64,cursor,s);
            }
        }
        for size in [0,1,len-1] {one("short",data,actual,size as u64,1,0.0);}
        one("geometry",data,[COLUMNS,ROWS],len as u64,1,0.0);
        one("retry",data,actual,len as u64,1,0.0);
    }
}
"""
cpp=cpp.replace('let len=ROWS*COLUMNS;', 'let len=ROWSusize*COLUMNSusize;').replace('if len==ROWS*COLUMNS','if len==ROWS*COLUMNS')
stems,out=sys.argv[1:3],Path(sys.argv[3])
drivers=[Path(a).resolve() for a in stems]
def check(job):
    h,w,partial,form=job
    key=f'{h}x{w}'+('-partial' if partial else '')+'/'+form
    end=h*w-int(partial)
    a=driver.SOURCE.split('square-result')[0].replace('6u64 ->',str(end)+'u64 ->')
    a=a.replace('ACCESS',f'values[offset / {w}u64 + 1u64, offset % {w}u64 + 1u64]').replace('STEP','1u64')
    source=a+f"data := values<[f64]:ROWS,COLUMNS>\nnew-data := [[data[i,j] - 0.375 | i <- 1u64..={h}u64]' | j <- 1u64..={w}u64]\nsquare-result := #Squares(new-data, start<u64>, seed<f64>)\n"
    source=source.replace('ROWS',str(h)).replace('COLUMNS',str(w))
    records=[]
    for label,exe in zip(['before','after'],drivers):
        root=out/"map"/key/label
        root.mkdir(parents=True)
        (root/'main.mec').write_text(source)
        write(root/'inputs.json',{'values':dict(shape=[h,w],element='f64',values=[1.0]*(h*w)),'start':{'u64':1},'seed':0.0})
        selector='emit-compact' if form=='original' else 'emit-compact-decoded'
        answer=json.loads(run([exe,'main.mec','inputs.json','0',selector+'=entry.o'],root,'compile'))
        assert answer['status']=='ok',(key,answer)
        m=read(root/'entry.metadata.json')
        assert m['output_words']==1 and m['concrete_heap_context'] and m.get('ordered_square_folds'),key
        assert bool(m.get('map_square_folds'))==(not partial),(key,m.get('map_square_folds'))
        offsets={bytes.fromhex(f['name'].removeprefix('mech-source-input-')).decode():f['input_offset'] for f in m['inputs']}
        rust=cpp
        for token,value in dict(SYMBOL=m['symbol'],INPUT_WORDS=m['input_words'],ROWS=h,COLUMNS=w,END=end,
                                ARRAY=offsets['values'],CURSOR=offsets['start'],SEED=offsets['seed']).items():
            rust=rust.replace(token,str(value))
        rust='#![allow(dead_code)]\nmod compact_runtime;\n'+rust.replace("HEAP_PARAMETER", "heap: *mut c_void").replace(
            "HEAP_SETUP", "let mut heap = compact_runtime::Heap::new();").replace(
            "HEAP_ARGUMENT", "(&mut heap as *mut compact_runtime::Heap).cast()")
        shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',root/'compact_runtime')
        (root/'probe.rs').write_text(rust)
        run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],root,'link')
        observed=run(['./probe'],root,'execute')
        (root/'probe.stdout').write_text(observed)
        records.append((digest(root/'entry.o'),observed))
    assert records[0][1]==records[1][1],(key,'different results')
    assert (records[0][0]!=records[1][0])==(not partial and (h,w) in changed_shapes),key
    count=len(records[0][1].splitlines())
    assert count==423
    changed=records[0][0]!=records[1][0]
    print(key,count,changed,flush=True)
    return key,dict(comparisons=count,changed=changed)
# Verify inputs on both sides of the packet cost rule, narrow rows,
# partial folds, signed zero, NaN payloads and finite overflow.
changed_shapes={(38,16),(13,64),(7,146),(344,3)}
jobs=[(h,w,p,f) for h,w,p in [(4,8,False),(35,16,False),(38,16,False),(13,64,False),
                             (7,146,False),(344,3,False),(32,32,False),(64,64,False),
                             (24,32,True)]
      for f in ['original','decoded']]
if '--first' in sys.argv:jobs=jobs[:1]
with ThreadPoolExecutor(max_workers=4) as pool:
    write(out/'map-results.json',dict(pool.map(check,jobs)))
