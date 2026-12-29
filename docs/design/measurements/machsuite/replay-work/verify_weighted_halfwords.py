"""Exercise exact paired copies, shifted inputs and literal edges."""
from concurrent.futures import ThreadPoolExecutor
from itertools import accumulate, product
from math import prod
from pathlib import Path
import json
import shutil
import sys

from recover_workers import REPOSITORY, digest, read, run, write

base, candidate = (Path(p).resolve() for p in sys.argv[1:3])
out = Path(sys.argv[3]).resolve()
# Exact, clipped and asymmetric rows. The negative shift denotes a literal edge.
geometries = (
    ((6, 12, 6), ((1, 5), (1, 11), (1, 5))),
    ((7, 8, 5), ((1, 6), (1, 7), (1, 4))),
    ((8, 7, 5), ((1, 7), (1, 6), (1, 4))),
    ((9, 8, 6), ((1, 8), (1, 7), (1, 5))),
    ((11, 8, 6), ((2, 8), (1, 7), (1, 5))),
    ((24, 10, 6), ((2, 17), (1, 8), (1, 5))),
    ((8, 7, 4, 4), ((1, 7), (1, 6), (1, 3), (1, 3))),
    ((16, 8, 5), ((1, 15), (1, 7), (1, 4))),
    ((24, 7, 6), ((2, 23), (1, 6), (1, 5))),
    ((32, 8, 5), ((5, 31), (1, 7), (1, 4))),
    ((40, 6, 7), ((1, 36), (1, 5), (1, 6))),
    ((16, 12), ((1, 15), (1, 11))),
    ((18, 8), ((3, 9), (0, 8))),
    ((15, 10), ((1, 13), (1, 9))),
)

harness = r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::Heap;
use core::ffi::c_void;
#[repr(C)] struct Status { status: u64, origin: u64 }
unsafe extern "C" { fn ENTRY(heap: *mut c_void, bytes: *const u64, result: *mut u64) -> Status; }

const CELLS: usize = CELLS_VALUE;
const EXTENTS: &[(usize, usize, usize, usize)] = &EXTENTS_VALUE;
const EDGE_SHIFT: i64 = EDGE_VALUE;
const INPUT_CELLS: usize = CELLS + if EDGE_SHIFT > 0 { EDGE_SHIFT as usize } else { 0 };

fn view(values: &[i64]) -> [u64; 6] {
    let len = values.len() as u64;
    [values.as_ptr() as u64, len, len, 1, len, 0]
}

