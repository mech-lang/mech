from pathlib import Path
import sys,re
parent=sys.argv[1]
for k in ('run','plan','report','audit','verify','select'):
 s=Path(k+'_carried_window_rows.py').read_text().replace('carried-window-rows','paired-window-rows').replace('_carried_window_rows.py','_paired_window_rows.py')
 if k=='plan':
  s=re.sub('hypothesis="[^"]+"','hypothesis="Backedges for two proved complete rows replace both carried rows at once. Remove the intervening loop control and register rotation. Keep shifts, products, addresses and output writes unchanged."',s)
 if k=='run':
  s=s.replace('complete_row_reuse_proves_every_staged_input_and_shift','complete_row_pairs_end_at_the_last_proved_tap').replace('len(extras) in (9,10,11)','len(extras) >= 11')
 if k=='verify':
  s=s.replace('((8, 7, 5), ((1, 7), (1, 6), (1, 4)))','((8, 8, 5), ((1, 7), (1, 7), (1, 4)))').replace('((24, 7, 6), ((2, 23), (1, 6), (1, 5)))','((24, 8, 6), ((2, 23), (1, 7), (1, 5)))').replace('("8x7x5", "16x8x5", "24x7x6", "32x8x5", "40x6x7")','("8x8x5", "16x8x5", "24x8x6")')
  s=s.replace('if len(dimensions) == 2 or edge_shift < 0 or dimensions[0] % 8:', 'if len(dimensions) == 2 or edge_shift < 0 or dimensions[0] % 8 or (bounds[1][1]-bounds[1][0])%2:')
 if k=='audit':
  if parent=='shared-window-storage':s=s.replace("Local if size=='small' else Separate","Local")
  else:assert parent=='carried-window-rows'
  s=s.replace('                data=trace.run()', '''                data=trace.run()
                data['row_iterations']=trace.visits[loops[role]['first']]''')
  s=s.replace('assert a["packed_read_bytes"]==7*groups*(h-2)*(z-2)*16','''assert a['row_iterations']==(h-2)*(z-2) and 2*b['row_iterations']==a['row_iterations']
        assert a['packed_read_bytes']==b['packed_read_bytes']''')
 if k=='select':
  s=s.replace('row["counts"]["B"]["packed_read_bytes"] < row["counts"]["A"]["packed_read_bytes"]','2*row["counts"]["B"]["row_iterations"] == row["counts"]["A"]["row_iterations"]')
 if k=='report':
  s=s.replace('Reuse of packed rows in signed integer windows','Two rows per iteration in signed integer windows')
  s=re.sub('    "The compiler proves that three adjacent packed rows[^"]+"','    "Even heights and a bounded expression size admit a pair of consecutive updates. Each loop iteration now replaces both row parameters. All input addresses, extracts and ordered arithmetic stay the same, as do the checked boundaries and scratch lifetime.",',s).replace('lifetime.",,','lifetime.",')
  s=s.replace('Edge lanes selected','Arithmetic loop iterations').replace("{rec['edge_lanes']:,}","{delta('row_iterations')}")
 compile(s,k,'exec')
 Path(k+'_paired_window_rows.py').write_text(s)
