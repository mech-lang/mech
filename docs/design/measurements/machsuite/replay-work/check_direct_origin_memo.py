from pathlib import Path
from recover_workers import read,write
from subprocess import run
import sys
base,stem=sys.argv[1:]
out=Path(stem+'-memo-direct')
out.mkdir(exist_ok=True)
records={}
for kind in ('paired','packed'):
 if kind=='packed':run(['python3','verify_direct_origin_packed.py',base,stem],check=True)
 facts=read(Path(stem+'-memo-'+('preserved' if kind=='packed' else kind)+'/results.json'))
 for form,record in facts.items():
  assert record['before']['outcomes']==record['after']['outcomes']
  assert record['before']['cases']==record['after']['cases']==128
  assert (record['before']['object']==record['after']['object'])==(kind=='packed')
  records[kind+'/'+form]=record
assert len(records)==4
write(out/'results.json',records)
