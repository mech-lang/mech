"""Diagnostic-only input placement and cache-state crossover with a fixed linked host."""
import argparse, runpy, shutil, subprocess, re
from pathlib import Path
from paired import root,h,check,digest,read,write,archive
diag=runpy.run_path(str(root/'scripts/numeric-transfer/host-diagnostic.py'))
names=('2mm','3mm','gemm','jacobi-1d','syr2k')
levels=('aligned','shifted','rewarm','shifted_rewarm')
for func in ('measure','analyze'):
    diag[func].__globals__.update(names=names,levels=levels)
ALIGN="""
    let flags = args[2].parse::<usize>().unwrap() % 8;
    let mut padded: Vec<_> = arrays.iter().map(|a| vec![0u64; a.len()+16]).collect();
    let arrays: Vec<&[u64]> = padded.iter_mut().zip(&arrays).map(|(buf,a)| {
        let start = buf.as_ptr().align_offset(128) + (flags & 1);
        let slice = &mut buf[start..start+a.len()];
        slice.copy_from_slice(a);
        &*slice
    }).collect();
"""
REPORT="""
    if show {
        let inputs: Vec<_> = arrays.iter().map(|a| a.as_ptr() as usize % 128).collect();
        eprintln!("alignment {:?} {}", inputs, output[0] % 128);
    }
"""


def prepare(args):
    args.out.mkdir(parents=True,exist_ok=False)
    plan={}
    for name in names:
        dest=args.out/name
        copy=dest/'project'
        src=args.public/name
        shutil.copytree(src/'app.project',copy,ignore=shutil.ignore_patterns('application'))
        shutil.copyfile(src/'values.txt',dest/'values.txt')
        rec=read(args.public/'public.json')[name]
        check(digest(copy/'entry.o')==rec['object'],name)
        original=(copy/'main.rs').read_text()
        # Diagnostic host only. The two low bits are discarded on division
        # by 8 before walking the identical number of cache words.
        text=original.replace('arrays: &[Vec<u64>]','arrays: &[&[u64]]')
        text=text.replace('let arrays = read_inputs(&text)?;', 'let arrays = read_inputs(&text)?;'+ALIGN)
        text=text.replace('    if status.status != 0 {',REPORT+'    if status.status != 0 {')
        text=text.replace('walk_cache(n)?;', '''walk_cache(n)?;
            if flags & 2 != 0 {
                for a in &arrays { for v in *a { black_box(*v); } }
            }''')
        check('black_box(*v)' in text and REPORT in text and ALIGN in text,'host drift')
        (copy/'main.rs').write_text(text)
        h['run'](['rustc','--edition=2024','--crate-name','mech_compact_app','--cfg',
                  'feature="canonical-native-runtime"','-C','link-arg=entry.o','main.rs','-o','../app','-O'],copy)
        offsets={}
        for key,path in [('cli',src/'app'),('same_link',dest/'app'),('worker',args.reference/name/'enabled/original/entry')]:
            symbols=h['run'](['nm','-n',path],dest)
            offsets[key]={sym:int(pc,16)%4096 for pc,sym in re.findall(r'^([0-9a-f]+) [Tt] (_mech_compact_\w+)$',symbols,re.M)}
        alignment=[]
        for i,k in enumerate(levels):
            check_run=subprocess.run([dest/'app',dest/'values.txt','entry',str(32770*1024+i)],capture_output=True,text=True,check=True)
            line=check_run.stderr.splitlines()[-2]
            check(line.startswith('alignment '),line)
            alignment.append(line)
        plan[name]=dict(object=rec['object'],executable=digest(dest/'app'),input=digest(dest/'values.txt'),
            host=digest(copy/'main.rs'),alignment=alignment,placement=offsets,
            shapes=read(args.reference/name/'receipt.json')['enabled']['original']['calls']['entry']['shapes'],
            expected=rec['entry'])
    write(args.out/'plan.json',plan)


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('action',choices=('prepare','measure','verify'))
    for key in ('public','reference','out','archive'):
        ap.add_argument('--'+key,type=Path)
    a=ap.parse_args()
    if a.action=='prepare':
        prepare(a)
    elif a.action=='measure':
        diag['measure'](a.out)
        archive(a.archive,{k:read(a.out/(k+'.json')) for k in ('plan','observations','statistics')})
    else:
        import gzip,json
        data=json.loads(gzip.decompress(a.archive.read_bytes()))
        check(diag['analyze'](data['observations'])==data['statistics'],'diagnostic changed')
