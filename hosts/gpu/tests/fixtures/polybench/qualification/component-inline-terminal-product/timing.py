"""Confirm the selected single-result storage change on both public clocks."""
from common import *

physical = HERE / 'allocation-candidate.json'
original = HERE / 'allocation-baseline.json'
for form in ('original', 'decoded'):
    a, b = (read(path)[form] for path in (original, physical))
    assert a['physical_calls_and_bytes'] == [[1, 336], [1, 336]]
    assert b['physical_calls_and_bytes'] == [[0, 0], [0, 0]]
    assert a['logical_counts'] == b['logical_counts']
    assert a['published_liveout'] == b['published_liveout']
    scope = read(HERE/'focused-scope.json')['atax'][form]
    assert a['ordinary_worker'] == scope['before_whole']
    assert b['ordinary_worker'] == scope['after_whole']

reason = (HERE/'intent.md').read_text().strip()
for suffix in ('', '-recheck', '-confirm-three', '-confirm-four'):
    name = HERE.name + suffix
    folder = HERE / 'studies' / name
    items = ('intent.md','allocation-baseline.json','allocation-candidate.json','focused-scope.json',
             'edge-baseline/receipt.json','edge-candidate/receipt.json','runtime-tests.log','measured.patch')
    trial('declare', folder, '--name', name, '--reason', reason, '--case', 'atax',
          *(arg for item in items for arg in ('--evidence', HERE/item)))
    trial('plan-component', folder, '--a', HERE/'baseline/arm/arm.json', '--b', HERE/'candidate/arm/arm.json',
          '--c', C_INDEX)
    for stage in ('screen-whole','screen-entry','confirm-whole','confirm-entry'):
        trial('run', folder, '--stage', stage, '--sha256', sha(folder/'plan.json'))
