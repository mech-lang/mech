"""Verify complete source identity across compiled host copies and both Mech arms."""
from pathlib import Path
import json, hashlib
out=Path(__file__).resolve().parent
study=out.parents[2]/'b-stream-timing/study-product-epilogue'
def sha(f):return hashlib.sha256(f.read_bytes()).hexdigest()
runtime=Path('hosts/gpu/src/native_artifact/compact_runtime')
def tree(d):
    h=hashlib.sha256()
    files={str(f.relative_to(d)):sha(f) for f in sorted(d.rglob('*')) if f.is_file()}
    for name,value in files.items():h.update(name.encode()+b'\0'+value.encode()+b'\n')
    return h.hexdigest(),files
ref,files=tree(out/'frozen-source'/runtime)
inputs={}
work={}
forms=('original','decoded')
comp={}
for arm in ('previous','candidate'):
    allpath=out/('all-'+arm); main=out/('gemm-'+arm)
    ds=json.loads((allpath/'qualification.json').read_text());comp[arm]=ds['compiler_sha256']
    assert len(ds['cases'])==30
    for case,r in ds['cases'].items():
        for form in forms:
            d=allpath/case/form; fields=(sha(d/'main.rs'),sha(d/'packets.rs'),tuple(r[form]['link']))
            assert tree(d/'compact_runtime')[0]==ref
            assert inputs.setdefault(case,fields)==fields
    case='gemm'
    receipt=json.loads((main/'qualification.json').read_text())
    for form in forms:
        d=main/form
        assert tree(d/'compact_runtime')[0]==ref
        fields=(sha(d/'main.rs'),sha(d/'automatic.rs'),sha(d/'allocation_probe.rs'),sha(d/'packets.rs'),tuple(receipt['forms'][form]['score_link']),tuple(receipt['forms'][form]['probe_link']))
        assert work.setdefault(case,fields)==fields
        for mode in ('score','work'):
            assert tree(out/('work-'+arm)/case/(form+'-'+mode)/'compact_runtime')[0]==ref
plans={p.name:sha(p/'plan.json') for p in sorted(out.glob('gemm-*-*')) if (p/'plan.json').is_file()}
assert len(plans)==4
binding=json.loads((study/'binding.json').read_text())
assert binding['expected']==binding['changed']==binding['decoded_changed']==binding['changed_workers']==['gemm']
as_record={'runtime_tree_sha256':ref,'runtime_files':files,'all_30_hosts_and_packets_equal_across_both_arms_and_forms':True,'checked_standard_workers':120,'checked_matched_host_workers':4,'checked_native_work_workers':8, 'complete_worker_main_sha256':work['gemm'][0],'complete_worker_gate_sha256':work['gemm'][1], 'complete_allocation_probe_sha256':work['gemm'][2], 'complete_packet_sha256':work['gemm'][3], 'complete_link_command':work['gemm'][4], 'diagnostic_link_command':work['gemm'][5], 'compiler_sha256':comp,'primary_plan_sha256':plans,'prepared_binding_sha256':sha(study/'binding.json'),'changed_optimization':binding['changed']}
(out/'host-identity.json').write_text(json.dumps(as_record,indent=2)+'\n')
print(json.dumps(as_record,indent=2))
