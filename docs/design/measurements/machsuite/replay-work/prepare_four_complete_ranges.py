from pathlib import Path
def adapted(src):
    return Path(src).read_text().replace('register_spans.py','four_complete_ranges.py').replace('register-spans"','four-complete-ranges"').replace('16_320','21_120').replace('16,320','21,120')
s=adapted('run_register_spans.py').replace('parent = "block-sparse-continuations"', 'parent = Path(stem+"-parent").read_text().strip()')
s=s.replace('        "register_spans_preserve_reflection_and_each_inward_choice",','''        "register_spans_preserve_reflection_and_each_inward_choice",
        "four_selections_stay_inside_their_own_slices",
        *(("whole_row_lanes_cannot_overrun_inputs_or_the_reserved_bank",) if parent.startswith("masked-window-edges") else ()) ,''')
s=s.replace('==5','==6+int(parent.startswith("masked-window-edges"))').replace('== 5','== 6+int(parent.startswith("masked-window-edges"))')
Path('run_four_complete_ranges.py').write_text(s.replace('[runner, "--exact", *tests]', '[runner, "--test-threads=1", "--exact", *tests]'))
s=adapted('verify_register_span_alignment.py').replace("paired_load","first_selection").replace("first paired loads","first selection loop loads")
Path('verify_four_range_alignment.py').write_text(s)
s=adapted("select_masked_window_edges.py")
s=s.replace('Stencil 3D','Merge Sort').replace('stencil3d/','merge/').replace('row["counts"]["B"]["raw_copy_cells"] < row["counts"]["A"]["raw_copy_cells"]','''row["traffic"]["new_backedges"] * 2 == row["traffic"]["old_backedges"]
           and row["traffic"]["new_loop_instructions"] < row["traffic"]["old_loop_instructions"]''')
s=s.replace('sum(read(replay).values())==1832','sum(len(r) for r in read(replay).values())==48').replace('sum(row["checks"] for row in read(direct).values())==1008','sum(read(direct).values())==21120').replace('Path(stem+"-parent").read_text().strip()=="direct-neighbor-groups"','Path(stem+"-parent").read_text().strip().startswith("masked-window-edges")')
Path('select_four_complete_ranges.py').write_text(s)
s=adapted("report_register_spans.py")
s=s.replace('register-resident short spans','independent complete ranges').replace('== 5\n','== 6 + int(Path(stem+"-parent").read_text().strip().startswith("masked-window-edges"))\n')
s=s.replace('The compiler keeps the four source words of a short reflected range in registers. Each choice retains the unconsumed prefix or suffix, including ties. The observable mirrored scratch writes still occur. The wider paired loop retains its 16 instructions and the single loop retains nine.', 'Where four disjoint ranges fit, four independent cursor choices share the same progress update and loop branch. Each range retains the original order and tie treatment. The compiler still writes the complete mirrored scratch and resumes ordinary execution at the first incomplete range.')
s=s.replace('the wider paired loop','the first load in the main selection loop').replace('"The 636 focused tests,', '''f"The {631+Path(stem+'-proof-test.log').read_text().count('1 passed; 0 failed;')} focused tests,''').replace('Keeping reflected short spans in registers','Grouping independent selections across complete disjoint ranges')
a=s.index('lines.extend(("", "## Four-cell pass"')
b=s.index('lines += ["", "## Primary',a)
s=s[:a]+'''lines.extend(("", "## Multi-range selection loop", "",
              "The table counts the instructions and progress branches of the reached wide selection iterations. Mirror copies, admission, tail ranges, and both shorter passes are outside these counts. Every selected output still reads its two ends and stores one word.", "",
              "| Case | Affected cells | Branches before → after | Loop instructions before → after |",
              "| --- | ---: | ---: | ---: |"))
for case in cases:
    t=census[case]["traffic"]
    lines.append(f"| {case} | {t['cells']:,} | {t['old_backedges']:,} → {t['new_backedges']:,} | {t['old_loop_instructions']:,} → {t['new_loop_instructions']:,} |")
''' +s[b:]
s=s.replace("verify_unit_pairs.py","verify_four_complete_ranges.py").replace("verify_register_span_alignment.py","verify_four_range_alignment.py").replace("block-sparse-continuations-merge-profile", "register-spans-merge-profile").replace("four-cell-census","four-range-census").replace('measure_merge_four_complete_ranges.py','measure_four_complete_ranges.py')
s=s.replace('    report, tests, replay, direct,','    report, tests, replay, direct, Path("prepare_four_complete_ranges.py"), Path("plan_four_complete_ranges.py"), Path(stem+"-parent"), Path("profile_merge_call_parts.py"), Path("register-spans-merge-call-parts/profile.json"),')
Path("report_four_complete_ranges.py").write_text(s)
