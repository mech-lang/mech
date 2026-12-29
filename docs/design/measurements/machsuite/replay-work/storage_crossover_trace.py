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
        elif kind in ('bsl','bif','bit'):
            old,a,b=map(self.raw,args)
            mask,yes,no={'bsl':(old,a,b),'bif':(b,old,a),'bit':(b,a,old)}[kind]
            self.save(args[0],(mask&yes)|(~mask&no))
        else:super().vector(op,args)

class Local(MaskOps,OutputPackedTrace):pass
class Separate(MaskOps,HalfwordTrace):pass
