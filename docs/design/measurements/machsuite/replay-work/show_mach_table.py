from show_three_size_primary import *
from html import escape
from collections import Counter
from pathlib import Path
import re
target=Path.cwd().parents[3]/'mach-2abe1f96d1-ratios.html'
assert target.parent.name=='01a2489f-2aae-7f90-8327-d64301eaa0b8'
def fmt(x):return f'{x:.3f}×'
def cell(r,role):
    a=r[role];n=a['ratio'];lo,hi=a['ci95']
    if role=='speedup':
        text=speedup(n);ci=f'{speedup(lo)} to {speedup(hi)}'
        cls='good' if lo>1 else 'loss' if hi<1 else ''
    else:
        cls='good' if hi<1 else ''
        text=fmt(n)+(' ✓' if hi<1 else '');ci=f'{fmt(lo)} to {fmt(hi)}'
    return f'<td class="{cls}" data-val="{n}">{text}<small>{ci}</small></td>'
def table(d,hold=False):
    allkeys=list(d['entry']['cases'])
    groups=['Stock'] if hold else ['Small','Stock','Large']
    h=[]
    h.append('<p class="compare"><code>'+d['baseline'][:10]+'</code> → <code>'+d['candidate'][:10]+'</code></p>')
    h.append('<div class="wrap"><table class="top"><thead><tr><th>Geometric mean</th><th>Compiled entry</th><th>Speedup</th><th>Pass</th><th>Complete call</th><th>Speedup</th><th>Pass</th><th>Both</th></tr></thead><tbody>')
    for g in (groups if hold else groups+['All sizes']):
        keys=[k for k in allkeys if hold or g=='All sizes' or k.endswith('/'+g.lower())]
        stats=items(d,keys);win=lambda l,k:d[l]['cases'][k]['candidate']['ci95'][1]<1
        h.append('<tr><th>'+g+'</th>')
        for l,t in stats.items():
            h.append(f'<td>{fmt(t["baseline"])} → {fmt(t["candidate"])}</td><td>{speedup(t["speedup"])}</td><td>{sum(win(l,k) for k in keys)}/{len(keys)}</td>')
        h.append(f'<td>{sum(all(win(l,k) for l in lanes) for k in keys)}/{len(keys)}</td></tr>')
    h.append('</tbody></table></div>')
    h.append('<div class="wrap"><table class="cases"><thead><tr><th colspan="2"></th><th class="entry" colspan="3">Compiled entry</th><th class="whole" colspan="3">Complete call</th></tr><tr>')
    for i,title in enumerate(['Benchmark','Size']+['Previous','New','Speedup']*2):
        h.append(f'<th><button data-col="{i}">{title}<span> ↕</span></button></th>')
    h.append('</tr></thead><tbody>')
    for i,g in enumerate(groups):
        for k in sorted((k for k in allkeys if hold or k.endswith('/'+g.lower())),key=lambda k:-d['entry']['cases'][k]['candidate']['ratio']):
            name=NAMES[k.split('/')[0]]
            h.append(f'<tr><th data-val="{name}">{name}</th><td data-val="{i}">{g}</td>')
            for l in lanes:
                v=d[l]['cases'][k]
                h.extend(cell(v,role)for role in ['baseline','candidate','speedup'])
            h.append('</tr>')
    h.append('</tbody></table></div>')
    return ''.join(h)
