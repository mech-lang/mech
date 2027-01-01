#!/usr/bin/env python3
"""Seal and verify the four Deriche whole and prepared comparison stages."""
from collections import Counter
import hashlib
import importlib.util
import itertools
import json
import math
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tarfile

BASE = Path('/private/tmp/mech-polybench-optimization')
ROOT = BASE/'deriche-complete-controls'
REPO = Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
STRICT = Path('/Users/cim310/mech-lang/benchmarks/experiments/polybench/pr1000-20261125/build/v4.2.1-mini/deriche')
PREV = BASE/'transactional-projection/reviewed/qualified-driver'
CAND = BASE/'outer-row-composition/review/deriche-qualified-driver'
RUNNER = REPO/'scripts/benchmark-polybench-automatic-storage.py'
Q = {'previous': ROOT/'previous-matched','candidate': ROOT/'candidate-matched'}
C = ROOT/'control'
STAGES = [(lane, phase) for phase in ('screen','confirm') for lane in ('whole','prepared')]

def sha(path):
    with Path(path).open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()

def read(path):
    return json.loads(Path(path).read_text())

def write(path, obj):
    with Path(path).open('x') as out: out.write(json.dumps(obj,indent=2,allow_nan=False)+'\n')

def load(path):
    spec=importlib.util.spec_from_file_location('timing',path)
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    return module

def capture():
    results = {role:read(d/'qualification.json') for role,d in Q.items()}
    c=read(C/'qualification.json')
    arch=read(ROOT/'assembly-audit.json')
    assert arch['pinned_binary_sha256']==sha(STRICT)==c['strict_kernel_sha256']
    assert arch['control_binary_sha256']==sha(C/'strict-complete')==c['control_sha256']
    assert sha(C/'changed.stdout')==c['changed_oracle']['raw_sha256']
    assert sha(C/'feedback.stdout')==c['feedback_oracle']['raw_sha256']
    changed_hash=hashlib.sha256(b''.join(bytes.fromhex(row.split()[1]) for row in (C/'changed.stdout').read_text().splitlines())).hexdigest()
    fixture_hash=c['calls']['actual']['liveout_sha256']
    identity={}
    for form in ('original','decoded'):
        host_files=['main.rs','automatic.rs','packets.rs','inputs.json','deriche.rs','durbin.rs','deriche_edges.rs',
                    'deriche_oracle.rs','deriche_feedback.rs','allocation_probe.rs']+[
            str(p.relative_to(Q['previous']/form)) for p in sorted((Q['previous']/form/'compact_runtime').rglob('*.rs'))]
        sources={f:sha(Q['previous']/form/f) for f in host_files}
        assert all(sha(Q['candidate']/form/f)==v for f,v in sources.items())
        records=[q['forms'][form] for q in results.values()]
        flags={k:v for k,v in records[0].items() if k.endswith('_link')}
        assert all(records[1][k]==v for k,v in flags.items())
        assert records[0]['edge_witness']['link']==records[1]['edge_witness']['link']
        assert records[0]['edge_witness']['empty_errors']==records[1]['edge_witness']['empty_errors']
        for arm,q in results.items():
            assert q['calls_timed']==0 and q['changed_control']['raw_sha256']==c['changed_oracle']['raw_sha256']
            f=q['forms'][form]
            for observed in f['changes'].values():
                for call,row in observed.items():
                    assert row['max_absolute_error']==0 and row['status']==0 and row['shapes']==[[64,64]]
                    assert row['liveout_sha256']==(changed_hash if call=='changed' else fixture_hash)
            assert f['edge_witness']['alias_feedback_cells']==4096 and len(f['edge_witness']['empty_errors'])==2
            assert f['edge_witness']['stdout_sha256']==sha(Q[arm]/form/'edges.stdout')
            meta=read(Q[arm]/form/'entry.metadata.json')
            assert not meta['phase_observer'] and 'source_work' not in meta and meta['symbol']=='mech_compact_closed_v2'
        identity[form]={'matching_host_files':sources,'matching_link_flags':flags,'matching_edge_link_flags':records[0]['edge_witness']['link']}
    assert sha(PREV)==results['previous']['compiler_sha256'] and sha(CAND)==results['candidate']['compiler_sha256']
    return {'changed_optimization_scope':['deriche'],'timed_calls':0,'whole':'owned result and all temporaries from call entry through final release; strict C allocates imgOut, y1, y2 and frees all three',
            'prepared':'ordinary complete owned entry with input and heap prepared vs strict original C with all buffers prepared',
            'repository_head_at_plan':subprocess.check_output(['git','rev-parse','HEAD'],cwd=REPO,text=True).strip(),
            'driver':{role:{'path':str(path),'sha256':sha(path)} for role,path in [('previous',PREV),('candidate',CAND)]},
            'benchmark_source_sha256':{role:q['source_sha256'] for role,q in results.items()},
            'source_work':{role:q['forms']['original']['probe']['whole']['actual'] for role,q in results.items()},
            'qualifications':{role:sha(path/'qualification.json') for role,path in Q.items()},
            'host':identity,'strict_control_receipt_sha256':sha(C/'qualification.json'),'audit_sha256':sha(ROOT/'assembly-audit.json'),
            'runner_sha256':sha(RUNNER),'script_sha256':sha(__file__)}

