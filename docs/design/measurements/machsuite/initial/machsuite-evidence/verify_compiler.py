"""Compare emitted F64 control objects to the archived compiler."""
from qualify_mech import ARCHIVED, ARCHIVED_SHA, FROZEN, ROOT, digest, record, save

ARCHIVE = ROOT / "compiler-controls"
ARCHIVE.mkdir(exist_ok=True)
prior = FROZEN / "hosts/gpu/tests/fixtures/polybench"
accepted = ROOT.parent / "mech-polybench-inlined-placement/all-entry"
adapter = ROOT / "frozen-target/release/examples/machsuite_input_adapter"
assert digest(ARCHIVED) == ARCHIVED_SHA
checks = {}
for name in ["doitgen", "jacobi-1d"]:
    files = accepted/name/"original"
    result = {}
    for label, compiler in [("archived", ARCHIVED), ("typed", adapter)]:
        obj = f"{name}-{label}.o"
        args = [str(compiler), str(prior/f"{name}.mec"), str(files/"inputs.json"), "0", "emit-compact="+obj]
        code, output, stderr = record(args, ARCHIVE, f"{name}-{label}")
        if code:
            raise RuntimeError((name, label, code, output[-600:], stderr[-600:]))
        result[label] = digest(ARCHIVE/obj)
    result["accepted_object"] = digest(files/"entry.o")
    result["same_bytes_as_archived"] = result["archived"] == result["typed"]
    result["same_bytes_as_accepted"] = result["accepted_object"] == result["typed"]
    checks[name] = result
    print(name, "typed matches archived", result["same_bytes_as_archived"],
          "typed matches accepted", result["same_bytes_as_accepted"], flush=True)
save(ROOT/"compiler-controls.json",checks)
