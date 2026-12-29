from pathlib import Path
s=Path('audit_narrow_stencil_sums.py').read_text()
r=s[s.index('    def run(self, on_call'):s.index('def arithmetic(')]
r=r.replace('''            elif op == "cmp":''','''            elif op in ("udiv","mul","madd"):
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
            elif op == "cmp":''')
s=Path('audit_invariant_edges.py').read_text()
s=s.replace('from attribute_window import decode','from attribute_window import decode,loops\nfrom trace_batched_halfword_validation import signed,lanes,packed')
s=s.replace('    def transfer(self,op,args):',r+'    def transfer(self,op,args):')
s=s.replace("        if op=='and.16b':","""        if op in ('mul.8h','mla.8h'):
            dest,one,two=args
            a,b,c=([signed(v,16) for v in lanes(self.raw(r),16,8)] for r in (one,two,dest))
            z=[i*j+(k if op=='mla.8h' else 0) for i,j,k in zip(a,b,c)]
            assert all(-32768<=i<=32767 for i in z)
            self.save(dest,packed(z,16))
        elif op=='and.16b':""")
s=s.replace('            loops[role]=arithmetic(asm,narrow)','''            if role=='A':
                loops[role]=arithmetic(asm,narrow)
            else:
                code=decode(asm)
                a,b,hist=min((q for q in find_loops(code) if q[2]["add.8h"] and q[2]["mul.8h"]),key=lambda t:t[1]-t[0])
                loops[role]=dict(first=a,last=b,instructions=sum(hist.values()),ops=hist,stack_operands=sum("[sp" in code[pc][1] for pc in range(a,b+4,4)))''').replace('from attribute_window import decode,loops','from attribute_window import decode,loops as find_loops')
s=s.replace("(-5462,-5461,5461,5462)","(-5462,-5461,-2731,-2730,2730,2731,5461,5462)")
s=s.replace("narrow=name not in ('-5462','5462')","narrow=name=='fixture' or abs(int(name)) <= (5461 if role=='A' else min(5461,32767//(abs(coeff[0])+6*abs(coeff[1]))))")
s=s.replace('assert loops["A"]["ops"]["bsl.16b"] and not loops["B"]["ops"].get("bsl.16b",0)','assert active["A"]["ops"]["smull.4s"] and active["B"]["ops"]["mul.8h"] and not active["B"]["ops"].get("smull.4s",0)')
s=s.replace("'copied lanes via coefficient identity'","'copied lanes before widening'")
compile(s,'trace','exec')
Path('audit_weighted_halfwords.py').write_text(s)
