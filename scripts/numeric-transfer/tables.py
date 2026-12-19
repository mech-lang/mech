#!/usr/bin/env python3
"""Render the archived ratios. A strict upper limit is tested before rounding."""
import gzip
import json
import math
from pathlib import Path
import sys


def fmt(v):
    return f"{v:.3f}×"


def band(lo,hi):
    return f"[{lo:.3f}, {hi:.3f}]"


def cell(v):
    if not v:
        return "Unavailable"
    r,lo,hi=v
    verdict = "✓" if hi<1 else ("loss" if lo>1 else "open")
    return f"{fmt(r)} {band(lo,hi)} {verdict}"


def pct(v):
    if not v:
        return "Unavailable"
    return f"{v[0]:+.1f}% [{v[1]:+.1f}, {v[2]:+.1f}]"


def table(head, rows):
    return ["| "+" | ".join(head)+" |","|---|"+"---:|"*(len(head)-1),
            *["| "+" | ".join(row)+" |" for row in rows],""]


def render(data):
    stats=data["statistics"]
    lanes={"entry":"Compiled entry","whole":"Complete call"}
    lines=["# Strict Clang comparisons","",
           "Every ratio is Mech divided by strict C at the same boundary. Lower is faster. "
           "Brackets show marginal 95% bootstrap intervals unless marked simultaneous. "
           "✓ means the unrounded upper endpoint is below 1×. A loss has its lower endpoint "
           "above 1×. Open includes ties and uncertainty. Speedup is 100 × (old/new − 1).",
           "", "The simultaneous assessment covers both boundaries together for each dataset. "
           "The public CLI has a separate host and marginal estimates. Identical production "
           "objects and binding packets share observations in the reviewed and revised columns. "
           "A zero change for a shared worker is mechanical.",""]
    rows=[]
    for suite in ("mini","small"):
        for lane,title in lanes.items():
            unit=stats[suite]["summary"][lane]
            for role in ("before","after","cli"):
                if role not in unit:
                    continue
                values=unit[role]
                rows.append([suite.upper()+" "+title,role,fmt(values["ratio"]),str(values["wins"]),
                             str(values["n"]-values["wins"]-values["losses"]),str(values["losses"]),
                             str(unit["simultaneous_wins"]) if role=="after" else "—"])
    lines+=table(["Case","Build","Geometric mean","Wins","Open","Losses","Joint wins"],rows)
    for lane,title in lanes.items():
        lines+=["## MINI "+title.lower(),"","Ordered by decreasing revised ratio.",""]
        records=stats["mini"]["cases"]
        rows=[]
        for name in sorted(records,key=lambda n:-records[n][lane]["after"][0]):
            r=records[name][lane]
            joint=r["simultaneous"]
            rows.append([name,cell(r["before"]),cell(r["after"]),pct(r["gain_pct"]),
                         (band(*joint)+(" ✓" if joint[1]<1 else "")) if joint else "Unresolved"])
        lines+=table(["Program","Reviewed / C","Revised / C","Speedup %","Simultaneous"],rows)
    lines+=["## Public build","","The last column in each pair is CLI runtime divided by the "
            "revised qualification worker. The same measured C denominator is used for both.",""]
    rows=[]
    for name,r in sorted(stats["mini"]["cases"].items(), key=lambda x:-x[1]["entry"]["cli"][0]):
        rows.append([name,*[cell(r[l][key]) for l in lanes for key in ("cli","cli_vs_worker")]])
    lines+=table(["Program","Entry / C","Entry / worker","Call / C","Call / worker"],rows)
    lines+=["## SMALL","","These measurements use the larger dataset and the frozen compiler.",""]
    rows=[]
    for name,r in sorted(stats["small"]["cases"].items(),key=lambda x:-x[1]["entry"]["after"][0]):
        row=[name]
        for lane in lanes:
            joint=r[lane]["simultaneous"]
            row.extend([cell(r[lane]["after"]),(band(*joint)+(" ✓" if joint[1]<1 else "")) if joint else "Unresolved"])
        rows.append(row)
    lines+=table(["Program","Entry / C","Simultaneous","Call / C","Simultaneous"],rows)
    lines+=["## One proof disabled","","Speedup compares the ordinary compiler with a single "
            "disabled proof. Positive values favor the ordinary compiler. The open-gate compiler "
            "reproduced each production object and packet before the comparison.",""]
    rows=[]
    for name,proof in data["ablation"].items():
        for lane,title in lanes.items():
            r=stats["mini"]["cases"][name][lane]
            rows.append([name,proof["gate"],title,cell(r.get("disabled")),cell(r["after"]),
                         pct(r.get("enabled_gain_pct"))])
    lines+=table(["Program","Gate","Boundary","Disabled / C","Enabled / C","Speedup %"],rows)
    for k,heading in [("measurement","Post-freeze applications"),("filter-check","Additional filter diagnostic")]:
        lines+=["## "+heading,"","A declined plan stays in the table. The diagnostic uses "
                "dimensions chosen after checking eligibility and contributes no observations to the primary results.",""]
        rows=[]
        for name,results in data[k]["ratios"].items():
            status=data[k]["plan"]["cases"][name]["versions"]["revised"]
            label="failed" if status.get("failed") else ("yes" if any(status["marker"]) else "no")
            for lane,title in lanes.items():
                r=results[lane]
                rows.append([name,title,label,cell(r.get("reviewed")),cell(r.get("revised")),
                             pct(r.get("speedup_over_reviewed")),cell(r.get("disabled")),pct(r.get("speedup_over_disabled"))])
        lines+=table(["Application","Boundary","Selected","Reviewed / C","Revised / C",
                      "vs reviewed %","Disabled / C","vs disabled %"],rows)
    return "\n".join(lines).rstrip()+"\n"


if __name__=="__main__":
    sys.stdout.write(render(json.loads(gzip.decompress(Path(sys.argv[1]).read_bytes()))))
