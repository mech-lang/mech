"""Test launch context with the exact pinned actors, original timing windows and C controls."""
import runpy

from common import *

crossover = runpy.run_path(str(HERE/"crossover.py"), run_name="imports")
os = crossover["os"]
rng_type = crossover["Random"]
permutations = crossover["permutations"]
median = crossover["median"]
rooted_actor = crossover["rooted_actor"]
environment = crossover["environment"]

destination = HERE / "launch-controls"
destination.mkdir()
modes = ("recorded", "same-path", "same-path-original-argv", "same-path-resigned")
schedule = {}
for lane in ("whole","entry"):
    rng = rng_type("launch context changes and same-byte controls " + lane)
    all_roles = list(permutations("ABC"))
    blocks = []
    for _ in range(4):
        orders = list(all_roles)
        rng.shuffle(orders)
        for order in orders:
            layout = list(modes)
            rng.shuffle(layout)
            blocks.append({"roles":order,"modes":layout})
    schedule[lane] = blocks
write(destination/"plan.json", {"modes":modes,"schedule":schedule,"comparison":"planning before native calls"})

def invoke(executable, arguments, argv0):
    process = subprocess.run([argv0,*arguments], executable=executable, cwd=REPO, env=environment,
                             capture_output=True, check=True)
    if process.stdout.startswith(b"{"):
        result = json.loads(process.stdout)
        sample, = result["samples_seconds"]
        return sample, b""
    match=crossover["re"].search(rb"(?m)^sample ([0-9.e+\-]+)$",process.stdout)
    assert match,(process.stdout[:120],process.stderr[:120])
    return float(match[1]),process.stdout[:match.start()]

for lane, blocks in schedule.items():
    result = []
    directory = destination/lane
    directory.mkdir()
    originals = {role:rooted_actor(lane,role) for role in "ABC"}
    signed = {r:directory/r for r in "ABC"}
    for role,path in signed.items():
        crossover["shutil"].copy2(originals[role][0],path)
        crossover["relink"](path)
        orig = originals[role][0].read_bytes()
        copy = path.read_bytes()
        orig_at,orig_size,orig_off = crossover["text_segments"](orig)
        copy_at,copy_size,copy_off = crossover["text_segments"](copy)
        assert (orig_at,orig_size,orig_off)==(copy_at,copy_size,copy_off)
        assert orig[orig_off:orig_off+orig_size]==copy[copy_off:copy_off+copy_size]
    launch = destination/"2mm-worker"
    expected = {}
    for spec in blocks:
        observation = {}
        for mode in spec["modes"]:
            current = {}
            for role in spec["roles"]:
                original, args = originals[role]
                if mode == "recorded":
                    executable = argv0 = original
                else:
                    launch.unlink(missing_ok=True)
                    os.link(signed[role] if mode=="same-path-resigned" else original,launch)
                    executable = launch
                    argv0 = original if mode=="same-path-original-argv" else launch
                elapsed, output = invoke(executable,args,argv0)
                assert expected.setdefault(role,output)==output
                current[role]=elapsed
            observation[mode]=current
        result.append(observation)
    write(directory/"observations.json",result)
    estimates={}
    for mode in modes:
        samples={role:median(row[mode][role] for row in result) for role in "ABC"}
        estimates[mode]={"previous_ratio":samples["A"]/samples["C"],"new_ratio":samples["B"]/samples["C"],
                         "speedup_percent":100*(samples["A"]/samples["B"]-1)}
    def factors(rows,mode,role):
        return median(row["recorded"][role] for row in rows)/median(row[mode][role] for row in rows)
    for mode in modes[1:]:
        for role in "ABC":
            rng=rng_type(lane+mode+role)
            draws=sorted(100*(factors([result[rng.randrange(len(result))] for _ in result],mode,role)-1)
                         for _ in range(5000))
            estimates[mode][role+"_same_worker_vs_recorded"]={
                "speedup_percent":100*(factors(result,mode,role)-1),"interval95_percent":[draws[124], draws[4874]]}
    write(directory/"results.json",estimates)
    print(lane, estimates, flush=True)
