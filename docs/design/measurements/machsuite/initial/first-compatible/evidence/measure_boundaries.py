"""One predeclared block campaign for both MachSuite timing boundaries."""
from collections import Counter, defaultdict
from itertools import permutations
from pathlib import Path
from statistics import mean,median
import json
import math
import random
import subprocess
import sys

ROOT=Path(__file__).resolve().parent
PORTS=Path("./scratch/holdout")
sys.path.insert(0,str(PORTS))
from qualify_mech import digest,load,save
from measure import BLOCKS,NAMES,SEED,paired_ratio,run,sample

LANES=("entry","complete")
ACTORS=("A","B","C")

def case_config(earliest):
    starts=ROOT/"qualification"/earliest
    qualification=load(starts/"qualification.json")
    last=load(PORTS/"mech-qualification.json")
    c=load(PORTS/"c-qualification.json")
    prior=load(PORTS/"timing-plan.json")
    complete=load(ROOT/"complete/qualification.json")
    assert qualification["correct_native"]==len(NAMES) and set(qualification["cases"])==set(last)==set(c)==set(complete)==set(NAMES)
    assert earliest==load(ROOT/"history-audit.json")["next_candidate"]
    cases={}
    fixtures={}
    for name in NAMES:
        a=starts/name
        final=PORTS/"cases"/name
        prev=qualification["cases"][name]
        new=last[name]
        assert prev["status"]==new["status"]=="qualified"
        assert c[name]["status"]=="C qualified"
        assert prev["source_sha256"]==digest(final/"main.mec")
        assert prev["inputs_sha256"]==digest(final/"typed-inputs.json")
        assert (a/"typed-fixture.json").read_bytes()==(final/"typed-fixture.json").read_bytes()
        assert digest(a/"entry.o")==prev["object_sha256"] and digest(final/"entry.o")==new["object_sha256"]
        fixtures[name]=load(final/"typed-fixture.json")["expected"]
        current=complete[name]
        assert current["C"]["asan_ubsan"]=="passed"
        assert current["A"]["object_sha256"]==prev["object_sha256"]
        assert current["B"]["object_sha256"]==new["object_sha256"]
        # The argument packet and caller belong to the same native ABI in each measurement.
        for role,arm in (("A",prev),("B",new)):
            assert current[role]["output_sha256"]==arm["output_sha256"]
        actors={
            "entry":{
                "A":dict(prev,directory=str(a),binary="mech-entry"),
                "B":dict(new,directory=str(final),binary="mech-entry"),
                "C":dict(c[name],directory=str(final),binary="c-entry",binary_sha256=prior["actors"][name]["c_sha256"]),
            },
            "complete":{
                role:dict(info,
                          directory=str(ROOT/"complete"/role/name),
                          binary="c-whole" if role=="C" else "mech-whole")
                for role,info in current.items()
            },
        }
        for lane in LANES:
            for actor in actors[lane].values():
                assert actor["binary_sha256"]==digest(Path(actor["directory"])/actor["binary"])
        cases[name]=actors
    return cases,fixtures,prior

def get_sample(lane,role,config,expected):
    path=Path(config["directory"])
    if lane=="entry":
        return sample(path,config,"C" if role=="C" else "M",expected)
    if role=="C":
        raw=run(["./c-whole","sample",*config["arguments"]],path)
        warm,actual=(json.loads(line) for line in raw.splitlines())
        assert warm["elapsed_ns"]==0
        assert warm["values"]==actual["values"]==expected
        time_ns=float(actual["elapsed_ns"])
    else:
        raw=run(["./mech-whole","sample"],path)
        assert [x for x in raw.splitlines() if x.startswith("call ")]==["call warm 0 0","call actual 0 0"]
        from hashlib import sha256
        words=[x.split()[1] for x in raw.splitlines() if x.startswith("word ")]
        end=len(expected)
        assert len(words)==2*end
        assert sha256(bytes.fromhex("".join(words[:end]))).hexdigest()==config["output_sha256"]
        assert sha256(bytes.fromhex("".join(words[end:]))).hexdigest()==config["output_sha256"]
        token,=[x.split()[1] for x in raw.splitlines() if x.startswith("sample ")]
        time_ns=float(token)*1e9
    assert time_ns>0 and math.isfinite(time_ns)
    return time_ns

