"""Check public result placement separately from unmodified timing executables."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

from scale_run import check, h, read, sha
from test_connected_rows import trial


def diagnostic(folder, scratch, data):
    """Relink the unmodified entry and observe its result address and live charge."""
    project = scratch/'project'
    shutil.copytree(folder/'app.project', project)
    meta = read(project/'entry.metadata.json')
    check(not meta['phase_observer'], 'observer changed selection')
    main = project/'main.rs'
    text = main.read_text()
    start = 'let mut heap = Heap::with_owner_storage(&mut storage);'
    end = 'let cleanup = whole.then(Instant::now);'
    check(text.count(start) == text.count(end) == 1, 'unrecognized host')
    text = text.replace(start, '''
    let lo = std::ptr::addr_of!(storage) as usize;
    let hi = lo + size_of::<OwnerStorage>();
    ''' + start)
    text = text.replace(end, '''
    let bytes = (output[1] as usize).checked_mul(8).unwrap();
    let base = output[0] as usize;
    let local = base >= lo && base.checked_add(bytes).unwrap() <= hi;
    let live = heap.counters.live_payload_bytes;
    let requests = heap.counters.payload_requests;
    heap.discard_private();
    eprintln!("{} {} {} {} {} {}", hi-lo, local, requests, bytes, live, heap.counters.live_payload_bytes);
    ''' + end)
    main.write_text(text)
    cmd = ['rustc', '--edition=2024', '-O', '--cfg', 'feature="canonical-native-runtime"',
           '-C', 'link-arg=entry.o', 'main.rs', '-o', 'probe']
    tier = meta.get('host_result_tier')
    if tier:
        cmd.extend(['--cfg', f'feature="{tier}"'])
    subprocess.run(cmd, cwd=project, env=h['ENV'], check=True, capture_output=True)
    def run(executable):
        return subprocess.run([executable, data], env=h['ENV'], capture_output=True, check=True)
    probe = run(project/'probe')
    check(probe.stdout == run(folder/'app').stdout, 'diagnostic changed output')
    size, local, requests, payload, live, released = probe.stderr.decode().split()
    check(requests == '1' and live == payload and released == '0', 'incorrect accounting')
    return dict(app=sha(folder/'app'), object=sha(project/'entry.o'), linked=sha(project/'probe'),
                output=hashlib.sha256(probe.stdout).hexdigest(), tier=tier,
                owner_bytes=int(size), inline=local == 'true', requests=int(requests),
                payload=int(payload), live=int(live), after_drop=int(released))


def placements(args, scratch, *, same_object=True):
    def cases(root):
        return {(r['size'], r['name']):r for r in read(root/'index.json')['cases']}
    before, after = cases(args.old_build), cases(args.new_build)
    check(before.keys() == after.keys(), 'different case inventory')
    records = {}
    for key, row in after.items():
        old = before[key]
        if row['app'] == old['app']:
            continue
        check(all(row[k] == old[k] for k in ('host', 'binding', 'config', 'source'))
              and (row['object'] == old['object']) == same_object,
              ('changed program', key))
        root = scratch/'-'.join(key)
        root.mkdir()
        data = root/'values'
        with data.open('wb') as stream:
            subprocess.run([args.new_build.joinpath(*key)/'entry', 'inputs'],
                           env=h['ENV'], stdout=stream, check=True)
        pair = [diagnostic(folder.joinpath(*key), root/tag, data)
                for tag, folder in [('old',args.old_build), ('new',args.new_build)]]
        check([x['inline'] for x in pair] == [False, True], ('storage placement', key))
        check(pair[0]['output'] == pair[1]['output'], ('different output',key))
        records['/'.join(key)] = dict(input=sha(data), builds=pair)
    check(records, 'no result location changed')
    return records


def limited(cli, folder):
    limits = dict(max_nodes=4096, max_inputs=4096, max_outputs=4096, max_code_bytes=16*1024**2,
                  max_stack_bytes=12*1024, max_definition_table_bytes=128*1024**2)
    (folder/'limit.json').write_text(json.dumps(limits))
    subprocess.run([cli, '--config', 'shape.mcfg', 'build', '--backend', 'compact',
                    '--keep-project', '--profile', 'release', '--name', 'test-numeric',
                    '--native-compile-limits', 'limit.json', '--out', 'limited', 'experiment.mec'],
                   cwd=folder, env=h['ENV'], check=True, capture_output=True)
    case = folder/'limited.project'
    check('host_result_tier' not in read(case/'entry.metadata.json'), 'ignored stack policy')
    return dict(limits=limits, app=sha(folder/'limited'), object=sha(case/'entry.o'))


def transfer(args, root):
    cases = [((8,7,10,16),False), ((11,13,9,17),True), ((14,13,16,22),False),
             ((30,13,16,23),True), ((38,15,14,30),False)]
    results = []
    for i, (dims, extra) in enumerate(cases):
        for declared in (False, True):
            directory = root/f'{i}-{declared}'
            rec = trial(args,directory,dims,declared,extra)
            size = dims[0]*dims[-1]*8
            new = directory/'new'
            info = read(new/'app.project/entry.metadata.json')
            expected = ('compact-native-inline-wide' if 1024 < size <= 4096 else
                        'compact-native-inline-dense-output' if 4096 < size <= 8192 else None)
            rec['tier'] = info.get('host_result_tier')
            check(rec['tier'] == expected, ('wrong tier', dims, declared, rec['tier']))
            check((rec['apps'][0] != rec['apps'][1]) == bool(expected), 'unexpected code change')
            rec['object'] = sha(new/'app.project/entry.o')
            check(rec['object'] == sha(directory/'old/app.project/entry.o'), 'changed object')
            if expected and not declared and i == 2:
                rec['limited'] = limited(args.after, new)
                check(rec['limited']['app'] == rec['apps'][0], 'different constrained host')
            results.append(rec)
    return results


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    for arg in ('before','after','old-build','new-build','out'):
        parser.add_argument('--'+arg, type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        evidence = dict(placement=placements(args,Path(tmp)), transfer=transfer(args,Path(tmp)))
    h['write'](args.out, evidence)
