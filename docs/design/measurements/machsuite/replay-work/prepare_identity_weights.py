from pathlib import Path
import sys,re
for action in ('audit','plan','run','select','report','verify'):
 s=Path(action+'_paired_window_rows.py').read_text()
 if action=='report':
  s=s[:s.index('crosscheck =')]+s[s.index('hashes = {'):]
  s=s.replace('Two rows per iteration in signed integer windows','Preselect broadcast weights at complete-row borders')
  s=re.sub('    "Even heights[^"]+",','    "A weighted sum of two products can preserve its edge input by substituting one and zero in independent broadcast slots on the border only. Literal constants are unchanged. The row body retains ordered arithmetic and uses preselected weights instead of widening and selecting each output edge.",',s)
  s=s.replace('Arithmetic loop iterations','Edge-only widenings').replace("delta('row_iterations')","delta('edge_widens')")
  s=s.replace('hashes = {','''files.extend([Path("identity-weights-kernel.rs"),Path("profile_complete_row_zones.py"),
    Path("profile_current_stencil3d.py"),Path("carried-window-rows-window-profile/zones.json"),
    Path("carried-window-rows-window-profile/results.json"),Path("paired-window-rows-proof/emitted.json")])
hashes = {''')
 if action=='verify':
  s=s.replace('or edge_shift < 0 or dimensions[0] % 8 or (bounds[1][1]-bounds[1][0])%2','or edge_shift != 0 or dimensions[0] % 8')
 if action=='audit':
  s=s.replace("elif kind in ('bsl','bif','bit'):","""elif op == 'and.16b':
            self.save(args[0], self.raw(args[1]) & self.raw(args[2]))
        elif kind in ('bsl','bif','bit'):""")
  s=s.replace("assert a['row_iterations']==(h-2)*(z-2) and 2*b['row_iterations']==a['row_iterations']","""assert b['row_iterations']==a['row_iterations']
        for k in (a,b):
            k['edge_widens']=sum(k['ops'].get(op,0) for op in ('sshll.4s','sshll2.4s'))
            k['selects']=sum(k['ops'].get(op,0) for op in ('bsl.16b','bit.16b','bif.16b'))
        assert a['edge_widens']==2*(h-2)*(z-2) and b['edge_widens']==0,(case,a['edge_widens'],b['edge_widens'])
        assert b['selects']<a['selects']
        assert b['instructions']<a['instructions']
        assert loops['B']['stack_operands']==0,loops['B']""")
 if action=='plan':
  s=s.replace('Backedges for two proved complete rows replace both carried rows at once. Remove the intervening loop control and register rotation. Keep shifts, products, addresses and output writes unchanged.', 'Use the product weights to select border lanes before entering a complete-row loop. Remove repeated edge widenings and vector selections. Verify the same ordered additions and multiplications, the same input traffic, checked recovery and output bytes.')
 if action=='select':
  s=s.replace('2*row["counts"]["B"]["row_iterations"] == row["counts"]["A"]["row_iterations"]','row["counts"]["B"]["edge_widens"] == 0 < row["counts"]["A"]["edge_widens"]')
 s=s.replace('paired-window-rows-reuse.rs','identity-weights-reuse.rs').replace('stem = "paired-window-rows"','stem = "identity-weights"').replace('_paired_window_rows.py','_identity_weights.py')
 s=s.replace('complete_row_pairs_end_at_the_last_proved_tap','border_identity_requires_independent_weights_and_the_requested_cell')
 compile(s,action,'exec')
 Path(action+'_identity_weights.py').write_text(s)