def args(lane,phase,action):
    return [sys.executable,str(RUNNER),action,'--repo',str(REPO),'--case','deriche','--previous',str(Q['previous']),
            '--candidate',str(Q['candidate']),'--control',str(C),'--strict-kernel',str(STRICT),'--lane',lane,
            '--phase',phase,'--out',str(ROOT/f'{lane}-{phase}')]

def copy(src,out):
    out.parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(src,out)

def audit():
    binding=read(ROOT/'timing-binding.json')
    frozen=read(ROOT/'pre-score-plans.json')
    recalculated={}
    for lane,phase in STAGES:
        key=f'{lane}-{phase}'
        stage=ROOT/key
        plan=read(stage/'plan.json'); result=read(stage/'result.json')
        assert sha(stage/'plan.json')==frozen[key]==result['plan_sha256']
        assert sha(stage/'observations.jsonl')==result['observations_sha256']
        assert sha(stage/'evidence.tar.gz')==result['evidence']['sha256']
        with tarfile.open(stage/'evidence.tar.gz') as tar:
            runner=tar.extractfile('scripts/'+RUNNER.name).read()
        assert hashlib.sha256(runner).hexdigest()==binding['runner_sha256']==plan['hashes']['harness_sha256']
        shadow=ROOT/'pinned-runner.py'
        if shadow.exists(): assert shadow.read_bytes()==runner
        else:shadow.write_bytes(runner)
        stats=load(shadow)
        roles,seed,orders=stats.order('deriche',lane,phase)
        assert orders==plan['schedule'] and seed==plan['seed'] and plan['holdout_observations']==0
        for epoch in range(4):assert set(map(tuple,orders[6*epoch:6*epoch+6]))==set(itertools.permutations(roles))
        obs=[json.loads(line) for line in (stage/'observations.jsonl').read_text().splitlines()]
        assert len(obs)==72 and Counter(r['actor'] for r in obs)==dict.fromkeys(roles,24)
        for n,row in enumerate(obs):
            i,j=divmod(n,3)
            assert (row['block'],row['position'],row['actor'])==(i,j,orders[i][j])
            assert row['seconds']>0 and math.isfinite(row['seconds'])
            assert row['validated_liveout_sha256']==read(C/'qualification.json')['calls']['actual']['liveout_sha256']
            f=f"{i:02}-{j}-{row['actor']}"
            for ext in ('stdout','stderr'):assert row[ext+'_sha256']==sha(stage/(f+'.'+ext))
        raw={role:[r['seconds'] for r in obs if r['actor']==role] for role in roles}
        values=stats.summarize(raw,roles,seed)
        assert all(result[k]==v for k,v in values.items())
        recalculated[key]={k:values[k] for k in ('previous_ratio','new_ratio','speedup_percent','speedup_interval95')}
    return recalculated

def package():
    stats=audit(); out=ROOT/'publication'
    out.mkdir()
    for lane,phase in STAGES:
        for name in ('plan.json','observations.jsonl','result.json','evidence.tar.gz'):
            copy(ROOT/f'{lane}-{phase}'/name,out/lane/phase/name)
    for name in ('timing-binding.json','pre-score-plans.json','audit-native.py','assembly-audit.json','campaign.py'):
        copy(ROOT/name,out/name)
    for role,folder in Q.items():copy(folder/'qualification.json',out/'qualification'/(role+'.json'))
    copy(C/'qualification.json',out/'qualification/strict-c.json')
    with tarfile.open(out/'qualification/checked-calls.tar.gz','x:gz') as tar:
        for arm,folder in Q.items():
            for form in ('original','decoded'):
                for p in sorted((folder/form).glob('*.stdout')):
                    if any(tag in p.name for tag in ('-changed.','-check.','edges.stdout')):
                        tar.add(p,arcname=f'{arm}/{form}/{p.name}')
    write(out/'summary.json',{'program':'deriche','observations':288,'holdout_observations':0,'optimization15_observations':0,
                              'results':stats,'host_binding_sha256':sha(out/'timing-binding.json')})
    write(out/'files.json',{p.relative_to(out).as_posix():sha(p) for p in sorted(out.rglob('*')) if p.is_file()})
    print(out)

if __name__=='__main__':
    if sys.argv[1:] == ['plan']:
        binding=capture();write(ROOT/'timing-binding.json',binding)
        for lane,phase in STAGES: subprocess.run(args(lane,phase,'plan'),check=True)
        write(ROOT/'pre-score-plans.json',{f'{l}-{p}':sha(ROOT/f'{l}-{p}'/'plan.json') for l,p in STAGES})
    elif len(sys.argv)==4 and sys.argv[1]=='run' and tuple(sys.argv[2:]) in STAGES:
        key='-'.join(sys.argv[2:])
        assert sha(ROOT/key/'plan.json')==read(ROOT/'pre-score-plans.json')[key]
        subprocess.run(args(*sys.argv[2:],'run'),check=True)
    elif sys.argv[1:]==['package']:package()
    else:raise SystemExit("usage: campaign.py plan | run {whole,prepared} {screen,confirm} | package")
