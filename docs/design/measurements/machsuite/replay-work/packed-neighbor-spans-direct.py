"""Compare the linked range schedule against the previous emitter and scalar reference."""
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path
import json
import shutil
import sys

from recover_workers import REPOSITORY, digest, read, run, write
from verify_nested_fold import HARNESS
from verify_scaled_edges import form_inputs, source

parent, trial = sys.argv[1:3]
root = Path.cwd()
out = root / (trial + '-direct')
construct = source.replace(':1,8', ':1,16').replace('(slot - 1u64) * 2u64', '(slot - 1u64) * 4u64')
identity = '| xs[k] == xs[point] -> :Items(g, k + 1u64, stop, a, b)'
body = '''| * -> {
        dx := xs[point] - xs[k]
        dy := ys[k] - ys[point]
        term := scale / (dx * dx + dy * dy)
      } -> :Items(g, k + 1u64, stop, a + term * dx, b - term * dy)'''
assert construct.count(identity) == construct.count(body) == 1
all_equal = identity.replace('xs[k] == xs[point]', 'xs[k] == xs[point] && ys[k] == ys[point]')
variants = {
    'adds': construct.replace(identity, all_equal).replace(' b - term * dy)', ' b + term * dy)'),
    'subtracts': construct.replace(identity + '\n    ' + body,
                                  body.replace('| * ->', '| xs[k] != xs[point] || ys[k] != ys[point] ->')
                                  .replace('a + term * dx', 'a - term * dx')
                                  + '\n    ' + identity.replace('xs[k] == xs[point]', '*')),
    'mixed': construct.replace(identity, all_equal),
}

initial = HARNESS.index('        for g in start..4 {')
final = HARNESS.index('                let dx = x0 - x1;', initial)
harness = HARNESS[:initial] + '''
        for g in start..6 {
            let row = end.checked_add(g / 3)?;
            let col = point.checked_add(g % 3)?;
            if row == 0 || col == 0 || row > 2 || col >= 3 { continue; }
            let index = (row - 1)*2 + (col-1);
            if index >= kl { return None; }
            let low = index*4 + 1;
            let high = low.checked_add(lengths[index as usize])?;
            for q in low..high {
                let x1 = get(&xs,xl,q)?;
                let x0 = get(&xs,xl,point)?;
                let y1 = get(&ys,yl,q)?;
                let y0 = get(&ys,yl,point)?;
                if x1 == x0 && y1 == y0 { continue; }
''' + HARNESS[final:]
harness = harness[:harness.index('fn main() {')]
edits = {
    'start.max(4)': 'start.max(6)',
    'a = a + term * dx;': 'a = A_UPDATE;',
    'b = b - term * dy;': 'b = B_UPDATE;',
    'let mut xs = [1., -0., 2., -3., 1., 1., f64::MAX, 2.];':
        'let mut xs = [1., -0., 2., -3., 1., 1., f64::MAX, 2., -0., 1., 2., 1., -3., 2., 0., 1.];',
    'let mut ys = [0., 0., -1., 3., 0., 0., -f64::MAX, 2.];':
        'let mut ys = [0., 0., -1., 3., 2., 0., -f64::MAX, 2., 1., 1., 1., 1., 1., 2., 0., 1.];',
    'let mut lengths = [2u64;4];': 'let mut lengths = [4u64;4];',
    '(x, [x[0],yl,8,1,yl,x[5]])': '(x, [x[0],yl,16,1,yl,x[5]])',
    '12 => lengths = [3,3,1,1],': '''12 => lengths = [3,3,1,1],
        13 => lengths = [4,3,0,1],
        14 => lengths = [1,4,3,4],
        15 => lengths = [1,2,3,4],''',
    '4 => { xs.fill(0.0); ys.fill(-0.0); }':
        '''4 => { xs.fill(0.0); ys.fill(-0.0); }
        16 => xs[3] = f64::from_bits(0xfff0_0000_0000_0013),
        17 => ys[5] = f64::from_bits(0x7ff8_0000_0010_0011),
        18 => xs[3] = f64::from_bits(1),
        19 => { xs[2] = xs[0]; ys[2] = ys[0]; }''',
    '3 => (0.0, -0.0, f64::INFINITY),':
        '''3 => (0.0, -0.0, f64::INFINITY),
        4 => (f64::from_bits(0x7ff8_0000_0000_0310), -0.0, -0.0),''',
}
for before, after in edits.items():
    assert harness.count(before) == 1, before
    harness = harness.replace(before, after)
