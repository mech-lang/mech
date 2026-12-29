"""Ensure the two-pack variant retains the measured code and restores the others."""
from pathlib import Path
from recover_workers import digest, read, write

root = Path("paired-halfword-window-stores-probe-objects")
earlier = Path("paired-widened-window-stores-probe-objects")
base = Path("bulk-zero-affine-fill-qualified")
inventory = read(root/"results.json")
assert len(inventory)==30
kept = []
restored = []
for case, item in inventory.items():
    prior = digest(base/case/"original/entry.o")
    reached = digest(root/case/"entry.o")
    broad = digest(earlier/case/"entry.o")
    assert item["sha256"]==reached
    if case.startswith("stencil2d/"):
        assert reached==broad and reached!=prior and item["changed"],case
        kept.append(case)
    else:
        assert reached==prior and not item["changed"],case
        if reached!=broad:
            restored.append(case)
assert len(kept)==len(restored)==3 and all(case.startswith("stencil3d/") for case in restored)
write(root/"scope.json",dict(kept=kept,restored=restored,total=len(inventory)))
print("retained exact emitted two-pack objects",kept)
print("restored exact singleton objects",restored)
print("all 27 other optimization objects match the accepted compiler")
