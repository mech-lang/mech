from recover_workers import read,write
from pathlib import Path
import subprocess,sys
out=Path(sys.argv[3])
all_results={}
for form in ('map','group'):
    subprocess.run(['python3', 'verify_packed_'+form+'.py', *sys.argv[1:]],check=True)
    all_results.update({form+'/'+k:r for k,r in read(out/(form+'-results.json')).items()})
assert len(all_results)==40
assert sum(row['comparisons'] for row in all_results.values())==16920
write(out/'results.json',all_results)
