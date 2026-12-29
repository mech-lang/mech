from pathlib import Path
s=Path("audit_carried_sparse_prefix.py").read_text()
s=s[:s.index("def preflight(")] + s[s.index("def audit_workers("):s.index('if __name__ == "__main__":')]
s=s.replace('                    assert name != "output"', '''                    if name == "output":
                        assert width == 8 and self.written[at] == 1
                        self.access["prefix_read"] += 1''')
s=s.replace('                        assert bits >> (64 * lane) & MASK == self.expected[i], (i, op, args)', '''                        words[i] = bits >> (64 * lane) & MASK
                        assert self.written[i] <= 1
                        self.access["prefix_replaced" if self.written[i] else "prefix_store"] += 1''')
s=s.replace('        assert self.written == Counter({i: 1 for i in range(len(self.expected))})','''        assert self.regions[0][2] == self.expected
        assert self.written.keys() == set(range(len(self.expected)))
        assert self.access["prefix_read"] == self.access["prefix_replaced"]''')
s=s.replace('            elif op.startswith(("f",', '''            elif op == "msub":
                dest, a, c, base = fields
                self.assign(dest, self.value(base) - self.value(a)*self.value(c))
            elif op in ("rbit", "clz"):
                dest, source = fields
                n = self.value(source)
                self.assign(dest, int(f"{n:064b}"[::-1],2) if op=="rbit" else 64-n.bit_length())
            elif op in ("movi.16b", "mvn.16b", "and.16b", "bsl.16b", "shl.2d", "sub.2d", "cmeq.2d", "fcmeq.2d"):
                dest,x,*y=fields
                a=self.raw(x)
                c=self.raw(y[0]) if y else 0
                if op=="movi.16b":
                    assert a==0
                    bits=0
                elif op=="mvn.16b": bits=~a
                elif op=="and.16b": bits=a&c
                elif op=="bsl.16b": bits=(self.raw(dest)&a)|(~self.raw(dest)&c)
                else:
                    bits=0
                    for i,(v,w) in enumerate(zip(self.split(a),self.split(c))):
                        if op=="shl.2d": out=v<<c
                        elif op=="sub.2d": out=v-w
                        elif op=="cmeq.2d": out=MASK if v==w else 0
                        elif op=="fcmeq.2d": out=MASK if as_float(v)==as_float(w) else 0
                        else: raise ValueError(op)
                        bits|=(out&MASK)<<(64*i)
                self.save(dest,bits)
            elif op.startswith(("f",''')
Path("audit_block_sparse_continuations.py").write_text(s)
