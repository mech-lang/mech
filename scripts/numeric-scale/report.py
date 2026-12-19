"""Regenerate tables from published raw launch blocks."""
from pathlib import Path
import argparse
from paired import verify


def one(v):
    x,lo,hi=v
    mark=' ✓' if hi<1 else ' loss' if lo>1 else ''
    return f'{x:.3f}× [{lo:.3f}, {hi:.3f}]{mark}'


def render(data):
    text=[]
    for name,summary in data['statistics'].items():
        plan=data['plan']
        text += [f"## {name}",'',f"Measured `{plan['before']}` against `{plan['revision']}`.",'']
        for lane,title in [('entry','Compiled entry'),('whole','Complete call')]:
            t=summary['summary'][lane]
            a,b=t['before'],t['after']
            text += [f'### {title}', '',
                f"The geometric mean changed from {a['ratio']:.3f}× to {b['ratio']:.3f}× ({100*(a['ratio']/b['ratio']-1):+.1f}%). "
                f"Individual wins changed from {a['wins']}/{a['n']} to {b['wins']}/{b['n']}. "
                f"Simultaneous wins total {t['simultaneous_wins']}/{b['n']}.",'',
                '| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |',
                '|---|---:|---:|---:|---:|']
            for case,lanes in sorted(summary['cases'].items(),key=lambda v:-v[1][lane]['after'][0]):
                q=lanes[lane]
                speed,lo,hi=q['gain_pct']
                gain=f'{speed:+.1f} [{lo:+.1f}, {hi:+.1f}]'
                if speed==lo==hi==0: gain='shared'
                joint='unavailable'
                if q['simultaneous']:
                    l,r=q['simultaneous']
                    joint=f'[{l:.3f}, {r:.3f}]'+(' ✓' if r<1 else ' loss' if l>1 else '')
                text.append(f"| {case} | {one(q['before'])} | {one(q['after'])} | {gain} | {joint} |")
            text.append('')
    return text


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('archives',nargs='+',type=Path)
    ap.add_argument('--out',type=Path,required=True)
    args=ap.parse_args()
    lines=['# Frozen matched comparisons','',
           'Lower Mech/C is faster. Each interval beside a ratio is an individual 95% interval. '
           'A check means its unrounded upper endpoint is below one. Joint bands include both boundaries within each experiment. '
           'Speedup is 100 × (previous ratio / revised ratio − 1). Shared launches compare identical worker code and bindings.','']
    for path in args.archives:
        lines+=render(verify(path))
    args.out.write_text('\n'.join(lines))
