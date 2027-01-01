"""Exercise the public build from source, compare its machine object and validate both modes."""
import argparse, concurrent.futures, re, subprocess
from pathlib import Path
from paired import public, prior
from qualify import h,digest,read,write,source,check,mini


def build(args,name):
    folder=args.out/name
    folder.mkdir(exist_ok=True)
    record={}
    try:
        path,case,shapes=source(args.data,name)
        worker,qualification=prior(args,name)
        packet=read(worker/'entry.metadata.json')
        ports=[bytes.fromhex(v['name'].removeprefix('mech-source-input-')).decode() for v in packet['inputs']]
        config,data=public['files'](case,folder,ports)
        exe=folder/'app'
        cmd=[args.cli,'--config',config,'build','--backend','compact','--keep-project','--name','test-numeric',
             '--profile','release','--out',exe,path]
        h['run'](cmd,folder)
        project=folder/'app.project'
        record.update(source=digest(path),executable=digest(exe),object=digest(project/'entry.o'),
                      host=digest(project/'main.rs'),binding=digest(project/'layout.rs'),
                      input=digest(data),config=digest(config),direct=(project/'direct-result').is_file())
        check(record['object']==qualification['object'], 'object differs')
        record['placement']={sym:int(pc,16)%4096 for pc,sym in
            re.findall(r'^([0-9a-f]+) [Tt] (_mech_compact_\w+)$',h['run'](['nm','-n',exe],folder),re.M)}
        for lane in ['entry','whole']:
            reference=qualification['calls'][lane]['liveout_sha256']
            actual,_=public['execute'](folder,lane,case,shapes)
            check(actual==reference,'different result')
            record[lane]=actual
        lines=data.read_text().splitlines()
        if any(len(l.split())>2 for l in lines):
            index=next(i for i,l in enumerate(lines) if len(l.split())>2)
            fields=lines[index].split()
            fields[1]=str(int(fields[1])+1)
            lines[index]=' '.join(fields)
            (folder/'bad').write_text('\n'.join(lines)+'\n')
            bad=subprocess.run([exe,folder/'bad'],capture_output=True,text=True)
            check(bad.returncode!=0 and 'invalid shape' in bad.stderr,'changed geometry accepted')
            record['reject_shape']=True
        print(name,'direct' if record['direct'] else 'packet','pass',flush=True)
    except Exception as e:
        error=str(e).replace(str(folder),'OUT').replace(str(args.cli),'CLI').replace(str(h['ROOT']),'ROOT')
        record['failure']=error[-650:]
        print(name,'FAIL',error[-220:],flush=True)
    return name,record


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    for k in ('data','reference','mini','cli','out'): ap.add_argument('--'+k,type=Path)
    ap.add_argument('names',nargs='*')
    args=ap.parse_args()
    args.out.mkdir(parents=True,exist_ok=False)
    with concurrent.futures.ThreadPoolExecutor(2) as pool:
        results=dict(pool.map(lambda n:build(args,n),args.names or list(mini)))
    write(args.out/'public.json',results)
    check(all('failure' not in v for v in results.values()),'incomplete')
