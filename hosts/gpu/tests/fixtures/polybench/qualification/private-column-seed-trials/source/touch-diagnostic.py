"""Compare cache-line initialization within the clock on one exact numerical Object."""
from common import *
from types import SimpleNamespace
import argparse
import runpy
import shutil

STUDY=HERE/'touch-diagnostic'
PLAN=read(HERE/'studies/covered-column-output/plan.json')
STATS=runpy.run_path(str(STATISTICS))
ENV=runpy.run_path(str(TOOLS/'prepare-polybench-boundary-actors.py'))['ENV']

def prepare():
    STUDY.mkdir()
    name='gramschmidt'
    original=PLAN['actors']['entry'][name]['B']
    p=Path(original['argv'][0]).parent
    for f in ('entry.o','packets.rs','main.rs'):
        shutil.copyfile(p/f,STUDY/f)
    shutil.copytree(p/'compact_runtime',STUDY/'compact_runtime')
    main=STUDY/'main.rs'
    before=main.read_text()
    anchor='    let measure = std::env::args().nth(1).as_deref() == Some("sample");'
    assert before.count(anchor)==1
    main.write_text(before.replace(anchor,anchor+'''
    let touch = std::env::args().nth(2).as_deref() == Some("touch-q");
    compact_runtime::PROBE_TOUCH.store(touch, std::sync::atomic::Ordering::Relaxed);
'''))
    size=64
    rt=STUDY/'compact_runtime/mod.rs'
    text=rt.read_text()
    start=text.index('pub unsafe extern "C" fn mech_compact_allocate(')
    match='''        Ok(view) => {
            unsafe { ptr::copy_nonoverlapping(view.as_ptr(), output, 6) };'''
    end=text.index(match,start)
    change=f'''        Ok(view) => {{
            if PROBE_TOUCH.load(std::sync::atomic::Ordering::Relaxed)
                && unsafe {{ &*context }}.counters.payload_requests == 3
                && stride == 8 && capacity != 0
            {{
                let data = view[0] as *mut u8;
                let bytes = capacity as usize * 8;
                // Only this qualified private output is touched. The source
                // phase writes all of it before publication in both modes.
                for offset in (0..bytes).step_by({size}).chain(std::iter::once(bytes - 1)) {{
                    unsafe {{ data.add(offset).write_volatile(0) }};
                }}
            }}
            unsafe {{ ptr::copy_nonoverlapping(view.as_ptr(), output, 6) }};'''
    rt.write_text(text[:end]+change+text[end+len(match):]+'''
pub static PROBE_TOUCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
''')
    worker=STUDY/'worker'
    subprocess.run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort',
                    '-C','link-arg=entry.o','main.rs','-o','worker'],cwd=STUDY,env=ENV,check=True)
    assert sha(STUDY/'entry.o')==sha(p/'entry.o')
    expected=subprocess.check_output([p/'worker','check'],env=ENV)
    assert all(subprocess.check_output([worker,'check',mode],env=ENV)==expected
               for mode in ('cold-q','touch-q'))
    sig=sha(worker)
    entries={'C':PLAN['actors']['entry'][name]['C']}
    for role,mode in [('A','cold-q'),('B','touch-q')]:
        entries[role]={**original,'argv':[str(worker),'sample',mode],'sha256':sig}
    desc={'kind':'same-image-destination-touch-diagnostic','sources':PLAN['sources'],
          'pinned_object_sha256':sha(STUDY/'entry.o'),'touch_stride_bytes':size,
          'actors':{'entry':{name:entries}},'stages':{},'calls_before_plan':0}
    for group in ('first','second'):
        stage=group+'-entry'
        desc['stages'][stage]={'scope':[name],'population':[name],'group':'optimization','lane':'entry',
                            'seed':STATS['seed']('covered-output-touch',stage),
                            'schedule':STATS['schedule']('covered-output-touch',stage,[name])}
    write(STUDY/'plan.json',desc)

def measure():
    plan=read(STUDY/'plan.json')
    sources={k:valid(v) for k,v in plan['sources'].items()}
    runner=runpy.run_path(str(sources['runner']))
    for stage in plan['stages']:
        runner['measure_stage'](SimpleNamespace(out=STUDY,stage=stage,action='run',
                                plan_sha256=sha(STUDY/'plan.json'),save_process_output=True),plan,sources)

args=argparse.ArgumentParser()
args.add_argument('action',choices=['prepare','run'])
prepare() if args.parse_args().action=='prepare' else measure()
