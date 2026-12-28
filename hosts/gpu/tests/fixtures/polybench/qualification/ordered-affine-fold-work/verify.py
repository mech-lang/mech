"""Verify the Nussinov native-work and semantic receipts without a compiler or platform tools."""
import collections
import hashlib
import json
import math
import re
import struct
import tarfile
from pathlib import Path

root = Path(__file__).resolve().parent
digest = lambda raw: hashlib.sha256(raw).hexdigest()
manifest = json.loads((root / "receipt.json").read_text())
archive = root / "data.tar.gz"
assert digest(archive.read_bytes()) == manifest["archive_sha256"]
with tarfile.open(archive, "r:gz") as tar:
    assert len(tar.getmembers()) == len(manifest["files"])
    raw = {p.name: tar.extractfile(p).read() for p in tar if p.isfile()}
assert {n: digest(v) for n,v in raw.items()} == manifest["files"]


def read(name):
    return json.loads(raw[name])


def address(image, pc):
    pos = 32
    assert image[:4] == bytes.fromhex("cffaedfe")
    for _ in range(struct.unpack_from("<I", image, 16)[0]):
        cmd, size = struct.unpack_from("<II", image, pos)
        if cmd == 0x19:
            start, _, offset, stored = struct.unpack_from("<QQQQ", image, pos+24)
            if start <= pc < start + stored:
                return offset + pc - start
        pos += size
    raise ValueError("unmapped native address")


def ordinary_case(raw_line):
    label, minus, *items = raw_line.split()
    assert minus == "-1" and len(items)==40
    values = [int(s,16) for s in items]
    words, (i,j,k,end,best) = values[:35], values[35:]
    f = lambda x: struct.unpack(">d",x.to_bytes(8,"big"))[0]
    u = lambda x: int.from_bytes(struct.pack(">d",x),"big")
    hits = collections.Counter()
    while k<end:
        if not (1<=i<=5 and 1<=j<=7 and 1<=k<5):
            return label,None,hits
        term = u(f(words[(i-1)*7+k-1])+f(words[k*7+j-1]))
        if f(best)>=f(term):
            hits["keep"]+=1
        else:
            hits["choose"]+=1
            if f(term)>f(best):
                hits["strict_improve"]+=1
            best = term
        k+=1
    if not (1<=i<=5 and 1<=j<=7):
        return label,None,hits
    words[(i-1)*7+j-1]=best
    return label,words,hits


refs={}
for line in raw["linked/A/original/cases.stdin"].decode().splitlines():
    name,out,hits=ordinary_case(line)
    refs[name]=out,hits
