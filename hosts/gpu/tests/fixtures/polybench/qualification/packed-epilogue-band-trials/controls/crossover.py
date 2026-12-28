"""Compare packed and ordinary kernel selection in one signed linked executable."""
from itertools import permutations
from random import Random
from statistics import median
import os
import re
import shutil
import struct

from common import *

out = HERE / "crossover-verified"
out.mkdir(exist_ok=True)
environment = {k:v for k,v in os.environ.items() if not k.startswith(("MECH_", "DYLD_", "LD_"))}
plan = read(HERE / "studies/packed-epilogue-stable-frame/plan.json")

def text_segments(image):
    pos = 32
    for _ in range(struct.unpack_from("<I", image, 16)[0]):
        command, length = struct.unpack_from("<II", image, pos)
        if command == 0x19 and image[pos+8:pos+14] == b"__TEXT":
            size, = struct.unpack_from("<I", image, pos+64)
            for index in range(size):
                section = pos + 72 + 80 * index
                if image[section:section+6] == b"__text":
                    return struct.unpack_from("<QQI", image, section+32)
        pos += length
    raise ValueError("missing executable code section")

def rooted_actor(lane, role):
    record = plan["actors"][lane]["2mm"][role]
    path = Path(record["argv"][0])
    assert sha(path) == record["sha256"]
    return path, record["argv"][1:]

def invoke(path, arguments):
    process = subprocess.run([path,*arguments], cwd=out, env=environment, capture_output=True, check=True)
    if process.stdout.startswith(b"{"):
        result = json.loads(process.stdout)
        sample, = result["samples_seconds"]
        return sample, b""
    timing = re.findall(rb"(?m)^(?:sample )?([0-9]+[.][0-9]+(?:[eE][+\-][0-9]+)?)$", process.stdout)
    assert len(timing) == 1, (path,process.stdout[:120],process.stderr[:120])
    checked = re.sub(rb"(?m)^(?:sample )?[0-9]+[.][0-9]+(?:[eE][+\-][0-9]+)?$",b"",process.stdout)
    return float(timing[0]),checked

def relink(path):
    subprocess.run(["codesign","--force","--sign","-",path],check=True,capture_output=True)
    subprocess.run(["codesign","--verify",path],check=True,capture_output=True)

def isolate(lane):
    directory=out / lane
    directory.mkdir(exist_ok=True)
    expected, args = rooted_actor(lane,"B")
    base, baseline_args = rooted_actor(lane,"A")
    reference, reference_args = rooted_actor(lane,"C")
    assert baseline_args==args
    actors={r:directory/r for r in ("A","B","G")}
    stale=directory/"launch"
    if stale.exists():
        stale.unlink()
    shutil.copy2(base,actors["A"])
    shutil.copy2(expected,actors["B"])
    shutil.copy2(expected,actors["G"])
    image=bytearray(actors["B"].read_bytes())
    code_address, code_size, code_offset = text_segments(image)
    symbols = [(int(pc,16),name) for pc,name in re.findall(
        r"(?m)^([a-f0-9]+) [a-zA-Z] (\S+)$",subprocess.check_output(["nm","-n",expected],text=True)
    )]
    entries={name:pc for pc,name in symbols}
    start=entries["_mech_compact_closed_v2"]
    end=min(pc for pc,name in symbols if pc>start)
    packed=entries["_mech_compact_f64_products_packed"]
    ordinary=entries["_mech_compact_f64_products"]
    def call(at,target):
        delta=target-at
        assert delta%4==0 and -(1<<27)<=delta<1<<27
        return 0x94000000 | (delta//4 & 0x3ffffff)
    edits=[]
    for pc in range(start,end,4):
        pos=code_offset+pc-code_address
        word,=struct.unpack_from("<I",image,pos)
        if word==call(pc,packed):
            edits.append((pc,pos,word,call(pc,ordinary)))
    assert len(edits)==1,edits
    pc,pos,word,replacement=edits[0]
    struct.pack_into("<I",image,pos,replacement)
    actors["G"].write_bytes(image)
    for path in actors.values():
        relink(path)
        if path.name in ("B","G"):
            assert text_segments(path.read_bytes())==(code_address,code_size,code_offset)
    packed_code=actors["B"].read_bytes()[code_offset:code_offset+code_size]
    ordinary_code=actors["G"].read_bytes()[code_offset:code_offset+code_size]
    assert packed_code[:pos-code_offset] + struct.pack("<I",replacement) + packed_code[pos-code_offset+4:] == ordinary_code
    launch=directory/"launch"
    all_actors = actors | {"C": reference}
    roles=["A","B","G","C"]
    observations=[]
    expected_output=None
    rng=Random("row-banded product dispatch verification " + lane)
    sweeps=list(permutations(roles))
    for sweep in range(2):
        rng.shuffle(sweeps)
        for order in sweeps:
            triple={}
            for role in order:
                if launch.exists():
                    launch.unlink()
                os.link(all_actors[role],launch)
                sample, output=invoke(launch,reference_args if role=="C" else args)
                if role != "C":
                    if expected_output is None:
                        expected_output=output
                    assert output==expected_output,(lane,role)
                triple[role]=sample
            observations.append({"order":order,"samples":triple})
    windows=[[obs["samples"] for obs in observations[start:start+24]] for start in (0,24)]
    def means(windows,numerator,denominator):
        return (median(row[numerator] for row in windows[0])/median(row[denominator] for row in windows[0])
                * median(row[numerator] for row in windows[1])/median(row[denominator] for row in windows[1]))**0.5
    def comparison(one,two):
        draws=[]
        interval_rng=Random(lane+one+two)
        for _ in range(12000):
            picks=[[rows[interval_rng.randrange(len(rows))] for _ in rows] for rows in windows]
            draws.append(100*(means(picks,one,two)-1))
        draws.sort()
        return {"previous":means(windows,one,"C"),"new":means(windows,two,"C"),
                "speedup_percent":100*(means(windows,one,two)-1),
                "interval95_percent":[draws[299],draws[11699]]}
    data={"actor_hashes":{r:sha(p) for r,p in all_actors.items()},
          "single_patched_call":{"linked_address":hex(pc),"packed_instruction":hex(word),"generic_instruction":hex(replacement)},
          "identical_text_outside_call":True,
          "identical_checked_output":True,"samples":observations,
          "original_vs_packed":comparison("A","B"),
          "by_kernel_only":comparison("G","B"),
          "original_vs_same_kernel_in_new_executable":comparison("A","G")}
    write(directory/"receipt.json",data)
    print(lane,{k:v for k,v in data.items() if isinstance(v,dict) and "speedup_percent" in v},flush=True)

if __name__ == "__main__":
    for lane in sys.argv[1:] or ("whole","entry"):
        isolate(lane)