fn main() {
    let mut heap = Heap::new();
    let terms = 2 * EXTENTS.iter().filter(|&&(_, size, lo, hi)| lo > 0 && hi < size).count() as i64;
    let bound = 32766 / terms;
    for kind in 0..24 {
        let mut input: Vec<i64> = (0..INPUT_CELLS).map(|i| ((i*971+kind*131)%419) as i64 - 199).collect();
        let mut coeff = [631i64 - kind as i64 * 227, (kind as i64 - 6) * 109];
        match kind {
            0 => input.fill(-1),
            1 => coeff.fill(0),
            2 => { input[CELLS/2] = -32768; coeff[0] = 32767; },
            3 => { input[CELLS/2] = 131073; coeff[1] = -65537; },
            4 => coeff.fill(-15611),
            5 => for x in &mut input { *x = x.abs(); },
            6 => for x in &mut input { *x = -*x; },
            7..=10 => {
                let value = [bound, -bound, bound + 1, -bound - 1][kind - 7];
                input.fill(value);
                coeff = [3, -2];
            }
            12 => coeff=[0,-1],
            13 => coeff=[-bound,bound],
            14 => coeff=[bound+1,0],
            15 => { coeff=[-1,1]; input.fill(-bound); },
            16..=19 => {
                coeff = [7, -4];
                let narrow = 32767 / (7 + 4 * terms);
                input.fill([narrow, -narrow, narrow+1, -narrow-1][kind-16]);
            }
            20 => { coeff = [0, 0]; input.fill(bound); }
            21 => { coeff = [17, -13]; input.fill(0); input[INPUT_CELLS-1] = 4096; }
            22 => { coeff = [-2, -3]; input.fill(-31); }
            23 => { coeff = [bound, bound]; input.fill(2); }
            _ => {}
        }
        let mut input_words = [0; 12];
        input_words[PORT_GRID..PORT_GRID+6].copy_from_slice(&view(&input));
        input_words[PORT_COEFF..PORT_COEFF+6].copy_from_slice(&view(&coeff));
        let mut result = [u64::MAX; 6];
        let ret = unsafe { ENTRY((&mut heap as *mut Heap).cast(), input_words.as_ptr(), result.as_mut_ptr()) };
        assert_eq!(ret.status, 0);
        assert_eq!((result[1], result[3], result[4]), (CELLS as u64, 1, CELLS as u64));
        let actual = unsafe { std::slice::from_raw_parts(result[0] as *const i64, CELLS) };
        for (idx, &got) in actual.iter().enumerate() {
            let active = EXTENTS.iter().all(|&(stride, size, lo, hi)| {
                (lo..hi).contains(&(idx / stride % size))
            });
            let expected = if active {
                let neighbors = EXTENTS.iter().filter(|&&(_, size, lo, hi)| lo > 0 && hi < size)
                    .map(|&(stride, _, _, _)| input[idx-stride] + input[idx+stride]).sum::<i64>();
                coeff[0] * input[idx] + coeff[1] * neighbors
            } else if EDGE_SHIFT >= 0 {
                input[idx + EDGE_SHIFT as usize]
            } else {
                -13
            };
            assert_eq!(got, expected, "case {kind} cell {idx}");
        }
        println!("{kind} {} {} {}", ret.origin, heap.counters.payload_requests, heap.counters.initialized_bytes_copied);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}
"""

def compile_and_run(driver, directory, dimensions, bounds, edge_shift, form):
    cells = prod(dimensions)
    input_cells = cells + max(edge_shift, 0)
    axes = list(zip(accumulate((1, *dimensions[:-1]), lambda a, b: a*b), dimensions, bounds))
    tests = []
    neighbors = []
    for k, (stride, size, (lo, hi)) in enumerate(axes):
        if (lo, hi) == (0, size):
            continue
        point = f'((i - 1u64) / {stride}u64)'
        if k != len(axes)-1:
            point += f' % {size}u64'
        coordinate = f'a{k}'
        tests.append((coordinate, point, f'{coordinate} >= {lo}u64 && {coordinate} < {hi}u64'))
        if lo > 0 and hi < size:
            neighbors.extend((f'grid[i - {stride}u64]', f'grid[i + {stride}u64]'))
    edge = 'grid[i + 1u64]' if edge_shift == 1 else 'grid[i]' if edge_shift == 0 else '-13i64'
    source = (
        f'cell(grid<[i64]:1,{input_cells}>, coeff<[i64]:1,2>, i<u64>) => (v<i64>) :=\n'
        + ''.join(f'  {coord} := {point}\n' for coord,point,_ in tests)
        + '  active := ' + ' && '.join(test for _,_,test in tests) + '\n'
        + f'  v := (active? | true => grid[i] * coeff[1u64] + ({" + ".join(neighbors)}) * coeff[2u64] | false => {edge}).\n'
        + f'[cell(grid, coeff, i) | i <- 1u64..={cells}u64]\n'
    )
    directory.mkdir(parents=True)
    (directory/'main.mec').write_text(source)
    write(directory/'inputs.json', {
        'grid': dict(shape=[1,input_cells], element='i64', values=[0]*input_cells),
        'coeff': dict(shape=[1,2], element='i64', values=[0,0]),
    })
    mode = 'emit-compact' if form == 'original' else 'emit-compact-decoded'
    reply = json.loads(run([driver, 'main.mec', 'inputs.json', '0', mode+'=entry.o'], directory, 'emit'))
    assert reply['status'] == 'ok', reply
    data = read(directory/'entry.metadata.json')
    assert (data['input_words'], data['output_words']) == (12,6)
    extents = '[' + ', '.join(f'({a},{size},{lo},{hi})' for a,size,(lo,hi) in axes) + ']'
    code = (harness.replace('ENTRY', data['symbol'])
            .replace('CELLS_VALUE', str(cells)).replace('EXTENTS_VALUE', extents)
            .replace('EDGE_VALUE', str(edge_shift)))
    for slot in data['inputs']:
        name = bytes.fromhex(slot['name'].removeprefix('mech-source-input-')).decode()
        code = code.replace('PORT_'+name.upper(), str(slot['input_offset']))
    (directory/'probe.rs').write_text(code)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime', directory/'compact_runtime')
    run(['rustc', '--edition=2024', '-O', '--cfg', 'feature="canonical-native-runtime"',
         '-C', 'link-arg=entry.o', 'probe.rs', '-o', 'probe'], directory, 'link')
    result = run(['./probe'], directory, 'compare')
    assert len(result.splitlines()) == 24
    return result, digest(directory/'entry.o')

def verify(spec):
    (dimensions, bounds), edge_shift, form = spec
    geometry = 'x'.join(map(str, dimensions))
    case = f'{geometry}/{edge_shift}/{form}'
    a, b = [compile_and_run(driver, out/case/role, dimensions, bounds, edge_shift, form)
            for driver,role in ((base,'A'), (candidate,'B'))]
    assert a[0] == b[0], case
    changed = a[1] != b[1]
    # A copied edge can refer to any shifted tap in the expression.
    # Literal edges and rows lacking a complete vector keep the old body.
    if len(dimensions) == 2 or edge_shift < 0 or dimensions[0] % 8:
        assert not changed, case
    print(case, 'changed' if changed else 'same', flush=True)
    return case, dict(changed=changed, checks=24)

with ThreadPoolExecutor(max_workers=3) as pool:
    evidence = dict(pool.map(verify, product(geometries, (-1, 0, 1), ('original', 'decoded'))))
assert sum(row["checks"] for row in evidence.values()) == 2016
for geometry in ("8x7x5", "16x8x5", "24x7x6", "32x8x5", "40x6x7"):
    assert any(name.startswith(geometry + "/") and row["changed"] for name, row in evidence.items())
write(out/'results.json', evidence)