harness += '''
fn main() {
    for (point, start, end) in [
        (1,0,0), (2,0,1), (1,0,1), (1,0,2), (0,0,0), (4,0,1),
        (0,0,4), (3,0,3), (1,1,0), (1,2,1), (1,3,1), (1,5,1),
        (1,6,1), (1,7,0), (1,u64::MAX,0), (1,0,u64::MAX), (u64::MAX,0,1),
        (1,0,u64::MAX-1), (u64::MAX-2,0,0), (u64::MAX-1,0,0)
    ] {
        for (xl,yl) in [(16,16),(15,16),(16,15),(0,0)] {
            for kind in 0..20 {
                for backing in 0..4 {
                    for seed in 0..5 { check([point,start,end,xl,yl,kind],backing,seed); }
                }
            }
        }
    }
}
'''

def build(variant, form, label, role):
    target = out / variant / form / role
    target.mkdir(parents=True)
    driver = root / (label + '-compiler') / 'candidate-driver'
    (target / 'main.mec').write_text(variants[variant])
    inputs = form_inputs()
    for k in ('xs', 'ys'):
        inputs[k].update(shape=[1,16], values=[0.]*16)
    inputs['lengths']['values'] = [4]*4
    write(target / 'inputs.json', inputs)
    mode = 'emit-compact' if form=='original' else 'emit-compact-decoded'
    result = json.loads(run([driver,'main.mec','inputs.json','0',mode+'=entry.o'],target,'compile'))
    assert result['status']=='ok', result
    metadata = read(target / 'entry.metadata.json')
    [fold] = metadata['ordered_float_range_folds']
    assert fold['clipped_rank']==2, fold
    code = harness.replace('SYMBOL', metadata['symbol']).replace('INPUT_WORDS', str(metadata['input_words']))
    code = code.replace('A_UPDATE', 'a - term * dx' if variant=='subtracts' else 'a + term * dx')
    code = code.replace('B_UPDATE', 'b + term * dy' if variant=='adds' else 'b - term * dy')
    for port in sorted(metadata['inputs'], key=lambda p:-len(p['name'])):
        name = bytes.fromhex(port['name'].removeprefix('mech-source-input-')).decode().upper()
        code = code.replace(name, str(port['input_offset']))
    (target / 'probe.rs').write_text(code)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime', target/'compact_runtime')
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],target,'link')
    stdout = run(['./probe'],target,'execute')
    file = target / 'probe.stdout'
    file.write_text(stdout)
    assert len(stdout.splitlines())==32000
    return dict(obj=digest(target/'entry.o'), cases=32000, checked=digest(file), capacity=fold.get('ordered_range_schedule_capacity'), packed=fold.get('packed_neighbor_span_bytes'))

def compare(pair):
    variant,form = pair
    a = build(variant,form,parent,'before')
    b = build(variant,form,trial,'after')
    assert a['checked']==b['checked'], (variant,form,a,b)
    assert a['capacity']==b['capacity']==4 and a['packed'] is None, (variant,form,a,b)
    expected = 272 if variant!='mixed' else None
    assert b['packed']==expected, (variant,form,a,b)
    assert (a['obj']!=b['obj'])==(expected is not None), (variant,form,a,b)
    print(variant,form,a['cases'],flush=True)
    return variant+'/'+form, dict(before=a,after=b)

with ThreadPoolExecutor(max_workers=3) as pool:
    write(out/'results.json',dict(pool.map(compare,product(variants,('original','decoded')))))
print('192,000 scalar reference, ordered schedules and recovery checks',flush=True)
