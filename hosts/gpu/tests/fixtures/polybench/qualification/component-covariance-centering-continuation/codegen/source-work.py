"""Record source-site work on the qualified ordinary entry, without timing."""
import os
import re
import shutil
from common import *

env={k:v for k,v in os.environ.items() if not k.startswith(('MECH_','LD_','DYLD_'))}
env['MECH_COMPACT_SOURCE_WORK']='1'
case='covariance'
work_pattern=re.compile(r"source-work actual Some\((\d+)\) Row \{ (.+) \}")
arms=dict(zip('AB',map(read,(BASE,HERE/'qualified/arm/arm.json'))))
values={}
for role,arm in arms.items():
    values[role]={}
    qualification=read(valid(arm['entry_qualification']))['cases'][case]
    for form, actor in arm['inventory']['cases'][case].items():
        canonical=valid(actor['object'])
        source=canonical.parent
        driver=valid(arm['inventory']['compiler'])
        dst=HERE/'source-work'/role/form
        dst.mkdir(parents=True)
        mode='emit-compact-work' if form=='original' else 'emit-compact-work-decoded'
        obj=dst/'entry.o'
        emit=subprocess.run([driver,FIXTURE/(case+'.mec'),source/'inputs.json','0',mode+'='+str(obj)],
            cwd=REPO,env=env,capture_output=True,check=True)
        assert json.loads(emit.stdout)['status']=='ok'
        (dst/'emit.log').write_bytes(emit.stderr)
        main=(source/'main.rs').read_text()
        old='let status = unsafe { mech_compact_closed_v2(context, input, destination) };'
        assert main.count(old)==1
        main=main.replace('let context = (heap as *mut Heap).cast();',
            'let context: *mut std::ffi::c_void = (heap as *mut Heap).cast();')
        main=main.replace('mod compact_runtime;',
            'mod compact_runtime;\n#[path = "compact_runtime/work_diagnostic.rs"]\nmod work_diagnostic;')
        main=main.replace(old,'''
    let (status, work) = work_diagnostic::collect(heap, |heap| {
        let context = (heap as *mut Heap).cast();
        unsafe { mech_compact_closed_v2(context, input, destination) }
    });
    for (site, row) in work {
        eprintln!("source-work {label} {site:?} {row:?}");
    }
        ''')
        (dst/'main.rs').write_text(main)
        shutil.copy2(source/'packets.rs',dst/'packets.rs')
        shutil.copytree(source/'compact_runtime',dst/'compact_runtime')
        with (dst/'link.log').open('wb') as log:
            subprocess.run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg=entry.o','main.rs','-o','worker'],
                           stdout=log,stderr=log,cwd=dst,check=True)
        result=subprocess.run([dst/'worker'],capture_output=True,cwd=dst,check=True,text=True)
        assert not any(line.startswith('sample ') for line in result.stdout.splitlines())
        (dst/'run.stdout').write_text(result.stdout)
        (dst/'run.stderr').write_text(result.stderr)
        shapes=lambda raw:[line for line in raw.splitlines() if line.startswith(('shape ','word '))]
        assert shapes((source/'call.stdout').read_text())==shapes(result.stdout)
        sites={}
        for line in result.stderr.splitlines():
            match=work_pattern.fullmatch(line)
            if match:
                items=(decl.split(': ') for decl in match.group(2).split(', '))
                sites[match.group(1)]={k:int(v) for k,v in items}
        meta=read(source/'entry.metadata.json')
        stats=qualification[form]['calls']['actual']['storage']
        values[role][form]={'scored_object':sha(canonical),'work_object':sha(obj),'source_work':sites,
                           'storage':stats,'fused_reductions':meta.get('fused_ordered_sums',[])}
        print(role,form,stats,values[role][form]['fused_reductions'],flush=True)
for form in ('original','decoded'):
    a,b=(values[r][form] for r in 'AB')
    assert a['storage']['requests']-b['storage']['requests']==2,(form,a['storage'],b['storage'])
    assert a['storage']['requested_bytes']-b['storage']['requested_bytes']==448
    removed=[]
    for site in ('2','3'):
        aa=a['source_work'][site]
        bb=b['source_work'].get(site,{})
        assert aa['payload_requests']==1 and aa['requested_bytes']==224 and aa['materialized_cells']==28
        assert bb.get('payload_requests',0)==0,(form,site,bb)
        removed.append((site,aa['materialized_cells'],aa['requested_bytes']))
    for site in ('4','6','8'):
        aa,bb=[rec['source_work'][site] for rec in (a,b)]
        for key in ('payload_requests','requested_bytes','materialized_cells'):
            assert aa[key]==bb[key],(form,site,key,aa,bb)
    assert any(p.get('entry')==2 and p.get('exit')==5 and p.get('operations')==[2,3,4]
               and p.get('consumer_broadcast') for p in b['fused_reductions'])
    b['removed_allocations']=removed
    print(form,'removed allocations',removed,flush=True)
write(HERE/'covariance-centering-continuation-physical.json',{
    'eligible_for_timing':True,'original_and_decoded':values,
    'source_patch_sha256':sha(HERE/'source.patch'),
    'edge_qualification_sha256':sha(HERE/'edge/qualification.json'),
})
