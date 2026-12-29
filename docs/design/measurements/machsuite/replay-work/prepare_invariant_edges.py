from pathlib import Path
import re
def read(stem):return Path(stem+'.py').read_text()
def put(stem,s):Path(stem+'.py').write_text(s)
s=read('audit_masked_window_edges')
s=s.replace("narrow=role=='B' or size!='small'","narrow=True")
s=s.replace("(role=='B' or size!='small') and name", "name")
s=s.replace("use_mask=narrow and role=='B'","use_mask=narrow")
s=s.replace("        result[case]=dict",'''        assert active["A"]["raw_copy_cells"]==active["B"]["raw_copy_cells"]
        assert active["A"]["output_cells_written"]==active["B"]["output_cells_written"]
        assert active["A"]["packed_write_bytes"]==active["B"]["packed_write_bytes"]
        assert active["A"]["packed_read_bytes"]==active["B"]["packed_read_bytes"]
        assert active["B"]["instructions"]<active["A"]["instructions"]
        assert loops["A"]["ops"]["bsl.16b"] and not loops["B"]["ops"].get("bsl.16b",0)
        result[case]=dict''')
s=s.replace("'wide edge reads removed',len(blended),'output stores removed',active['A']['output_cells_written']-active['B']['output_cells_written']","'copied lanes via coefficient identity',len(blended)")
s=s.replace('''        if kind in ('bsl','bif','bit'):''','''        if op=='and.16b':
            self.save(args[0],self.raw(args[1]) & self.raw(args[2]))
        elif op=='bic.16b':
            self.save(args[0],self.raw(args[1]) & ~self.raw(args[2]))
        elif kind in ('bsl','bif','bit'):''')
s=s.replace("symbol,aa=leaf(paths['A']); bb=disassemble(paths['B'],symbol)", "symbol,_=leaf(paths['A']); aa,bb=[disassemble(paths[key],symbol) for key in 'AB']")
put('audit_invariant_edges',s)
s=read('verify_masked_window_edges').replace('edge_shift < 0 or','edge_shift != 0 or')
s=s.replace('for kind in 0..12','for kind in 0..16').replace('            _ => {}','''            12 => coeff=[0,-1],
            13 => coeff=[-bound,bound],
            14 => coeff=[bound+1,0],
            15 => { coeff=[-1,1]; input.fill(-bound); },
            _ => {}''')
s=s.replace('splitlines()) == 12','splitlines()) == 16').replace('checks=12','checks=16').replace('== 1008','== 1344')
put('verify_invariant_edges',s)
s=read('plan_masked_window_edges')
s=re.sub(r'         hypothesis=.*', '''         hypothesis="Hoist edge selection into invariant coefficient broadcasts after proving the root is a copy on every excluded lane. Preserve I16 input bounds, all I32 product and sum checks, exact fallback and memory lifetimes. Count mask selections inside and outside the loop.",''',s)
s=s.replace('==1008','==1344')
put("plan_invariant_edges",s)
s=read('run_masked_window_edges').replace('stem = "masked-window-edges"','stem = "invariant-edges"')
s=s.replace('''        *(("grouped_guards_require_each_member_and_each_origin_to_agree",) if parent=="direct-neighbor-groups" else ()) ,''','''        "four_selections_stay_inside_their_own_slices",
        "edge_identities_cover_the_complete_expression_and_shared_weights",
        *(("origin_memo_preserves_every_pending_lane_and_expires_at_the_last",) if parent in ("consecutive-origins","ready-high-cursors") else ()) ,''')
s=s.replace('6+int(parent=="direct-neighbor-groups")','8+int(parent in ("consecutive-origins","ready-high-cursors"))').replace("audit_masked_window_edges.py","audit_invariant_edges.py")
put('run_invariant_edges',s)
for op in ('select','report'):
 s=read(op+'_masked_window_edges')
 s=s.replace('6 + int(Path(stem+"-parent").read_text().strip()=="direct-neighbor-groups")','8 + int(Path(stem+"-parent").read_text().strip() in ("consecutive-origins","ready-high-cursors"))')
 s=s.replace('==1008','==1344').replace('== 1008','== 1344').replace("1,008","1,344")
 s=s.replace('row["counts"]["B"]["raw_copy_cells"] < row["counts"]["A"]["raw_copy_cells"]','''row["counts"]["B"]["raw_copy_cells"] == row["counts"]["A"]["raw_copy_cells"]
           and row["counts"]["B"]["instructions"] < row["counts"]["A"]["instructions"]
           and not row["arithmetic"]["B"]["ops"].get("bsl.16b",0)''')
 if op=='report':
  s=s.replace('Path(stem+"-tests-concurrent.log"), Path(stem+"-isolated.log"),','Path("prepare_invariant_edges.py"),')
  s=re.sub('    "When an edge copies.*', '''    "Constant coefficient vectors can select the exact copied edge without a conditional blend after every row operation. A proof over the whole expression checks that the replacement coefficients are in the verified range and that their product and sum reduce to the copied cell on excluded lanes. The original coefficients occupy every interior lane.",''',s)
  s=s.replace('Selecting shifted edge copies in the full row','Selecting copied cells through loop-invariant coefficient vectors')
  s=s.replace('Separate edge reads removed','Edge lanes handled by fixed coefficients')
  for mod in ['plan','run','audit','verify','edit','format','select']:
   s=s.replace(mod+'_masked_window_edges.py',mod+'_invariant_edges.py')
 put(op+'_invariant_edges',s)
