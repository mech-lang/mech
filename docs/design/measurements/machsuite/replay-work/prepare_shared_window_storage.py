from pathlib import Path
import re
rd=lambda f:Path(f).read_text()
def save(f,s):
 compile(s,f,'exec')
 Path(f).write_text(s)
save('replay_shared_window_storage.py',rd('verify_narrow_stencil_replay.py').replace('from verify_paired_widened_window_stores import verify','from verify_widening_replay import verify'))
save('summarize_shared_window_storage.py',rd('summarize_masked_window_edges.py').replace('("small", "stock", "large")','("stock", "large")'))
for k in ('run','plan','report','audit','verify','select'):
 s=rd(k+'_carried_window_rows.py').replace('carried-window-rows','shared-window-storage').replace('_carried_window_rows.py','_shared_window_storage.py')
 s=s.replace('("small", "stock", "large")','("stock", "large")').replace("('small','stock','large')","('stock','large')").replace('("stencil3d/small", "stencil3d/stock", "stencil3d/large")','("stencil3d/stock", "stencil3d/large")')
 s=s.replace('summarize_masked_window_edges.py','summarize_shared_window_storage.py')
 if k=='plan':
  s=re.sub('hypothesis="[^"]+"','hypothesis="Use the unpublished result tail as packed workspace for complete-row maps once both possible widths have separate nonoverlap proofs. Remove one scratch request and release per call."',s)
  i=s.index('   assert all(x[k]');j=s.index('assert sum(row["checks"]',i)
  s=s[:i]+'''   assert x["output_sha256"]==y["output_sha256"]
   if case not in p["changed"]:assert x["storage"]==y["storage"]
   else:
    assert len(x["storage"])==len(y["storage"])>0
    for before,after in zip(x["storage"],y["storage"]):
     old,new=[list(map(int,row.split()[1:]))for row in (before,after)]
     assert old[0]==2 and new[0]==1 and old[1]>new[1] and old[2:4]==new[2:4]==[0,0]
     assert new[4]==new[1] and old[4]==old[1]
assert sum(row["matched"] for row in read(Path(s+"-replay/results.json")).values())==1824
'''+s[j:]
 if k=='run':
  s=s.replace('complete_row_reuse_proves_every_staged_input_and_shift','separated_complete_rows_allow_only_disjoint_live_packed_bytes').replace('len(extras) in (9,10,11)','len(extras) in (10,11,12)')
 if k=='verify':
  i=s.index('geometries = (');j=s.index('harness = r',i)
  s=s[:i]+'''geometries=tuple((dims,tuple((1,size-1) for size in dims)) for dims in (
    (8,21,18),(16,14,12),(24,15,8),(32,17,9),(40,11,9),(48,9,10),
    (8,9,6,7),(16,8,5,6),(20,14,10),(23,11,13),(11,14,16),
    (16,8,5),(24,8,5),(32,8,6)))
'''+s[j:]
  s=s.replace('    assert a[0] == b[0], case','''    for i,(prev,new) in enumerate(zip(a[0].splitlines(),b[0].splitlines(),strict=True)):
        old,now=[list(map(int,z.split())) for z in (prev,new)]
        assert old[:2]==now[:2] and old[-1]==now[-1],(case,old,now)
        assert 0<=old[2]-now[2]<=i+1
        if a[1]==b[1]: assert old==now
    if a[1]!=b[1]: assert int(a[0].splitlines()[0].split()[2])-int(b[0].splitlines()[0].split()[2])==1''')
  s=s.replace('("8x7x5", "16x8x5", "24x7x6", "32x8x5", "40x6x7")','("8x21x18","16x14x12","24x15x8")')
 if k=='audit':
  s=s.replace("for s in GEOMETRY}", "for s in ('stock','large')}").replace("Local if size=='small' else Separate","Local if role=='B' else Separate")
  i=s.index('        assert a["packed_read_bytes"]==7');j=s.index('        assert all(a[',i)
  s=s[:i]+'''        assert a["packed_read_bytes"]==b["packed_read_bytes"]
        assert a["ops"]["ext.16b"]==b["ops"]["ext.16b"]
'''+s[j:]
 if k in ('select','report'):
  s=s.replace('len(census) == 3 and len(layouts) == 6','len(census) == 2 and len(layouts) == 4').replace('["primary"]) == 6','["primary"]) == 4').replace('["alternate"]) == 12','["alternate"]) == 8')
  s=s.replace('sum(read(replay).values())','sum(row["matched"] for row in read(replay).values())').replace('1832','1824').replace('1,832','1,824')
  s=s.replace('len(read(proof/"alignment.json"))==6','len(read(proof/"alignment.json"))==4')
 if k=='select':
  s=s.replace('["packed_read_bytes"] < row["counts"]["A"]["packed_read_bytes"]','["packed_read_bytes"] == row["counts"]["A"]["packed_read_bytes"]')
  s=s.replace('assert len(read(qualification))==30','''assert len(read(qualification))==30
assert all(v["before"][2]==2 and v["after"][2]==1 for key,v in read(replay).items() if key.rsplit("/",1)[0] in cases)
''')
 if k=='report':
  s=s.replace('Path("shared-window-storage-reuse.rs")','Path("verify_widening_replay.py")').replace('verify_narrow_stencil_replay.py','replay_shared_window_storage.py')
  s=re.sub('    "The compiler proves that three adjacent packed rows[^"]+"','    "The private result now holds packed inputs up to their last read. Separate nonoverlap checks cover the complete halfword row and the checked word fallback. One scratch request and release disappear, saving 65,408 B on stock and 153,408 B on large. Both former second-allocation denial probes and recovery are checked against the successful reference. All remaining allocation, error, copy and cleanup observations are compared."',s)
  s=s.replace('Reuse of packed rows in signed integer windows','Shared storage for complete signed windows').replace('Report reuse of adjacent packed rows in signed windows','Report reuse of result storage in complete windows')
 save(k+'_shared_window_storage.py',s)
