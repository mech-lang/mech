"""Render the diagnostic comparisons as ratios separate from formal Mech/C."""
from pathlib import Path
import argparse,gzip,json


def render(folder):
    def read(name):
        return json.loads(gzip.decompress((folder/(name+'.json.gz')).read_bytes()))
    def ratio(r):
        return f'{r[0]:.3f}× [{r[1]:.3f}, {r[2]:.3f}]'
    lines=['# Diagnosing host effects','',
        'These follow-ups compare Mech with itself. Each bracket is a marginal 95% interval from resampling 12 balanced blocks. A ratio below one favors the numerator. The results have no weight in the [frozen suite](RESULTS.md).','']
    for name,title,detail,cols in [
        ('alignment','Input placement and cache state',
        'One executable uses an aligned input, shifts the same input by eight bytes, or rereads the input after the standard cache walk. All four modes use identical numerical code. '
        'Every ratio uses the aligned input with the ordinary cache walk as denominator. The rereads are diagnostic only. The compiler and the qualification protocol do not use them.',
        [('shifted','Input +8 B'),('rewarm','Reread'),('shifted_rewarm','Input +8 B and reread')]),
        ('destination','Direct results on the same link',
        'The denominator is the ordinary packet. The direct arms use the proved result entry, either in the regular stack slot, at 128-byte alignment or shifted eight bytes from that alignment. '
        'All three require success without replay. The entry rows are negative controls, with all flag values running the same prepared packet. Each variant preserves the original number of cache words.',
        [('direct','Direct'),('aligned','Aligned'),('shifted','Aligned +8 B')]),
        ('launch','Public binary and launch context',
        'The full set of public regressions whose marginal paired interval excludes zero is included along with MINI SYRK as a positive control. '
        'The first two columns compare new and old binaries on one path. The next two change the launch context on one fixed binary. The last column crosses both. '
        'The context is the argument vector, working directory and file path. Input bytes and the cache walk are invariant. These results are post-selection diagnostics. '
        'The data cannot distinguish a path-length effect from another consequence of the changed launch context.',
        [('binary_on_old_path','Binary on old path'),('binary_on_new_path','Binary on new path'),
         ('path_on_old_binary','Path on old binary'),('path_on_new_binary','Path on new binary'),('original_pair','Both changed')])]:
        data=read(name)
        lines+=['## '+title,'',detail,'','| Program | Boundary | '+' | '.join(t for _,t in cols)+' |',
            '|---|---|'+'---:|'*len(cols)]
        for case,r in sorted(data['statistics'].items()):
            for lane in ['entry','whole']:
                row=[case,'Entry' if lane=='entry' else 'Complete']+[ratio(r[lane][k]) for k,_ in cols]
                lines.append('| '+' | '.join(row)+' |')
        lines.extend(['',f'[Raw orders, observations and link fingerprints]({name}.json.gz)',''])
    lines+=['## Linked code for the launch comparison','',
        'Each range runs from a visible text symbol to the next distinct text symbol and may include padding. Addresses are offsets from the image base. '
        'A shared digest and offset rule out different bytes or image-relative placement in that range. Dynamic cache state, heap layout and absolute virtual addresses can still differ.','',
        '| Program | Function | Offset before → after | Bytes before → after | Same bytes |',
        '|---|---|---:|---:|---|']
    for case,p in data['plan'].items():
        for key,a in sorted(p['old']['symbols'].items()):
            if key not in p['new']['symbols']: continue
            if 'invoke' in key: label='Host invocation'
            elif any(x in key for x in ('f64_products','selected_','numeric_')): label=key.removeprefix('_mech_compact_')
            else: continue
            b=p['new']['symbols'][key]
            lines.append(f"| {case} | {label} | {a[0]:,} → {b[0]:,} | {a[1]:,} → {b[1]:,} | {'Yes' if a[2]==b[2] else 'No'} |")
    return '\n'.join(lines)+'\n'


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('folder',type=Path)
    ap.add_argument('--out',type=Path,required=True)
    a=ap.parse_args()
    a.out.write_text(render(a.folder))
