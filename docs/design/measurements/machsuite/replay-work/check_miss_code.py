from pathlib import Path
from attribute_window import decode,loops
from audit_shared_right_lane_products import disassemble
from count_miss_intervals import trace
from census_origin_transitions import path
import sys
s=sys.argv[1]
for n in ('small','stock','large'):
 p=Path(s+'-probe-objects/md-grid/'+n+'/entry.o')
 code=decode(disassemble(p))
 for w in (1,2):
  a,b,c=min((r for r in loops(code) if r[2]['fdiv.2d']==w and r[2]['fcmeq.2d']==w and r[2]['fadd.2d']==5*w), key=lambda v:v[1]-v[0])
  print(n,w,hex(a),sum(c.values()),[(op,args)for i in range(a,b+4,4) for op,args in [code[i]] if op.startswith(('ld','st')) or '[sp'in args])
 try:print(n,trace(code,'md-grid/'+n))
 except Exception as e: print(type(e),e)
 try:print('continue',path(code)['vector_stack_bytes'])
 except Exception as e:print(type(e),e)
