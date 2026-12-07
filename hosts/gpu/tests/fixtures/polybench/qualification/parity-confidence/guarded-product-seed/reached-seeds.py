"""Count first-term work from the admitted input encodings and generated branches."""
from pathlib import Path
from functools import reduce
import json
import operator
import struct

root = Path(__file__).resolve().parent
inputs = json.loads((root/'all-entry/2mm/original/inputs.json').read_text())
rows, terms = inputs['A']['shape']
shared, cols = inputs['C']['shape']
a, b, c = (inputs[k]['values'] for k in ('A','B','C'))
alpha = inputs['alpha']


def words(values):
    return [struct.unpack('=Q', struct.pack('=d', value))[0] for value in values]


def acceptable(values):
    return reduce(operator.or_, words(values), 0) < 0x7ff0000000000000


left = a[::terms]
first_weights = b[:shared]
assert rows % 2 == 0
assert acceptable(left) and words(first_weights) == [0] * shared
produced = []
for row in range(rows):
    total = 0.0
    for k in range(terms):
        total += a[row * terms + k] * b[k * shared]
    produced.append(alpha * total)
assert all(x < 0x7ff0000000000000 for x in words(produced))
assert acceptable(c[:cols])
assert any(words(c[:cols]))
work = {
    'row_pairs': rows // 2,
    'producer': {'first_term_vector_products_removed': rows // 2 * shared,
                 'first_term_vector_additions_removed': rows // 2 * shared},
    'consumer': {'first_term_vector_products_removed': 0,
                 'first_term_vector_additions_removed': rows // 2 * cols},
}
(root/'reached-first-terms.json').write_text(json.dumps(work, indent=2) + '\n')
print(json.dumps(work))
