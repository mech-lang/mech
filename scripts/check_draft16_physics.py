#!/usr/bin/env python3
"""Check Draft 16 numerical models and recorded latency with NumPy.

Run python3 scripts/check_draft16_physics.py . from the repository root.
Checks magnitudes only. Unit checking and runtime execution belong to the Rust tests.
"""

import argparse
import ast
import csv
import hashlib
import json
import math
import operator
import re
from pathlib import Path

import numpy as np


def require(ok, message):
    if not ok:
        raise ValueError(message)


# Only arithmetic in the EKF example. Treat names as data and never execute source.
BINARY = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv}
FUNCTIONS = {"abs": abs, "sin": math.sin, "cos": math.cos, "sqrt": math.sqrt, "atan2": math.atan2}


def arithmetic(node):
    if isinstance(node, ast.Constant) and type(node.value) in (int, float):
        return lambda env: float(node.value)
    if isinstance(node, ast.Name):
        return operator.itemgetter(node.id)
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        operand = arithmetic(node.operand)
        return lambda env: -operand(env)
    if isinstance(node, ast.BinOp) and type(node.op) in BINARY:
        left, op, right = arithmetic(node.left), BINARY[type(node.op)], arithmetic(node.right)
        return lambda env: op(left(env), right(env))
    if isinstance(node, ast.Compare) and len(node.ops) == 1 and isinstance(node.ops[0], ast.Gt):
        left, right = arithmetic(node.left), arithmetic(node.comparators[0])
        return lambda env: left(env) > right(env)
    if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and not node.keywords:
        fn = FUNCTIONS[node.func.id]
        args = [arithmetic(arg) for arg in node.args]
        return lambda env: fn(*(arg(env) for arg in args))
    raise ValueError(f"Unsupported EKF expression {ast.dump(node)}")


def equation(text):
    text = re.sub(r"<[\w-]+>", "", text).replace("math/", "")
    text = re.sub(r"(?<=[a-z])-(?=[a-z])", "_", text)
    return arithmetic(ast.parse(text, mode="eval").body)


def scalar_trace(source, frames):
    declarations, tick = source.split("~> tick {")
    env = {"true": True}
    for line in declarations.splitlines():
        if not line or line.startswith(("--", "<", "+>")):
            continue
        name, value = line.lstrip("~").split(" := ")
        if name == "frames":
            demo = [[float(x) for x in row.split()] for row in value.split("|")[2:-1]]
            np.testing.assert_array_equal(demo, frames[:3])
        else:
            env[name.split("<")[0].replace("-", "_")] = equation(value)(env)

    # Feed the complete trace in place of the demo's three-row sample cycle.
    step = []
    for line in tick.split("}")[0].splitlines():
        line = line.strip()
        if not line or line.startswith("--") or line == "sample = sample % 3 + 1":
            continue
        name, rhs = re.split(r" :?= ", line)
        step.append((name.replace("-", "_"), equation(rhs.removeprefix("frames[sample]."))))

    fields = "speed yaw distance bearing".split()
    components = "x y heading pxx pxy pxh pxy pyy pyh pxh pyh phh".split()
    for turn, frame in enumerate(frames.tolist(), 1):
        env.update(zip(fields, frame))
        for name, compute in step:
            value = compute(env)
            if name.endswith("!"):
                require(value is True, f"EKF guard {name} failed at turn {turn}")
            else:
                require(math.isfinite(value), f"Nonfinite {name} at turn {turn}")
                env[name] = value
        yield [env[name] for name in components]


def joseph_trace(config, frames):
    def covariance(name, size):
        return np.array(config[name + "_covariance_column_major"]).reshape((size, size), order="F")

    state = np.array(config["initial_state"])
    dt, landmark = config["dt"], np.array(config["landmark"])
    P, Q, R = covariance("initial", 3), covariance("process", 2), covariance("measurement", 2)
    for speed, yaw, distance, bearing in frames:
        c, s = math.cos(state[2]), math.sin(state[2])
        F = np.array([[1, 0, -speed*s*dt], [0, 1, speed*c*dt], [0, 0, 1]])
        G = np.array([[c*dt, 0], [s*dt, 0], [0, dt]])
        P = F @ P @ F.T + G @ Q @ G.T
        state += np.array([speed*c*dt, speed*s*dt, yaw*dt])

        x, y = landmark - state[:2]
        q = x*x + y*y
        require(q > 1e-12, "Landmark too close")
        r = math.sqrt(q)
        H = np.array([[-x/r, -y/r, 0], [y/q, -x/q, -1]])
        S = H @ P @ H.T + R
        require(abs(np.linalg.det(S)) > 1e-12, "Singular innovation covariance")
        K = np.linalg.solve(S.T, (P @ H.T).T).T
        state += K @ np.array([distance - r, bearing - (math.atan2(y, x) - state[2])])
        A = np.eye(3) - K @ H
        P = A @ P @ A.T + K @ R @ K.T
        P = (P + P.T) * 0.5
        yield np.concatenate((state, P.ravel(order="F")))


