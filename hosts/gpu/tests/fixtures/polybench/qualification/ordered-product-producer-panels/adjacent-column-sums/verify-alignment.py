"""Verify the emitted arithmetic in each worker and its executable-page span."""
import hashlib
import re
import runpy

from common import HERE, read, subprocess, write

symbol = "mech_compact_f64_products_register_rows"
probe = runpy.run_path(HERE / "count-native.py")
page = int(subprocess.check_output(["getconf", "PAGESIZE"], text=True))
roots = {"two columns": HERE.parent / "register-product-chain-hot-first", "four columns": HERE}
cases = {}
for label, root in roots.items():
    cases[label] = {}
    for form in ("original", "decoded"):
        stage = root / "qualified/entry/2mm" / form
        obj = stage / "entry.o"
        metadata = read(stage / "entry.metadata.json")
        math = metadata["automatic_matrix_storage"]["register_product_chain"]["arithmetic"]
        size = math["code_bytes"]
        object_start = probe["MACH"]["symbol"](HERE, obj, symbol)
        # In Mach-O Objects, the file offset of the zero-addressed __text
        # section is recorded by the segment command as in linked workers.
        image = obj.read_bytes()
        offset = probe["fileoffset"](image, object_start)
        arithmetic = image[offset:offset + size]
        assert len(arithmetic) == size
        alignment = max(4096, 1 << (size - 1).bit_length())
        assert alignment <= page
        boundaries = {}
        for boundary, worker in (
            ("entry", stage / "worker"),
            ("whole", root / "qualified/arm/whole/arm/2mm" / form / "worker"),
        ):
            symbols = subprocess.check_output(["nm", "-n", worker], text=True)
            address = int(re.search(rf"(?m)^([0-9a-f]+) [a-zA-Z] _{symbol}$", symbols)[1], 16)
            image = worker.read_bytes()
            offset = probe["fileoffset"](image, address)
            assert image[offset:offset + size] == arithmetic
            confined = address // page == (address + size - 1) // page
            assert address % alignment == 0 and confined
            boundaries[boundary] = {
                "function_address": hex(address),
                "one_executable_page": confined,
            }
        cases[label][form] = {
            "arithmetic_sha256": hashlib.sha256(arithmetic).hexdigest(),
            "bytes": size,
            "alignment_bytes": alignment,
            "boundaries": boundaries,
        }
write(HERE / "placement.json", {"page_bytes": page, "cases": cases})
print("Arithmetic bytes and executable-page spans verified for original and decoded workers.")
