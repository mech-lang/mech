"""Exercise packed adjacent origins with exact seed bits, changing keys and odd and even occupancy."""
import json
from pathlib import Path
import shutil
import sys

from recover_workers import REPOSITORY, digest, read, run, write

base, stem = sys.argv[1:3]
root = Path.cwd()
out = root / (stem + '-memo-packed')

# This is the project's Mech fixture. Keep its checked neighbor machine
# and call it in a deliberately irregular order from a second machine.
source = Path('cases/md-grid/small/main.mec').read_text().split('unused-particle(', 1)[0]
source = source.replace('bz<u64>) =>', 'bz<u64>, seed<f64>) =>')
source = source.replace('point, bx, by, bz) -> :Block(0u64, 0.0, 0.0, 0.0)',
                        'point, bx, by, bz, seed) -> :Block(0u64, seed, seed, seed)').rstrip()
source += '''

#Queries(counts<[u64]:27,1>, xs<[f64]:270,1>, ys<[f64]:270,1>, zs<[f64]:270,1>, points<[u64]:1,12>, lefts<[u64]:1,12>, middles<[u64]:1,12>, rights<[u64]:1,12>, seeds<[f64]:1,12>) => <([f64]:12,1, [f64]:12,1, [f64]:12,1)>
  | :Start
  | :Visit(i<u64>, fx<[f64]:12,1>, fy<[f64]:12,1>, fz<[f64]:12,1>)
  | :Done(fx<[f64]:12,1>, fy<[f64]:12,1>, fz<[f64]:12,1>).
#Queries(counts, xs, ys, zs, points, lefts, middles, rights, seeds) -> :Start
  :Start -> {
    zero := [0.0 | i <- 1u64..=12u64]'
  } -> :Visit(1u64, zero, zero, zero)
  :Visit(i, fx, fy, fz)
    | i > 12u64 -> :Done(fx, fy, fz)
    | * -> {
        (x, y, z) := #PointForce(counts, xs, ys, zs, points[i], lefts[i], middles[i], rights[i], seeds[i])
        ~a := fx
        ~b := fy
        ~c := fz
        a[i] = x
        b[i] = y
        c[i] = z
      } -> :Visit(i + 1u64, a, b, c)
  :Done(fx, fy, fz) => (fx, fy, fz).

#Queries(counts<[u64]:27,1>, xs<[f64]:270,1>, ys<[f64]:270,1>, zs<[f64]:270,1>, points<[u64]:1,12>, lefts<[u64]:1,12>, middles<[u64]:1,12>, rights<[u64]:1,12>, seeds<[f64]:1,12>)
'''

source = source.replace(":27,1>", ":36,1>").replace(":270,1>", ":360,1>")
source = source.replace("x < 4u64", "x < 5u64")

