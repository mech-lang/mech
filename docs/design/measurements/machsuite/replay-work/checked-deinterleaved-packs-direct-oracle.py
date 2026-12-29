"""Exercise packed signed coefficients on varying layouts and fallback values."""
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path
from recover_workers import REPOSITORY, digest, read, run, write
import json, shutil, sys

base, candidate = (Path(p).resolve() for p in sys.argv[1:3])
out = Path(sys.argv[3]).resolve()
geometries = [(7, 16, 8), (13, 21, 9), (19, 23, 12), (37, 33, 12)]

harness = r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::Heap;
use core::ffi::c_void;
#[repr(C)] struct Status { status: u64, origin: u64 }
unsafe extern "C" { fn ENTRY(heap: *mut c_void, bytes: *const u64, result: *mut u64) -> Status; }

const ROWS: usize = ROWS_VALUE;
const COLS: usize = COLS_VALUE;
const CELLS: usize = ROWS * COLS;
const TAPS: usize = TAPS_VALUE;
const EXTRA: bool = EXTRA_VALUE;

fn view(values: &[i64]) -> [u64; 6] {
    let len = values.len() as u64;
    [values.as_ptr() as u64, len, len, 1, len, 0]
}

fn main() {
    let mut heap = Heap::new();
    for kind in 0..36 {
        let mut input: Vec<i64> = (0..CELLS).map(|i| ((i*971+kind*131)%596) as i64 - 313).collect();
        let mut filter: Vec<i64> = (0..TAPS).map(|i| ((i*709+kind*977)%12341) as i64 - 6189).collect();
        match kind % 9 {
            0 => input.fill(-1),
            1 => filter.fill(0),
            2 => { input[CELLS/2] = -32768; filter[0] = 32767; },
            3 => { input[CELLS/2] = 131073; filter[TAPS-1] = -65537; },
            4 => filter.fill(-15611),
            5 => for (i,x) in filter.iter_mut().enumerate(){ *x = if i%2==0 {-57} else {123}; },
            6 => input.iter_mut().for_each(|value| *value = value.abs()),
            7 => {
                input.iter_mut().for_each(|value| *value = value.abs());
                input[CELLS * 3 / 4] = -1;
            },
            _ => {}
        }
        let filter = if kind%9==8 { &input[..TAPS] } else { &filter[..] };
        let mut input_words = [0; 12];
        input_words[PORT_GRID..PORT_GRID+6].copy_from_slice(&view(&input));
        input_words[PORT_COEFF..PORT_COEFF+6].copy_from_slice(&view(filter));
        let mut result = [u64::MAX; 6];
        let ret = unsafe { ENTRY((&mut heap as *mut Heap).cast(), input_words.as_ptr(), result.as_mut_ptr()) };
        assert_eq!(ret.status,0);
        assert_eq!((result[1],result[3],result[4]),(CELLS as u64,1,CELLS as u64));
        let actual = unsafe { std::slice::from_raw_parts(result[0] as *const i64,CELLS) };
        for (idx,&got) in actual.iter().enumerate() {
            let mut expected = 0;
            if idx/COLS + (TAPS-1)/4 < ROWS && idx%COLS+3 < COLS {
                expected = filter.iter().enumerate().map(|(tap,w)| w * input[idx+(tap/4)*COLS+(tap%4)]).sum();
                if EXTRA {expected += filter[0];}
            }
            assert_eq!(got,expected,"case {kind} cell {idx}");
        }
        println!("{kind} {} {} {}",ret.origin,heap.counters.payload_requests,heap.counters.initialized_bytes_copied);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
    }
}
"""

def compile_and_run(driver, directory, rows, cols, taps, mixed, form):
    cells=rows*cols
    term = ' + '.join(
        f"grid[i + {(tap//4)*cols+tap%4}u64] * coeff[{tap+1}u64]"
        for tap in range(taps))
    if mixed:
        term += " + coeff[1u64]"
    source = (
        f'cell(grid<[i64]:1,{cells}>, coeff<[i64]:1,{taps}>, i<u64>) => (v<i64>) :=\n'
        f'  row := (i - 1u64) / {cols}u64\n'
        f'  column := (i - 1u64) % {cols}u64\n'
        f'  v := (row < {rows-(taps-1)//4}u64 && column < {cols-3}u64? | true => {term} | false => 0i64).\n'
        f'[cell(grid, coeff, i) | i <- 1u64..={cells}u64]\n')
    directory.mkdir(parents=True)
    (directory/'main.mec').write_text(source)
    write(directory/'inputs.json',{
        'grid':dict(shape=[1,cells],element='i64',values=[0]*cells),
        'coeff':dict(shape=[1,taps],element='i64',values=[0]*taps),
    })
    mode = 'emit-compact' if form=='original' else 'emit-compact-decoded'
    reply=json.loads(run([driver,'main.mec','inputs.json','0',mode+'=entry.o'],directory,'emit'))
    assert reply['status']=='ok',reply
    data=read(directory/'entry.metadata.json')
    assert (data['input_words'],data['output_words'])==(12,6)
    code=(harness.replace('ENTRY',data['symbol'])
          .replace('ROWS_VALUE',str(rows)).replace('COLS_VALUE',str(cols))
          .replace('TAPS_VALUE',str(taps)).replace('EXTRA_VALUE',str(mixed).lower()))
    for slot in data['inputs']:
        name = bytes.fromhex(slot['name'].removeprefix('mech-source-input-')).decode()
        code=code.replace('PORT_'+name.upper(),str(slot['input_offset']))
    (directory/'probe.rs').write_text(code)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',directory/'compact_runtime')
    run(['rustc','--edition=2024','-O','--cfg','feature="canonical-native-runtime"','-C','link-arg=entry.o','probe.rs','-o','probe'],directory,'link')
    text=run(['./probe'],directory,'compare')
    assert len(text.splitlines())==36
    return text,digest(directory/'entry.o')

def measure(formset):
    (rows,cols,taps),mixed,form=formset
    group=f'{rows}-{cols}-{taps}/{mixed}/{form}'
    a,b=tuple(compile_and_run(driver,out/group/role,rows,cols,taps,mixed,form)
              for driver,role in ((base,'A'),(candidate,'B')))
    assert a[0]==b[0],group
    changed=a[1]!=b[1]
    print(group,'changed' if changed else 'same',flush=True)
    return group,dict(changed=changed,checks=36)

with ThreadPoolExecutor(max_workers=3) as pool:
    results=dict(pool.map(measure,product(geometries,(False,True),('original','decoded'))))
assert any(row['changed'] for row in results.values())
write(out/'results.json',results)
