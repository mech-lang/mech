"""Isolate whether matching linked function addresses changes the private output copy result."""
import argparse
import runpy
import shutil
from types import SimpleNamespace
from common import *

STUDY = HERE/'code-layout'
OLD = read(HERE/'studies/covered-column-output/plan.json')
SYMBOLS = ('_mech_compact_allocate','_mech_compact_numeric_5','_mech_compact_closed_v2')
STATS = runpy.run_path(str(STATISTICS))
ENV = runpy.run_path(str(TOOLS/'prepare-polybench-boundary-actors.py'))['ENV']

def prepare():
    STUDY.mkdir()
    order=STUDY/'order.txt'
    order.write_text('_compact_layout_diagnostic_anchor\n'+''.join(symbol+'\n' for symbol in SYMBOLS))
    asm = STUDY/'anchor.s'
    asm.write_text(
        '.text\n.p2align 14\n.globl _compact_layout_diagnostic_anchor\n'
        '.no_dead_strip _compact_layout_diagnostic_anchor\n'
        '_compact_layout_diagnostic_anchor:\n.space 128\n'
    )
    subprocess.run(['clang','-c',asm,'-o',STUDY/'anchor.o'],check=True)
    actors={}
    placements={}
    for lane in ('entry','whole'):
        choices=OLD['actors'][lane]['gramschmidt']
        actors[lane]={'gramschmidt':{'C':choices['C']}}
        placements[lane]={}
        for role in 'AB':
            src=Path(choices[role]['argv'][0]).parent
            folder=STUDY/lane/role
            folder.mkdir(parents=True)
            for f in ('entry.o','packets.rs','main.rs'):
                shutil.copyfile(src/f,folder/f)
            shutil.copytree(src/'compact_runtime',folder/'compact_runtime')
            config=[]
            if lane=='whole':
                shutil.copyfile(src/'automatic.rs',folder/'automatic.rs')
                config=['--cfg','automatic_storage']
            cmd=['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg=entry.o',
                '-C',f'link-arg=-Wl,-order_file,{order}',
                '-C',f'link-arg={STUDY / "anchor.o"}',*config,'main.rs','-o','worker']
            with (folder/'link.stderr').open('wb') as log:
                subprocess.run(cmd,cwd=folder,env=ENV,stderr=log,check=True)
            mode=['check'] if lane=='entry' else ['whole','check']
            before=subprocess.check_output([src/'worker',*mode],cwd=src,env=ENV)
            after=subprocess.check_output([folder/'worker',*mode],cwd=folder,env=ENV)
            assert before==after,(lane,role)
            (folder/'check.stdout').write_bytes(after)
            nm=subprocess.check_output(['nm','-n',folder/'worker'],text=True)
            sym={line.split()[-1]:int(line.split()[0],16) for line in nm.splitlines() if line.split()[-1] in SYMBOLS}
            assert set(sym)==set(SYMBOLS),(folder,sym)
            placements[lane][role]=sym
            actors[lane]['gramschmidt'][role]={**choices[role], 'argv':[str(folder/'worker'),*choices[role]['argv'][1:]],
                'sha256':sha(folder/'worker')}
            assert sha(folder/'entry.o')==sha(src/'entry.o')
        assert placements[lane]['A']==placements[lane]['B'],(lane,placements[lane])
    stages={}
    name='covered-column-common-code-address-diagnostic'
    for rep in ('first','second'):
        for lane in actors:
            stage=rep+'-'+lane
            stages[stage]={'scope':['gramschmidt'],'population':['gramschmidt'],'group':'optimization','lane':lane,
                          'seed':STATS['seed'](name,stage),
                          'schedule':STATS['schedule'](name,stage,['gramschmidt'])}
    plan={'kind':'same-address-diagnostic','sources':OLD['sources'],'placements':placements,
          'actors':actors,'stages':stages,'calls_before_plan':0}
    write(STUDY/'plan.json',plan)
    print(placements,sha(STUDY/'plan.json'))

def measure():
    plan=read(STUDY/'plan.json')
    sources={k:valid(v) for k,v in plan['sources'].items()}
    runner=runpy.run_path(str(sources['runner']))
    pin=sha(STUDY/'plan.json')
    for stage in plan['stages']:
        runner['measure_stage'](SimpleNamespace(out=STUDY,stage=stage,action='run',
                                plan_sha256=pin,save_process_output=True),plan,sources)

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('action',choices=['prepare','run'])
args=p.parse_args()
prepare() if args.action=='prepare' else measure()
