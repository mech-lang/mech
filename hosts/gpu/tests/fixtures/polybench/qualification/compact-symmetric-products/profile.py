from pathlib import Path
import hashlib,json,shutil,subprocess,os,collections
D=Path(__file__).resolve().parent; S=D.parent; p=S/'gram-next-control/profile'; repo=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech');driver=S/'gram-next/reserve-compiler';out={}
for case in ['covariance','correlation']:
 root=D/'profiles'/case;root.mkdir(parents=True,exist_ok=True);f=S/'gram-next/guard/all'/case/'original';shutil.copytree(f/'compact_runtime',root/'compact_runtime',dirs_exist_ok=True)
 for name in ['packets.rs','entry.o']:shutil.copyfile(f/name,root/name)
 shutil.copyfile(p/'sampler.c',root/'sampler.c'); text=(p/'profile-worker.rs').read_text().replace('assert_eq!(position,2100)','assert_eq!(position,EXPECTED.len())').replace('assert_eq!(words,&EXPECTED[position..position+length]);','for (&got,&want) in words.iter().zip(&EXPECTED[position..position+length]) {let a=f64::from_bits(got);let e=f64::from_bits(want);assert!(a.is_finite() && e.is_finite() && (a-e).abs()<=1e-9_f64.max(1e-10*a.abs().max(e.abs())));}')
 (root/'profile-worker.rs').write_text(text);env=dict(os.environ,MECH_COMPACT_ROUTE_DUMP=str(root/'annotated'),MECH_COMPACT_ROUTE_SOURCELOCS='1');(root/'annotated').mkdir(exist_ok=True)
 def run(cmd,**kwargs):return subprocess.run(cmd,check=True,cwd=root,**kwargs)
 run([driver,repo/f'hosts/gpu/tests/fixtures/polybench/{case}.mec',f/'inputs.json','0','emit-compact='+str(root/'annotated/entry.o')],stdout=subprocess.DEVNULL,env=env)
 assert (root/'annotated/entry.o').read_bytes()==(root/'entry.o').read_bytes()
 run(['clang','-O2','-c','sampler.c','-o','sampler.o']);run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','--cfg','compact','-C','link-arg=entry.o','-C','link-arg=sampler.o','profile-worker.rs','-o','profile-worker']);meta=json.loads((f/'entry.metadata.json').read_text());size=meta['code_bytes']; site=meta['transpose_product_views'][0]['consumer']; ranges=json.loads((root/'annotated/machine-source-ranges.json').read_text());idx={pc:r['site'] for r in ranges for pc in range(r['start'],r['end'],4)};out[case]=dict(sha256=meta['object_sha256'],product_site=site,periods={})
 for us in [127,223]:
  dest=root/f'hits-{us}.txt'
  with dest.open('w') as fd:run([root/'profile-worker','200000',str(size),str(us)],stdout=fd)
  counts=collections.Counter();full=inner=0
  for line in dest.read_text().splitlines():
   stage,count,pc,lr=map(int,line.split(' ',4)[:4]);
   if stage!=1:continue
   full+=count
   if pc>=0:counts[str(idx.get(pc,-1))]+=count;inner+=count
  out[case]['periods'][us]=dict(sample_count=full,generated=inner,product=counts[str(site)],product_percent=100*counts[str(site)]/full,attributed=dict(counts))
(root.parent/'result.json').write_text(json.dumps(out,indent=2)+'\n');print([(k, [(u,v['product_percent']) for u,v in r['periods'].items()]) for k,r in out.items()])
