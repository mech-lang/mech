"""Validate actor identity, actual sampled native text, and the complete profile from raw histograms."""
from pathlib import Path
import argparse,hashlib,json,struct,subprocess,sys,tarfile,tempfile
def sha(b):return hashlib.sha256(b).hexdigest()
def macho_text(binary,name,size):
    # Darwin arm64, little-endian MH_MAGIC_64. Resolve text via Load Commands
    # and the symbol table directly so native tooling is unnecessary for replay.
    u32=lambda p:struct.unpack_from('<I',binary,p)[0]
    assert u32(0)==0xfeedfacf and u32(4)==0x0100000c
    cursor=32;sections={};sym=None;nsec=0
    for _ in range(u32(16)):
        kind,length=struct.unpack_from('<II',binary,cursor)
        if kind==0x19:
            count=u32(cursor+64)
            for i in range(count):
                at=cursor+72+i*80;nsec+=1
                sect=binary[at:at+16].rstrip(b'\0')
                addr,extent,off=struct.unpack_from('<QQI',binary,at+32)
                reloc_off,n_reloc=struct.unpack_from('<II',binary,at+56)
                sections[nsec]=(sect,addr,extent,off,reloc_off,n_reloc)
        elif kind==2:sym=struct.unpack_from('<IIII',binary,cursor+8)
        cursor+=length
    off,n,stab,ssize=sym
    for i in range(n):
        idx,typ,sect,_,address=struct.unpack_from('<IBBHQ',binary,off+i*16)
        if not idx or not sect:continue
        label=binary[stab+idx:binary.index(b'\0',stab+idx)]
        if label!=name.encode():continue
        section,start,extent,loc,relo,n_reloc=sections[sect]
        assert section==b'__text' and start<=address<=start+extent-size
        loc+=address-start
        rels=set()
        for j in range(n_reloc):
            at,attrs=struct.unpack_from('<iI',binary,relo+8*j)
            if address-start<=at<address-start+size:rels.add(at-(address-start))
        return binary[loc:loc+size],rels
    raise AssertionError(name)
def run():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--native',action='store_true',help='Validate all 2,100 output words in each Darwin arm64 actor')
    args=p.parse_args();d=Path(__file__).resolve().parent
    with tempfile.TemporaryDirectory() as tmp:
        t=Path(tmp)
        with tarfile.open(d/'profile-data.tar.gz') as ar:
            for item in ar:
                assert item.isfile() and not Path(item.name).is_absolute() and '..' not in Path(item.name).parts
                f=t/item.name;f.parent.mkdir(parents=True,exist_ok=True)
                with ar.extractfile(item) as data:f.write_bytes(data.read())
                if item.mode&0o111:f.chmod(0o700)
        read=lambda path:json.loads(path.read_bytes())
        manifest=read(t/'MANIFEST.json');assert all(sha((t/n).read_bytes())==h for n,h in manifest.items())
        assert len(manifest)==sum(1 for x in t.rglob('*') if x.is_file())-1
        bound=read(t/'binding.json');codes=read(t/'code-verification.json')
        assert bound['frozen_driver']=='b1530502d9e22f956e1bf6a3ea8b717601535c337322afa8ee03f877350c76b3'
        assert bound['expected_object']==bound['annotated_object']==sha((t/'entry.o').read_bytes())==sha((t/'annotated/entry.o').read_bytes())
        assert bound['expected_object']==read(t/'score-physical.json')['forms']['original']['candidate']['score_object']
        for actor,sym in [('compact','_mech_compact_closed_v2'),('strict','_strict_gramschmidt')]:
            size=bound['sizes'][actor]
            text,_=macho_text((t/(actor+'-profile')).read_bytes(),sym,size)
            assert sha(text)==codes[actor]['linked_body_sha256']
            assert all((t/f'{actor}-{us}.text.bin').read_bytes()==text for us in (127,223))
            if actor=='compact':
                unlinked,slots=macho_text((t/'entry.o').read_bytes(),sym,size)
                changed={i for i in range(0,size,4) if unlinked[i:i+4]!=text[i:i+4]}
                assert slots==set(map(int,codes['relocation_sites'])) and changed==set(codes['changed_linked_offsets']) and changed<=slots
            else:
                pinned=(t/'pinned-strict').read_bytes()
                assert sha(pinned)==bound['C_binary'] and pinned.count(text)==1 and text==(t/'strict-kernel.bin').read_bytes()
            if args.native:subprocess.run([t/(actor+'-profile'),'1',str(size),'199'],stdout=subprocess.DEVNULL,check=True)
        for f in ('analyze-profile.py','spans.py'):subprocess.run([sys.executable,t/f],stdout=subprocess.DEVNULL,check=True)
        for f in ('profile.json','spans.json'):
            assert sha((t/f).read_bytes())==manifest[f]
        assert read(t/'spans.json')==read(d/'spans.json')
        print(f'{len(manifest)} files verified. All Mech and strict C bytes matched both live profile processes; all nonrelocated Mech instructions matched the frozen scored Object, with {len(slots)} relocation records. Both profile tables reproduced from raw PC histograms.')
        if args.native:print('Both native actors matched all 2,100 expected output words.')
if __name__=='__main__':run()
