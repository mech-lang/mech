"""Give byte-identical, archived Stencil transcripts independent APFS clones without dropping any files."""
from pathlib import Path
import ctypes,hashlib,stat,json,os,sys,time
clone=ctypes.CDLL(None,use_errno=True).clonefile
listxattr=ctypes.CDLL(None,use_errno=True).listxattr
listxattr.argtypes=(ctypes.c_char_p,ctypes.c_void_p,ctypes.c_size_t,ctypes.c_int)
listxattr.restype=ctypes.c_ssize_t
getxattr=ctypes.CDLL(None,use_errno=True).getxattr
getxattr.argtypes=(ctypes.c_char_p,ctypes.c_char_p,ctypes.c_void_p,ctypes.c_size_t,ctypes.c_uint32,ctypes.c_int)
getxattr.restype=ctypes.c_ssize_t
def attrs(p):
 buf=ctypes.create_string_buffer(2048)
 n=listxattr(bytes(p),buf,len(buf),0)
 if n<0:return None
 if n==0:return ()
 if buf.raw[:n]!=b'com.apple.provenance\x00':return None
 n=getxattr(bytes(p),b'com.apple.provenance',buf,len(buf),0,0)
 if n<0:return None
 return (buf.raw[:n],)
clone.argtypes=(ctypes.c_char_p,ctypes.c_char_p,ctypes.c_int)
clone.restype=ctypes.c_int
receipt=Path('verified-stencil-log-clones.jsonl')
def digest(p):
 with p.open('rb') as r:
  return hashlib.file_digest(r,'sha256').hexdigest()
def info(p):
 st=p.stat(follow_symlinks=False)
 return (st.st_ino,st.st_size,st.st_mode,st.st_mtime_ns,st.st_uid,st.st_gid,st.st_nlink,st.st_flags)
seen={json.loads(line)['path'] for line in receipt.read_text().splitlines()} if receipt.exists() else set()
start=time.monotonic()
cap=int(sys.argv[1])*2**30
saved=0
n=0
index={}
for root in sorted(Path('.').glob('*-replay')):
 stem=root.name.removesuffix('-replay')
 if root.is_symlink() or not (root/'results.json').is_file() or not any(Path("..",stem+'-'+key+'.tar.gz').is_file() for key in ('diagnostic','evidence')):continue
 for p in sorted(root.glob('stencil*/**/probe.stdout')):
  if saved>=cap or time.monotonic()-start>int(sys.argv[2]):break
  if str(p) in seen or p.resolve()!=Path.cwd()/p:continue
  orig=info(p)
  if orig[1]<1000000 or orig[2]!=stat.S_IFREG|0o644 or orig[4]!=os.geteuid() or orig[6:]!=(1,0) or attrs(p) is None:continue
  h=digest(p)
  key=(orig[1],orig[2],orig[4],orig[5],attrs(p),h)
  if key not in index:
   index[key]=p,orig
   continue
  src,sig=index[key]
  assert info(src)==sig and info(p)==orig
  tmp=p.with_name('probe.stdout.cow-'+str(os.getpid()))
  assert not tmp.exists()
  if clone(bytes(src),bytes(tmp),0):raise OSError(ctypes.get_errno(),str(tmp))
  assert digest(tmp)==h and attrs(tmp)==attrs(p)
  os.utime(tmp,ns=(p.stat().st_atime_ns,orig[3]))
  assert info(tmp)[1:]==orig[1:] and info(tmp)[0]!=sig[0] and info(p)==orig and info(src)==sig
  os.replace(tmp,p)
  with receipt.open('a') as f:print(json.dumps(dict(path=str(p),source=str(src),sha256=h,bytes=orig[1])),file=f)
  n+=1
  saved+=orig[1]
 if saved>=cap or time.monotonic()-start>int(sys.argv[2]):break
print(n,'verified independent transcripts sharing',round(saved/2**30,3),'GiB')
