"""Project-authored numerical translations of three Livermore loop equations.

Original equations from F. McMahon, https://netlib.org/benchmark/livermore
(lines 1965, 2060 and 2159). The external source is a local input only.
These are individual loop bodies, not a run of the original timing harness.
"""
from hashlib import sha256
from random import Random

SHA='9ef4c23768c4b49eb4bca8ce98e84468003c4bcaaf9e460469ce8cc7a0140f89'


def cases(reference):
    if sha256(reference.read_bytes()).hexdigest()!=SHA:
        raise ValueError('unexpected reference revision')
    rng=Random(119101)
    def values(n):
        return [rng.uniform(-0.75,0.75) for _ in range(n)]
    for n in (257,1024):
        for number in (1,7,12):
            q,r,t=coeff=values(3)
            if number==1:
                y,z=values(n),values(n+11)
                variables=dict(y=y,z=z,factor=coeff)
                result=[q+y[i]*(r*z[i+10]+t*z[i+11]) for i in range(n)]
                mech='q + y[i] * (r * z[i + 10u64] + t * z[i + 11u64])'
                expr='q + y[i] * (r*z[i+10] + t*z[i+11])'
            elif number==7:
                u,y,z=values(n+6),values(n),values(n)
                variables=dict(u=u,y=y,z=z,factor=coeff)
                result=[]
                for i in range(n):
                    near=u[i+3]+r*(u[i+2]+r*u[i+1])
                    far=u[i+6]+q*(u[i+5]+q*u[i+4])
                    base=u[i]+r*(z[i]+r*y[i])
                    result.append(base+t*(near+t*far))
                mech=('u[i] + r * (z[i] + r * y[i]) + t * (u[i + 3u64] + r * (u[i + 2u64] + r * u[i + 1u64])'
                      ' + t * (u[i + 6u64] + q * (u[i + 5u64] + q * u[i + 4u64])))')
                expr='u[i]+r*(z[i]+r*y[i])+t*(u[i+3]+r*(u[i+2]+r*u[i+1])+t*(u[i+6]+q*(u[i+5]+q*u[i+4])))'
            else:
                y=values(n+1)
                variables=dict(y=y)
                result=[b-a for a,b in zip(y,y[1:])]
                mech='y[i + 1u64] - y[i]'
                expr='y[i+1]-y[i]'
            inputs={name+'-data':dict(shape=[len(v),1],values=v) for name,v in variables.items()}
            inputs['steps']={'u64':1}
            program=[f'{k} := {k}-data<[f64]:{len(v)},1>' for k,v in variables.items()]
            body=['#include <stddef.h>','void compute(const double *const *src, size_t count, double *output, double *scratch) {']
            body.extend(f'const double *{k}=src[{i}];' for i,k in enumerate(variables))
            if 'factor' in variables:
                body.append('const double q=factor[0], r=factor[1], t=factor[2];')
                program.extend(f'{name} := factor[{i+1}u64]' for i,name in enumerate('qrt'))
            body.append(f'for (size_t i=0; i<{n}; ++i) output[i]={expr};')
            body.append('}')
            program.append(f"[{mech} | i <- 1u64..={n}u64]'")
            yield dict(name=f'livermore-{number:02}-{n}',reference=dict(sha256=SHA,number=number,extent=n),
                       mech='\n'.join(program)+'\n',c='\n'.join(body)+'\n',inputs=inputs,
                       expected=result,shapes=[[n,1]],scratch=0)


def public_validation(args):
    from paired import public
    from qualify import digest, check, h, write
    from geometry import bits
    records={}
    for case in cases(args.reference):
        path=args.out/case['name']
        source=path/'source.mec'
        if args.cli:
            path.mkdir(parents=True,exist_ok=False)
            source.write_text(case['mech'])
            config,_=public['files'](case,path,set(case['inputs'])-{'steps'})
            h['run']([args.cli,'--config',config,'build','--backend','compact','--keep-project',
                     '--name','test-numeric','--profile','release','--out',path/'app',source],path)
        check(source.read_text()==case['mech'],case['name'])
        record=records[case['name']]=dict(source=digest(source),object=digest(path/'app.project/entry.o'),
            executable=digest(path/'app'),input=digest(path/'values.txt'),config=digest(path/'input.mcfg'))
        for lane in ['entry','whole']:
            actual,_=public['execute'](path,lane,case,case['shapes'])
            check(actual==bits(case['expected']),(case['name'],lane))
            record[lane]=actual
        print(case['name'],'bitwise',flush=True)
    write(args.out/'public.json',records)


if __name__=='__main__':
    import argparse
    from pathlib import Path
    ap=argparse.ArgumentParser()
    ap.add_argument('--cli',type=Path,help='Omit to revalidate existing executables')
    for key in ['out','reference']: ap.add_argument('--'+key,type=Path,required=True)
    public_validation(ap.parse_args())
