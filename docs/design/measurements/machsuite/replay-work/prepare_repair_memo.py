from pathlib import Path
s=Path("verify_overlapping_packed.py").read_text().replace("assert grid['packed_neighbor_span_bytes']==6496","assert grid['packed_neighbor_span_bytes'] is None").replace("a['object']!=b['object']", "a['object']==b['object']")
Path("verify_repair_packed.py").write_text(s)
Path("check_repair_memo.py").write_text(Path("check_combo_memo.py").read_text().replace("verify_tail_packed.py","verify_repair_packed.py"))
