"""Verify the original and decoded workers under identical current runtime sources."""
from common import *

published = read(BASE)
old, new = (read(HERE / role / 'arm/arm.json') for role in ('baseline', 'candidate'))
assert new['host']['sha256'] == old['host']['sha256']
report = {}
for name in old['inventory']['cases']:
    report[name] = {}
    for form in ('original', 'decoded'):
        before = old['inventory']['cases'][name][form]
        after = new['inventory']['cases'][name][form]
        pinned = published['inventory']['cases'][name][form]
        assert before['object']['sha256'] == pinned['object']['sha256']
        for key in ('source_sha256','packets_sha256','runtime_sha256','qualified'):
            assert before[key] == after[key], (name, form, key)
        before_whole, after_whole, published_whole = (
            arm['boundary_workers']['cases'][name][form]['whole'] for arm in (old, new, published))
        assert before_whole['actual'] == after_whole['actual'] == published_whole['actual']
        assert before_whole['sha256'] == published_whole['sha256']
        assert before['worker']['sha256'] == pinned['worker']['sha256']
        report[name][form] = {
            'published': pinned['object']['sha256'],
            'candidate': after['object']['sha256'],
            'before_entry': before['worker']['sha256'], 'after_entry': after['worker']['sha256'],
            'before_whole': before_whole['sha256'], 'after_whole': after_whole['sha256'],
            'liveout': after_whole['actual']['liveout_sha256'],
        }
        if name == 'atax':
            assert report[name][form]['published'] != report[name][form]['candidate']
        else:
            for a, b in (('published','candidate'),('before_entry','after_entry'),('before_whole','after_whole')):
                assert report[name][form][a] == report[name][form][b], (name, form, a, b)
write(HERE / 'focused-scope.json', report)
print('Verified exact actors and values in both forms for', ', '.join(report))
