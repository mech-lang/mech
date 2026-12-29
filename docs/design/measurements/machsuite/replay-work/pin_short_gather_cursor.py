"""Keep the already advanced cursor live in the equality check."""
from pathlib import Path

kernel = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
text = kernel.read_text()
old = "        let cursor = if shorten { next } else { out };\n"
new = """        let cursor = if shorten {
            b.func.preserve_value_placement(next);
            next
        } else {
            out
        };
"""
assert text.count(old) == 1
kernel.write_text(text.replace(old, new))
