"""Independent causal filter checks for automatic private result and scratch owners."""
import argparse
import hashlib
import shutil
from pathlib import Path
import struct
import subprocess
import tempfile

from scale_build import ports
from scale_run import check, h, read, sha


def application(rows, width):
    col = f'[f64]:{width},1'
    mat = f'[f64]:{rows},{width}'
    # Two forward recurrences with different signs and gains. Both read the
    # same immutable row. There is no column pass or exponential coefficient.
    return f"""#Echo(line<{col}>, gain<f64>) => <{col}>
  | :Step(cells<{col}>, position<u64>, previous<f64>)
  | :End(cells<{col}>).
#Echo(line, gain) -> :Step([0.0 | j <- 1u64..={width}u64]', 1u64, 0.0)
  :Step(cells, position, previous)
    | position <= {width}u64 -> {{
        y := line[position] - gain * previous
        ~next := cells
        next[position] = y
      }} -> :Step(next, position + 1u64, y)
    | * -> :End(cells)
  :End(cells) => cells.
combine(samples<{mat}>, first<f64>, second<f64>) => <{mat}> :=
  [(#Echo([samples[i,j] | j <- 1u64..={width}u64]', first)) - (#Echo([samples[i,j] | j <- 1u64..={width}u64]', second)) | i <- 1u64..={rows}u64]'.
combine(signal<{mat}>, left<f64>, right<f64>)
"""


def build(cli, folder, rows, width):
    folder.mkdir()
    src, cfg, app = [folder/f for f in ('echo.mec', 'shape.mcfg', 'app')]
    src.write_text(application(rows, width))
    cfg.write_text('config := {build: {matrix-shapes: {signal: [%d %d]}}}\n' % (rows,width))
    cp = subprocess.run([cli, '--config', cfg, 'build', '--backend', 'compact', '--keep-project',
                         '--name', 'test-numeric', '--profile', 'release', '--out', app, src],
                        cwd=folder, env=h['ENV'], capture_output=True, text=True)
    check(cp.returncode == 0, cp.stderr[-750:])
    return app


def denied_reservations(app, input_path, expected, capacities, *, checked_output=False):
    """Relink the unchanged native object with a single-use allocation fault."""
    project = app.parent/'app.project'
    copy = app.parent/'fault.project'
    shutil.copytree(project, copy)
    runtime = copy/'compact_runtime/mod.rs'
    marker = '        if stride == 0 || alignment == 0 || !alignment.is_power_of_two() {'
    observer = """
fn deny_attempt(capacity: usize, live: u64) -> bool {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static INDEX: AtomicUsize = AtomicUsize::new(0);
        let ordinal = INDEX.fetch_add(1, Ordering::Relaxed);
        let deny: usize = std::env::var("DENY").unwrap().parse().unwrap();
        if ordinal <= deny + 1 {
            eprintln!("allocation {ordinal} {capacity} {live}");
        }
        ordinal == deny
}
"""
    instrumentation = """
        if deny_attempt(capacity, self.counters.live_payload_bytes) { return Err(ALLOCATION); }
"""
    text = runtime.read_text()
    check(text.count(marker) == 1, 'unrecognized allocation implementation')
    runtime.write_text(text.replace(marker, instrumentation+marker)+observer)
    if checked_output:
        # A terminal packet may reserve its result inline, bypassing the
        # general allocator. Deny that claim before it changes the heap.
        pair = copy/'compact_runtime/f64_output_pair.rs'
        symbol = 'pub unsafe extern "C" fn mech_compact_allocate_checked_inline_f64_output('
        prefix, body = pair.read_text().split(symbol)
        position = body.index('    if length == 0')
        refusal = """
    if super::deny_attempt(length, heap.counters.live_payload_bytes) {
        return Err(super::ALLOCATION).into();
    }
"""
        pair.write_text(prefix+symbol+body[:position]+refusal+body[position:])
    check(sha(copy/'entry.o') == sha(project/'entry.o'), 'changed generated object')
    h['run'](['rustc', '--edition=2024', '--crate-name', 'mech_compact_app',
              '--cfg', 'feature="canonical-native-runtime"', '-C', 'link-arg=entry.o',
              'main.rs', '-o', 'fault', '-O'], copy)
    records = []
    for ordinal, target in enumerate(capacities):
        trial = subprocess.run([copy/'fault', input_path], env=dict(h['ENV'], DENY=str(ordinal)),
                               capture_output=True)
        trace = [list(map(int, line.split()[1:])) for line in trial.stderr.decode().splitlines()
                 if line.startswith("allocation ")]
        check(trial.returncode == 0 and trial.stdout == expected, (target, trial.stderr[-450:]))
        check(len(trace) == ordinal+2 and trace[ordinal][1] == target, ('missed owner', target, trace))
        check(trace[ordinal+1][2] == 0, ('private result remained live on replay', trace))
        records.append(dict(request=ordinal, capacity=target, trace=trace,
                            result=hashlib.sha256(trial.stdout).hexdigest()))
    return records


