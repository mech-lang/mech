"""Exercise every pair-group tail, the seeded accumulator, input failures and bit-level order."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import sys
import json
import verify_ordered_square_fold as check
from recover_workers import read, run, write

check.SOURCE = check.SOURCE.replace('i <= 6u64','i <= 25u64')
check.WORKER = check.WORKER.split('fn main() {')[0].replace(
    '    if result.status != 0 {',
    '''    if shape == [ROWS, COLUMNS] {
        if start == 0 || (start <= 25 && len < 25) {
            assert_ne!(result.status,0);
        } else {
            let mut sum = seed;
            for index in start..=25 {
                let value = contents[index as usize - 1];
                sum += value * value;
            }
            assert_eq!(result.status,0);
            if sum.is_nan() {
                assert!(f64::from_bits(output[0]).is_nan());
            } else {
                assert_eq!(output[0],sum.to_bits());
            }
        }
    }
    if result.status != 0 {''') + r"""
fn main() {
    let shape = [ROWS,COLUMNS];
    for variant in 0..6 {
        let mut data = [0.0;25];
        for (index,value) in data.iter_mut().enumerate() {
            *value = ((index*31 + 7)%61) as f64 / 7.0 - 3.1;
        }
        match variant {
            1 => data.fill(-0.0),
            2 => { data[0] = 1e-145; data[1] = 1e8; data[7] = -0.; data[8] = 1e8; data[23]=0.25; }
            3 => { data[7]=f64::from_bits(0x7ff8_0000_0000_1234); data[8]=f64::from_bits(0xfff8_0001_0000_0001); }
            4 => { data[8]=f64::INFINITY; data[24]=f64::MIN_POSITIVE; }
            5 => { data.fill(f64::from_bits(1)); data[13]=f64::MAX; data[24] = -1e-206; }
            _ => (),
        }
        for seed in [-0.0, 1.25, -1e16, f64::from_bits(0x7ff8_0000_ffff_0000)] {
            for start in (0..=27).chain([u64::MAX]) {
                one(&format!("{variant} {start}"), &data, shape,25,start,seed);
            }
            for len in [0,1,7,8,9,15,16,23,24] {
                one(&format!("short {variant} {len}"),&data,shape,len,1,seed);
            }
            one("exhausted short", &data,shape,1,26,seed);
            one("changed layout", &data,[25,1],25,1,seed);
        }
    }
}
"""


def compare(job):
    name,form=job
    shape,access=shapes[name]
    report=[]
    for label,driver in drivers.items():
        folder=target/name/form/label
        folder.mkdir(parents=True)
        source=check.SOURCE.replace('ROWS',str(shape[0])).replace('COLUMNS',str(shape[1]))
        (folder/'main.mec').write_text(source.replace('ACCESS',access).replace('STEP','1u64'))
        write(folder/'inputs.json',dict(values=dict(shape=shape,element='f64',values=[1.0]*(shape[0]*shape[1])),
                                        start=dict(u64=1),seed=0.0))
        mode='emit-compact' if form=='original' else 'emit-compact-decoded'
        result=json.loads(run([driver,'main.mec','inputs.json','0',mode+'=entry.o'],folder,'compile'))
        assert result['status']=='ok',result
        meta=read(folder/'entry.metadata.json')
        assert len(meta['ordered_square_folds'])==1
        report.append(check.replay(folder,meta,shape))
    assert report[0]==report[1],(job,next(((n,x,y) for n,(x,y) in enumerate(zip(report[0].splitlines(),report[1].splitlines())) if x!=y),None))
    count=len(report[0].splitlines())
    print(name,form,count,'identical results and errors',flush=True)
    return '/'.join(job),count


if __name__=='__main__':
    before,after,target=(Path(x).resolve() for x in sys.argv[1:])
    drivers={'before':before/'candidate-driver','after':after/'candidate-driver'}
    shapes={'matrix':([5,5],'values[offset / 5u64 + 1u64, offset % 5u64 + 1u64]'),
            'vector':([1,25],'values[i]')}
    jobs=[(shape,form) for shape in shapes for form in ('original','decoded')]
    with ThreadPoolExecutor(max_workers=2) as pool:
        records=dict(pool.map(compare,jobs))
    write(target/'results.json',records)
