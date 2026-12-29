from pathlib import Path
import json, shutil, subprocess, sys
from recover_workers import digest, write, REPOSITORY

stem, sha, target = sys.argv[1:4]
v = subprocess.check_output(['git','-C',str(REPOSITORY),'rev-parse','HEAD'], text=True).strip()
assert v == sha
assert not subprocess.check_output(['git','-C',str(REPOSITORY),'status','--porcelain'], text=True)
log = Path(stem+'-build.jsonl')
records = [json.loads(line) for line in log.read_text().splitlines()]
assert records[-1] == dict(reason='build-finished', success=True)
root = Path(target).resolve()/'release'
example, = [Path(row['executable']) for row in records
            if row.get('reason')=='compiler-artifact' and row.get('executable')
            and row['target']['name']=='polybench_qualification' and row['target']['kind']==['example']]
assert example.is_relative_to(root) and example.is_file()
gpu, = [Path(file) for row in records if row.get('reason')=='compiler-artifact'
        and row['target']['name']=='mech_gpu' and row['target']['kind']==['lib']
        for file in row['filenames'] if file.endswith('.rlib')]
assert gpu.is_relative_to(root) and gpu.is_file()
folder = Path(stem+'-compiler')
folder.mkdir()
shutil.copy2(example,folder/'candidate-driver')
assert digest(example)==digest(folder/'candidate-driver')
(folder/'commit').write_text(sha+'\n')
write(folder/'provenance.json',dict(commit=sha,driver_sha256=digest(example),build_log_sha256=digest(log),gpu_sha256=digest(gpu)))
print(sha,digest(example))
