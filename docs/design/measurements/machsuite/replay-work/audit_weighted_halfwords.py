"""Replay the deployed signed arithmetic and each byte of result-backed packing."""
from pathlib import Path
from collections import Counter
from hashlib import sha256
import re,sys
from attribute_window import decode,loops as find_loops
from trace_batched_halfword_validation import signed,lanes,packed
import audit_deinterleaved_halfword_packs as shared
from audit_deinterleaved_halfword_packs import live_words,verify
from verify_window_masks import checked_leaf,disassemble,literals
shared.checked_leaf=checked_leaf
from audit_narrow_stencil_sums import HalfwordTrace,arithmetic
from audit_padded_halfword_stencil_rows import OutputPackedTrace
from audit_paired_stencil_edges import GEOMETRY,expected_result,inputs,TRANSFER
from audit_staged_packed_magnitude import classify,leaf
from recover_workers import read,write,digest
from audit_shared_right_lane_products import machine_words

class MaskOps:
    def __init__(self,asm,*args):
        super().__init__(asm,*args)
        self.origin,self.raw_words=machine_words(asm)
    def run(self, on_call=None):
        pc = 0
        for _ in range(900_000):
            op, args = self.asm[pc]
            args = args.split(";", 1)[0].strip()
            fields = args.split(", ")
            self.counts[op] += 1
            self.visits[pc] += 1
            if op.startswith("ret"):
                break
            next_pc = pc + 4
            if op == "b" or (op.startswith("b.") and self.condition(op[2:])):
                next_pc = self.branch(args)
            elif op.startswith("b."):
                pass
            elif op == "bl" and on_call is not None:
                on_call(self, pc)
            elif op in ("cbz", "cbnz", "tbz", "tbnz"):
                condition = self.value(fields[0])
                if op.startswith("tb"):
                    condition &= 1 << self.value(fields[1])
                if bool(condition) == op.endswith("nz"):
                    next_pc = self.branch(args)
            elif op in ("ldr", "ldur", "ldp", "str", "stur", "stp", "ldrh", "strh"):
                self.transfer(op, args)
            elif op in ("add", "sub", "subs", "orr", "and", "lsl"):
                dest, left, *right = fields
                a, b = self.value(left), self.operands(right)
                if op == "subs":
                    self.subtract_flags(a, b, left.startswith("w"))
                self.assign(dest, {"add": a+b, "sub": a-b, "subs": a-b, "orr": a|b,
                                   "and": a&b, "lsl": a << (b&63)}[op])
            elif op in ("udiv","mul","madd"):
                a,c=[self.value(x) for x in fields[1:3]]
                value=a*c if op!="udiv" else (a//c if c else 0)
                if op=="madd":value+=self.value(fields[3])
                self.assign(fields[0],value)
            elif op == "cneg":
                x=self.value(fields[1])
                self.assign(fields[0],-x if self.condition(fields[2]) else x)
            elif op in ("csel","csinc","csneg"):
                a,c=[self.value(x) for x in fields[1:3]]
                if op=='csinc':c+=1
                elif op=='csneg':c=-c
                self.assign(fields[0],a if self.condition(fields[3]) else c)
            elif op == "cmp":
                self.subtract_flags(self.value(fields[0]), self.operands(fields[1:]), fields[0].startswith("w"))
            elif op == "cset":
                self.assign(fields[0], int(self.condition(fields[1])))
            elif op in ("mov", "uxtb"):
                value = self.raw(fields[1])
                self.save(fields[0], value & 255 if op == "uxtb" else value)
            elif op == "fmov" and all(reg.startswith("d") for reg in fields):
                dest, source = fields
                self.save(dest, self.raw(source) & ((1 << 64) - 1))
            elif op == "movk":
                dest, word, shift = fields
                n = self.value(shift.split()[1])
                self.assign(dest, (self.value(dest) & ~(65535 << n)) | (self.value(word) << n))
            elif "." in op:
                self.vector(op, fields)
            else:
                assert op in ("pacibsp", "autibsp", "nop"), (hex(pc), op, args)
            pc = next_pc
        else:
            raise AssertionError("window leaf did not return")
        assert self.value("x0") == 0 and self.registers["sp"] == 0x900000
        return dict(instructions=sum(self.counts.values()), ops=self.counts,
                    packed_read_bytes=self.packed_reads, packed_write_bytes=self.packed_writes)


    def transfer(self,op,args):
        if op=='ldr' and ', 0x' in args and '[' not in args:
            dest,address=args.split(', ',1)
            assert dest.startswith('q')
            pc=int(address.split()[0],16)-self.origin
            value=sum(int(self.raw_words[pc+4*i],16)<<(32*i) for i in range(4))
            self.save(dest,value)
            return
        regs,address,upd=TRANSFER.fullmatch(args).groups()
        _,ptr=self.read_pointer(address)
        start,grid=self.regions['grid']
        if start<=ptr<start+len(grid):
            self.started_scan=True
        early=not getattr(self,"started_scan",False)
        # A coefficient read used to compute a packing limit precedes the
        # first grid read. It cannot mark the beginning of result stores.
        super().transfer(op,args)
        if early:
            self.arithmetic_started=False
    def vector(self,op,args):
        kind=op.partition('.')[0]
        if op in ('mul.8h','mla.8h'):
            dest,one,two=args
            a,b,c=([signed(v,16) for v in lanes(self.raw(r),16,8)] for r in (one,two,dest))
            z=[i*j+(k if op=='mla.8h' else 0) for i,j,k in zip(a,b,c)]
            assert all(-32768<=i<=32767 for i in z)
            self.save(dest,packed(z,16))
        elif op=='and.16b':
            self.save(args[0],self.raw(args[1]) & self.raw(args[2]))
        elif op=='bic.16b':
            self.save(args[0],self.raw(args[1]) & ~self.raw(args[2]))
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
    assert len(probes)==30 and changed=={'stencil3d/'+s for s in GEOMETRY},changed
    directory=Path(stem+'-proof')
    directory.mkdir(exist_ok=True)
    result,guards={},{}
    for case in sorted(changed,key=lambda k:GEOMETRY[k.split('/')[1]]):
        size=case.split('/')[1]; w,h,z=GEOMETRY[size]
        paths={'A':Path(parent+'-qualified',case,'original/entry.o'),'B':Path(stem+'-probe-objects',case,'entry.o')}
        symbol,_=leaf(paths['A']); aa,bb=[disassemble(paths[key],symbol) for key in 'AB']
        assert digest(paths['B'])==probes[case]['sha256']
        words,loops,packs={},{},{}
        for role,asm in zip('AB',(aa,bb)):
            (directory/(case.replace('/','-')+'-'+role+'.asm')).write_text(asm)
            narrow=True
            words[role]=live_words(asm)[1]
            if role=='A':
                loops[role]=arithmetic(asm,narrow)
            else:
                code=decode(asm)
                a,b,hist=min((q for q in find_loops(code) if q[2]["add.8h"] and q[2]["mul.8h"]),key=lambda t:t[1]-t[0])
                loops[role]=dict(first=a,last=b,instructions=sum(hist.values()),ops=hist,stack_operands=sum("[sp" in code[pc][1] for pc in range(a,b+4,4)))
            [packs[role]]=classify(asm,False,2 if narrow else 4)
        grid,coeff=inputs(case)
        blended=Counter((plane*h+row)*w+col for plane in range(1,z-1) for row in range(1,h-1) for col in (0,w-1))
        cases=[('fixture',grid)]+[(str(n),[n]*len(grid)) for n in (-5462,-5461,-2731,-2730,2730,2731,5461,5462)]
        for name,values in cases:
            exact,border=expected_result(values,coeff,GEOMETRY[size])
            seen={}
            for role,asm in zip('AB',(aa,bb)):
                trace=(Local if size=='small' else Separate)(asm,values,coeff)
                data=trace.run()
                narrow=name=='fixture' or abs(int(name)) <= (5461 if role=='A' else min(5461,32767//(abs(coeff[0])+6*abs(coeff[1]))))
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
        assert active["A"]["raw_copy_cells"]==active["B"]["raw_copy_cells"]
        assert active["A"]["output_cells_written"]==active["B"]["output_cells_written"]
        assert active["A"]["packed_write_bytes"]==active["B"]["packed_write_bytes"]
        assert active["A"]["packed_read_bytes"]==active["B"]["packed_read_bytes"]
        assert active["B"]["instructions"]<active["A"]["instructions"]
        assert active["A"]["ops"]["smull.4s"] and active["B"]["ops"]["mul.8h"] and not active["B"]["ops"].get("smull.4s",0)
        result[case]=dict(symbol=symbol,objects={k:digest(v) for k,v in paths.items()},
                          leaf_words=words,mask_words={'A':literals(aa),'B':literals(bb)},baseline=packs['A'],candidate=packs['B'],arithmetic=loops,
                          counts=active,edge_lanes=len(blended),output_sha256=sha256(expected_result(grid,coeff,GEOMETRY[size])[0]).hexdigest())
        print(case,'instructions',active['A']['instructions'],active['B']['instructions'],'copied lanes before widening',len(blended),flush=True)
    write(directory/'emitted.json',result)
    write(directory/'signed-bounds.json',guards)

stem,parent,*options=sys.argv[1:]
if options:verify(stem)
else:inspect(stem,parent)
