"""Link the reduction schedule estimates to the exact measured development objects."""
from pathlib import Path
import argparse,gzip,json
from paired import digest,read,write,check


def options(value):
    if isinstance(value,dict):
        if value.get('column_reduction'):
            yield value['column_reduction']
        for v in value.values():
            yield from options(v)
    if isinstance(value,list):
        for v in value: yield from options(v)


def extract(folder,archive):
    data=json.loads(gzip.decompress(archive.read_bytes()))
    result={}
    for name,case in data['plan']['cases'].items():
        candidates={}
        for arm in ['before','after']:
            base=folder/name/arm
            meta=read(base/'entry.metadata.json')
            obj=digest(base/'entry.o')
            check(meta['object_sha256']==obj==case[arm]['object'],name)
            [group]=options(meta)
            [phase]=case[arm]['selected']
            candidates[arm]=dict(object=obj,code_bytes=phase['code_bytes'],stack_bytes=phase['stack_bytes'],
                                 static_packed_multiplies=case[arm]['packed_multiply'],group=group)
        result[name]=candidates
    return result


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    for arg in ('folder','archive','out'):
        ap.add_argument('--'+arg,type=Path,required=True)
    args=ap.parse_args()
    write(args.out,extract(args.folder,args.archive))
