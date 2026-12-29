from pathlib import Path
import re
for kind in ('report','plan','run','select'):
 s=Path(kind+'_ready_high_cursors.py').read_text().replace('ready-high-cursors','equal-copy-spans').replace('_ready_high_cursors.py','_equal_copy_spans.py')
 if kind=='run':
  i=s.index('    for test in (');j=s.index('        subprocess.run([runner, test]',i)
  s=s[:i]+'''    extras = re.findall(r"^test (\\S+) \\.\\.\\. ok$", Path(parent+"-proof-test.log").read_text(),re.M)
    assert len(extras) in (8,9) and len(extras)==len(set(extras))
    for test in [*extras, "equal_halves_preserve_odd_and_even_ends"]:
'''+s[j:]
  s=s.replace('==8\n','==len(extras)+1\n')
 else:
  s=s.replace('== 8\n','== 1 + Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text().count("1 passed; 0 failed;")\n')
 s=s.replace('row["traffic"]["old_dependent_subtractions"] > 0','row["traffic"]["old_instructions"] > row["traffic"]["new_instructions"]').replace('row["traffic"]["new_dependent_subtractions"] == 0','row["traffic"]["before_pairs"] == 2*row["traffic"]["after_pairs"]')
 if kind=='plan':
  s=s.replace('four-complete-ranges-proof/emitted.json','consecutive-origins-merge-profile/copy-schedule.json')
  s=re.sub('hypothesis="[^"]+"','hypothesis="Group equal-length forward and reflected private copies under one offset and loop test. Keep the exact ordered selection, both scratch halves and any odd cell. Audit the number of branches and reached instructions in the paired copy bodies."',s)
 if kind=='report':
  s=s.replace("Preparing the preceding address before selection","Sharing loop control across two equal-length copies")
  s=re.sub('The compiler computes the previous high address[^"]+','For admitted forward and reflected halves, one byte offset controls both copies and an odd final cell stays in bounds on each side. The first two short widths, unproved spans, ordered comparisons, source fees and both observable banks are preserved.',s)
  s=s.replace('Path("register-spans-merge-profile/four-range-census.json"),','Path("consecutive-origins-merge-profile/copy-schedule.json"), Path("profile_equal_copy_spans.py"),')
  s=s.replace('register-spans-merge-profile/','consecutive-origins-merge-profile/').replace('Path("profile_merge_call_parts.py"), Path("register-spans-merge-call-parts/profile.json"),','Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log"),')
  i=s.index('lines.extend(("", "## Load dependency"')
  j=s.index('lines += ["", "## Primary',i)
  s=s[:i]+'''lines.extend(("", "## Copy loop work", "",
              "Each pair of consecutive words is still copied exactly once. The table counts the forward and reflected loop bodies together, excluding the setup, scalar tails and selection loop. Every complete copy in the measured fixtures has even width. Direct checks also cover odd widths.", "",
              "| Case | Copied cells | Loop iterations | Reached instructions |", "| --- | ---: | ---: | ---: |"))
for case in cases:
    t=census[case]["traffic"]
    lines.append(f"| {case} | {t['cells']:,} | {t['before_pairs']:,} → {t['after_pairs']:,} | {t['old_instructions']:,} → {t['new_instructions']:,} |")
'''+s[j:]
 compile(s,kind,'exec')
 Path(kind+'_equal_copy_spans.py').write_text(s)
