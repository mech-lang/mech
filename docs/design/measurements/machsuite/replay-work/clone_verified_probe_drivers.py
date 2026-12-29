"""Keep both compiler paths independent using APFS copy-on-write for old verified identical probes."""
import ctypes,json,hashlib,os,stat,sys
from pathlib import Path as P
libc=ctypes.CDLL(None,use_errno=True)
clone=libc.clonefile
clone.argtypes=(ctypes.c_char_p,ctypes.c_char_p,ctypes.c_int)
clone.restype=ctypes.c_int
def digest(p):
 with p.open('rb') as f:
  return hashlib.file_digest(f,'sha256').hexdigest()
out=P('verified-probe-clones.jsonl')
seen={json.loads(s)['probe'] for s in out.read_text().splitlines()} if out.exists() else set()
n=0
for probe in sorted(P('.').glob('*-probe-compiler/candidate-driver')):
 name=probe.parent.name.removesuffix('-probe-compiler')
 if str(probe) in seen or not P('..',name+'-evidence.tar.gz').is_file():continue
 original=P(name+'-compiler','candidate-driver')
 proof=original.with_name('provenance.json')
 if not proof.is_file() or not original.is_file() or any(p.is_symlink() or p.parent.is_symlink() for p in (probe,original)):continue
 a,b=probe.stat(),original.stat()
 if (a.st_nlink,a.st_size,a.st_mode,a.st_uid,a.st_gid)!=(1,b.st_size,b.st_mode,b.st_uid,b.st_gid) or a.st_uid!=os.getuid():continue
 d=json.loads(proof.read_text())
 if d['commit']!=original.with_name('commit').read_text().strip(): continue
 h=d['driver_sha256']
 if h!=digest(probe) or h!=digest(original):continue
 tmp=probe.with_name('.verified-independent-copy')
 if clone(bytes(original),bytes(tmp),0):raise OSError(ctypes.get_errno(),str(tmp))
 assert tmp.stat().st_ino!=original.stat().st_ino and digest(tmp)==h
 os.utime(tmp,ns=(a.st_atime_ns,a.st_mtime_ns))
 assert probe.stat().st_ino==a.st_ino and probe.stat().st_mtime_ns==a.st_mtime_ns
 os.replace(tmp,probe)
 with out.open('a') as f:print(json.dumps(dict(probe=str(probe),original=str(original),sha256=h,commit=d['commit'],bytes=a.st_size)),file=f)
 n+=1
 if n>=int(sys.argv[1]):break
print(n,'verified APFS clones, both paths and independent writes preserved')
