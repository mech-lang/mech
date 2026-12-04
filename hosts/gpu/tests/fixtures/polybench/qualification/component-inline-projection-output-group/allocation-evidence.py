"""Count worker allocations with timings disabled and output words checked."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
repo = Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
base = here.parent / 'inline-terminal-row-product-result/full-candidate/arm/arm.json'
arm = Path(sys.argv[2]) if len(sys.argv) == 3 else base
label = sys.argv[1]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


manifest = json.loads(arm.read_text())
result = {}
for form in ('original', 'decoded'):
    actor = manifest['boundary_workers']['cases']['gramschmidt'][form]['whole']
    exec_path = Path(actor['argv'][0])
    assert digest(exec_path) == actor['sha256']
    ref = actor['receipt']
    ref_path = Path(ref['path'])
    assert digest(ref_path) == ref['sha256']
    receipt = json.loads(ref_path.read_text())
    inventory = manifest['inventory']['cases']['gramschmidt'][form]
    assert digest(Path(inventory['object']['path'])) == receipt['object_sha256']
    path = here / ('allocation-' + label) / form
    shutil.copytree(exec_path.parent, path)
    shutil.copyfile(repo / 'src/core/tests/support/allocation_probe.rs', path / 'allocation_probe.rs')
    link = receipt['link']
    assert link[0] == 'rustc' and link[-2:] == ['-o', 'worker']
    command = [link[0], '--cfg', 'allocation_probe', *link[1:-1], 'allocator-probe']
    subprocess.run(command, cwd=path, check=True)
    env = {k: v for k, v in os.environ.items() if not k.startswith(('MECH_', 'DYLD_', 'LD_'))}
    raw = subprocess.check_output(['./allocator-probe', 'whole', 'check'], cwd=path, text=True, env=env)
    assert '\nsample ' not in raw
    (path / 'allocator-probe.stdout').write_text(raw)
    words = [line.split()[1] for line in raw.splitlines() if line.startswith('word ')]
    cells = actor['actual']['cells']
    assert len(words) == 2 * cells
    for start in (0, cells):
        assert hashlib.sha256(bytes.fromhex(''.join(words[start:start + cells]))).hexdigest() == actor['actual']['liveout_sha256']
    calls = [list(map(int, line.split()[1:])) for line in raw.splitlines() if line.startswith('allocator ')]
    logical = [list(map(int, line.split()[1:])) for line in raw.splitlines() if line.startswith('logical ')]
    assert len(calls) == len(logical) == 2
    result[form] = {'object': receipt['object_sha256'], 'ordinary_worker': actor['sha256'],
                    'untimed_probe': digest(path / 'allocator-probe'), 'physical_calls_and_bytes': calls,
                    'logical_counts': logical, 'published_liveout': actor['actual']['liveout_sha256']}
    print(form, result[form], flush=True)
(here / ('allocation-' + label + '.json')).write_text(json.dumps(result, indent=2) + '\n')
