from pathlib import Path
from difflib import SequenceMatcher
import subprocess
from edit_masked_window_edges import src
for name in ('proof','kernel'):
 p=Path('masked-window-edges-'+name+'.rs')
 subprocess.run(['rustfmt','--edition','2024',p],check=True)
 old=(src/(name+'.rs')).read_text().splitlines(True)
 new=p.read_text().splitlines(True)
 zones={'proof':[(916,990),(1349,1352)],'kernel':[(618,625),(890,912)]}[name]
 out=[]
 for tag,a,b,i,j in SequenceMatcher(None,old,new,autojunk=False).get_opcodes():
  if tag=='equal' or any(lo<=a<=hi for lo,hi in zones):out.extend(new[i:j])
  else:out.extend(old[a:b])
 p.write_text(''.join(out))
