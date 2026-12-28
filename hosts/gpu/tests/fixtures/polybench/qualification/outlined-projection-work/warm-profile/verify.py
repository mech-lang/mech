"""Recheck all Mach-O live captures and reaggregate warm PC observations."""
import hashlib,json,subprocess,sys,tarfile,tempfile,struct
from pathlib import Path
base=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def code(blob,address,length):
    for n in range(1):
        assert struct.unpack_from('<I',blob)[0]==0xfeedfacf
    at=32
    for _ in range(struct.unpack_from('<I',blob,16)[0]):
        kind,sz=struct.unpack_from('<II',blob,at)
        if kind==0x19:
            n=struct.unpack_from('<I',blob,at+64)[0]
            for i in range(n):
                start=at+72+80*i;name,_,vm,size,off=struct.unpack_from('<16s16sQQI',blob,start)
                if name.rstrip(b'\0')==b'__text' and vm<=address and address+length<=vm+size:
                    return blob[off+address-vm:off+address-vm+length]
        at+=sz
    raise ValueError('code span')
with tempfile.TemporaryDirectory() as temp:
    d=Path(temp)
    with tarfile.open(base/'raw.tar.gz') as tar:
        for entry in tar:
            name=Path(entry.name);assert entry.isfile() and not name.is_absolute() and '..' not in name.parts
            path=d/name;assert not path.exists();path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(tar.extractfile(entry).read())
    hashes=json.loads((d/'MANIFEST.json').read_bytes());assert hashes=={str(p.relative_to(d)):sha(p.read_bytes()) for p in d.rglob('*') if p.is_file() and p.name!='MANIFEST.json'}
    w=d/'warm-profile';ref=(w/'attribution.json').read_bytes()
    assert ref==(base/'attribution.json').read_bytes()
    for arm in ['A','B']:
        for lane in ['entry','whole']:
            f=w/arm/lane;idt=json.loads((f/'identity.json').read_bytes())
            linked=(f/'linked.bin').read_bytes();obj=(f/'entry.o').read_bytes();worker=(f/'worker').read_bytes()
            assert sha(obj)==idt['object_sha256'] and sha(worker)==idt['worker_sha256']
            assert sha(linked)==idt['live_linked_code_sha256'] and len(linked)==idt['code_bytes']
            assert linked== (f/'127.bin').read_bytes()==(f/'223.bin').read_bytes()
            assert linked in worker
            assert obj==(w/arm/'annotated/entry.o').read_bytes()
            assert len(code(obj,0,len(linked)))==len(linked)
    subprocess.run([sys.executable,d/'analyze-warm.py'],cwd=d,check=True,stdout=subprocess.DEVNULL)
    assert ref==(w/'attribution.json').read_bytes()
    print(f'{len(hashes)} files and eight exact live-code captures checked; stage-one PC attribution reproduced from raw records.')
