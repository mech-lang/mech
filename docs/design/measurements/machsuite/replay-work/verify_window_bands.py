"""Check signed shifted windows against scalar results at packed span boundaries."""
import json
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path
from string import Template

from profile_radix_hot_paths import OBJDUMP
from recover_workers import REPOSITORY, digest, read, run, write
from verify_triple_windows import runner

source = Template("""#Window(a<[i64]:1,$count>, b<[i64]:1,9>, base<u64>) => <i64>
  | :Tap(k<u64>, total<i64>)
  | :Done(total<i64>).
#Window(a, b, base) -> :Tap(0u64, 0i64)
  :Tap(k, total)
    | k < 9u64 -> {
        tap := $tap
        delta := ${width}u64 * (tap / 3u64) + (tap % 3u64) * ${spacing}u64
        term := b[k + 1u64] * a[base + delta]
      } -> :Tap(k + 1u64, total + term)
    | * -> :Done(total)
  :Done(total) => total.

weighted(a<[i64]:1,$count>, b<[i64]:1,9>, i<u64>) => (v<i64>) :=
  row := (i - 1u64) / ${width}u64
  col := (i - 1u64) % ${width}u64
  v := ($mech_domain? | true => #Window(a,b,$base) | false => 0i64).

[weighted(a, b, i) | i <- 1u64..=${count}u64]
""")
parent, candidate, root = map(lambda s: Path(s).resolve(), sys.argv[1:4])
layouts = [
    (29, 41, 'forward'), (128, 64, 'forward'), (117, 67, 'forward'),
    (141, 63, 'forward'), (160, 79, 'center'), (129, 131, 'reverse'),
    (103, 97, 'spaced'), (128, 133, 'forward'), (121, 67, 'center'),
]

def terms(height, width, mode):
    forward = mode in ('forward', 'spaced')
    cols = [0, 5, 10] if mode == 'spaced' else [0, 1, 2] if forward else [-1, 0, 1]
    rows = [0, 1, 2] if forward else [-1, 0, 1]
    taps = [dy*width+dx for dy,dx in product(rows,cols)]
    if mode == 'reverse':
        taps.reverse()
    y = f'row < {height-2 if forward else height-1}u64'
    x = f'col < {width-max(cols)}u64'
    if not forward:
        y, x = 'row > 0u64 && ' + y, 'col > 0u64 && ' + x
    domain = f'i/W<{height-2 if forward else height-1} && i%W<{width-max(cols)}'
    if not forward:
        domain = 'i/W>0 && i%W>0 && ' + domain
    def index(offset, lang):
        return 'i' if not offset else f'i {"+" if offset>0 else "-"} {abs(offset)}{lang}'
    rust = ' + '.join(f'a[{index(offset,"")}] * b[{n}]' for n,offset in enumerate(taps))
    base='i' if forward else f'i - {width+1}u64'
    tap='8u64 - k' if mode=='reverse' else 'k'
    return y+' && '+x, domain, rust, base, tap, 5 if mode=='spaced' else 1