HARNESS = r'''
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::Heap;
use std::ffi::c_void;

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn SYMBOL(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn view(data: &[u64], rows: u64, cols: u64) -> [u64; 6] {
    let n = data.len() as u64;
    assert_eq!(n, rows * cols);
    [data.as_ptr() as u64, n, n, rows, cols, 0]
}

fn reference(p: u64, key: [u64; 3], seed: u64, lengths: &[u64; 36], xyz: &[[u64; 360]; 3]) -> Option<[u64; 3]> {
    let mut result = [f64::from_bits(seed); 3];
    for off in 0..27u64 {
        let position = [key[0].checked_add(off/9)?, key[1].checked_add((off/3)%3)?, key[2].checked_add(off%3)?];
        if position.iter().zip([4,3,3]).any(|(&d,limit)| d==0 || d>limit) { continue; }
        let ordinal = ((position[0] - 1)*9 + (position[1]-1)*3 + position[2]-1) as usize;
        let first = ordinal as u64 * 10 + 1;
        let end = first.checked_add(lengths[ordinal])?;
        for q in first..end {
            let origin = [(p.checked_sub(1)? as usize),(q as usize)-1];
            let [a,b] = origin.map(|i| [xyz[0].get(i),xyz[1].get(i),xyz[2].get(i)]);
            let left = [f64::from_bits(*a[0]?),f64::from_bits(*a[1]?),f64::from_bits(*a[2]?)];
            let right = [f64::from_bits(*b[0]?),f64::from_bits(*b[1]?),f64::from_bits(*b[2]?)];
            if left==right { continue; }
            let [dx,dy,dz] = std::array::from_fn(|axis| left[axis]-right[axis]);
            let inverse = 1.0 / (dx*dx + dy*dy + dz*dz);
            let power = inverse * inverse * inverse;
            let force = inverse * (power * (1.5 * power - 2.0));
            for (axis, delta) in [dx,dy,dz].into_iter().enumerate() {
                result[axis] += force * delta;
            }
        }
    }
    Some(result.map(f64::to_bits))
}

fn main() {
    let mut heap = Heap::new();
    for kind in 0..128 {
        let mut lengths = [5; 36];
        if kind % 2 == 0 { lengths[1] = 4; }
        let mut xyz: [[u64; 360]; 3] = std::array::from_fn(|axis| {
            std::array::from_fn(|i| (((i*13 + axis*59)%361) as f64 / 19.0).to_bits())
        });
        let mut points = [1,2,3,4,5,11,12,13,14,15,1,2];
        let mut keys = [[0u64; 12]; 3];
        let mut seeds = [0.0f64.to_bits(); 12];
        match kind % 32 {
            1 => seeds[1] = 1.0f64.to_bits(),
            2 => keys[0][1] = 1,
            3 => { points[1]=3; points[2]=2; },
            4 => seeds.fill((-0.0f64).to_bits()),
            5 => points[11]=0,
            6 => lengths[26]=u64::MAX,
            7 => {
                keys[0][1]=2;
                keys[1][1]=2;
                keys[2][1]=2;
            }
            8 => seeds[2] = (-0.0f64).to_bits(),
            9 => seeds[3] = 1.0f64.to_bits(),
            10 => keys[2][2] = 1,
            11 => keys[1][3] = 1,
            12 => points.swap(2,3),
            13 => points[2] = 0,
            14 => points[3] = u64::MAX,
            15 => points[0..4].copy_from_slice(&[7,8,9,10]),
            16 => lengths[0] = 1,
            17 => lengths[0] = 2,
            18 => lengths[0] = 3,
            19 => lengths[0] = 4,
            20 => lengths[0] = 0,
            21 => { lengths[0] = 10; points[0..4].copy_from_slice(&[7,8,9,10]); },
            22 => { lengths[0] = 10; points[0..4].copy_from_slice(&[8,9,10,11]); },
            23 => { lengths[0] = 8; points[0..5].copy_from_slice(&[1,2,3,4,1]); },
            24 => {lengths[0]=3;seeds[1]=(-0.0f64).to_bits();},
            25 => {lengths[0]=3;seeds[2]=2.0f64.to_bits();},
            26 => {lengths[0]=3;keys[2][2]=1;},
            27 => {lengths[0]=7;points[0..8].copy_from_slice(&[1,2,3,4,5,6,7,8]);},
            28 => {lengths[35]=10;points[0..4].copy_from_slice(&[358,359,360,1]);},
            29 => {lengths[0]=3;points.swap(1,2);},
            30 => {lengths[0]=3;points[2]=0;},
            31 => {lengths[35]=10;points[0..4].copy_from_slice(&[358,359,360,361]);},
            _ => {}
        }
        match kind / 32 {
            1 => { xyz[0][0]=0x7ff0_0000_0000_0042; xyz[1][1]=f64::INFINITY.to_bits(); },
            2 => { xyz[0][1]=xyz[0][0]; xyz[2][2]=(-0.0f64).to_bits(); },
            3 => for bank in &mut xyz { bank.fill((-0.0f64).to_bits()) },
            _ => {}
        }
        let mut input = [0; INPUT_WORDS];
        for (base, bank, rows, cols) in [
            (PORT_COUNTS, &lengths[..], 36, 1),
            (PORT_XS, &xyz[0][..],360,1),
            (PORT_YS, &xyz[1][..],360,1),
            (PORT_ZS, &xyz[2][..],360,1),
            (PORT_POINTS,&points[..],1,12),
            (PORT_LEFTS,&keys[0][..],1,12),
            (PORT_MIDDLES,&keys[1][..],1,12),
            (PORT_RIGHTS,&keys[2][..],1,12),
            (PORT_SEEDS,&seeds[..],1,12),
        ] {
            input[base..base+6].copy_from_slice(&view(bank,rows,cols));
        }
        let expected: Option<Vec<_>> = (0..12).map(|i| reference(
            points[i], [keys[0][i],keys[1][i],keys[2][i]], seeds[i], &lengths, &xyz,
        )).collect();
        let mut output = [u64::MAX; 18];
        let status = unsafe { SYMBOL((&mut heap as *mut Heap).cast(),input.as_ptr(),output.as_mut_ptr()) };
        assert_eq!(status.status==0,expected.is_some(),"{kind}");
        let mut actual = Vec::new();
        if let Some(expected) = expected {
            for (axis, d) in output.chunks_exact(6).enumerate() {
                assert_eq!((d[1],d[3],d[4]),(12,12,1));
                assert!(d[5]!=0);
                let view = unsafe { std::slice::from_raw_parts(d[0] as *const u64,12) };
                for (i,&word) in view.iter().enumerate() {
                    let want = expected[i][axis];
                    assert!(word==want || (f64::from_bits(word).is_nan() && f64::from_bits(want).is_nan()),
                            "{kind} {axis} {i} {word:016x} {want:016x}");
                }
                actual.extend_from_slice(view);
            }
        } else {
            assert_eq!(output,[u64::MAX;18]);
        }
        println!("{kind} {} {} {:?} {}", status.status, status.origin, actual, heap.counters.payload_requests);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
    }
}
'''

