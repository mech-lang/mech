"""Compare streamed and ordinary SIMD turns from one canonical source artifact."""
import ctypes as ct
import json
import subprocess
import sys
import tempfile
from pathlib import Path

SOURCE = """+> math
~total := [1.0 2.0 3.0]
x := X<[f64]:1,3>
scale := factor<f64>
y := Y<[f64]:1,3>
total += x * scale + y
total
"""


def main(driver):
    with tempfile.TemporaryDirectory() as directory:
        tmp = Path(directory)
        source = tmp / "source.mec"
        source.write_text(SOURCE)
        stream, fixed = tmp / "stream.o", tmp / "fixed.o"
        for profile in ("strict", "fast"):
            def compile_source(output, *inputs):
                return subprocess.run([driver, source, output, profile, *inputs],
                                      capture_output=True, text=True)

            for selection in (("X", "X"), ("unknown",)):
                rejected = compile_source(tmp / "reject.o", *selection)
                assert rejected.returncode and "streamed input" in rejected.stderr, rejected
            normal = compile_source(fixed)
            advanced = compile_source(stream, "Y", "X")
            normal.check_returncode()
            advanced.check_returncode()
            meta = json.loads(advanced.stdout)
            assert meta["states"] == [[0, 3]]
            assert meta["inputs"] == [["X", 3, 1, 3], ["factor", 6, 1, 1], ["Y", 7, 1, 3]]
            assert meta["state"] == json.loads(normal.stdout)["state"]
            # Link the actual native objects, using only a generic pow import.
            support = tmp / "imports.c"
            support.write_text("#include <math.h>\ndouble mech_fused_pow(double x,double y){return pow(x,y);}\n")
            lib = tmp / (profile + ".so")
            subprocess.run(["cc", "-shared", "-fPIC", fixed, stream, support, "-lm", "-o", lib], check=True)
            obj = ct.CDLL(str(lib))
            ptr = ct.POINTER(ct.c_double)
            obj.mech_turns.argtypes = [ptr, ct.c_size_t]
            obj.mech_turns.restype = ct.c_int
            obj.mech_stream.argtypes = [ptr, ct.c_size_t, ptr, ct.c_size_t]
            obj.mech_stream.restype = ct.c_int
            Frame = ct.c_double * 10
            start = Frame(*meta["state"])
            start[6] = -2.0
            data = (ct.c_double * 18)(*range(18))
            expected = Frame(*start)
            for j in range(3):
                expected[3:6] = data[6*j:6*j+3]
                expected[7:10] = data[6*j+3:6*j+6]
                assert obj.mech_turns(expected, 1) == 0
            actual = Frame(*start)
            for n, length, status in [(0, 0, 0), (3, 17, 1), (2, 18, 1), (2**63, 0, 1)]:
                assert obj.mech_stream(actual, n, data, length) == status
                assert bytes(actual) == bytes(start)
            assert obj.mech_stream(actual, 3, data, 18) == 0
            assert actual[:3] == expected[:3] == [-8.0, -10.0, -12.0]
            assert actual[3:] == start[3:]
            assert list(data) == list(range(18))
            # A later cancellation cannot hide a failed multiply. A fault
            # on the second turn must not commit the first turn either.
            actual = Frame(*start)
            data[6], data[9] = -1e308, -1e308
            assert obj.mech_stream(actual, 3, data, 18) == 2
            assert bytes(actual) == bytes(start)
            actual[3], actual[7] = -1e308, -1e308
            before = bytes(actual)
            assert obj.mech_turns(actual, 1) == 2 and bytes(actual) == before
            print(profile, "stream matches three ordinary turns")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable Python assertions to validate the stream")
    main(sys.argv[1])
