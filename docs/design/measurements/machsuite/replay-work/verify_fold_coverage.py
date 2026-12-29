"""Exercise two recurrences with a shared tail header, different tags and the same index slot."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from recover_workers import read, run, write, REPOSITORY
from verify_float_range_fold import HARNESS
from verify_ordered_square_fold import compile_fixture, replay
import json
import shutil
import sys

SOURCE = """#DualFold(values<[f64]:1,6>, start<u64>, seed<f64>, which<u64>) => <f64>
  | :Start
  | :Squares(i<u64>, s<f64>)
  | :Linear(i<u64>, s<f64>)
  | :Done(s<f64>).
#DualFold(values, start, seed, which) -> :Start
  :Start
    | which == 0u64 -> :Squares(start, seed)
    | * -> :Linear(start, seed)
  :Squares(i, s)
    | i <= 6u64 -> {
        v := values[i]
      } -> :Squares(i + 1u64, s + v * v)
    | * -> :Done(s)
  :Linear(i, s)
    | i <= 6u64 -> {
        v := values[i]
      } -> :Linear(i + 1u64, s + v)
    | * -> :Done(s)
  :Done(s) => s.

#WithOutput(values<[f64]:1,6>, start<u64>, seed<f64>, which<u64>) => <(f64, [f64]:1,3)>
  | :Start
  | :Done(total<f64>, payload<[f64]:1,3>).
#WithOutput(values, start, seed, which) -> :Start
  :Start -> {
    total := #DualFold(values, start, seed, which)
    payload := [seed | j <- 1u64..=3u64]
  } -> :Done(total, payload)
  :Done(total, payload) => (total, payload).
#WithOutput(values<[f64]:1,6>, start<u64>, seed<f64>, which<u64>)
"""

WORKER = HARNESS.split("fn check(")[0] + r"""
fn main() {
    let mut heap = Heap::new();
    for input_case in 0..4 {
        let vector: [f64; 6] = match input_case {
            0 => [2.0, -3.0, 0.25, -0.5, 10.0, 13.0],
            1 => [f64::INFINITY, -3.5, f64::from_bits(1), 2.75, -0.0, 1e-200],
            2 => [0., -0., 0., -0., 0., -0.],
            _ => [f64::from_bits(0x7ff8_0000_0000_1234), -0., 4., 1., 5., 7.],
        };
        for which in [0,1] {
            for (start, length) in [(0,6),(1,6),(2,6),(5,6),(6,6),(7,6),(u64::MAX,6),
                                    (1,0),(1,3),(5,5),(7,1)] {
                for seed in [-0.0f64, 2.125, -1e16] {
                    for private in [false,true] {
                        let mut packet = [0; INPUT_WORDS];
                        let view = if private { owned(&mut heap,&vector,length) }
                                   else { borrowed(&vector,length) };
                        packet[VALUES..VALUES+6].copy_from_slice(&view);
                        packet[START] = start;
                        packet[SEED] = seed.to_bits();
                        packet[WHICH] = which;
                        let mut output = [u64::MAX; 7];
                        let status = unsafe { SYMBOL((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
                        if start == 0 || start <= 6 && length < 6 {
                            assert_ne!(status.status,0);
                            assert_eq!(output, [u64::MAX; 7]);
                        } else {
                            let mut sum = seed;
                            for i in start..=6 {
                                let value = vector[i as usize - 1];
                                sum += if which == 0 { value * value } else { value };
                            }
                            assert_eq!(status.status,0);
                            if sum.is_nan() { assert!(f64::from_bits(output[0]).is_nan()); }
                            else { assert_eq!(output[0],sum.to_bits()); }
                            assert_eq!(output[2],3);
                            let payload = unsafe { std::slice::from_raw_parts(output[1] as *const u64,3) };
                            assert_eq!(payload, [seed.to_bits();3]);
                        }
                        println!("{which} {start} {length} {input_case} {private} {} {} {:016x} {} {}",
                            status.status, status.origin, output[0],
                            heap.counters.payload_requests, heap.counters.live_payload_bytes);
                        heap.discard_private();
                        assert_eq!(heap.counters.live_payload_bytes,0);
                    }
                }
            }
        }
    }
}
"""

def mixed(driver, form, folder, candidate):
    folder.mkdir(parents=True)
    (folder/'main.mec').write_text(SOURCE)
    write(folder/'inputs.json',dict(values=dict(shape=[1,6],element="f64",values=[1.]*6),
                                    seed=0.,start=dict(u64=1),which=dict(u64=0)))
    command='emit-compact' if form=='original' else 'emit-compact-decoded'
    status=json.loads(run([driver,'main.mec','inputs.json','0',command+'=entry.o'],folder,'compile'))
    assert status['status']=='ok',status
    meta=read(folder/'entry.metadata.json')
    assert len(meta['ordered_square_folds'])==1
    assert [item['tag'] for item in meta['ordered_float_range_folds']] == ([2] if candidate else [1,2])
    assert meta['output_words']==7
    code=WORKER.replace("SYMBOL",meta["symbol"]).replace("INPUT_WORDS",str(meta["input_words"]))
    for port in meta['inputs']:
        name=bytes.fromhex(port['name'].removeprefix('mech-source-input-')).decode().upper()
        code=code.replace(name,str(port['input_offset']))
    (folder/'probe.rs').write_text(code)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    result=run(['./probe'],folder,'execute')
    (folder/'probe.stdout').write_text(result)
    return result


def compare(job):
    variant,form=job
    runs=[]
    for i,driver in enumerate(drivers):
        folder=output/variant/form/('before','after')[i]
        if variant=='dual':
            record=mixed(driver, form, folder, bool(i))
        else:
            shape,access,step=variants[variant]
            meta=compile_fixture(driver,folder,shape,access,step,form)
            assert bool(meta.get('ordered_square_folds')) == (step == '1u64')
            record=replay(folder,meta,shape)
        runs.append(record)
    assert runs[0] == runs[1],job
    print(variant,form,len(runs[0].splitlines()),'identical results and errors',flush=True)
    return '/'.join(job),runs[0].splitlines()


if __name__ == '__main__':
    before,after,output=map(lambda s: Path(s).resolve(),sys.argv[1:])
    drivers=(before/'candidate-driver',after/'candidate-driver')
    variants={
        "vector":([1,6],"values[i]","1u64"),
        "matrix":([2,3],"values[offset / 3u64 + 1u64, offset % 3u64 + 1u64]","1u64"),
        "stride":([1,6],"values[i]","2u64"),
        "dual":None,
    }
    jobs=[(kind,form) for kind in variants for form in ('original','decoded')]
    with ThreadPoolExecutor(max_workers=2) as pool:
        results=dict(pool.map(compare,jobs))
    write(output/'results.json',results)
