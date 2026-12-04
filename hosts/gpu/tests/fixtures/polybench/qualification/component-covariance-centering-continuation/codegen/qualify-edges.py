"""Check the ordered centering continuation with exact decoded and source outputs."""
import argparse
import os
import shutil
import struct
from common import *

prefix = ("+> stats\n"
          "observations := A<[f64]>\n"
          "coefficient := stats/sum/row(observations) / scale<f64>\n")
center = prefix + "centered := observations - coefficient\n"
sources = {
    "sole-use-gram": center + "centered' ** centered\n",
    "held-coefficient": center + "product := centered' ** centered\n(product, coefficient)\n",
    "distinct-input": prefix + "centered := B<[f64]> - coefficient\ncentered' ** centered\n",
    "terminal-transpose": center + "centered'\n",
}
modes={"system":[],"bounded":["4096","12"],"record-denied":["4096","1"],
       "byte-denied":["40","8"],"empty-heap":["0","0"]}
env={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","LD_","DYLD_"))}


def bits(x):
    return struct.unpack(">Q",struct.pack(">d",x))[0]


def packet(label,rows,cols,k,ports,special=None):
    words=[label]
    for n,scalar in ports:
        if scalar:
            words.append(format(k,'x'))
        else:
            kind="owned" if label=="owned-input" and n=="A" else "new"
            words.extend([str(rows),str(cols),kind])
            for i in range(rows*cols):
                value=(special[i%len(special)] if special else bits((i%7+1)*0.125+(1 if n=="A" else -1)))
                words.append(format(value,'x'))
    return " ".join(words)


def read_output(path):
    summary={}
    for line in path.read_text().splitlines():
        tag,case,*rest=line.split()
        record=summary.setdefault(case,{"out":[]})
        if tag=='out':
            record['out'].append(rest)
        else:
            assert tag in ('status','storage')
            record[tag]=list(map(int,rest))
    return summary


def main(args):
    args.out.mkdir(exist_ok=False)
    report={}
    for name,program in sources.items():
        folder=args.out/name
        folder.mkdir()
        mec=folder/(name+'.mec')
        mec.write_text(program)
        array={"shape":[3,5],"values":[float(i) for i in range(15)]}
        inputs={"A":array,"scale":-2.0}
        if "B<" in program:
            inputs["B"]=array
        write(folder/'inputs.json',inputs)
        forms={}
        for form in ('original','decoded'):
            unit=folder/form
            unit.mkdir()
            entry=unit/'entry.o'
            flag='emit-compact' if form=='original' else 'emit-compact-decoded'
            with (unit/'emit.log').open('wb') as log:
                subprocess.run([args.driver,mec,folder/'inputs.json','0',flag+'='+str(entry)],
                    cwd=REPO,env=env,stdout=log,stderr=log,check=True)
            meta=read(unit/'entry.metadata.json')
            ports=[(bytes.fromhex(p['name'].rsplit('-',1)[1]).decode(),p['input_offset'],p['type']['words']==1)
                   for p in meta['inputs']]
            assert {n for n,_,_ in ports}==set(inputs)
            assert meta['output_words'] in (6,12)
            spec=', '.join(f'({at}, {str(scalar).lower()})' for _,at,scalar in ports)
            (unit/'layout.rs').write_text(f"const INPUT_WORDS: usize = {meta['input_words']};\n"
                f"const OUTPUT_WORDS: usize = {meta['output_words']};\n"
                f"const INPUTS: [(usize, bool); {len(ports)}] = [{spec}];\n")
            shutil.copy2(HERE/'inputs-host.rs',unit/'main.rs')
            shutil.copytree(RUNTIME,unit/'compact_runtime')
            with (unit/'link.log').open('wb') as log:
                subprocess.run(['rustc','--edition=2024','-C','opt-level=2','-C','panic=abort',
                    '-C','link-arg=entry.o','main.rs','-o','worker'],cwd=unit,env=env,stdout=log,stderr=log,check=True)
            route=any(v.get("consumer_broadcast") for v in meta.get("fused_ordered_sums", ()))
            if name == "sole-use-gram":
                assert route==(args.previous is not None), (name, form, route)
            if name in ("distinct-input", "held-coefficient"):
                assert not route, (name, form, route)
            geometry={
                'wide':(3,5,bits(-2.),None), 'tall':(7,3,bits(2.),None),
                'scalar-cell':(1,1,bits(-2.),None), 'empty-rows':(0,5,bits(2.),None),
                'empty-columns':(3,0,bits(2.),None), 'negative-zero':(3,5,bits(-0.),[bits(-0.)]),
                'infinite-scale':(3,5,bits(float('inf')),None),
                'nan-scale':(3,5,0xfff8000000010002,[0x7ff8000000020003,bits(-0.),bits(float('inf'))]),
                'owned-input':(3,5,bits(2.),None), 'retry':(2,3,bits(3.),None),
            }
            geometry.update({f"bad-packet-{i}":(3,5,bits(2.),None) for i,(_,_,scalar) in enumerate(ports) if not scalar})
            checks={}
            for label,limits in modes.items():
                names=[k for k in geometry if not (limits and k=='owned-input')]
                packets=[packet(k,*geometry[k][:3],[(n,t) for n,_,t in ports],geometry[k][3]) for k in names]
                data='\n'.join(packets)+'\n'
                (unit/(label+'.stdin')).write_text(data)
                path=unit/(label+'.stdout')
                with path.open('w') as out:
                    subprocess.run([unit/'worker',*limits],input=data,text=True,cwd=unit,env=env,stdout=out,check=True)
                got=read_output(path)
                assert set(got)==set(names)
                fewer=0
                for key,observed in got.items():
                    if key.startswith('bad-packet-'):
                        assert observed['status'][0] != 0
                    if not limits and not key.startswith('bad-packet-'):
                        assert observed['status']==[0,0],(name,form,key,observed)
                if args.previous:
                    before=read_output(args.previous/name/form/path.name)
                    for key,observed in got.items():
                        a=before[key]
                        assert (a['status'],a['out'])==(observed['status'],observed['out']), (name,form,label,key)
                        if limits or name!='sole-use-gram' or key.startswith('bad-packet-'):
                            assert a['storage']==observed['storage'],(name,form,label,key)
                        elif key in ('wide','tall','scalar-cell','negative-zero','infinite-scale','nan-scale','owned-input','retry'):
                            rows,cols=geometry[key][:2]
                            size=2*cols*8
                            assert a['storage'][0]-observed['storage'][0]==2,(name,form,key,a['storage'],observed['storage'])
                            assert a['storage'][1]-observed['storage'][1]==size,(name,form,key,a['storage'],observed['storage'])
                            fewer+=1
                checks[label]={'checks':len(names),'two_fewer_allocations':fewer,'output_sha256':sha(path)}
            forms[form]={'fused_centering':route,'checks':checks,'object_sha256':sha(entry)}
            print(name,form,checks['system'],flush=True)
        report[name]=forms
    write(args.out/'qualification.json',report)


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('driver',type=Path)
    parser.add_argument('out',type=Path)
    parser.add_argument('--previous',type=Path)
    args=parser.parse_args()
    args.driver=args.driver.resolve()
    args.out=args.out.resolve()
    if args.previous:
        args.previous=args.previous.resolve()
    main(args)