def compile_case(label, form, directory):
    directory.mkdir(parents=True)
    driver = root / (label+'-compiler/candidate-driver')
    (directory/'main.mec').write_text(source)
    specs = {k: (r,c,t) for k,r,c,t in (
        ('counts',36,1,'u64'), ('xs',360,1,'f64'), ('ys',360,1,'f64'), ('zs',360,1,'f64'),
        ('points',1,12,'u64'), ('lefts',1,12,'u64'), ('middles',1,12,'u64'), ('rights',1,12,'u64'),
        ('seeds',1,12,'f64'),
    )}
    write(directory/'inputs.json', {k: {'shape':[r,c], 'element':t, 'values':[0]* (r*c)}
                                    for k,(r,c,t) in specs.items()})
    mode = 'emit-compact' if form=='original' else 'emit-compact-decoded'
    result = json.loads(run([driver,'main.mec','inputs.json','0',mode+'=entry.o'],directory,'emit'))
    assert result['status']=='ok', result
    info = read(directory/'entry.metadata.json')
    assert info['output_words']==18 and info['input_words']==54
    grid, = (r for r in info['ordered_float_range_folds'] if r['clipped_rank']==3)
    assert grid['ordered_range_schedule_capacity']==27
    assert grid['packed_neighbor_span_bytes']==read(Path(base+'-qualified/md-grid/stock/original/entry.metadata.json'))['ordered_float_range_folds'][0]['packed_neighbor_span_bytes']
    code = HARNESS.replace('SYMBOL', info['symbol']).replace('INPUT_WORDS', str(info['input_words']))
    for slot in info['inputs']:
        name = bytes.fromhex(slot['name'].removeprefix('mech-source-input-')).decode().upper()
        code = code.replace('PORT_'+name, str(slot['input_offset']))
    (directory/'probe.rs').write_text(code)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',directory/'compact_runtime')
    run(['rustc','--edition=2024','-O','--cfg','feature="canonical-native-runtime"','-C','link-arg=entry.o','probe.rs','-o','probe'],directory,'link')
    result = run(['./probe'],directory,'verify')
    stdout = directory/'outcomes.txt'
    stdout.write_text(result)
    return dict(object=digest(directory/'entry.o'),outcomes=digest(stdout),cases=len(result.splitlines()))

verified={}
for form in ('original','decoded'):
    a=compile_case(base,form,out/form/'A')
    b=compile_case(stem,form,out/form/'B')
    assert a['object']!=b['object'] and a['outcomes']==b['outcomes'] and a['cases']==b['cases']==128
    verified[form]=dict(before=a,after=b)
    print(form,b['cases'],flush=True)
write(out/'results.json',verified)
