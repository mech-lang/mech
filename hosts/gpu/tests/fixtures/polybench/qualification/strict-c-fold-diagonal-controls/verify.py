"""Verify the scored strict-C donors and run optional untimed native probes."""
import argparse
import ctypes
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess
import tempfile
ROOT=Path(__file__).resolve().parent

def read(p):
    return json.loads(p.read_bytes())

def digest(data):
    return hashlib.sha256(data).hexdigest()

def extract(image, start, size):
    magic, cpu, _, _, count=struct.unpack_from("<IIIII",image)
    assert magic==0xfeedfacf and cpu==0x0100000c
    at=32
    for _ in range(count):
        cmd, length=struct.unpack_from("<II",image,at)
        if cmd==0x19:
            n, = struct.unpack_from("<I",image,at+64)
            for s in range(n):
                section,_,addr,span,offset=struct.unpack_from("<16s16sQQI",image,at+72+80*s)
                if section.rstrip(b"\0")==b"__text" and addr<=start and start+size<=addr+span:
                    off=offset+start-addr
                    return image[off:off+size]
        at+=length
    raise ValueError("No matching text section")

def symbol(library, name):
    text=subprocess.check_output(["nm","-an",library],text=True)
    return int(re.search(r"(?m)^([0-9a-f]+) [Tt] _"+name+"$",text)[1],16)

def reference(seq,initial):
    n=len(seq)
    result=list(initial)
    total=wins=ties=0
    for i in reversed(range(n)):
        for j in range(i+1,n):
            pos=i*n+j
            bond=int(i+1<j and seq[i]+seq[j]==3)
            best=max(result[pos],result[pos-1],result[pos+n],result[pos+n-1]+bond)
            for k in range(i+1,j):
                term=result[i*n+k]+result[(k+1)*n+j]
                total+=1
                wins+=term>best
                ties+=term==best
                best=max(best,term)
            result[pos]=best
    return struct.pack("=3600d",*result),[total,wins,ties]

def verify(native=False):
    manifest=read(ROOT/"files.json")
    assert all(digest((ROOT/k).read_bytes())==v for k,v in manifest.items())
    donors=read(ROOT/"donors.json")
    for case,row in donors.items():
        folder=ROOT/case
        receipt=read(folder/"strict-reach.json")
        fixture=read(folder/"fixture.json");inputs=fixture["inputs"]
        donor=(folder/"strict-c").read_bytes()
        assert digest(donor)==row["strict_c_sha256"]
        is_nuss=case=="nussinov"
        if is_nuss:
            start=int(receipt["timed_body_start"],16)
            size=receipt["timed_body_bytes"]
            expected=receipt["original_bytes_sha256"]
            sites=[0x1000038d0]
            seq=next(v["values"] for v in inputs.values() if isinstance(v,dict) and len(v.get("values",[]))==60)
            table=next(v["values"] for v in inputs.values() if isinstance(v,dict) and len(v.get("values",[]))==3600)
            changed=read(folder/"changed-strict.json")
            checked=[]
            for sequence,counts in ((seq,[34220,0,2517]),(changed["sequence"],[34220,140,7652])):
                words,hits=reference(sequence,table)
                assert hits==counts
                checked.append((sequence,words,hits))
            assert checked[0][1]==struct.pack("=3600d",*fixture["expected"])
            assert digest(checked[1][1])==changed["result_sha256"]
            assert [receipt["per_call_split_candidates"],receipt["candidate_strictly_improved_previous_best"],receipt["ordered_equal"]]==checked[0][2]
            assert [changed["counted_recurrence_terms"],changed["strict_improvements"],changed["ordered_ties"]]==checked[1][2]
        else:
            start=int(receipt["kernel_start"],16);size=receipt["kernel_bytes"];expected=receipt["kernel_sha256"]
            sites=[0x100002b3c,0x100002e04]
            assert [receipt["counted_sites"][hex(s)] for s in sites]==[27,1]
            assert receipt["diagonal_output_stores"]==28
        code=extract(donor,start,size)
        assert digest(code)==expected
        if not native:
            continue
        with tempfile.TemporaryDirectory() as tmp:
            library=Path(tmp)/"probe.dylib"
            subprocess.run(["clang","-dynamiclib",folder/"numerical.S","-o",library],check=True)
            lib=ctypes.CDLL(str(library))
            mutants=[]
            for mode in ("untouched","counted"):
                key=("nuss_" if is_nuss else "corr_")+mode
                addr=symbol(library,key+("_body" if is_nuss else ""))
                loaded=bytearray(extract(library.read_bytes(),addr,size))
                if mode=="counted":
                    for site in sites:
                        off=site-start
                        assert struct.unpack_from("<I",loaded,off)[0]>>26==5
                        loaded[off:off+4]=code[off:off+4]
                assert loaded==code
                func=getattr(lib,key)
                dp=ctypes.POINTER(ctypes.c_double)
                wp=ctypes.POINTER(ctypes.c_uint64)
                func.restype=None
                if is_nuss:
                    func.argtypes=[dp,ctypes.POINTER(ctypes.c_int8),wp]
                    for sequence,words,wanted in checked:
                        cells=(ctypes.c_double*len(table))(*table)
                        seqbuf=(ctypes.c_int8*len(sequence))(*map(int,sequence))
                        tally=(ctypes.c_uint64*3)()
                        func(cells,seqbuf,tally)
                        assert bytes(cells)==words and list(tally)==(wanted if mode=="counted" else [0,0,0])
                else:
                    func.argtypes=[dp,dp,dp,dp,ctypes.c_double,wp]
                    arrays=[(ctypes.c_double*len(inputs[k]["values"]))(*inputs[k]["values"]) for k in ("data","corr","mean","stddev")]
                    tally=(ctypes.c_uint64*2)()
                    func(*arrays,inputs["float-n"],tally)
                    assert bytes(arrays[1])==struct.pack("=784d",*fixture["expected"])
                    assert list(tally)==([27,1] if mode=="counted" else [0,0])
                    mutants.append(list(map(bytes,arrays)))
            if not is_nuss:
                assert mutants[0]==mutants[1]

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--native",action="store_true")
    verify(p.parse_args().native)
    print("Strict-C donor bytes and independent control checks passed.")
