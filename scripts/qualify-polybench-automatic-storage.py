#!/usr/bin/env python3
"""Verify normal calls and direct final-output entries without supplying temporary storage."""
import argparse
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess


def load(path):
    return json.loads(path.read_text())


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def run(argv, directory, stdout, stderr):
    env = {k:v for k,v in os.environ.items() if not k.startswith(('MECH_', 'LD_', 'DYLD_'))}
    with stdout.open('x') as out, stderr.open('x') as err:
        child = subprocess.run(argv, cwd=directory, env=env, stdout=out, stderr=err)
    if child.returncode:
        raise RuntimeError(f'{argv[0]} failed ({child.returncode}): {stderr.read_text()[-1500:]}')


def inspect(path, cod, count):
    # Preserve all raw output for a separate hash comparison of every changed-input invocation.
    result = {}
    for row in path.read_text().splitlines():
        tag,*fields = row.split()
        if tag=='call':
            name,status,origin=fields
            assert name not in result and int(status)==0
            record=result[name]={'status':int(status),'origin':int(origin),'words':[],'shapes':[]}
        elif tag=='word': record['words'].append(bytes.fromhex(fields[0]))
        elif tag=='shape': record['shapes'].append(list(map(int,fields)))
        elif tag=='verified':
            cells,error=fields
            assert int(cells)==count and math.isfinite(float(error))
            record.update(cells=int(cells),max_absolute_error=float(error))
        elif tag=='logical':
            record['logical']=dict(zip(('requests','requested_bytes','copied_bytes','zeroed_bytes','peak_bytes'),map(int,fields),strict=True))
        elif tag=='allocator':
            record['system_allocations'],record['system_bytes']=map(int,fields)
        else: raise ValueError(row)
    for r in result.values():
        words=r.pop('words')
        assert len(words)==r['cells']==count and r['shapes']==cod
        r['liveout_sha256']=hashlib.sha256(b''.join(words)).hexdigest()
    return result


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo',type=Path,required=True)
    parser.add_argument('--driver',type=Path,required=True)
    parser.add_argument('--out',type=Path,required=True)
    parser.add_argument('--case',required=True)
    parser.add_argument('--changed-control',type=Path,help="Qualified strict C complete-control directory with the changed-input oracle.")
    parser.add_argument('--direct-output',action='store_true',help='Require the compiler-generated output-only entry and validate its refusal contract.')
    args=parser.parse_args()
    repo,driver,out=(i.resolve() for i in (args.repo,args.driver,args.out))
    out.mkdir(parents=True,exist_ok=False)
    source_root=repo/'scripts'
    spec=importlib.util.spec_from_file_location('compact',source_root/'qualify-polybench-compact-call.py')
    helper=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    fixtures=helper.FIXTURE
    split=load(fixtures/'optimization-protocol.json')
    assert args.case in split['optimization']
    case=next(r for r in load(fixtures/'cases.json')['cases'] if r['name']==args.case)
    shapes=load(fixtures/'training-experiments/r233-compact-polybench-qualification.json')['cases'][args.case]['output_shapes']
    gram=args.case=='gramschmidt'
    assert len(shapes)==(3 if gram else 1)
    source=fixtures/(args.case+'.mec')
    assert digest(source)==case['mech_sha256']
    template=Path(__file__).resolve().parent/'polybench_compact'
    worker=template/'worker.rs'
    receipt={'schema':'mech.polybench.automatic-storage-qualification.v2','complete':False,
             'case':args.case,'compiler_sha256':digest(driver),'source_sha256':digest(source),
             'calls_timed':0,'forms':{},'host_inputs':'typed inputs plus caller-visible final output in direct mode; generated temporary storage has no harness bindings',
             'worker_source_sha256':{f.name:digest(f) for f in (worker, template/'automatic.rs')}}
    durbin=args.case=='durbin'
    if durbin or gram:
        if not args.changed_control or args.direct_output:
            parser.error(f"{args.case} requires --changed-control and uses the ordinary entry")
        control=args.changed_control.resolve()
        cr=load(control/'qualification.json')
        assert cr['case']==args.case and cr['complete'] and cr['calls_timed']==0
        assert cr['published_sources'][case['upstream_c_path']]==case['upstream_c_sha256']
        assert cr['strict_kernel_sha256']==load(fixtures/'baseline-m3-mini.json')['runs'][args.case+'-mini']['c_binary_sha256']
        assert digest(control/'strict-complete')==cr['control_sha256']
        assert digest(control/'changed.stdout')==cr['changed_oracle']['raw_sha256']
        rows=[line.split() for line in (control/'changed.stdout').read_text().splitlines()]
        if gram:
            assert shapes==cr['visible_shapes']==[case['inputs'][name]['shape'] for name in ('A','R','Q')]
            groups={name:[(old,new) for key,old,new in rows if key==name] for name in ('A','R','Q')}
            assert [key for key,_,_ in rows]==[key for key,group in groups.items() for _ in group]
            for key,pairs in groups.items():
                values=case['inputs'][key]['values']
                assert len(pairs)==len(values)
                expected=[2.*v if key=='A' else -(i+1)*.125 if key=='R' else (i+1)*.25
                          for i,v in enumerate(values)]
                assert [bits for bits,_ in pairs]==[struct.pack(">d",v).hex() for v in expected]
            changed=[int(new,16) for _,_,new in rows]
            receipt['worker_source_sha256']['gramschmidt.rs']=digest(template/'gramschmidt.rs')
            oracle_hash=hashlib.sha256(b''.join(bytes.fromhex(new) for _,_,new in rows)).hexdigest()
        else:
            assert [r for r,_ in rows]==[struct.pack(">d",v).hex() for v in reversed(case['inputs']['r']['values'])]
            changed=[int(y,16) for _,y in rows]
            receipt['worker_source_sha256']['durbin.rs']=digest(template/'durbin.rs')
        assert len(changed)==len(case['expected']) and all(math.isfinite(struct.unpack(">d",y.to_bytes(8,'big'))[0]) for y in changed)
        receipt['changed_control']={'receipt_sha256':digest(control/'qualification.json'),'raw_sha256':digest(control/'changed.stdout')}
    numeric_keys=('status','origin','cells','shapes','liveout_sha256','max_absolute_error')
    all_words={}
    for form in ('original','decoded'):
        folder=out/form
        folder.mkdir()
        inputs=folder/'inputs.json'
        inputs.write_text(json.dumps(case['inputs'])+'\n')
        obj=folder/'entry.o'
        mode='emit-compact'+('-decoded' if form=='decoded' else '')
        run([driver,source,inputs,'0',mode+'='+str(obj)],repo,folder/'emit.stdout',folder/'emit.stderr')
        meta=load(folder/'entry.metadata.json')
        assert meta['symbol']=='mech_compact_closed_v2' and meta['object_sha256']==digest(obj)
        assert not meta['phase_observer'] and 'source_work' not in meta
        (folder/'packets.rs').write_text(helper.packets(case,meta,shapes))
        shutil.copyfile(worker,folder/'main.rs')
        shutil.copyfile(template/'automatic.rs',folder/'automatic.rs')
        if durbin:
            ports=[p for p in meta['inputs'] if 'array_element' in p['type']['kind']]
            names=[bytes.fromhex(p['name'].removeprefix('mech-source-input-')).decode() for p in ports]
            assert sorted(names)==['r','y']
            (folder/'durbin_oracle.rs').write_text(f"const R_INDEX:usize={names.index('r')};\nconst CHANGED:&[u64]=&{changed};\n")
            shutil.copyfile(template/'durbin.rs',folder/'durbin.rs')
        if gram:
            shutil.copyfile(template/'gramschmidt.rs',folder/'gramschmidt.rs')
            ports=[p for p in meta['inputs'] if 'array_element' in p['type']['kind']]
            names=[bytes.fromhex(p['name'].removeprefix('mech-source-input-')).decode() for p in ports]
            assert sorted(names)==sorted(groups)
            arrays=[f"({p['input_offset']},&{[int(old,16) for old,_ in groups[name]]})"
                    for p,name in zip(ports,names,strict=True)]
            (folder/'gram_oracle.rs').write_text("const CHANGED_INPUTS:&[(usize,&[u64])]=&["+','.join(arrays)+"];\n"
                                                 +f"const CHANGED_EXPECTED:&[u64]=&{changed};\n")
        shutil.copyfile(repo/'src/core/tests/support/allocation_probe.rs',folder/'allocation_probe.rs')
        shutil.copytree(helper.RUNTIME,folder/'compact_runtime')
        rec=receipt['forms'][form]={'object_sha256':digest(obj),'metadata_sha256':digest(folder/'entry.metadata.json'),'actors':{},'probe':{},'changes':{}}
        rec['packet_source_sha256'] = digest(folder/'packets.rs')
        if durbin:
            rec['changed_oracle_source_sha256']=digest(folder/'durbin_oracle.rs')
        if gram:
            rec['changed_oracle_source_sha256']=digest(folder/'gram_oracle.rs')
        if args.direct_output:
            route = meta['automatic_matrix_storage']
            assert route['selected'] and route['direct_entry']['symbol'] == 'mech_compact_f64_into_v1'
            rec['placement'] = route
        for kind in ('score','probe'):
            for actor in (('whole','prepared') if durbin else ('whole','raw') if args.direct_output else ('whole',)):
                # Both ordinary actors compile the identical host with identical flags.
                stem = kind if actor=='whole' else kind+'-'+actor
                binary = folder/stem
                cmd = ['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg=entry.o','--cfg','automatic_storage']
                if actor == 'raw':
                    cmd += ['--cfg','direct_output']
                if durbin:
                    cmd += ['--cfg','durbin_controls']
                if gram:
                    cmd += ['--cfg','gram_controls']
                if kind == 'probe':
                    cmd += ['--cfg','allocation_probe']
                cmd += ['main.rs','-o',stem]
                run(cmd,folder,folder/(stem+'-link.stdout'),folder/(stem+'-link.stderr'))
                rec[stem+'_sha256'] = digest(binary)
                rec[stem+'_link'] = cmd
                for task in ('check','changed'):
                    prefix=f'{kind}-{actor}-{task}'
                    stdout=folder/(prefix+'.stdout')
                    run([binary,actor,task],folder,stdout,folder/(prefix+'.stderr'))
                    calls=inspect(stdout,shapes,len(case['expected']))
                    assert list(calls)==(['warm','actual'] if task=='check' else ['warm','changed','retry'])
                    warm=calls['warm']['liveout_sha256']
                    for label,row in calls.items():
                        assert (row['liveout_sha256']!=warm)==(label=='changed')
                        if kind=='probe' and actor=='raw':
                            assert (row['system_allocations'],row['system_bytes'])==(0,0)
                        if gram:
                            target=oracle_hash if label=='changed' else cr['calls']['actual']['liveout_sha256']
                            assert row['liveout_sha256']==target,(label,row['liveout_sha256'],target)
                        key=label if label=='changed' else 'fixture'
                        asserted=all_words.setdefault(key,row['liveout_sha256'])
                        assert row['liveout_sha256']==asserted
                    where=rec['actors'] if kind=='score' else rec['probe']
                    if task=='check':
                        where[actor]=calls
                    else:
                        rec['changes'][prefix]=calls
                    if kind=='probe' and task=='check':
                        for label,row in calls.items():
                            assert all(where[actor][label][k]==rec['actors'][actor][label][k] for k in numeric_keys)
                if actor=='raw':
                    stem=kind+'-denial'
                    run([binary,'raw','denial'],folder,folder/(stem+'.stdout'),folder/(stem+'.stderr'))
                    lines=[s.split() for s in (folder/(stem+'.stdout')).read_text().splitlines()]
                    assert [r[1] for r in lines]==['short','alias']
                    rec.setdefault('refusals',{})[kind]={why:{'status':int(st),'origin':int(pc)} for _,why,st,pc in lines}
        print(args.case,form,rec['object_sha256'],list(rec['actors']),flush=True)
    receipt['complete']=True
    (out/'qualification.json').write_text(json.dumps(receipt,indent=2,allow_nan=False)+'\n')

if __name__=='__main__':main()
