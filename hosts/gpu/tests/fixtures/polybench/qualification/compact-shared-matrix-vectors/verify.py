"""Replay numerical and structural checks offline from the archived receipts."""
import collections
import hashlib
import json
import math
import re
import struct
import tarfile
from pathlib import Path

base=Path(__file__).resolve().parent
sha=lambda x:hashlib.sha256(x).hexdigest()
manifest=json.loads((base/"manifest.json").read_text())
assert sha((base/"data.tgz").read_bytes())==manifest["archive_sha256"]
with tarfile.open(base/"data.tgz") as t:
 raw={p.name:t.extractfile(p).read() for p in t if p.isfile()}
assert {k:sha(v) for k,v in raw.items()}==manifest["contents"]
read=lambda n:json.loads(raw[n])
decl=read("declaration.json")
assert decl["score_observations"]==0 and decl["declared_cases"]==["mvt","bicg"]
hw=read("physical.json")
u=lambda x:int.from_bytes(struct.pack(">d",x),"big")
f=lambda bits:struct.unpack(">d",bits.to_bytes(8,"big"))[0]
roles={"mvt":["A","y-1","y-2","x1","x2"],"bicg":["A","p","r"],"swapped":["A","s","t","b","c"]}

def oracle(data,name):
 table,x,y,*bias=[data[k] for k in roles[name]]
 def dot(rev):
  nr,nc,a=table
  if rev:
   a=[a[r*nc+c] for c in range(nc) for r in range(nr)]
   nr,nc=nc,nr
  rows,cols,vec=y if rev else x
  if rows!=nc:raise ValueError
  out=[]
  for r in range(nr):
   for c in range(cols):
    acc=0.
    for k in range(nc):
     acc=acc+f(a[r*nc+k])*f(vec[k*cols+c])
    out.append(u(acc))
  return nr,cols,out
 def add(lhs,rhs):
  nr,nc,a=lhs;rr,cc,b=rhs
  def bc(n,m):
   if n==m:return n
   if n==1:return m
   if m==1:return n
   raise ValueError
  m,n=bc(nr,rr),bc(nc,cc)
  return m,n,[u(f(a[(0 if nr==1 else i)*nc+(0 if nc==1 else j)])+f(b[(0 if rr==1 else i)*cc+(0 if cc==1 else j)])) for i in range(m) for j in range(n)]
 try:
  l,r=dot(False),dot(True)
  if bias:
   l=add(l,bias[0]) if name=="swapped" else add(bias[0],l)
   r=add(bias[1],r)
  return [l,r] if name=="mvt" else [r,l]
 except ValueError:
  return None

def address(image,pc):
 pos=32
 assert image[:4]==bytes.fromhex("cffaedfe")
 for _ in range(struct.unpack_from("<I",image,16)[0]):
  cmd,size=struct.unpack_from("<II",image,pos)
  if cmd==0x19:
   start,_,off,stored=struct.unpack_from("<QQQQ",image,pos+24)
   if start<=pc<start+stored:return off+pc-start
  pos+=size
 raise ValueError(pc)

