from pathlib import Path
import subprocess
for unit in ('kernel','reuse'):
 filename='identity-weights-'+unit+'.rs'
 src=Path(filename).read_text()
 if unit=='reuse':
  line='        if valid.contains(&first) && valid.contains(&(first + 7)) {'
  assert src.count(line)==1
  src=src.replace(line,'''        // Specialize a single border. Interior vectors need no mask,
        // and a vector spanning both borders keeps the compact blend.
        if valid.contains(&first) == valid.contains(&(first + 7)) {''')
 dst=Path('one-border-weights-'+unit+'.rs')
 dst.write_text(src)
 Path('before-one-border-weights-'+unit+'.rs').write_bytes(Path('before-'+filename).read_bytes())
 subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(dst)],check=True)
