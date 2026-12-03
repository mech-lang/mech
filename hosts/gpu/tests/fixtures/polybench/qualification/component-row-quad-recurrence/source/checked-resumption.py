"""Exercise a late fourth-cell overflow after an earlier four-cell group commits."""
import runpy
import shutil
from common import *

api=runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))
verify=api['run_counts']
original_invoke=verify.__globals__['invoke']
reports={}
for form in ('original','decoded'):
    a=HERE/'edges-accepted'/'mini'/form
    b=HERE/'edges-quad'/'mini'/form
    name=b'late-fourth-cell-overflow '
    shapes={}
    for stop in (10,11):
        def input_case(path):
            line,=[line for line in (path/'system.stdin').read_bytes().splitlines() if line.startswith(name)]
            values=line.split()
            assert values[-1]==b'b'
            values[-1]=format(stop, "x").encode()
            line=b' '.join(values)
            return (line+b'\n')*2
        data=input_case(b)
        assert data==input_case(a)
        def run(worker):
            proc=subprocess.run([worker],input=data,capture_output=True,check=True)
            assert not proc.stderr
            return proc.stdout
        output=run(b/'worker')
        assert output==run(a/'worker')
        stage=HERE/'cold-probes'/form/str(stop)/'actor'
        stage.mkdir(parents=True)
        for file in ('main.rs','layout.rs','entry.o','worker'):
            shutil.copy2(b/file,stage/file)
        shutil.copytree(b/'compact_runtime',stage/'compact_runtime')
        (stage/'call.stdout').write_bytes(output)
        def invoke(cwd,*args):
            if Path(args[0]).name in ('linked','counted'):
                return subprocess.run(list(map(str,args)),cwd=cwd,input=data,capture_output=True,check=True)
            return original_invoke(cwd,*args)
        verify.__globals__['invoke']=invoke
        try:
            receipt=verify(stage,stage.parent/'probe','mech_compact_numeric_5',
                           {0x234:'shared_vector',0x44c:'completed_group',0x3f8:'replayed_fourth_dot'})
        finally:
            verify.__globals__['invoke']=original_invoke
        totals={s['group']:s['hits_per_call'] for s in receipt['sites']}
        shapes[stop]={'events':totals,'probe_sha256':sha(stage.parent/'probe/counts.json'),
                     'baseline_output_matches':True}
    before,after=[shapes[stop]['events'] for stop in (10,11)]
    diff={key:after[key]-before[key] for key in after}
    reports[form]={'cases':shapes,'extra_row_events':diff}
    print(form, before, after, diff, flush=True)
    assert diff=={'shared_vector':4,'completed_group':1,'replayed_fourth_dot':1},(form,shapes)
write(HERE/'cold-resumption.json',reports)
print(json.dumps(reports,indent=2))
