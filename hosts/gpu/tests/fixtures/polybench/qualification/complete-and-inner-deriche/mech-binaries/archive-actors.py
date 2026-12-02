#!/usr/bin/env python3
"""Archive and restore the exact Mech executables and Objects for a frozen paired timing plan."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import tarfile
import tempfile

ARMS = ("A", "B")
FORMS = ("original", "decoded")


def check(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes())


def sha(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def save(path, value):
    with path.open("x") as out:
        print(json.dumps(value, indent=2, allow_nan=False), file=out)


def object_name(digest):
    return "files/" + digest


def inventory(plan, frozen):
    """Make relocatable bindings using only hashes and argv from the retained evidence."""
    check(plan["commit"] == frozen["candidate_commit"], "Different compiler commits")
    names = set(frozen["arms"]["A"]["cases"])
    check(names == set(frozen["arms"]["B"]["cases"]) and len(names) == 30, "Incomplete Object freeze")
    check(set(plan["actors"]) == {"whole", "entry", "direct"}, "Expected whole, entry and direct lanes")
    paths, workers, objects = {}, {}, {}
    for lane, cases in plan["actors"].items():
        check(set(cases) == names if lane in ("whole", "entry") else set(cases) <= names, f"Incomplete {lane} inventory")
        workers[lane] = {}
        for name, roles in cases.items():
            workers[lane][name] = {}
            for arm in ARMS:
                spec = roles[arm]
                digest = spec["sha256"]
                original, *tail = spec["argv"]
                # Each runner entry can be looked up independently with its original command tail.
                workers[lane][name][arm] = {"sha256": digest, "argv": [object_name(digest), *tail]}
                paths.setdefault(digest, set()).add(Path(original))
            check(roles["C"]["sha256"], f"{name}/{lane}: missing reference control")
    for name in sorted(names):
        objects[name] = {}
        for arm in ARMS:
            objects[name][arm] = {}
            for form in FORMS:
                spec = frozen["arms"][arm]["cases"][name][form]["object"]
                digest = spec["sha256"]
                objects[name][arm][form] = {"sha256": digest, "file": object_name(digest)}
                paths.setdefault(digest, set()).add(Path(spec["path"]))
    check(all(re.fullmatch("[0-9a-f]{64}", h) for h in paths), "Invalid frozen SHA-256")
    return paths, workers, objects


def pack(args):
    check(not args.out.exists(), "Choose a new package directory")
    plan, frozen = read(args.plan), read(args.freeze)
    check(sha(args.freeze) == plan["freeze_sha256"], "The plan and freeze digests differ")
    paths, workers, objects = inventory(plan, frozen)
    modes = {row["sha256"] for lanes in workers.values() for case in lanes.values() for row in case.values()}
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".boundary-evidence-", dir=args.out.parent) as temp:
        dest = Path(temp)/"package"
        dest.mkdir()
        for source, name in ((args.plan, "plan.json"), (args.freeze, "freeze.json"), (Path(__file__), "archive-actors.py")):
            shutil.copyfile(source, dest/name)
        sizes = {}
        archive = dest/"mech-files.tar.xz"
        with tarfile.open(archive, "x:xz", preset=5) as tar:
            # Keep similar executables close together in the compression dictionary.
            for digest, bind in sorted(paths.items(), key=lambda row: (row[0] not in modes, str(min(row[1])))):
                for path in bind:
                    check(sha(path) == digest, f"Frozen file changed: {path}")
                path = min(bind)
                sizes[digest] = path.stat().st_size
                item = tarfile.TarInfo(object_name(digest))
                item.size, item.mode = sizes[digest], (0o755 if digest in modes else 0o644)
                with path.open("rb") as handle:
                    tar.addfile(item, handle)
        save(dest/"index.json", {"schema":"mech.polybench.boundary-binaries.v1", "source_commit":plan["commit"],
             "plan_sha256":sha(dest/"plan.json"), "freeze_sha256":sha(dest/"freeze.json"),
             "archive":{"file":archive.name, "sha256":sha(archive), "bytes":archive.stat().st_size},
             "distinct_bytes":sum(sizes.values()), "distinct_files":len(sizes), "sizes":sizes,
             "workers":workers, "objects":objects, "scope":"Measured Mech executables and all frozen original/decoded Objects for both compilers. Reference C binaries are supplied by the separate C control package."})
        verify(dest, None)
        dest.rename(args.out)
    print(args.out/"index.json")


def verify(package, restore):
    index = read(package/"index.json")
    check(index["schema"]=="mech.polybench.boundary-binaries.v1", "Unexpected binary evidence schema")
    plan = read(package/"plan.json")
    freeze = read(package/"freeze.json")
    check(sha(package/"plan.json")==index["plan_sha256"] and sha(package/"freeze.json")==index["freeze_sha256"]==plan["freeze_sha256"],
          "Frozen plan or Object inventory changed")
    expected, workers, objects = inventory(plan, freeze)
    check(index["distinct_files"]==len(expected) and index["distinct_bytes"]==sum(index["sizes"].values()), "Summary counts changed")
    check(workers==index["workers"] and objects==index["objects"] and set(expected)==set(index["sizes"]),
          "Relative-role bindings differ from the signed-off plan or Object freeze")
    archive = package/"mech-files.tar.xz"
    check(sha(archive)==index["archive"]["sha256"] and archive.stat().st_size==index["archive"]["bytes"], "Archive digest changed")
    required = {object_name(digest):digest for digest in expected}
    executables = {row["sha256"] for lanes in workers.values() for roles in lanes.values() for row in roles.values()}
    if restore is not None:
        (restore/"files").mkdir(parents=True)
    with tarfile.open(archive,"r|xz") as tar:
        for item in tar:
            check(item.isfile() and item.name in required, "Duplicate, missing or unexpected archive member")
            digest = required.pop(item.name)
            check(item.size==index["sizes"][digest], f"Invalid payload length: {digest}")
            handle = tar.extractfile(item)
            if restore is None:
                h = hashlib.sha256()
                for block in iter(lambda: handle.read(1024*1024), b""):
                    h.update(block)
                computed = h.hexdigest()
            else:
                path = restore/object_name(digest)
                with path.open("xb") as output:
                    shutil.copyfileobj(handle,output)
                computed = sha(path)
                path.chmod(0o755 if digest in executables else 0o644)
            check(computed==digest, f"Invalid file content: {digest}")
    check(not required, "Incomplete archive")
    if restore is not None:
        # These paths resolve relative to restore. The original scored plan stays untouched.
        save(restore/"mech-actors.json",{"source_plan_sha256":index["plan_sha256"],"workers":workers,"objects":objects})
    return index


def main():
    cli=argparse.ArgumentParser(description=__doc__)
    sub=cli.add_subparsers(dest="command",required=True)
    packer=sub.add_parser("pack")
    for name in ("plan","freeze","out"):
        packer.add_argument("--"+name,type=Path,required=True)
    for cmd in ("verify","restore"):
        child=sub.add_parser(cmd)
        child.add_argument("--package",type=Path,required=True)
        if cmd=="restore":child.add_argument("--out",type=Path,required=True)
    args=cli.parse_args()
    if args.command=="pack":
        pack(args);return
    if args.command=="restore":
        check(not args.out.exists(), "Choose a new restore directory")
        args.out.parent.mkdir(parents=True,exist_ok=True)
        with tempfile.TemporaryDirectory(prefix=".boundary-restore-",dir=args.out.parent) as temp:
            dst=Path(temp)/"restored"
            result=verify(args.package,dst)
            dst.rename(args.out)
    else:
        result=verify(args.package,None)
    print(f"{result['distinct_files']} verified files, {result['distinct_bytes']} original bytes")

if __name__=="__main__":
    main()
