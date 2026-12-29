"""Check exact worker identity and compare sparse row dot products with strict Clang."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import median
import json
import re
import shutil

from profile_backprop_regression import DRIVER, profile as profile_mech
from profile_md_grid import profile_c
from profile_radix_hot_paths import SAMPLER, OBJDUMP, instructions
from recover_workers import CLANG, FROZEN, ROOT, digest, read, run, write

SOURCE = r"""
void profile_start(void *, size_t, unsigned);
void profile_stage(int);
void profile_end(void);
int main(int argc, char **argv) {
    if (argc != 5) abort();
    struct bench_args_t *values = calloc(1, sizeof *values);
    if (!values) abort();
    load(4, argv[1], values);
    const size_t repeats = strtoull(argv[2], NULL, 10);
    const size_t width = strtoull(argv[3], NULL, 10);
    const unsigned period = strtoul(argv[4], NULL, 10);
    profile_start((void *)ROUTINE, width, period);
    for (size_t i = 0; i < repeats; ++i) {
        memset(values->out, 0, sizeof values->out);
        profile_stage(1);
        ROUTINE(ARGUMENTS, values->out);
        profile_stage(2);
        if (i == 0) dump_outputs(values, 0);
        profile_stage(0);
    }
    profile_end();
    free(values);
}
"""

ARGUMENTS = {
    'ellpack': 'values->nzval, values->cols, values->vec',
    'spmv': 'values->val, values->cols, values->rowDelimiters, values->vec',
}


def build(qualified, timing, out, benchmark, size):
    case = benchmark + '/' + size
    where = out / case
    where.mkdir(parents=True)
    source=qualified / case / "original"
    receipt=read(source.parent/'qualification.json')['original']
    frozen=ROOT/'cases'/case
    for name in ('entry.o','packets.rs'):
        shutil.copyfile(source/name,where/name)
    shutil.copytree(source/'compact_runtime',where/'compact_runtime')
    shutil.copyfile(SAMPLER,where/'sampler.c')
    assert digest(where/'entry.o') == digest(Path(timing[case]['B']['path'])/'entry.o') == receipt['object_sha256']
    code=(source/'entry.rs').read_text()
    anchor='#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {'
    assert code.count(anchor)==1
    (where/'entry.rs').write_text(code.replace(anchor,anchor+'\n    profile_training();\n    return;')+DRIVER)
    wrapper=SOURCE.replace('ROUTINE',benchmark).replace('ARGUMENTS',ARGUMENTS[benchmark])
    (where/'profile-c.c').write_text(f'#define main frozen_adapter_main\n#include "{frozen / "adapter.c"}"\n#undef main\n'+wrapper)
    run([CLANG,*FROZEN['clang_flags'],'-O2','-c','sampler.c','-o','sampler.o'],where,'sampler')
    run([*read(source/'entry-link.json'),'-C','link-arg=sampler.o'],where,'mech-link')
    remap={'adapter.c':'profile-c.c','spmv.c':str(frozen/'spmv.c'),'local_support.c':str(frozen/'local_support.c'),'c-worker':'c-profile'}
    run([*(remap.get(arg,arg) for arg in read(frozen/'c-worker-command.json')),'sampler.o'],where,'c-link')
    mech=instructions(where,'mech-entry','mech_compact_closed_v2')
    clang=instructions(where,'c-profile',benchmark)
    reference=timing[case]['C']
    file=Path(reference['path'])/reference['binary']
    assert digest(file)==reference['binary_sha256']
    sampled=(where/'c-profile.asm').read_text()
    original=run([OBJDUMP,'-d',f'--disassemble-symbols=_{benchmark}',str(file)],where,'frozen-c-objdump')
    (where/'frozen-c.asm').write_text(original)
    def machine_code(asm):
        return re.findall(r"(?m)^\s*[0-9a-f]+:\s+([0-9a-f]{8})\s+",asm)
    assert machine_code(sampled)==machine_code(original) and len(machine_code(original))>0,case
    return case,where,frozen,receipt,mech,clang


if __name__=='__main__':
    parser=ArgumentParser(description=__doc__)
    for arg in ('qualified','matched','out'):
        parser.add_argument(arg,type=Path)
    args=parser.parse_args()
    timing=read(args.matched/'plan.json')['actors']['entry']
    observations=[json.loads(row) for row in (args.matched/'observations.jsonl').read_text().splitlines()]
    cases=[(name,size) for name in ARGUMENTS for size in ('small','stock','large')]
    with ThreadPoolExecutor(max_workers=3) as pool:
        entries=list(pool.map(lambda job:build(args.qualified,timing,args.out,*job),cases))
    results={}
    for case,folder,frozen,receipt,mech,clang in entries:
        samples=[row['time_ns'] for row in observations if row['case']==case and row['lane']=='entry']
        assert len(samples)==48
        findings={}
        for name,role,period in (('mech','B',173),('clang','C',173),('clang','C',277),('mech','B',277)):
            repeats=max(256,int(1.2e9/median(row[role] for row in samples)))
            if name=='mech':
                row=profile_mech(receipt['qualified']['entry'],folder,(mech,{}),repeats,period)
            else:
                row=profile_c(folder,frozen,clang,repeats,period)
            findings[f'{name}-{period}']=row
            print(case,name,period,row['symbols']['entry'],row['stack_samples'],flush=True)
        results[case]=dict(object_sha256=receipt['object_sha256'],c_kernel_bytes_verified=True,samples=findings)
        write(args.out/'results.json',results)