def probe(folder, args, rows, width, output_owner, scratch_owner):
    folder.mkdir()
    old, new = [build(c, folder/tag, rows, width) for c,tag in [(args.before,'old'),(args.after,'new')]]
    meta = read(new.parent/'app.project/entry.metadata.json')
    plans = meta.get('closed_row_generators', [])
    rec = dict(shape=[rows, width], source=sha(new.parent/'echo.mec'), apps=[sha(old), sha(new)],
               checks=[], generators=plans, declines=meta.get('managed_generator_declines'))
    check(len(plans) == 1 and 'paired_rows' in plans[0], ('missing pair', rows, width))
    plan = plans[0]
    # The generator forms columns. The source transposes its completed result.
    check(plan['destination_shape'] == [width, rows] and plan['private_extent_bytes'] <= 65536,
          ('frame', plan))
    check((plan.get('private_output_owner', False), plan.get('private_scratch_owner', False)) ==
          (output_owner, scratch_owner), ('unexpected allocation', plan))
    check(plan['paired_rows']['one_row_tail'] == rows % 2, 'incorrect tail')
    print(rows, width, [(x.get('private_output_owner'), x.get('private_scratch_owner'),
                         'paired_rows' in x) for x in plans], rec['declines'], flush=True)
    path = folder/'input'
    for mode in ('regular', 'signed', 'overflow', 'shape-miss'):
        left, right = (1e250 if mode == 'overflow' else -0.375), 0.1875
        v = [((i*37)%199 - 98)/256 for i in range(rows*width)]
        if mode == 'signed':
            v = [-0.0 if i % 3 else 0.0 for i in range(rows*width)]
        lines = dict(signal=f"signal {rows+(mode=='shape-miss')} {width} "+' '.join(map(str,v)),
                     left=f'left {left}', right=f'right {right}')
        path.write_text(''.join(lines[k]+'\n' for k in ports(meta)))
        def run(app, lane):
            return subprocess.run([app, path, lane, '0'], env=h['ENV'], capture_output=True)
        baseline = run(old, 'entry')
        for lane in ('entry', 'whole'):
            trial = run(new, lane)
            check((trial.returncode,trial.stdout)==(baseline.returncode,baseline.stdout),
                  (rows, width, mode, lane, trial.stderr[-300:],baseline.stderr[-300:]))
        if mode == 'shape-miss':
            check(baseline.returncode != 0, 'invalid shape accepted')
        elif mode != 'overflow':
            check(baseline.returncode == 0, baseline.stderr[-300:])
            words = baseline.stdout.split()
            check(list(map(int,words[:2])) == [rows,width] and len(words) == 2+rows*width, 'shape')
            for i, x in enumerate(v):
                if i % width == 0:
                    a, b = 0., 0.
                a, b = x-left*a, x-right*b
                check(struct.pack('d', float(words[2+i])) == struct.pack('d',a-b), ('bits',i))
            if mode == 'regular' and output_owner:
                capacities = [rows*width] + ([plan['scratch_cells']] if scratch_owner else [])
                rec['denials'] = denied_reservations(new, path, baseline.stdout, capacities)
        rec['checks'].append(dict(mode=mode, status=baseline.returncode, input=sha(path),
                                  output=hashlib.sha256(baseline.stdout).hexdigest()))
    return rec


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    for key in ('before', 'after', 'out'):
        parser.add_argument('--'+key, required=True, type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        results = [probe(Path(tmp)/str(i),args,*dims) for i,dims in
                   enumerate([(11, 37, False, False), (97, 89, True, False), (98, 106, True, False),
                              (13, 673, True, True), (14, 814, True, True)])]
    h['write'](args.out, results)
