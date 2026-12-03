"""Count and verify the allocation layouts of the exact shared product Objects."""
import shutil
from common import *

source = SCRATCH/'shared-matvec-output-cost'
main = (source/'profile-worker.rs').read_text()
main = main.replace('layout.size(), Relaxed','(layout.size() << 8) | layout.align(), Relaxed')
protocol = {}
for role,base in (('A','baseline-rebound'),('B','qualified')):
    protocol[role] = {}
    for name in ('bicg','mvt'):
        for form in ('original','decoded'):
            root = (SCRATCH/'matvec-aligned-results') if role == 'A' else HERE
            qualified = root/base/'entry'/name/form
            out = HERE/'allocation'/role/name/form
            out.mkdir(parents=True)
            for item in ('entry.o','packets.rs','entry.metadata.json'):
                shutil.copyfile(qualified/item,out/item)
            shutil.copytree(qualified/'compact_runtime',out/'compact_runtime')
            (out/'main.rs').write_text(main)
            subprocess.run(['clang','-O2','-c',source/'sampler.c','-o','sampler.o'],cwd=out,check=True)
            subprocess.run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort',
                '-C','link-arg=sampler.o','-C','link-arg=entry.o','--cfg','allocation_census',
                'main.rs','-o','worker'],cwd=out,check=True)
            meta = read(out/'entry.metadata.json')
            raw = subprocess.check_output([out/'worker','0',str(meta['code_bytes']),'1'],cwd=out,text=True)
            (out/'call.stdout').write_text(raw)
            lines = [line.split() for line in raw.splitlines()]
            counts = {}
            for label in ('allocation','release'):
                packed = [int(item[1]) for item in lines if item[0]==label]
                counts[label] = [[n >> 8,n & 255] for n in packed]
            assert sorted(counts['allocation']) == sorted(counts['release'])
            counts['sum_allocated_bytes'] = sum(x[0] for x in counts['allocation'])
            counts['logical'] = [int(x) for x in lines[0][1:]]
            assert counts['logical'] == [2,640,640]
            assert any(size==21504 for size,_ in counts['allocation']) == (role=='A')
            if role=='B':
                assert sum(n for n,alignment in counts['allocation'] if alignment==16)==640
            counts['object_sha256'] = sha(out/'entry.o')
            assert counts['object_sha256'] == meta['object_sha256']
            counts['stdout_sha256'] = sha(out/'call.stdout')
            protocol[role][name+'/'+form] = counts
            print(role,name,form,counts['allocation'],counts['sum_allocated_bytes'],flush=True)
write(HERE/'allocation.json',protocol)
