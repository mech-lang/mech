from pathlib import Path

from recover_workers import read, write

old = 'packed-neighbor-spans'
new = 'subdomain-neighbor-spans'
p, q = [read(Path(x+'-matched/plan.json')) for x in (old, new)]
actors = {}

def same(xs, ys, title):
    proof = {}
    for k in 'ABC':
        a, b = xs[k], ys[k]
        assert a['binary_sha256']==b['binary_sha256'], (title,k)
        assert a.get('entry_address')==b.get('entry_address'), (title,k)
        proof[k] = dict(sha256=a['binary_sha256'], address=a.get('entry_address'))
    actors[title] = proof

for size in ('stock','large'):
    key='md-grid/'+size
    r,t = [read(Path(x+'-placement-'+size,'plan.json')) for x in (old,new)]
    for boundary in ('whole','entry'):
        same(p['actors'][boundary][key],q['actors'][boundary][key],f'{size}/{boundary}/primary')
        for placement in ('2e00','2e80'):
            k=boundary+'/'+placement
            same(r['actors'][k],t['actors'][k],f'{size}/{boundary}/{placement}')

restored = {}
for lane in ('whole','entry'):
    actor=q['actors'][lane]['md-grid/small']
    assert actor['A']['binary_sha256']==actor['B']['binary_sha256']
    restored[lane]=actor['A']['binary_sha256']
print(len(actors),'repeated triplet binaries and placements verified, small restored at both boundaries')
write(Path(new+'-binary-audit.json'),dict(prior_vs_refined=actors,restored_small=restored))
