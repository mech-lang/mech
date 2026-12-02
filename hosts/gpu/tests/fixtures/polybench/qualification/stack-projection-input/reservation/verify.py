"""Rebuild source/decoded object and actor equivalence from the native files and both fresh qualifications."""
from pathlib import Path
import hashlib,json,tarfile
d=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
with tarfile.open(d/'raw.tar.gz') as ar:
    def file(p):
        with ar.extractfile(p) as f:return f.read()
    manifest=json.loads(file('MANIFEST.json'))
    assert all(sha(file(p))==h for p,h in manifest.items())
    receipt=json.loads(file('identity.json'))
    assert receipt['timings_taken']==0 and len(receipt['matched'])==62
    verifier={'ordinary':0,'complete':0}
    for a in ['measured','guarded']:
        doc=json.loads(file(a+'-all.json'))
        whole=json.loads(file(a+'-whole.json'))
        assert doc['compiler_sha256']==whole['compiler_sha256']==receipt[a+'_compiler_sha256']
        for name,forms in doc['cases'].items():
            for f in ('original','decoded'):
                qualification=forms[f]
                answer=receipt['matched']['all/'+name+'/'+f]
                for n,k in [('entry.o','object_sha256'),('worker','worker_sha256')]:
                    h=qualification[k]
                    assert h==answer['files'][n] and manifest['native/'+h]==h
                assert qualification['calls']==answer['status']
                for v in qualification['calls'].values():assert v['status']==0
                verifier['ordinary']+=1
        for f in ('original','decoded'):
            qualification=whole['forms'][f];answer=receipt['matched']['whole/gramschmidt/'+f]
            for n,k in [('entry.o','object_sha256'),('score','score_sha256'),('probe','probe_sha256')]:
                h=qualification[k]
                assert h==answer['files'][n] and manifest['native/'+h]==h
            assert qualification['actors']==answer['status']
            verifier['complete']+=1
    assert verifier=={'ordinary':120,'complete':4}
    assert 'test result: ok.' in file('reserve-tests.log').decode()
print('Verified both builds, 60 matching native Objects and 60 prepared workers, both complete Gram score workers and allocation probes, original and decoded outputs, and focused reservation tests. No timing observations.')
