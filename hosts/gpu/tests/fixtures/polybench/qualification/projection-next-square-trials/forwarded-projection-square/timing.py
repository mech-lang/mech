"""Run fresh, balanced matched trials on the affected optimization program."""
from common import *

candidate = HERE / "qualified" / "arm" / "arm.json"
work = HERE / "physical-work.json"
edges = HERE / "replay" / "receipt.json"
scope = HERE / "full-scope.json"
assert read(scope)["changes_by_set"] == {"optimization": ["gramschmidt"], "holdout": []}
for role, arm in (("A", BASE), ("B", candidate)):
    inventory = read(arm)["inventory"]["cases"]["gramschmidt"]
    for form in ("original", "decoded"):
        object_sha = inventory[form]["object"]["sha256"]
        assert read(work)[role][form]["object_sha256"] == object_sha
        assert read(edges)[f"{role}/{form}/ordinary"]["exact_object_sha256"] == object_sha
reason = (HERE / "intent.md").read_text().strip()
for suffix in sys.argv[1:]:
    name = HERE.name + suffix
    folder = HERE / "studies" / name
    trial("declare", folder, "--name", name, "--reason", reason, "--case", "gramschmidt",
          *(flag for evidence in (work, edges, HERE / "intent.md", HERE / "measured.patch", scope)
            for flag in ("--evidence", evidence)))
    trial("plan-component", folder, "--a", BASE, "--b", candidate, "--c", C_INDEX)
    for stage in ("screen-whole", "screen-entry", "confirm-whole", "confirm-entry"):
        trial("run", folder, "--stage", stage, "--sha256", sha(folder / "plan.json"))