def check_ekf(root, examples):
    fixture = root / "tests/fixtures/resident-ekf"
    manifest = json.loads((fixture / "ekf-v1.json").read_text())
    data = (fixture / "ekf-input-v1.bin").read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    require(digest == manifest["trace"]["sha256"], "EKF input digest mismatch")
    frames = np.frombuffer(data, dtype="<f8").reshape(-1, 4)
    require(len(frames) == manifest["episode_length"] == 4096, "Unexpected EKF input length")
    print(f"EKF input SHA-256 {digest}")

    expected = np.array(list(joseph_trace(manifest["constants"], frames)))
    smallest = np.linalg.eigvalsh(expected[:, 3:].reshape(-1, 3, 3)).min()
    require(smallest > 0, "Reference posterior is not positive definite")
    actual = np.array(list(scalar_trace((examples / "ekf.mec").read_text(), frames)))
    np.testing.assert_allclose(actual, expected, atol=1e-10, rtol=1e-10, equal_nan=False)
    final = manifest["reference"]
    frozen = final["final_state"] + final["final_covariance_column_major"]
    np.testing.assert_allclose(actual[-1], frozen, atol=1e-10, rtol=0, equal_nan=False)
    print(f"EKF {len(frames)} turns, {actual.size} components, "
          f"max error {abs(actual - expected).max():.6g}, "
          f"final manifest error {abs(actual[-1] - frozen).max():.6g}, "
          f"min reference eigenvalue {smallest:.6g}")


def orbit_inputs(path, arrays):
    # Read each layout separately. Convert the literal velocities from AU/day to AU/year.
    text = path.read_text().split("~> tick {")[0]
    for declaration in ("<yr> ::= 31556736<s>", "<day> ::= 86400<s>", "step<yr> := 0.01",
                        "pi := 3.141592654", "solar-gm<gravity> := 4<gravity> * pi * pi"):
        require(declaration in text.splitlines(), f"Unexpected {path.name} constants")
    fields = dict(re.findall(r"^~?([\w-]+)<\w+> := (.+)$", text, re.M))
    axes = "x y z vx vy vz".split()
    if arrays:
        columns = [fields[k].strip("[]").split() for k in axes]
        ratios = re.findall(r"\((\S+) \* solar-gm\)", fields["mu"])
    else:
        columns = [[fields[f"{k}{i}"] for i in range(10)] for k in axes]
        bodies = "sun mercury venus earth mars jupiter saturn uranus neptune pluto".split()
        ratios = [fields["gm-" + body].removesuffix(" * solar-gm") for body in bodies]
        require(ratios[0] == "solar-gm", "Unexpected solar mass")
        ratios[0] = "1"
    position = np.array(columns[:3], dtype=float).T
    velocity = np.array([[float(v.removesuffix("<per-day_f64>")) for v in col] for col in columns[3:]]).T
    require(all(v.endswith("<per-day_f64>") for col in columns[3:] for v in col), "Expected AU/day")
    return position, velocity * 365.24, np.array(ratios, dtype=float) * (4 * 3.141592654**2)


def check_orbits(examples):
    p, v, mass = orbit_inputs(examples / "n-body.mec", False)
    point, vel, mu = orbit_inputs(examples / "n-body-arrays.mec", True)
    np.testing.assert_array_equal(np.column_stack((p, v, mass)), np.column_stack((point, vel, mu)))
    left, right = np.triu_indices(10, 1)
    dt, worst = 0.01, 0.0
    for turn in range(1, 4):
        # Scalar control computes each inverse cube and updates both endpoints.
        for i in range(10):
            for j in range(i + 1, 10):
                delta = p[i] - p[j]
                scale = dt * sum(x*x for x in delta) ** -1.5
                for axis, dx in enumerate(delta):
                    v[i, axis] -= dx * mass[j] * scale
                    v[j, axis] += dx * mass[i] * scale
        p += v * dt

        # Array model accumulates all repeated indices before drifting.
        delta = point[left] - point[right]
        squared = np.sum(delta * delta, axis=1)
        factor = dt / (squared * np.sqrt(squared))
        np.add.at(vel, right, delta * mu[left, None] * factor[:, None])
        np.subtract.at(vel, left, delta * mu[right, None] * factor[:, None])
        point += vel * dt
        error = np.abs(np.stack((point - p, vel - v))).max()
        require(error < 1e-12, f"Orbit mismatch at turn {turn}: {error}")
        worst = max(worst, error)
    print(f"N-body scalar vs array, 3 turns × 60 components, max error {worst:.6g}")


def check_latency(root):
    path = root / "docs/design/measurements/draft16-filter-latency.csv"
    samples = {backend: {} for backend in ("interpreter", "resident", "native", "gpu")}
    with path.open(newline="") as file:
        for row in csv.DictReader(file):
            group = samples[row["backend"]]
            frame, ns = int(row["frame"]), int(row["elapsed_ns"])
            require(frame not in group and ns > 0, f"Invalid latency sample {row}")
            group[frame] = ns
    for backend, group in samples.items():
        require(group.keys() == set(range(5, 105)), f"Unexpected {backend} sample frames")
        ordered = sorted(group.values())
        # For exactly 100 observations the nearest rank is the percentile itself.
        ranks = [ordered[k - 1] / 1e6 for k in (50, 95, 99, 100)]
        misses = sum(ns > 50_000_000 for ns in ordered)
        print(f"{backend} p50/p95/p99/max (ms) " + " ".join(f"{x:.3f}" for x in ranks)
              + f", 50 ms deadline misses {misses}/100")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, nargs="?", default=Path.cwd())
    root = parser.parse_args().root
    examples = root / "examples/draft16"
    check_ekf(root, examples)
    check_orbits(examples)
    check_latency(root)
