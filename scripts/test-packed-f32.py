"""Exercise the standalone FP32 entries, including shape and purity rejections."""
import ctypes as ct
import json
import math
import subprocess
import sys
import tempfile
from pathlib import Path


def main(driver):
    if not __debug__:
        raise ValueError("checks require Python assertions")
    with tempfile.TemporaryDirectory() as work:
        work = Path(work)
        objects = []

        def emit(code, *options, reject=False):
            source = work / "source.mec"
            obj = work / f"kernel-{len(objects)}.o"
            source.write_text(code + "\n")
            result = subprocess.run([driver, source, obj, *options], text=True, capture_output=True)
            if reject:
                assert result.returncode != 0 and not obj.exists(), code
                return
            assert result.returncode == 0, result.stderr
            objects.append(obj)
            return json.loads(result.stdout)

        for source in ("x<[f32]:4,3> + y<[f32]:4,3>", "x<[f32]:3,2> ** y<[f32]:2,4>",
                       "x<[f32]:4,3> ** y<[f32]:3,2> + 1f32"):
            emit(source, "product", reject=True)
        meta = emit("x<[f32]:4,3> ** y<[f32]:3,5>", "product")
        assert meta["tile"] == [4, 3, 5] and meta["inputs"] == ["x", "y"]
        emit("x<f32> > y<f32>", "map", "x", "mech_bad", reject=True)
        emit("x<f32> - y<f32>", "map", "z", "mech_bad", reject=True)
        emit("x<f64> - y<f64>", "fold", "x", "mech_bad", reject=True)
        emit("x<f32> - y<f32>", "fold", "x", "mech_sub")
        emit("x<f32> > y<f32>", "fold", "y", "mech_min")
        emit("+> math\nmath/exp(x<f32> - y<f32>)", "map", "x", "mech_exp")
        library = work / "kernels.so"
        subprocess.run(["cc", "-shared", *objects, "-lm", "-o", library], check=True)
        lib = ct.CDLL(str(library))
        ptr = ct.POINTER(ct.c_float)
        product = lib.mech_product_4_3_5
        product.argtypes, product.restype = [ptr, ptr, ptr], ct.c_uint32
        a = (ct.c_float * 12)(*range(-5, 7))
        b = (ct.c_float * 15)(*range(-7, 8))
        c = (ct.c_float * 20)()
        assert product(a, b, c) == 0
        assert list(c) == [sum(a[i + 4*k]*b[5*k+j] for k in range(3))
                           for j in range(5) for i in range(4)]
        before = bytes(c)
        a[0] = 3e38
        assert product(a, b, c) != 0 and bytes(c) == before
        for row in (lib.mech_sub, lib.mech_min, lib.mech_exp):
            row.argtypes = [ptr, ct.c_size_t, ct.c_float, ptr]
            row.restype = ct.c_float
        x = (ct.c_float * 3)(3., -1., 2.)
        assert lib.mech_sub(None, 0, 5., None) == 5.
        assert lib.mech_sub(x, 3, 5., None) == 2. - (-1. - (3. - 5.))
        assert lib.mech_min(x, 3, 0., None) == -1.
        lib.mech_exp(x, 3, 2., x)
        for value, argument in zip(x, (1., -3., 0.)):
            assert math.isclose(value, math.exp(argument), rel_tol=1e-7)
        # exp(-inf) would mask the overflow of a subtraction.
        x[0] = -3e38
        assert math.isnan(lib.mech_exp(x, 1, 3e38, x)) and x[0] < -2e38
        assert math.isnan(lib.mech_sub(x, 1, 3e38, None))
        print("checked dense product, ordered folds, in-place map and rejection cases")


if __name__ == "__main__":
    main(sys.argv[1])
