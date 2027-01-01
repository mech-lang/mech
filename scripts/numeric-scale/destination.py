"""Within-executable control for packet vs direct results and direct output alignment.

Use a diagnostic link only. The committed public binaries and formal comparisons
are never rebuilt, instrumented, or selected according to this measurement.
"""
from pathlib import Path
import argparse, gzip, json, re, runpy, shutil
from paired import root,h,check,digest,read,write,archive,public
diag=runpy.run_path(str(root/'scripts/numeric-transfer/host-diagnostic.py'))
levels=('packet','direct','aligned','shifted')
names=('gemver','gramschmidt','jacobi-1d','mvt')
for func in ('measure','analyze'):
    diag[func].__globals__.update(names=names,levels=levels)
EXTRA="""
    #[repr(align(128))]
    struct Aligned([std::mem::MaybeUninit<u64>; RESULT_CELLS + 1]);
    let mut padded = std::mem::MaybeUninit::<Aligned>::uninit();
    let data = if variant == 1 {
        data.as_mut_ptr().cast::<u64>()
    } else {
        unsafe { padded.as_mut_ptr().cast::<u64>().add(variant - 2) }
    };
"""
SELECT="""
    if mode != Some("entry") && variant != 0 {
        return if direct(arrays, start, show, variant) { Ok(()) }
            else { Err("direct call refused".to_owned()) };
    }
"""


def prepare(args):
    args.out.mkdir(parents=True,exist_ok=False)
    plan={}
    for name in names:
        src=args.public/name
        dest=args.out/name
        folder=dest/'project'
        shutil.copytree(src/'app.project',folder,ignore=shutil.ignore_patterns('application'))
        shutil.copyfile(src/'values.txt',dest/'values.txt')
        rec=read(args.public/'public.json')[name]
        check((folder/'direct-result').exists() and digest(folder/'entry.o')==rec['object'],name)
        text=(folder/'main.rs').read_text()
        text=text.replace('show: bool)', 'show: bool, variant: usize)')
        text=text.replace('let arrays = read_inputs(&text)?;', '''let arrays = read_inputs(&text)?;
    let variant = args[2].parse::<usize>().unwrap() % 4;''')
        text=text.replace('mode, false)?','mode, false, variant)?').replace('mode, true)','mode, true, variant)')
        text=text.replace('    if mode != Some("entry") && direct(arrays, start, show) {\n        return Ok(());\n    }',SELECT)
        marker='    let mut data = std::mem::MaybeUninit::<[u64; RESULT_CELLS]>::uninit();'
        text=text.replace(marker,marker+EXTRA).replace('data.as_mut_ptr().cast()),','data),')
        text=text.replace('data.assume_init_ref() }.as_slice()', 'std::slice::from_raw_parts(data, RESULT_CELLS) }')
        check(SELECT in text and EXTRA in text and 'data.assume_init_ref' not in text,'host drift')
        (folder/'main.rs').write_text(text)
        h['run'](['rustc','--edition=2024','--crate-name','mech_compact_app','--cfg','compact_direct_result','--cfg',
            'feature="canonical-native-runtime"','-C','link-arg=entry.o','main.rs','-o','../app','-O'],folder)
        offsets={sym:int(pc,16)%4096 for pc,sym in re.findall(r'^([0-9a-f]+) [Tt] (_mech_compact_\w+)$',
                  h['run'](['nm','-n',dest/'app'],dest),re.M)}
        shapes=read(args.reference/name/'receipt.json')['calls']['entry']['shapes']
        for variant in range(4):
            actual,_=public['execute'](dest,'whole',diag['cases'][name],shapes,32770*1024+variant)
            check(actual==rec['entry'],name)
        plan[name]=dict(object=rec['object'],executable=digest(dest/'app'),input=digest(dest/'values.txt'),
            host=digest(folder/'main.rs'),placement=offsets,shapes=shapes,expected=rec['entry'])
        print(name,'verified',flush=True)
    write(args.out/'plan.json',plan)


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('action',choices=('prepare','measure','verify'))
    for key in ('public','reference','out','archive'): ap.add_argument('--'+key,type=Path)
    a=ap.parse_args()
    if a.action=='prepare': prepare(a)
    elif a.action=='measure':
        diag['measure'](a.out)
        archive(a.archive,{k:read(a.out/(k+'.json')) for k in ('plan','statistics','observations')})
    else:
        data=json.loads(gzip.decompress(a.archive.read_bytes()))
        check(diag['analyze'](data['observations'])==data['statistics'],'different results')