def geometric(values):
    return math.exp(mean(math.log(v) for v in values))

def summarize(data):
    output={}
    rng=random.Random(SEED+823)
    draws=[rng.choices(range(BLOCKS),k=BLOCKS) for _ in range(10_000)]
    for lane in LANES:
        cases={}
        times={}
        for name in NAMES:
            rows=data[lane,name]
            assert len(rows)==BLOCKS
            a,ac=paired_ratio([(r["A"],r["C"]) for r in rows])
            b,bc=paired_ratio([(r["B"],r["C"]) for r in rows])
            ratio,rc=paired_ratio([(r["A"],r["B"]) for r in rows])
            times[name]={role:[r[role] for r in rows] for role in ACTORS}
            cases[name]=dict(before_mech_c=a,before_mech_c_ci95=ac,
                             after_mech_c=b,after_mech_c_ci95=bc,
                             speedup=ratio,speedup_ci95=rc,speedup_percent=100*(ratio-1))
        aggregate={}
        for metric,num,den in [("before_mech_c","A","C"),("after_mech_c","B","C"),("speedup","A","B")]:
            estimates = sorted(geometric(
                median(times[name][num][k] for k in draw) /
                median(times[name][den][k] for k in draw)
                for name in NAMES
            ) for draw in draws)
            aggregate[metric]=geometric(row[metric] for row in cases.values())
            aggregate[metric+"_ci95"]=[estimates[250],estimates[9749]]
        aggregate["speedup_percent"]=100*(aggregate["speedup"]-1)
        output[lane]=dict(cases=cases,geometric_mean=aggregate)
    return output

def main(earliest):
    cases,fixtures,prior=case_config(earliest)
    rng=random.Random(SEED+822)
    order={}
    for lane in LANES:
        for name in NAMES:
            permutations_of_arms=list(map("".join,permutations(ACTORS)))
            assert BLOCKS%len(permutations_of_arms)==0
            arms=permutations_of_arms*(BLOCKS//len(permutations_of_arms))
            rng.shuffle(arms)
            order[lane,name]=arms
    groups=list(order)
    sequence=[]
    for i in range(BLOCKS):
        block=groups.copy()
        rng.shuffle(block)
        sequence.append([(lane,name,order[lane,name][i]) for lane,name in block])
    out=ROOT/"measurement"
    out.mkdir()
    plan=dict(
        before=earliest,after=prior["compiler_commit"],host=prior["host"],clang=prior["clang"],
        blocks=BLOCKS,seed=SEED+822,actors=cases,schedule=sequence,
        boundaries=dict(
            entry="Prepared inputs, context and output slots. One entry call including work inside the entry.",
            complete="Caller inputs ready. Time binding, call-owned storage, entry, and reclamation. Keep C's published in-place public buffers. Pause both clocks for validation."
        ),
        audit_sha256=digest(ROOT/"history-audit.json"),
        complete_qualification_sha256=digest(ROOT/"complete/qualification.json"),
    )
    save(out/"plan.json",plan)
    data=defaultdict(list)
    with (out/"observations.jsonl").open("x") as fp:
        for i,block in enumerate(sequence):
            for lane,name,arms in block:
                stats={role:get_sample(lane,role,cases[name][lane][role],fixtures[name]) for role in arms}
                data[lane,name].append(stats)
                print(json.dumps(dict(block=i,case=name,boundary=lane,order=arms,duration_ns=stats)),file=fp,flush=True)
            if (i+1)%12==0:
                print(f"{i+1}/{BLOCKS} matched blocks passed output checks at both boundaries",flush=True)
    save(out/"results.json",dict(before=earliest,after=prior["compiler_commit"],
         scope=NAMES,blocks=BLOCKS,measures=summarize(data),
         plan_sha256=digest(out/"plan.json"),observations_sha256=digest(out/"observations.jsonl")))
    for lane in LANES:
        print(lane,load(out/"results.json")["measures"][lane]["geometric_mean"],flush=True)
if __name__=="__main__":
    main(sys.argv[1])