a,b,c=load_rows('common-index'),load_rows('full-domain-schedule'),load_rows('full-domain-schedule',True)
assert b['candidate']==c['candidate']==a['baseline'] and b['baseline']==c['baseline']
page="""<!doctype html><html lang="en"><meta name="viewport" content="width=device-width, initial-scale=1"><meta charset="utf-8"><title>MachSuite · Mech and Clang</title>
<style>
*{box-sizing:border-box}body{color:#172c40;background:#f5f7fa;font:15px/1.48 -apple-system,BlinkMacSystemFont,Arial,sans-serif;margin:0}main{max-width:1350px;margin:auto;padding:26px 3vw 42px}h1{letter-spacing:-.04em;font-size:clamp(25px,3vw,38px);margin:3px 0}p{margin:6px 0;color:#41566b}header{font-weight:650;color:#32597a;text-transform:uppercase;letter-spacing:.1em;font-size:12px}.controls{display:flex;flex-wrap:wrap;gap:7px;margin:20px 0 12px;align-items:center}.controls button{background:white;border:1px solid #b8c8d6;padding:7px 13px;border-radius:6px}.controls button[aria-pressed=true]{color:white;background:#1d405f;border-color:#1d405f}label{margin-left:auto;font-size:14px}.wrap{overflow:auto;background:white;border-radius:8px;border:1px solid #d8e2ea;margin:14px 0}table{width:100%;border-collapse:collapse;text-align:right;font-variant-numeric:tabular-nums;font-size:14px}th,td{padding:9px 11px;border-bottom:1px solid #e1e8ed;white-space:nowrap}tbody tr:hover{background:#edf5f9}th:first-child{text-align:left}thead{background:#edf2f7}th{font-weight:600}.entry,.whole{text-align:center;font-size:15px;color:#174d70;background:#dfedf9}.whole{color:#693a0e;background:#f8eadc}.good{color:#04734c;font-weight:650}.loss{color:#9e3524}.top tr:last-child{font-weight:650}.cases tbody :nth-child(3),.cases tbody :nth-child(6){border-left:1px solid #d8e2ea}small{display:none;font-size:11px;color:#576d7b;font-weight:400}.ci small{display:block}button{font:inherit;background:none;color:inherit;cursor:pointer;border:0;padding:0}button span{color:#67839d}.compare{font-size:14px}.compare code{font-weight:600}code{font-size:13px}footer{font-size:13px;color:#546679}</style>
<main><header>MachSuite / Apple M3 / Clang 23.1.4</header><h1>Mech performance against strict Clang C</h1>
<p>Lower Mech/C ratios are faster. Positive speedup favors the new compiler. A check means the upper 95% confidence bound is below 1×.</p>
<div class="controls"><button aria-pressed="true">Latest candidate · 30</button><button aria-pressed="false">Last published · 30</button><button aria-pressed="false">Published holdout · 9</button><label><input id="ci" type="checkbox"> Show 95% intervals</label></div>
"""
for i,(d,note) in enumerate([(a,'The candidate is provisional. Only the three MD Grid binaries changed. All other differences reflect measurement variation.'),(b,'The published comparison changed only the small MD Grid binary.'),(c,'These stock cases were timed after the published selection. All nine Mech binaries are unchanged.')]):
    page+='<section'+(' hidden' if i else '')+'><p>'+note+'</p>'+table(d,i==2)+'</section>'
page+="""<footer>Each pair uses a fresh baseline with 48 interleaved blocks per case and timing boundary. Speedup uses unrounded medians. Intervals use 10,000 paired bootstrap samples. Select a column to sort.</footer></main>
<script>
const tabs=[...document.querySelectorAll('.controls button')],panels=[...document.querySelectorAll('section')];
tabs.forEach((b,i)=>b.onclick=()=>{panels.forEach((p,j)=>p.hidden=i!==j);tabs.forEach((v,j)=>v.setAttribute('aria-pressed',String(i===j)))})
document.querySelector('#ci').onchange=e=>document.body.classList.toggle('ci',e.target.checked)
document.querySelectorAll('.cases').forEach(table=>{let idx=-1,dir=1;const body=table.tBodies[0];const buttons=table.querySelectorAll('button');buttons.forEach(b=>b.onclick=()=>{const i=Number(b.dataset.col);dir=idx===i?-dir:(i<=1?1:-1);idx=i;buttons.forEach(c=>c.querySelector('span').textContent=c===b?(dir===1?' ↑':' ↓'):' ↕');const v=r=>r.cells[i].dataset.val;const rows=[...body.rows];rows.sort((a,c)=>dir*(i===0?v(a).localeCompare(v(c)):Number(v(a))-Number(v(c))));body.append(...rows)})})
</script></html>"""
assert page.count('<small>')==69*6
assert page.count('data-val=')==69*8
assert 'time_ns' not in page
target.write_text(page)
print(target)
