"""Bind the second public compilation to both earlier links and the frozen workers."""
from pathlib import Path
import argparse
from paired import archive,check,digest,read


def collect(work,previous):
    result=dict(compiler=digest(work/'cli-packet'),contract=(work/'packet-contract.log').read_text(),cases={})
    for size,base in [('mini',previous/'revised-cli'),('small',work/'old-public-small')]:
        prior=read(base/'public.json')
        first=read(work/('public-'+size)/'public.json')
        final=read(work/('packet-'+size)/'public.json')
        qualified=read(work/('rev-'+size)/'qualified.json')
        check(len(final)==30 and final.keys()==prior.keys()==first.keys()==qualified.keys(),size)
        for n,r in final.items():
            folder=work/('packet-'+size)/n
            check(r['reject_shape'] and r['object']==qualified[n]['object'],n)
            check(digest(folder/'app')==r['executable'] and digest(folder/'values.txt')==r['input'],n)
            for field in ['entry','whole','input']:
                check(prior[n][field]==first[n][field]==r[field],(n,field))
            check(first[n]['direct']==r['direct'],n)
            r['same_as_start']=prior[n]['executable']==r['executable']
            r['same_as_first']=first[n]['executable']==r['executable']
            if r['direct']:
                check(r['same_as_first'],(n,'direct executable changed'))
            elif prior[n]['object']==r['object']:
                check(r['same_as_start'],(n,'packet-only executable changed'))
        result['cases'][size]=final
        print(size,'identical to start',sum(r['same_as_start'] for r in final.values()),
              'unchanged direct links',sum(r['same_as_first'] and r['direct'] for r in final.values()),flush=True)
    return result


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    for field in ('work','previous','out'): parser.add_argument('--'+field,type=Path,required=True)
    a=parser.parse_args()
    archive(a.out,collect(a.work,a.previous))
