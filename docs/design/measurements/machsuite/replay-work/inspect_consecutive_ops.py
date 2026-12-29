from attribute_window import decode,loops
from audit_shared_right_lane_products import disassemble
from pathlib import Path
import sys
for f in sorted(Path(sys.argv[1]+'-probe-objects').glob('md-grid/*/entry.o')):
 code=decode(disassemble(f))
 for width in (1,2):
  lo,hi,ops=min(((l,h,hist) for l,h,hist in loops(code) if hist['fdiv.2d']==width and hist['fcmeq.2d']==width and hist['fadd.2d']==5*width),key=lambda x:x[1]-x[0])
  print(f.parent.name,width,sum(ops.values()),ops)
  print([(op,args) for i in range(lo,hi+4,4) for op,args in [code[i]] if op.startswith(('ld','st')) or '[sp' in args])
