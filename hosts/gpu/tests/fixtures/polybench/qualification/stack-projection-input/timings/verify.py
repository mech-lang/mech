"""Check 288 observations, native actor identities, all original/decoded outputs, and the tested source commit."""
from pathlib import Path
import hashlib,json,runpy,shutil,tarfile,tempfile
d=Path(__file__).resolve().parent
read=lambda p:json.loads(p.read_bytes())
def sha(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def arhash(ar,name):
    with ar.extractfile(name) as f:return hashlib.file_digest(f,'sha256').hexdigest()
def same(actual,report):assert actual==report,(actual,report)
if (d/'files.json').is_file():
    manifest=read(d/'files.json');same(manifest,{str(p.relative_to(d)):sha(p) for p in d.rglob('*') if p.is_file() and p.name!='files.json'})
tested=read(d/'source.json')
assert tested['candidate_source_commit']=='e96cc4c0baca28d04b61d693fc1835d1c1254978'
q={a:read(d/'qualifications'/(a+'.json')) for a in ('previous','candidate')}
binding=read(d/'prepared/binding.json')
assert binding['expected']==binding['changed']==binding['changed_workers']==binding['decoded_changed']==['gramschmidt']
for a,arm in [('A','previous'),('B','candidate')]:
    assert q[arm]['compiler_sha256']==tested['compiler'][arm]==binding['arms'][a]['compiler']['sha256']
    assert len(q[arm]['cases'])==30
    for n,forms in q[arm]['cases'].items():
        ref=q['previous']['cases'][n]['original']['calls']['actual']
        for form in ('original','decoded'):
            for v in forms[form]['calls'].values():
                for key in ('status','origin','shapes','cells','liveout_sha256','max_absolute_error'):
                    assert v[key]==ref[key]
                assert v['status']==0
verify=runpy.run_path(str(d/'verify-timing-stage.py'))['verify_stage']
doc={}
with tempfile.TemporaryDirectory() as tmp:
    t=Path(tmp)
    verify.__globals__['HERE']=t
    for phase in ('screen','confirm'):
        w=d/'whole'/phase;dest=t/('whole-'+phase);dest.mkdir()
        for n in ('result.json','plan.json','observations.jsonl','evidence.tar.gz'):(dest/n).symlink_to(w/n)
        wp=read(w/'plan.json')
        with tarfile.open(w/'evidence.tar.gz') as ar:
            for member in ar:
                p=Path(member.name)
                if p.parent==Path('timing') and p.suffix in ('.stdout','.stderr'):
                    assert member.isfile()
                    with (dest/p.name).open('xb') as out:shutil.copyfileobj(ar.extractfile(member),out)
            for arm in ('previous','candidate'):
                qa=read(d/'qualifications'/(arm+'-whole.json'))
                assert qa['worker_source_sha256']==read(d/'qualifications/previous-whole.json')['worker_source_sha256']
                assert qa['compiler_sha256']==q[arm]['compiler_sha256']==wp['hashes'][arm]['compiler_sha256']
                for form in ('original','decoded'):
                    record=qa['forms'][form];h=wp['hashes'][arm]['forms'][form]
                    assert arhash(ar,f'{arm}/{form}/entry.o')==h['object_sha256']==record['object_sha256']==q[arm]['cases']['gramschmidt'][form]['object_sha256']
                    assert h['score_sha256']==record['score_sha256']
                assert arhash(ar,arm+'/original/score')==wp['hashes'][arm]['forms']['original']['score_sha256']
            assert arhash(ar,'c-control/strict-complete')==wp['hashes']['complete_c']
        p=d/'prepared'/phase
        (t/'prepared').mkdir(exist_ok=True);(t/'prepared'/phase).symlink_to(p);(t/('prepared-'+phase+'-frozen.json')).symlink_to(p/'frozen.json')
        with tarfile.open(d/'prepared/actors.tar.gz') as ar:
            actors=read(p/'plan.json')['actor_hashes']['gramschmidt']
            for a,arm in [('A','previous'),('B','candidate')]:
                for form in ('original','decoded'):
                    h=q[arm]['cases']['gramschmidt'][form]
                    for n,k in [('worker','worker_sha256'),('entry.o','object_sha256')]:
                        assert arhash(ar,f'{arm}/{form}/'+n)==h[k]==actors[a]['worker' if n=='worker' else 'object']
            assert arhash(ar,'strict-c')==actors['C']
        for lane in ('whole','prepared'):
            doc.setdefault(lane,{})[phase]=verify(lane,phase)
if (d/'summary.json').exists():same(doc,read(d/'summary.json')['timings'])
print(json.dumps(doc,sort_keys=True,indent=2))
