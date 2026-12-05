"""Recompute the three full matched comparisons from pinned process observations."""
import argparse
import hashlib
import json
from math import prod
from pathlib import Path
from random import Random
from statistics import median
import tarfile


def read(path):
    return json.loads(path.read_bytes())


def sha(data):
    return hashlib.sha256(data).hexdigest()


def ratio_geo(values):
    values = tuple(values)
    return prod(values)**(1/len(values))


def observations(folder, main, lane, verify):
    plan = read(folder/"plan.json")
    stage = "optimization-"+lane
    scope = main["stages"][stage]["scope"]
    assert scope == plan["stages"][stage]["scope"]
    assert plan["actors"][lane] == main["actors"][lane]
    directory = folder/stage
    raw = (directory/"observations.jsonl").read_bytes()
    result = read(directory/"result.json")
    assert sha(raw) == result["observations_sha256"]
    assert result["plan_sha256"]==sha((folder/"plan.json").read_bytes())
    records = [json.loads(line) for line in raw.splitlines()]
    if verify:
        with tarfile.open(directory/"processes.tar.gz","r|*") as source:
            logs={member.name:sha(source.extractfile(member).read()) for member in source}
        assert len(logs) == 2 * len(records)
        for row in records:
            name=f"{row['block']:02}-{row['case']}-{row['actor']}"
            assert logs[name+".stdout"]==row["stdout_sha256"] and logs[name+".stderr"]==sha(b"")
    values = {name: [{} for _ in range(24)] for name in scope}
    for row in records:
        case, role, block = (row[k] for k in ("case","actor","block"))
        assert row["binary_sha256"]==plan["actors"][lane][case][role]["sha256"]
        assert role not in values[case][block]
        values[case][block][role] = row["seconds"]
    assert len(records)==72*15
    assert all(set(block)==set("ABC") for samples in values.values() for block in samples)
    return values


def clock(arms, lane):
    a,b,c = (median(row[k] for row in arms) for k in "ABC")
    return a/c,b/c,a/b


def interval(runs, name, lane):
    rng = Random(name+":"+lane+":full-confirmation")
    ratios, gains = [], []
    for _ in range(20000):
        sets=[clock([group[start+rng.randrange(6)] for start in range(0,24,6) for _ in range(6)],lane)
              for group in runs]
        ratios.append(ratio_geo(v[1] for v in sets))
        gains.append((ratio_geo(v[2] for v in sets)-1)*100)
    return [sorted(values)[j] for values in (ratios,gains) for j in (499,19499)]


def combine(folders, verify=False):
    plan = read(folders[0]/"plan.json")
    by_lane={}
    for lane in ("whole","entry"):
        measurements=[observations(folder,plan,lane,verify) for folder in folders]
        rows={}
        for name in measurements[0]:
            groups=[capture[name] for capture in measurements]
            p,q,relative=map(ratio_geo,zip(*(clock(group,lane) for group in groups)))
            row={"previous_ratio":p,"new_ratio":q,"speedup_percent":(relative-1)*100}
            if name in ("deriche","gramschmidt","mvt"):
                lo,hi,start,end=interval(groups,name,lane)
                row.update({"mech_c_interval95":[lo,hi],"speedup_interval95_percent":[start,end]})
            rows[name]=row
        previous=ratio_geo(r["previous_ratio"] for r in rows.values())
        new=ratio_geo(r["new_ratio"] for r in rows.values())
        by_lane[lane]={"programs":rows,"previous_wins":sum(r["previous_ratio"]<1 for r in rows.values()),
                       "new_wins":sum(r["new_ratio"]<1 for r in rows.values()),
                       "aggregate":{"previous_ratio":previous,"new_ratio":new,
                                    "speedup_percent":(previous/new-1)*100}}
    return by_lane


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folders",nargs=3,type=Path)
    parser.add_argument("--output",type=Path,required=True)
    parser.add_argument("--verify-streams",action="store_true")
    args=parser.parse_args()
    results=combine(args.folders,args.verify_streams)
    args.output.write_text(json.dumps(results,indent=2)+"\n")
    for lane,data in results.items():
        print(lane,data["previous_wins"],"to",data["new_wins"],data["aggregate"])
        for name,row in sorted(data["programs"].items(),key=lambda item:-item[1]["new_ratio"]):
            print(name,f"{row['previous_ratio']:.5f}× to {row['new_ratio']:.5f}× ({row['speedup_percent']:+.2f}%)",
                  row.get("mech_c_interval95",""))