assert len(refs)==17
choices=sum((hits for out,hits in refs.values() if out is not None),collections.Counter())
assert choices["strict_improve"]>0 and choices["choose"]>0 and choices["keep"]>0
for arm in ("A","B"):
    result=read("physical/"+arm+"/result.json")
    assert result["original"]==result["decoded"]
    for form, data in result.items():
        physical=f"physical/{arm}/{form}/"
        actual=f"actual/{arm}/{form}/"
        oracle=f"linked/{arm}/{form}/"
        obj=raw[actual+"entry.o"]
        counts=read(physical+"counts.json")
        assert counts["timings"]==0 and counts["consecutive_identical_calls"]==2
        assert digest(obj)==data["forms_object"]==counts["object_sha256"]
        assert counts["sites"]==data["details"]
        stderr=[tuple(map(int,line.split()[1:])) for line in raw[physical+"counted.stderr"].splitlines()]
        assert [n for n,k in stderr]==list(range(len(counts["sites"])))
        accumulated=collections.Counter()
        for (_,k),site in zip(stderr,counts["sites"],strict=True):
            assert k==site["hits_two_calls"]==2*site["hits_per_call"]
            assert struct.unpack_from("<I",obj,address(obj,site["object_offset"]))[0]==site["word"]
            accumulated[site["group"]]+=k//2
        assert dict(accumulated)==data["counts"]
        whole=raw[actual+"call.stdout"]
        assert digest(whole)==counts["full_output_sha256"]
        assert raw[physical+"counted.stdout"]==whole==raw["actual/A/original/call.stdout"]
        words=re.findall(rb"(?m)^word ([0-9a-f]{16})$",whole)
        assert len(words)==7200 and words[:3600]==words[3600:]
        assert digest(bytes.fromhex(b"".join(words[:3600]).decode()))=="95391015f68d416e09d02e8c129f978d27546e7bf7e803f1cabbbd758cdc130b"
        folds=[v for p in read(actual+"entry.metadata.json")["numeric_phases"] for v in p.get("ordered_conditional_folds",[])]
        assert folds==([] if arm=="A" else [[104,119]])
        expected_operands=["A","row","col","first","last","seed"]
        assert [bytes.fromhex(port["name"].rsplit("-",1)[1]).decode() for port in read(oracle+"entry.metadata.json")["inputs"]]==expected_operands
        assert raw[oracle+"cases.stdin"]==raw["linked/A/original/cases.stdin"]
        for mode in ("ordinary","bounded","denied"):
            log=raw[oracle+mode+".stdout"]
            assert log==raw[f"linked/A/original/{mode}.stdout"]
            summary=read(f"linked/{arm}/summary.json")[form+"-"+mode]
            assert digest(log)==summary["output_sha256"] and summary["calls"]==17
            assert summary["object"]==digest(raw[oracle+"entry.o"])
            assert summary["admitted_folds"]==([] if arm=="A" else [[18,33]])
            states,observed={},{}
            for line in log.decode().splitlines():
                typ,label,*parts=line.split()
                if typ=="status": states[label]=tuple(map(int,parts))
                if typ=="out": observed[label]=[int(w,16) for w in parts[2:]]
            assert set(states)==set(refs)
            assert set(observed)=={k for k,v in states.items() if v==(0,0)}
            if mode=="denied":
                assert all(v[0] for v in states.values())
                continue
            for label,(expected,hits) in refs.items():
                if expected is None:
                    assert label not in observed
                else:
                    assert len(observed[label])==len(expected)==35
                    for x,y in zip(observed[label],expected):
                        if label=="opposite_infinities" and (y & 0x7ff0000000000000)==0x7ff0000000000000 and y & 0xfffffffffffff:
                            assert (x & 0x7ff0000000000000)==0x7ff0000000000000 and x & 0xfffffffffffff
                        else:
                            assert x==y
        if arm=="B":
            assert accumulated["fold_admit"]==accumulated["fold_restore"]==1706
            assert accumulated["fold_read_row"]==accumulated["fold_read_column"]==accumulated["fold_split_sum"]==34213
            assert accumulated["private_split_fallback"]==0 and accumulated["ordinary_split_sum"]==7
            assert accumulated["header"]==5284
            assert [x[1] for x in data["paths"]["steady"]["ops"]]==["ldr","ldr","sub","add","add","fadd","fcmp","fcsel","cbnz"]
        else:
            assert accumulated["old_split_sum"]==accumulated["old_repack"]==34213
            assert accumulated["ordinary_split_sum"]==7 and accumulated["header"]==37791
            assert [data["paths"][name]["instruction_count"] for name in ("keep_best","choose_candidate")]==[29,30]
c=read("strict/reach.json")
donor=raw["strict/nussinov"]
assert c["actual_donor_sha256"]==digest(donor)
offset=address(donor,int(c["timed_body_start"],16))
assert digest(donor[offset:offset+c["timed_body_bytes"]])==c["original_bytes_sha256"]
assert c["per_call_split_candidates"]==math.comb(60,3)==34220
assert (int(c["timed_inner_end_exclusive"],16)-int(c["timed_inner_start"],16))//4==len(c["inner_steady_opcodes"])==9
assert c["timing_observations"]==0 and c["candidate_strictly_improved_previous_best"]==0 and c["ordered_equal"]==2517
print("Verified original and decoded Objects, 34,220 split terms per full call, 9 steady instructions, all 3,600 published words, 204 synthetic linked calls, and a changed rectangular reference with", dict(choices))
