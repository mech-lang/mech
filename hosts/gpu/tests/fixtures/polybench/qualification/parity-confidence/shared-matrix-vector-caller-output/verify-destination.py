"""Exercise the shared-product destination entry in both source forms."""
import hashlib
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
repo = Path.cwd()
fixture = repo / 'hosts/gpu/tests/fixtures/polybench/mvt.mec'
runtime = repo / 'hosts/gpu/src/native_artifact/compact_runtime'
link = runpy.run_path(str(repo / 'scripts/qualify-polybench-compact-call.py'))['compact_runtime_link']
env = {name: value for name, value in os.environ.items() if not name.startswith(('MECH_', 'DYLD_', 'LD_'))}
driver = Path(sys.argv[1]).resolve()
output = Path(sys.argv[2]).resolve()
output.mkdir()
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

rows = {}
for name, r, c in [('fixed', 40, 40), ('swapped', 12, 60)]:
    source = fixture
    if name == 'swapped':
        source = output / 'swapped.mec'
        source.write_text("a := A<[f64]>\n(x2<[f64]> + a' ** y-2<[f64]>, a ** y-1<[f64]> + x1<[f64]>)\n")
    ports = {'A': (r, c, 0), 'y-1': (c, 1, 1), 'y-2': (r, 1, 2), 'x1': (r, 1, 3), 'x2': (c, 1, 4)}
    for form in ('original', 'decoded'):
        folder = output / f'{name}-{form}'
        folder.mkdir()
        inputs = {port: {'shape': [r, c], 'values': [1.]*(r*c)} for port, (r,c,_) in ports.items()}
        (folder / 'inputs.json').write_text(json.dumps(inputs))
        obj = folder / 'entry.o'
        mode = 'emit-compact' if form == 'original' else 'emit-compact-decoded'
        with (folder / 'emit.log').open('w') as log:
            subprocess.run([driver, source, folder/'inputs.json', '0', f'{mode}={obj}'],
                           env=env, stdout=log, stderr=log, check=True)
        meta = json.loads((folder / 'entry.metadata.json').read_bytes())
        direct = meta['borrowed_f64_inputs']['direct_results']
        assert direct['cells'] == r+c
        order = [bytes.fromhex(port['name'].rsplit('-',1)[1]).decode() for port in meta['inputs']]
        (folder / 'layout.rs').write_text(
            f'const CELLS: usize = {r+c};\nconst PORTS: [(usize, usize, usize); 5] = {[ports[name] for name in order]};\n'
        )
        shutil.copyfile(here/'witness.rs',folder/'main.rs')
        (folder/'compact_runtime').symlink_to(runtime, target_is_directory=True)
        command = link(['rustc', '--edition=2024', '-C', 'opt-level=2', '-C', 'panic=abort',
                        '-C', 'link-arg=entry.o', 'main.rs', '-o', 'witness'], obj)
        with (folder/'link.log').open('w') as log:
            subprocess.run(command,cwd=folder,env=env,stdout=log,stderr=log,check=True)
        run=subprocess.run([folder/'witness'], cwd=folder, env=env, text=True, capture_output=True)
        (folder/'witness.stderr').write_text(run.stderr)
        run.check_returncode()
        (folder/'witness.stdout').write_text(run.stdout)
        rows[folder.name] = {'result': run.stdout.strip(), 'source_sha256': sha(source),
                             'object_sha256': sha(obj), 'witness_sha256': sha(folder/'witness'),
                             'direct': direct, 'call_count': int(run.stdout.split()[0])}
(output/'result.json').write_text(json.dumps(rows,indent=2)+'\n')
print(json.dumps(rows,indent=2))
