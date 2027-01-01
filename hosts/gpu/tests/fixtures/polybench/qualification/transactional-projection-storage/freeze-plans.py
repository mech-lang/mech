from pathlib import Path
import sys,runpy,json,hashlib
out=Path(__file__).resolve().parent
a1=Path('/private/tmp/mech-polybench-optimization/b-stream-timing/campaign.py')
tool=runpy.run_path(str(a1))
def read(p):return json.loads(p.read_text())
def pin(p):return tool['pin'](p)
form_data=[read(out/f'all-{arm}'/'qualification.json')['cases'] for arm in ('previous','candidate')]
a,b=form_data
assert len(a)==len(b)==30 and a.keys()==b.keys()
for case in a:
  ids=set()
  for arm in (a,b):
    for f in ('original','decoded'):
      for label in ('warm','actual'):
        call=arm[case][f]['calls'][label]
        assert call['status']==0
        ids.add((call['liveout_sha256'],call['cells'],str(call['shapes'])))
  assert len(ids)==1,case
binding=read(out/'prepared/binding.json'); intent=read(out/'prepared/intent.json')
assert binding['expected']==binding['changed']==binding['decoded_changed']==binding['changed_workers']==['gramschmidt']
actors={'gramschmidt':binding['optimization_actor_hashes']['gramschmidt']}
for stage in ('screen','confirm'):
    prepared={'scope':binding['changed'],'lane':tool['LANE'],'stage':stage,'blocks':24,'actor_hashes':actors,'seed':intent['seeds'][stage],
        'schedule':tool['schedule'](intent['study'],stage,binding['changed']),'intent':pin(out/'prepared/intent.json'),'binding':pin(out/'prepared/binding.json')}
    (out/('prepared-'+stage+'-frozen.json')).write_text(json.dumps(prepared,indent=2)+'\n')
qualification={'scope':'original+decoded, all 30; physical and numerical checks, zero timing observations','calls_timed':0,'source_bitwise_agreement':30,
  'changed_optimization_cases':binding['changed'],'baseline':pin(out/'all-previous/qualification.json'),'candidate':pin(out/'all-candidate/qualification.json'),
  'plans':{s: {'whole':pin(out/('whole-'+s)/'plan.json'),'prepared':pin(out/('prepared-'+s+'-frozen.json'))} for s in ('screen','confirm')},
  'guard_witness':pin(out/'arithmetic-rollback/receipt.json'),'qualification':{k:pin(out/f'{k.split("_")[0]}-{k.split("_")[1]}'/f) for k,f in
                     [(dest+'_'+arm,filename) for dest,filename in [('bank','evidence.json'),('work','report.json'),('whole','qualification.json')] for arm in ['previous','candidate']]}}
(out/'qualification-summary.json').write_text(json.dumps(qualification,indent=2)+'\n')
