#!/usr/bin/env python3
"""Verify pinned workers, raw process outputs, paired statistics and the common pre-holdout freeze."""
import hashlib,json,math,random,runpy,tarfile
from pathlib import Path

def h(data):return hashlib.sha256(data).hexdigest()
def read(p):return json.loads(p.read_bytes())
def check(root):
    manifest=read(root/'files.json')
    assert all(h((root/f).read_bytes())==v for f,v in manifest.items())
    opt=read(root/'plan.json');fr=read(root/'freeze.json')
    assert fr['holdout_observations_before_freeze']==0 and fr['parent_plan']['sha256']==h((root/'plan.json').read_bytes())
    assert fr['compilers']==opt['compilers'] and fr['c_index']==opt['c_index'] and fr['commit']==opt['commit']
    assert (root/'freeze-sha256.txt').read_text().strip()==h((root/'freeze.json').read_bytes())
    for stage,refs in fr['optimization_results'].items():
        assert h((root/stage/'result.json').read_bytes())==refs['result']['sha256']
        if 'raw' in refs:assert h((root/stage/'observations.jsonl').read_bytes())==refs['raw']['sha256']
    for role in 'AB':
        arm=read(root/'qualification'/(role+'-arm.json'));q=read(root/'qualification'/(role+'-entry.json'))
        assert h((root/'qualification'/(role+'-arm.json')).read_bytes())==opt['arms'][role]['sha256']==fr['arms'][role]['sha256']
        assert h((root/'qualification'/(role+'-entry.json')).read_bytes())==arm['entry_qualification']['sha256']
        assert q['compiler_sha256']==opt['compilers'][role]['sha256'] and len(q['cases'])==30
    arms={role:read(root/'qualification'/(role+'-entry.json'))['cases'] for role in 'AB'}
    for case,row in arms['A'].items():
        baseline=row['original']['calls']['actual']
        for role in 'AB':
            for form in ('original','decoded'):
                for which in ('warm','actual'):
                    observed=arms[role][case][form]['calls'][which]
                    assert all(observed[k]==baseline[k] for k in ('status','origin','shapes','cells','liveout_sha256','max_absolute_error'))
                    assert observed['status']==0 and math.isfinite(observed['max_absolute_error'])
    protocol=runpy.run_path(str(root/'source/campaign.py'))
    validator=runpy.run_path(str(root/'source/qualify-polybench-compact-call.py'))['validation']
    corpus=read(root/'source/expected.json')
    census=read(root/'actors.json')
    found=set()
    with tarfile.open(root/'actors.tar.gz','r|gz') as ar:
        for obj in ar:
            fingerprint=obj.name.removeprefix('by-sha256/')
            assert obj.isfile() and fingerprint not in found and fingerprint in census
            assert h(ar.extractfile(obj).read())==fingerprint
            found.add(fingerprint)
    assert found==set(census)
    totals={}
    all_done=(root/'holdout-whole/result.json').is_file()
    for group,plan,path in [('optimization',opt,'plan.json'),('holdout',fr,'freeze.json')]:
        for stage,rules in plan['stages'].items():
            folder=root/stage
            nset=rules['scope'];pop=rules['population'];lane=rules['lane']
            assert len(pop)==15 and (lane=='direct' or len(nset)==15)
            assert len(rules['schedule'])==24
            for name in nset:
                for role,actor in plan['actors'][lane][name].items():
                    assert actor['sha256'] in census
            if group=='holdout' and not all_done:continue
            stats=read(folder/'result.json')
            assert stats['plan_sha256']==h((root/path).read_bytes()) and stats['coverage']==len(nset)
            if not nset:
                assert stats['observations']==0 and 'aggregate' not in stats
                totals[stage]=0;continue
            rows=(folder/'observations.jsonl').read_bytes()
            assert h(rows)==stats['observations_sha256']
            iterator=iter(json.loads(x) for x in rows.splitlines());samples={n:{r:[] for r in 'ABC'} for n in nset}
            with tarfile.open(folder/'processes.tar.gz') as raw:
                for b in rules['schedule']:
                    for n in b['cases']:
                        for role in b['order']:
                            row=next(iterator)
                            assert (row['case'],row['actor'],row['block'])==(n,role,b['block'])
                            actor=plan['actors'][lane][n][role]
                            assert actor['sha256']==row['binary_sha256']
                            prefix=f"{b['block']:02}-{n}-{role}"
                            std=raw.extractfile(prefix+'.stdout').read()
                            assert h(std)==row['stdout_sha256'] and raw.extractfile(prefix+'.stderr').read()==b''
                            if lane!='whole' and role=='C':
                                data=json.loads(std.splitlines()[-1]);seconds,=data['samples_seconds']
                                assert len(data['values'])==len(corpus[n]) and all(math.isfinite(x) and math.isclose(x,y,rel_tol=1e-10,abs_tol=1e-9) for x,y in zip(data['values'],corpus[n]))
                            else:
                                calls=validator(std.decode(),len(corpus[n]),True)
                                seconds=calls['actual'].pop('seconds')
                                assert all(all(r[k]==want for k,want in actor['expected'].items()) for r in calls.values())
                            assert math.isfinite(seconds) and seconds==row['seconds'] and seconds>0
                            samples[n][role].append(seconds)
            assert next(iterator,None) is None
            result=protocol['estimate'](samples,nset,random.Random(rules['seed']+1),group=='holdout')
            if len(nset)!=len(pop):del result['aggregate']
            assert all(v==stats[k] for k,v in result.items())
            assert stats['observations']==len(nset)*72
            totals[stage]=stats['observations']
    print('Verified all reported point estimates, intervals and process outputs:',totals)
if __name__=='__main__':check(Path(__file__).resolve().parent)

if __name__ == '__main__':
    from verify_extras import verify_extra
    verify_extra(Path(__file__).resolve().parent)

if __name__ == '__main__':
    root = Path(__file__).resolve().parent
    pool = runpy.run_path(str(root/'pool-assembly.py'))['combine']
    confirmations = sorted((root/'optimization-confirmations').iterdir())
    precision = read(root/'qualification/precision-plan.json')
    schedules = precision['sweeps']
    assert len(confirmations) + 1 == len(schedules) == 9
    for label, sample in [('assembled', root), *(
        ('assembly-confirmations/' + p.name, p) for p in confirmations
    )]:
        planned = schedules[label]
        actual = read(sample/'plan.json')
        assert h((sample/'plan.json').read_bytes()) == planned['sha256']
        assert actual['id'] == planned['id'] and actual['commit'] == precision['source_commit']
        assert all(actual['stages'][stage] == schedule
                   for stage, schedule in planned['scheduled_stages'].items())
    for sample in confirmations:
        for clock in ('whole','entry'):
            stage=sample/('optimization-'+clock)
            assert read(stage/'packed-processes.json')['archive_sha256']==h((stage/'processes.tar.gz').read_bytes())
    assert pool([root,*confirmations], True)==read(root/'pooled-optimization.json')
    print('Verified all nine full optimization sweeps and pooled parity estimates.')
