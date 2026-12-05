"""Audit the prepared entries before attributing a change to finalization."""
from runpy import run_path
from common import *

compare=run_path(str(HERE/'verify-baseline-relink.py'))['compare']
a,b=(read(HERE/f'full-{name}'/'arm/arm.json') for name in ('baseline','candidate'))
records={}
for name in ('bicg','mvt'):
    for form in ('original','decoded'):
        old,new=(arm['inventory']['cases'][name][form] for arm in (a,b))
        assert old['link']==new['link'],(name,form)
        assert 'compact-native-terminal-pair' not in str(new['link'])
        paths=[valid(entry['worker']) for entry in (old,new)]
        record=compare(*paths)
        code='__TEXT/__text'
        assert record['previous']['loaded_sections'][code]==record['current']['loaded_sections'][code],(name,form,record['changed'])
        records[f'{name}/{form}']=record
        print(name,form,'prepared binaries identical' if record['previous']['file']==record['current']['file'] else
              'matched prepared instructions, changed '+','.join(sorted(record['changed'])))
write(HERE/'prepared-identity.json',records)
