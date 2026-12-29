"""Describe the literal backedges entering the shared Radix state dispatch."""
from collections import defaultdict, deque
from pathlib import Path
import re
import sys


def parse(path):
    blocks = {}
    owner = {}
    literals = {}
    for line in path.read_text().splitlines():
        head = re.match(r"^block(\d+)(?:\((.*)\))?(?: cold)?:$", line)
        if head:
            block = int(head[1])
            params = re.findall(r"v\d+", head[2] or "")
            blocks[block] = (params, [])
            owner.update((value, block) for value in params)
        if line.startswith("    ") and blocks:
            text = line.split(";")[0].strip()
            blocks[block][1].append(text)
            if " = " in text:
                result, operation = text.split(" = ", 1)
                owner.update((value, block) for value in re.findall(r"v\d+", result))
                if operation.startswith("iconst"):
                    literals[result] = int(operation.split()[1].replace("_", ""), 0)
    return blocks, owner, literals


def calls(text):
    return [
        (int(target), re.findall(r"v\d+", arguments or ""))
        for target, arguments in re.findall(r"block(\d+)(?:\(([^)]+)\))?", text)
    ]


def analyze(path, latch):
    blocks, owner, literals = parse(path)
    parents = defaultdict(set)
    uses = defaultdict(set)
    children = {}
    for block, (params, ops) in blocks.items():
        children[block] = calls(ops[-1])
        for dest, _ in children[block]:
            parents[dest].add(block)
        for line in ops:
            for use in re.findall(r"\bv\d+\b", line.split(" = ")[-1]):
                uses[use].add(block)

    entry = next(iter(blocks))
    dom = {block: set(blocks) for block in blocks}
    dom[entry] = {entry}
    pending = deque(b for b in blocks if b != entry)
    queued = set(pending)
    while pending:
        block = pending.popleft()
        queued.discard(block)
        new = {block}
        if parents[block]:
            new.update(set.intersection(*(dom[p] for p in parents[block])))
        if new != dom[block]:
            dom[block] = new
            for next_block, _ in children[block]:
                if next_block not in queued and next_block != entry:
                    queued.add(next_block)
                    pending.append(next_block)

    for block in sorted(parents[latch]):
        [(_, original_args)] = [(b, args) for b, args in children[block] if b == latch]
        route = []
        tests = []
        known = dict(literals)
        transport = {}
        current, incoming = latch, original_args
        stop = ""
        while current not in route:
            params, instructions = blocks[current]
            transport.update((p, transport.get(a, a)) for p, a in zip(params, incoming))
            for p in params:
                if transport[p] in known:
                    known[p] = known[transport[p]]
            branches = children[current]
            for text in instructions[:-1]:
                result, op = text.split(" = ") if " = " in text else ("", text)
                if result in literals:
                    continue
                compare = re.fullmatch(r"icmp_imm(?:\.\w+)? eq (v\d+), ([-0-9]+)", op)
                if compare:
                    word = known.get(compare[1])
                    if word is not None:
                        known[result] = int(word == int(compare[2]))
                    continue
                extend = re.fullmatch(r"uextend(?:\.\w+)? (v\d+)", op)
                if extend:
                    if extend[1] in known:
                        known[result] = known[extend[1]]
                    continue
                stop = text
                break
            if stop:
                break
            if len(branches) == 1 and instructions[-1].startswith("jump"):
                selected = branches[0]
            elif len(branches) == 2 and instructions[-1].startswith("brif"):
                condition = re.search(r"v\d+", instructions[-1])[0]
                if condition not in known:
                    stop = instructions[-1]
                    break
                tests.append((current, condition, known[condition]))
                selected = branches[1 - known[condition]]
            else:
                stop = instructions[-1]
                break
            route.append(current)
            current, incoming = selected

        rejected = []
        repairs = []
        for value, definition in owner.items():
            if definition not in route:
                continue
            pending = [current]
            seen = {definition}
            while pending:
                v = pending.pop()
                if v in seen:
                    continue
                seen.add(v)
                pending.extend(b for b, _ in children[v])
            live = seen & uses[value] - {definition}
            if live:
                repairs.append(value)
                if definition not in dom[current] or any(current not in dom[b] for b in live):
                    rejected.append((value, sorted(b for b in live if current not in dom[b])))
        print(block, "tag", literals.get(original_args[0]), "known tests", len(tests),
              "target", current, "stop", stop, "lives", len(repairs),
              "invalid scopes", len(rejected), "first", rejected[:2],
              "backedge", bool(set(route) & dom[block]), flush=True)


if __name__ == "__main__":
    analyze(Path(sys.argv[1]), int(sys.argv[2]))
