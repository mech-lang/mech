from pathlib import Path
from recover_workers import read,write
from subprocess import run
import sys
base,stem=sys.argv[1:]
out=Path(stem+'-memo-direct')
out.mkdir()
records={}
for kind in ('paired','packed'):
 run(['python3',('verify_intervals_packed.py' if kind=='packed' else 'verify_overlapping_paired.py'),base,stem],check=True)
 facts=read(Path(stem+'-memo-'+kind+'/results.json'))
 for form,record in facts.items():
  assert record['before']['outcomes']==record['after']['outcomes']
  assert record['before']['cases']==record['after']['cases']==128
  records[kind+'/'+form]=record
assert len(records)==4
write(out/'results.json',records)