def build(driver, folder, form, height, width, mode):
    count = height*width
    pred, domain, oracle, base, tap, spacing = terms(height,width,mode)
    folder.mkdir(parents=True)
    (folder/'main.mec').write_text(source.substitute(count=count,width=width,mech_domain=pred,base=base,tap=tap,spacing=spacing))
    write(folder/'inputs.json',{k:dict(shape=[1,n],element='i64',values=[0]*n) for k,n in [('a',count),('b',9)]})
    command = 'emit-compact' if form=='original' else 'emit-compact-decoded'
    result = json.loads(run([driver,'main.mec','inputs.json','0',command+'=entry.o'],folder,'compile'))
    assert result['status']=='ok',result
    obj=folder/'entry.o'
    m=read(folder/'entry.metadata.json')
    assert (m['input_words'], m['output_words'])==(12,6)
    offsets={bytes.fromhex(x['name'].removeprefix('mech-source-input-')).decode():x['input_offset'] for x in m['inputs']}
    rust=runner.replace('i/W>0 && i/W<N/W-1 && i%W>0 && i%W<W-1',domain)
    rust=rust.replace('(a[i-W]+a[i]-a[i+W])*3+(b[i+W]-b[i]+b[i-W])*2',oracle)
    rust=rust.replace('N as u64,N as u64,1,N as u64', 'data.len() as u64,data.len() as u64,1,data.len() as u64')
    rust=rust.replace('let mut b:Vec<i64>=(0..N)', 'let mut b:Vec<i64>=(0..9)')
    rust=rust.replace('b[N/2]=-17','b[4]=-17').replace('b[9]=-32768', 'b[6]=-32768')
    rust=rust.replace('if trial%3==1 { b[0]=i64::MIN; b[N-1]=i64::MAX; }','')
    rust=rust.replace('let b=if trial%3==2 {&a} else {&b}', 'let b=if trial%3==2 {&a[..9]} else {&b}')
    assert rust.count('}else{ b[i] };')==1
    rust=rust.replace('}else{ b[i] };', '}else{ 0 };')
    rust=rust.replace('MAXIMAL','4096').replace('SYMBOL',m['symbol']).replace('WIDTH',str(width)).replace('SIZE',str(count))
    rust=rust.replace('PORTA',str(offsets['a'])).replace('PORTB',str(offsets['b']))
    (folder/'probe.rs').write_text(rust.rstrip().removesuffix('}') + late_checks.replace('PORTA',str(offsets['a'])).replace('PORTB',str(offsets['b'])).replace('SYMBOL',m['symbol']).replace('DOMAIN',domain).replace('ORACLE',oracle) + '}\n')
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    outputs=run(['./probe'],folder,'execute')
    (folder/'probe.stdout').write_text(outputs)
    asm=subprocess.check_output([OBJDUMP,'-d',obj],text=True)
    count_ext = asm.count('ext.16b')
    return outputs,digest(obj),count_ext


late_checks = r'''
    // Force original checked evaluation to fail near the last band after
    // the earlier output cells could already have been written privately.
    let mut a = vec![1i64; N];
    let b = [2i64; 9];
    let late = (N/W - 3)*W + W/2;
    let mut inp = [0; 12];
    inp[PORTA..PORTA+6].copy_from_slice(&view(&a));
    inp[PORTB..PORTB+6].copy_from_slice(&view(&b));
    for value in [i64::MAX, 16_000, i64::MIN, -32_768, 1] {
        a[late] = value;
        let mut out = [u64::MAX; 6];
        let ret = unsafe { SYMBOL((&mut heap as *mut Heap).cast(), inp.as_ptr(), out.as_mut_ptr()) };
        match value {
            i64::MIN | i64::MAX => {
                assert_ne!(ret.status, 0);
                assert_eq!(out,[u64::MAX;6]);
            }
            _ => {
                assert_eq!(ret.status, 0);
                assert_eq!(out[1],N as u64);
                let data=unsafe { std::slice::from_raw_parts(out[0] as *const i64,N) };
                for (i,&actual) in data.iter().enumerate() {
                    let expect = if DOMAIN { ORACLE } else { 0 };
                    assert_eq!(actual,expect,"{} {}",late,i);
                }
            }
        }
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
        println!("late {} {} {}",late,value,ret.origin);
    }
'''

def compare(job):
    (h,w,mode),form=job
    label=f'{mode}/{h}x{w}/{form}'
    directory=root/label
    a,old,_=build(parent,directory/'before',form,h,w,mode)
    b,new,_=build(candidate,directory/'after',form,h,w,mode)
    assert a==b and len(b.splitlines())==101,label
    assert sum(line.startswith('late ') for line in b.splitlines())==5
    if (h,w)==(29,41):
        assert old==new,label
    print(label,101,'banded' if old!=new else 'unchanged',flush=True)
    return label,dict(changed=old!=new,cases=101,words=h*w*96)

with ThreadPoolExecutor(max_workers=3) as pool:
    results=dict(pool.map(compare,product(layouts,('original','decoded'))))
assert sum(v['changed'] for v in results.values())>=8
write(root/'results.json',results)
print(len(results),'fixture forms;',sum(v['cases'] for v in results.values()),'checked cases',flush=True)
