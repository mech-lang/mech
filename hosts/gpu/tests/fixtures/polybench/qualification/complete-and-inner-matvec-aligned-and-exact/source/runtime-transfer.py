"""Measure the released runtime's transfer on the already frozen holdout Objects."""
import argparse
import runpy
import tarfile
from types import SimpleNamespace
from common import *

primary = HERE/'assembled'
release = HERE/'runtime-transfer'
directory = ('hosts/gpu/tests/fixtures/polybench/qualification/'
             'complete-and-inner-matvec-aligned-and-exact/runtime-transfer')
old = SCRATCH/'row-quad-recurrence/assembled/freeze.json'

def declare():
    release.mkdir()
    new = read(primary/'freeze.json')
    prior = read(old)
    assert new['holdout_observations_before_freeze'] == 0
    assert new['stages']['holdout-whole']['scope'] == prior['stages']['holdout-whole']['scope']
    assert not read(HERE/'scope.json')['holdout']['compiler_changes']
    prior = read(old)
    actors, stages = {}, {}
    source = {k:valid(v) for k,v in new['sources'].items()}
    stats = runpy.run_path(str(source['statistics']))
    for structure in ('whole','entry'):
        lane = 'holdout-'+structure
        names = new['stages'][lane]['scope']
        assert len(names)==15
        actors[structure] = {}
        for name in names:
            previous = prior['actors'][structure][name]
            final = new['actors'][structure][name]
            assert previous['C'] == final['C']
            assert previous['B']['expected'] == final['B']['expected']
            actors[structure][name] = {'A':previous['B'],'B':final['B'],'C':final['C']}
        experiment='same-objects-old-to-new-runtime-holdout'
        stages[lane] = {'scope':names,'population':names,'group':'holdout','lane':structure,
            'seed':stats['seed'](experiment,lane),'schedule':stats['schedule'](experiment,lane,names)}
    write(release/'plan.json',{'sources':new['sources'],'actors':actors,'stages':stages,
        'same_compiler_objects_in_both_arms':True,'primary_freeze_sha256':sha(primary/'freeze.json'),
        'prior_freeze_sha256':sha(old),'calls_timed_before_freeze':0})
    pin = sha(release/'plan.json')
    (release/'plan-sha256.txt').write_text(pin+'\n')
    print(pin,flush=True)

def run_holdout(commit):
    p=release/'plan.json'
    raw=p.read_bytes()
    assert subprocess.check_output(['git','show',f'{commit}:{directory}/plan.json'],cwd=REPO)==raw
    plan = read(p)
    source = {k:valid(v) for k,v in plan['sources'].items()}
    runner = runpy.run_path(str(source['runner']))
    reporter = runpy.run_path(str(source['reporter']))
    pin = sha(p)
    for stage in plan["stages"]:
        folder=release/stage
        if not (folder/"result.json").is_file():
            runner['measure_stage'](SimpleNamespace(out=release,stage=stage,action='run',
                plan_sha256=pin,save_process_output=True),plan,source)
        result,individual=reporter['rows'](folder,plan['stages'][stage],pin)
        assert result['observations']==1080 and len(individual)==15
        streams={f.name:f for f in folder.iterdir() if f.suffix in ('.stdout','.stderr')}
        archive=folder/'processes.tar.gz'
        if streams:
            with tarfile.open(archive,'x:gz',compresslevel=1) as dst:
                for file in streams.values():
                    dst.add(file,arcname=file.name)
        expected = {}
        for line in (folder/'observations.jsonl').read_text().splitlines():
            row=json.loads(line)
            prefix=f"{row['block']:02}-{row['case']}-{row['actor']}"
            expected[prefix+'.stdout']=row['stdout_sha256']
            expected[prefix+'.stderr']=hashlib.sha256(b'').hexdigest()
        with tarfile.open(archive,'r|gz') as dst:
            checked=set()
            for f in dst:
                data=dst.extractfile(f).read()
                assert f.name not in checked and hashlib.sha256(data).hexdigest()==expected[f.name]
                if f.name in streams:
                    assert data==streams[f.name].read_bytes()
                checked.add(f.name)
            assert checked==expected.keys()
        for stream in streams.values():
            stream.unlink()

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('action',choices=('declare','run'))
p.add_argument('--commit')
a=p.parse_args()
declare() if a.action=='declare' else run_holdout(a.commit)
