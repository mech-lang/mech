"""Verify that rebuilding the baseline changed only panic source locations."""
import struct
from common import *

receipts=read(HERE/'baseline-relinks.json')
published,baseline=(read(path) for path in (BASE,HERE/'baseline/arm/arm.json'))
for name,forms in receipts.items():
    for form,lanes in forms.items():
        assert set(lanes)=={'whole'}
        record=lanes['whole']
        section='__DATA_CONST/__const'
        sections=record['previous']['loaded_sections']
        changes=record['changed']
        assert set(changes)=={'loaded_sections'} and set(changes['loaded_sections'])=={section}
        before,after=sections[section],record['current']['loaded_sections'][section]
        assert before[:-1]==after[:-1]
        va,length,offset,*_=before
        paths=[Path(arm['boundary_workers']['cases'][name][form]['whole']['argv'][0]) for arm in (published,baseline)]
        old,new=(path.read_bytes() for path in paths)
        texts=[(path.parent/'automatic.rs').read_bytes().splitlines() for path in paths]
        matched=set()
        locations=[]
        for at in range(offset,offset+length-23,8):
            if old[at+16:at+24]==new[at+16:at+24]:
                continue
            address,size,line,column=struct.unpack_from('<QQII',old,at)
            if size!=len(b'automatic.rs') or not 1<=line<=len(texts[0]) or not 1<=column<=len(texts[0][line-1]):
                continue
            storage=next((s for s in sections.values() if s[0]<=address and address+size<=s[0]+s[1]),None)
            if storage is None:
                continue
            start=storage[2]+address-storage[0]
            if old[start:start+size]!=b'automatic.rs':
                continue
            new_address,new_size,new_line,new_column=struct.unpack_from('<QQII',new,at)
            assert (address,size)==(new_address,new_size)
            text,new_text=(lines[index-1] for lines,index in zip(texts,(line,new_line)))
            assert text.strip()==new_text.strip(),(name,line,new_line,text,new_text)
            assert text[column-1:]==new_text[new_column-1:]
            matched.update(i for i in range(at+16,at+24) if old[i]!=new[i])
            locations.append({'file':'automatic.rs','old':[line,column],'new':[new_line,new_column],
                              'address':hex(va+at-offset+16)})
        assert matched=={i for i in range(offset,offset+length) if old[i]!=new[i]},(name,form)
        record['only_rust_panic_source_locations']=locations
write(HERE/'baseline-panic-locations.json',receipts)
print('Verified panic location changes for both forms of',len(receipts),'baseline workers.')