forms=("original","decoded")
for name in decl["declared_cases"]:
 c=decl["cases"][name];cells=math.prod(c["geometry"])
 for arm in ["A","B"]:
  for form in forms:
   p=f"actual/{arm}/{name}/{form}/";d=f"physical/{name}/{arm}/{form}/"
   counts=read(d+"counts.json");rec=hw[name][arm][form];obj=raw[p+"entry.o"]
   assert counts["object_sha256"]==rec["object"]==sha(obj)
   sites=counts["sites"];counter=collections.Counter()
   observed=[tuple(map(int,s.split()[1:])) for s in raw[d+"counted.stderr"].splitlines()]
   assert [k for k,_ in observed]==list(range(len(sites)))
   for (_,v),op in zip(observed,sites,strict=True):
    assert struct.unpack_from("<I",obj,address(obj,op["object_offset"]))[0]==op["word"]
    assert op["op"]=="ldr" and v==op["hits_two_calls"]==2*op["hits_per_call"]
    lanes={"d":1,"q":2}[op["args"][0]]
    assert op["group"]==f"words-{lanes}"
    counter["matrix_cells"]+=lanes*op["hits_per_call"]
   assert counter["matrix_cells"]==rec["matrix_word_loads"]==cells*(2 if arm=="A" else 1)
   stdout=raw[p+"call.stdout"]
   assert counts["full_output_sha256"]==sha(stdout)==sha(raw[d+"counted.stdout"])
   assert bool(read(p+"entry.metadata.json").get("shared_matrix_vector_products"))==(arm=="B")
   assert stdout.splitlines().count(b"verified 80 0.00000000000000000e0") in (0,2)
   words=re.findall(rb"(?m)^word ([a-f0-9]{16})$",stdout)
   other=re.findall(rb"(?m)^word ([a-f0-9]{16})$",raw[f"actual/A/{name}/original/call.stdout"])
   assert len(words)==160 and words[:80]==words[80:]==other[:80]
   st=[list(map(int,line.split()[1:])) for line in stdout.splitlines() if line.startswith(b"storage ")]
   assert st[0]==st[1] and len(st)==2
   if arm=="B":assert st[0]==[2,640,0,320 if name=="mvt" else 336,640]
   else:assert st[0]==([4,1280,0,0,960] if name=="mvt" else [2,640,0,0,640])

def results(path):
 records={}
 for l in raw[path].decode().splitlines():
  typ,key,*v=l.split()
  e=records.setdefault(key,{"out":[]})
  if typ=="out":e["out"].append((int(v[0]),int(v[1]),list(map(lambda x:int(x,16),v[2:]))))
  elif typ in ["status","storage"]:e[typ]=list(map(int,v))
  else:raise ValueError
 return records

def inputs(path,names):
 cases={}
 for line in raw[path].decode().splitlines():
  key,*fields=line.split();frame={};terms=iter(fields)
  for name in names:
   rows,cols=int(next(terms)),int(next(terms));kind=next(terms)
   words=[int(next(terms),16) for _ in range(rows*cols)] if kind in ("new","owned") else frame[names[int(kind)]][2]
   assert len(words)==rows*cols
   frame[name]=rows,cols,words
  assert next(terms,None) is None
  cases[key]=frame
 return cases
counts=0
for name in roles:
 for form in forms:
  prefix=f"{name}/{form}/"
  meta=read(f"linked/B/{prefix}entry.metadata.json")
  ports=[bytes.fromhex(p["name"].rsplit("-",1)[1]).decode() for p in meta["inputs"]]
  modes=["system","bounded-generous","two-records","byte-denied","no-payload"]
  for mode in modes:
   stem=prefix+mode
   assert raw["linked/A/"+stem+".stdin"]==raw["linked/B/"+stem+".stdin"]
   calls=inputs("linked/B/"+stem+".stdin",ports)
   old=results("linked/A/"+stem+".stdout");new=results("linked/B/"+stem+".stdout")
   assert set(calls)==set(old)==set(new)
   for case,view in calls.items():
    counts+=1
    expected=None if case.startswith("bad-packet-") else oracle(view,name)
    x,y=old[case],new[case]
    assert x["status"]==y["status"] and x["out"]==y["out"]
    if mode!="system" or case in ("caller-owned","wider-factors","broadcast-or-wider","empty-rows","empty-columns","both-empty"):
     assert x["storage"]==y["storage"]
    if y["status"][0]:
     assert y["out"]==[] and (mode!="system" or expected is None)
    else:
     assert expected is not None
     for (r,c,want),(rr,cc,got) in zip(expected,y["out"],strict=True):
      assert (r,c,len(want))==(rr,cc,len(got))
      assert all(a==b or math.isnan(f(a)) and math.isnan(f(b)) for a,b in zip(want,got))
assert counts==646
print("Verified MVT 3,200 to 1,600 matrix loads, BiCG 3,192 to 1,596; both 80-word outputs, original and decoded Objects and 646 call pairs including exact refusal origins.")
