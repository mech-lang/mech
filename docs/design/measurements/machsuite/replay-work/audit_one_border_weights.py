"""Replay the deployed signed arithmetic and each byte of result-backed packing."""
from pathlib import Path
from collections import Counter
from hashlib import sha256
import re,sys
from attribute_window import decode
import audit_deinterleaved_halfword_packs as shared
from audit_deinterleaved_halfword_packs import live_words,verify
from verify_window_masks import checked_leaf,disassemble,literals
shared.checked_leaf=checked_leaf
from audit_narrow_stencil_sums import HalfwordTrace,arithmetic
from audit_padded_halfword_stencil_rows import OutputPackedTrace
from audit_paired_stencil_edges import GEOMETRY,expected_result,inputs
from audit_staged_packed_magnitude import classify,leaf
from recover_workers import read,write,digest
from audit_shared_right_lane_products import machine_words

class MaskOps:
    def __init__(self,asm,*args):
        super().__init__(asm,*args)
        self.origin,self.raw_words=machine_words(asm)
    def transfer(self,op,args):
        if op=='ldr' and ', 0x' in args and '[' not in args:
            dest,address=args.split(', ',1)
            assert dest.startswith('q')
            pc=int(address.split()[0],16)-self.origin
            value=sum(int(self.raw_words[pc+4*i],16)<<(32*i) for i in range(4))
            self.save(dest,value)
            return
        super().transfer(op,args)
    def vector(self,op,args):
        kind=op.partition('.')[0]
        if op=='ext.16b':
            d,a,b,off=args
            bits=int(off.lstrip('#'),0)*8
            assert 0<=bits<128
            self.save(d,((self.raw(a)|(self.raw(b)<<128))>>bits)&((1<<128)-1))
        elif op == 'and.16b':
            self.save(args[0], self.raw(args[1]) & self.raw(args[2]))
        elif kind in ('bsl','bif','bit'):
            old,a,b=map(self.raw,args)
            mask,yes,no={'bsl':(old,a,b),'bif':(b,old,a),'bit':(b,a,old)}[kind]
            self.save(args[0],(mask&yes)|(~mask&no))
        else:super().vector(op,args)

class Local(MaskOps,OutputPackedTrace):pass
class Separate(MaskOps,HalfwordTrace):pass

def inspect(stem,parent):
    probes=read(Path(stem+'-probe-objects/results.json'))
    changed={case for case,row in probes.items() if row['changed']}
    assert len(probes)==30 and changed=={'stencil3d/stock','stencil3d/large'},changed
    earlier=read(Path(parent+'-probe-objects/results.json'))
    broad=read(Path('identity-weights-probe-objects/results.json'))
    for key,row in probes.items():
        assert row['sha256']==(broad if key in changed else earlier)[key]['sha256'],key
    directory=Path(stem+'-proof')
    directory.mkdir(exist_ok=True)
    result,guards={},{}
    for case in sorted(changed,key=lambda k:GEOMETRY[k.split('/')[1]]):
        size=case.split('/')[1]; w,h,z=GEOMETRY[size]
        paths={'A':Path(parent+'-qualified',case,'original/entry.o'),'B':Path(stem+'-probe-objects',case,'entry.o')}
        symbol,_=leaf(paths['A']); aa,bb=[disassemble(paths[k],symbol) for k in 'AB']
        assert digest(paths['B'])==probes[case]['sha256']
        words,loops,packs={},{},{}
        for role,asm in zip('AB',(aa,bb)):
            (directory/(case.replace('/','-')+'-'+role+'.asm')).write_text(asm)
            narrow=True
            words[role]=live_words(asm)[1]
            loops[role]=arithmetic(asm,narrow)
            [packs[role]]=classify(asm,False,2 if narrow else 4)
        grid,coeff=inputs(case)
        blended=Counter((plane*h+row)*w+col for plane in range(1,z-1) for row in range(1,h-1) for col in (0,w-1))
        cases=[('fixture',grid)]+[(str(n),[n]*len(grid)) for n in (-5462,-5461,5461,5462)]
        for name,values in cases:
            exact,border=expected_result(values,coeff,GEOMETRY[size])
            seen={}
            for role,asm in zip('AB',(aa,bb)):
                trace=(Local if size=='small' else Separate)(asm,values,coeff)
                data=trace.run()
                data['row_iterations']=trace.visits[loops[role]['first']]
                narrow=(True) and name not in ('-5462','5462')
                assert bool(data['ops']['add.8h'])==narrow
                assert trace.regions['output'][1]==exact and len(trace.result_writes)==len(grid)
                use_mask=narrow
                assert trace.copy_read==(border-blended if use_mask else border),(case,role,name,len(trace.copy_read))
                if use_mask:
                    assert set(trace.result_writes.values())=={1}
                data.update(raw_copy_cells=sum(trace.copy_read.values()),output_cells_written=sum(trace.result_writes.values()))
                seen[role]=data
            if name=='fixture':
                active=seen
            else:guards[case+'/'+name]=seen
        a,b=active["A"],active["B"]
        assert a["packed_write_bytes"]==b["packed_write_bytes"]
        assert a["raw_copy_cells"]==b["raw_copy_cells"]
        assert a["output_cells_written"]==b["output_cells_written"]==len(grid)
        groups=w//8
        assert b['row_iterations']==a['row_iterations']
        for k in (a,b):
            k['edge_widens']=sum(k['ops'].get(op,0) for op in ('sshll.4s','sshll2.4s'))
            k['selects']=sum(k['ops'].get(op,0) for op in ('bsl.16b','bit.16b','bif.16b'))
        assert a['edge_widens']==2*(h-2)*(z-2) and b['edge_widens']==0,(case,a['edge_widens'],b['edge_widens'])
        assert b['selects']<a['selects']
        assert b['instructions']<a['instructions']
        assert loops['B']['stack_operands']==0,loops['B']
        assert a['packed_read_bytes']==b['packed_read_bytes']
        assert b["packed_read_bytes"]==groups*(2+3*(h-2))*(z-2)*16
        assert b["ops"]["ext.16b"]==2*groups*(h-2)*(z-2)
        assert all(a['ops'][op]==b['ops'][op] for op in ('smull.4s','smlal.4s','smull2.4s','smlal2.4s','add.8h'))
        result[case]=dict(symbol=symbol,objects={k:digest(v) for k,v in paths.items()},
                          leaf_words=words,mask_words={'A':literals(aa),'B':literals(bb)},baseline=packs['A'],candidate=packs['B'],arithmetic=loops,
                          counts=active,edge_lanes=len(blended),output_sha256=sha256(expected_result(grid,coeff,GEOMETRY[size])[0]).hexdigest())
        print(case,'instructions',active['A']['instructions'],active['B']['instructions'],'packed read bytes',a["packed_read_bytes"],b["packed_read_bytes"],"stack operands",loops["B"]["stack_operands"],flush=True)
    write(directory/'emitted.json',result)
    write(directory/'signed-bounds.json',guards)

stem,parent,*options=sys.argv[1:]
if options:verify(stem)
else:inspect(stem,parent)
