from pathlib import Path
import re
for name in ('run', 'plan','report','select'):
    f=Path(name+'_four_complete_ranges.py')
    s=f.read_text()
    for which in ('plan','run','audit','select','edit','prepare'):
        s=s.replace(which+'_four_complete_ranges.py',which+'_ready_high_cursors.py')
    s=s.replace('stem = "four-complete-ranges"','stem = "ready-high-cursors"')
    s=s.replace('*(("whole_row_lanes_cannot_overrun_inputs_or_the_reserved_bank",) if parent.startswith("masked-window-edges") else ()) ,','"whole_row_lanes_cannot_overrun_inputs_or_the_reserved_bank",\n        "origin_memo_preserves_every_pending_lane_and_expires_at_the_last",')
    s=s.replace('6+int(parent.startswith("masked-window-edges"))','8')
    s=s.replace('6 + int(Path(stem+"-parent").read_text().strip().startswith("masked-window-edges"))','8')
    s=s.replace('row["traffic"]["new_backedges"] * 2 == row["traffic"]["old_backedges"]','row["traffic"]["old_dependent_subtractions"] > 0').replace('row["traffic"]["new_loop_instructions"] < row["traffic"]["old_loop_instructions"]','row["traffic"]["new_dependent_subtractions"] == 0')
    if name=='plan':
        s=s.replace('register-spans-merge-profile/four-range-census.json','four-complete-ranges-proof/emitted.json')
        s=re.sub('hypothesis="[^"]+"','hypothesis="Instead of subtracting a conditional offset after the choice, prepare the preceding address before selection and choose it alongside the value. Remove one instruction from the serial next-load dependency for each proved cell. Preserve memory traffic, comparison, ties, bounds and cursor advancement."',s)
        s=s.replace('dominant selection loop (two to four ranges)','dominant four-range selection loop')
    if name=='report':
        s=s.replace('Grouping independent selections across complete disjoint ranges','Preparing the preceding address before selection').replace('Paired loop matched','Four-range loop matched')
        s=re.sub('Where four disjoint ranges fit,[^"]+','The compiler computes the previous high address independently of the two loads. One comparison chooses both the next cursor and the current value. This preserves the original tie order, all cells read and written, and the partial-range fallback.',s)
        i=s.index('lines.extend(("", "## Multi-range selection loop"')
        j=s.index('lines += ["", "## Primary',i)
        s=s[:i]+'''lines.extend(("", "## Load dependency", "",
              "The high cursor previously depended on a comparison, a select and then a subtraction. The subtraction can now issue before selection. Both versions perform the same number of subtractions and read both endpoints on each step.", "",
              "| Case | Selected cells | Subtractions after selection |", "| --- | ---: | ---: |"))
for case in cases:
    t=census[case]["traffic"]
    lines.append(f"| {case} | {t['cells']:,} | {t['old_dependent_subtractions']:,} → {t['new_dependent_subtractions']:,} |")
'''+s[j:]
        s=s.replace('Path("measure_four_complete_ranges.py"),', 'Path("four-complete-ranges-proof/emitted.json"),')
    compile(s,name,'exec')
    Path(name+'_ready_high_cursors.py').write_text(s)
