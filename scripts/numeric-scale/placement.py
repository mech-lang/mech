"""Collect link placement separately from numerical object and executable digests."""
import argparse, re, struct
from pathlib import Path
from hashlib import sha256
from paired import read,write,check,digest,h


def text_segment(blob):
    # Little-endian 64-bit Mach-O header, LC_SEGMENT_64 with section_64 records.
    check(blob[:4]==bytes.fromhex('cffaedfe'),'expected thin Mach-O')
    pos=32
    for _ in range(struct.unpack_from('<I',blob,16)[0]):
        cmd,length=struct.unpack_from('<II',blob,pos)
        if cmd==0x19:
            for k in range(struct.unpack_from('<I',blob,pos+64)[0]):
                offset=pos+72+80*k
                if blob[offset:offset+16].rstrip(b'\0')==b'__text':
                    addr,size,at=struct.unpack_from('<QQI',blob,offset+32)
                    body=blob[at:at+size]
                    check(len(body)==size and size>0,'short section')
                    return dict(base_mod4096=addr%4096,bytes=size,sha256=sha256(body).hexdigest())
        pos+=length
    raise ValueError('missing __text')


def scan(work,previous):
    result={}
    for size,old in [('mini',previous/'revised-cli'),('small',work/'old-public-small')]:
        new=work/('public-'+size)
        for where,folder in [('before',old),('after',new)]:
            for n,record in read(folder/'public.json').items():
                path=folder/n/'app'
                check(record['executable']==digest(path),n)
                sym=h['run'](['nm','-n',path],path.parent)
                offsets={k:int(pc,16)%4096 for pc,k in re.findall(r'^([0-9a-f]+) [Tt] (_mech_compact_\w+)$',sym,re.M)}
                result.setdefault(size,{}).setdefault(n,{})[where]=dict(
                    symbols=offsets,text=text_segment(path.read_bytes()),executable=record['executable'],
                    direct=record.get('direct',False),numerical_object=record['object'],
                    binding=digest(path.parent/'app.project/layout.rs'))
    return result


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    for k in ['work','previous']: ap.add_argument('--'+k,type=Path,required=True)
    args=ap.parse_args()
    data=scan(args.work,args.previous)
    write(args.work/'placement.json',data)
    for size,rows in data.items():
        print(size,len(rows),{key:sum(r['before'][key]==r['after'][key] for r in rows.values())
              for key in ['numerical_object','binding','symbols','text','executable']})
