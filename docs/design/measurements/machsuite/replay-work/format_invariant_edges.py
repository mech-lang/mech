from pathlib import Path
from difflib import SequenceMatcher
import subprocess
for name in ('proof','kernel'):
 p=Path('invariant-edges-'+name+'.rs')
 subprocess.run(['rustfmt','--edition','2024',p],check=True)
 old=Path('masked-window-edges-'+name+'.rs').read_text().splitlines(True)
 new=p.read_text().splitlines(True)
 zones={'proof':[(56,60),(1451,1455)],'kernel':[(314,317),(391,395),(413,415),(439,441),(502,504),(628,630),(957,960),(976,982),(1065,1068)]}[name]
 out=[]
 for tag,a,b,i,j in SequenceMatcher(None,old,new,autojunk=False).get_opcodes():
  if tag=='equal' or any(lo<=a<=hi for lo,hi in zones):out.extend(new[i:j])
  else:out.extend(old[a:b])
 p.write_text(''.join(out))
