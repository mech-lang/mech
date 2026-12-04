"""Calculate candidate-to-C parity uncertainty from the four matched confirmations."""
from math import prod
from random import Random
from statistics import median
from common import *

pool = read(HERE/(HERE.name+'-four-confirmations.json'))
result = {}
for boundary in ('whole','entry'):
    groups = []
    for campaign in pool[boundary]['campaigns']:
        file = HERE/'studies'/campaign/('confirm-'+boundary)/'observations.jsonl'
        rows = [{} for _ in range(24)]
        for line in file.read_text().splitlines():
            row=json.loads(line)
            rows[row['block']][row['actor']]=row['seconds']
        assert all(set(row)==set('ABC') for row in rows)
        groups.append(rows)
    ratio = lambda rows: median(row['B'] for row in rows) / median(row['C'] for row in rows)
    point = [ratio(x) for x in groups]
    rng=Random('inline-projection-output-group-c-parity/'+boundary)
    samples=[]
    for _ in range(20000):
        selected=[ratio([x[at+rng.randrange(6)] for at in range(0,24,6) for _ in range(6)]) for x in groups]
        samples.append(prod(selected)**(1/len(groups)))
    samples.sort()
    result[boundary]={'ratio':prod(point)**(1/len(groups)),'individual_ratios':point,
                      'below_c_runs':sum(v<1.0 for v in point),
                      'interval95':[samples[499],samples[19499]]}
write(HERE/'parity-four-confirmations.json',result)
for boundary,row in result.items():
    print(boundary,row)
