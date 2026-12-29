from pathlib import Path
import re
for k in ('run','audit','plan','verify','select','report'):
 base='weighted_halfwords' if k=='run' else 'masked_window_edges'
 s=Path(k+'_'+base+'.py').read_text().replace(base.replace('_','-'),'carried-window-rows').replace(k+'_'+base+'.py',k+'_carried_window_rows.py')
 for word in ('run','plan','report','audit','verify','edit','select'):
  s=s.replace(' '+word+'_'+base+'.py',' '+word+'_carried_window_rows.py').replace('"'+word+'_'+base+'.py','"'+word+'_carried_window_rows.py')
 if k=='run':
  s=s.replace('len(extras)==9','len(extras) in (9,10,11)').replace('==10\nfor suffix','==len(extras)+1\nfor suffix').replace('tighter_input_limits_apply_to_every_packed_group_and_tail','complete_row_reuse_proves_every_staged_input_and_shift')
 if k=='audit':
  s=s.replace('        if kind in (\'bsl\',','''        if op=='ext.16b':
            d,a,b,off=args
            bits=int(off.lstrip('#'),0)*8
            assert 0<=bits<128
            self.save(d,((self.raw(a)|(self.raw(b)<<128))>>bits)&((1<<128)-1))
        elif kind in ('bsl',''')
  s=s.replace("role=='B' or size!='small'","True").replace("use_mask=narrow and role=='B'","use_mask=narrow")
  s=s.replace("        result[case]=dict(symbol=symbol",'''        a,b=active["A"],active["B"]
        assert a["packed_write_bytes"]==b["packed_write_bytes"]
        assert a["raw_copy_cells"]==b["raw_copy_cells"]
        assert a["output_cells_written"]==b["output_cells_written"]==len(grid)
        groups=w//8
        assert a["packed_read_bytes"]==7*groups*(h-2)*(z-2)*16
        assert b["packed_read_bytes"]==groups*(2+3*(h-2))*(z-2)*16
        assert b["ops"]["ext.16b"]==2*groups*(h-2)*(z-2)
        assert all(a['ops'][op]==b['ops'][op] for op in ('smull.4s','smlal.4s','smull2.4s','smlal2.4s','add.8h'))
        result[case]=dict(symbol=symbol''')
  a=s.index(",'wide edge reads removed'")
  j=s.index(',flush=True)',a)
  s=s[:a]+""",'packed read bytes',a["packed_read_bytes"],b["packed_read_bytes"],"stack operands",loops["B"]["stack_operands"]"""+s[j:]
 if k=='plan':
  s=re.sub('hypothesis="[^"]+"','hypothesis="Read each adjoining packed source row once per slab. Reuse it for proved vertical taps and exact horizontal extracts. Preserve the checked scan, each multiplication, copied edges, and output storage."',s)
 if k in ('select','report'):
  s=re.sub('assert Path\\(stem \\+ "-proof-test.log"\\)[^\\n]+', '''assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 1 + Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text().count("1 passed; 0 failed;")''',s)
 if k=='select':
  s=s.replace('["raw_copy_cells"] < row["counts"]["A"]["raw_copy_cells"]','["packed_read_bytes"] < row["counts"]["A"]["packed_read_bytes"]')
 if k=='report':
  s=s.replace('Separate edge reads removed','Edge lanes selected').replace('Path(stem+"-tests-concurrent.log"), Path(stem+"-isolated.log")','Path("prepare_carried_window_rows.py"), Path("carried-window-rows-reuse.rs")').replace('Path("format_masked_window_edges.py"),','')
  s=s.replace('When an edge copies a value already read by the interior expression, a full vector row can select the original edge lanes after arithmetic. The proof covers each extra input cell, the footprint of each private bank, and the lifetime of any packed input in a result backing.', 'The compiler proves that three adjacent packed rows belong to one immutable input. Two are carried and one new row is loaded per step. Exact byte extracts replace shifted reads. The scan, copied edges, private storage, additions and ordered products stay the same. The replay checks all bytes at the signed guard endpoints as well as the original fixtures.').replace('Full-width edge selection in integer windows','Reuse of packed rows in signed integer windows')
 Path(k+'_carried_window_rows.py').write_text(s)

p=Path('audit_carried_window_rows.py')
p.write_text(p.read_text().replace("symbol,aa=leaf(paths['A']); bb=disassemble(paths['B'],symbol)","symbol,_=leaf(paths['A']); aa,bb=[disassemble(paths[k],symbol) for k in 'AB']"))

p=Path('report_carried_window_rows.py')
p.write_text(p.read_text().replace('Selecting shifted edge copies in the full row','Reuse of packed rows in signed integer windows').replace('Report full-width edge selection in integer windows','Report reuse of adjacent packed rows in signed windows'))
